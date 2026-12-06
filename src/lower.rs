use iced_x86::Instruction;
use rustc_middle::mir::pretty::MirWriter;
use rustc_middle::mir::{
    BinOp, Body, CastKind, Local, NonDivergingIntrinsic, Operand, Place, PlaceElem, Rvalue,
    START_BLOCK, StatementKind, TerminatorKind, UnOp,
};
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{self, EarlyBinder, Instance, Ty, TyCtxt, TypingEnv};
use rustc_span::{Span, sym};
use rustc_target::callconv::PassMode;

use crate::audit;
use crate::egraph;
use crate::error::{CodegenError, Result};
use crate::ir::{self, CmpCond, FuncIr, IntKind, Op, VReg};
use crate::regalloc;

pub struct LoweredFn {
    pub symbol: String,
    pub code: Vec<u8>,
    pub insts: Vec<Instruction>,
    pub mir: String,
}

const MAX_REG_ARGS: usize = 6;
const MAX_VEC_ARGS: usize = 8;
const RAW_U64: IntKind = IntKind { bits: 64, signed: false, is_bool: false, is_vec: false };

enum ResolvedPlace {
    Local(Local),
    Mem { base: VReg, offset: i32, kind: IntKind },
}

#[derive(Clone, Copy)]
enum LocalVal {
    Scalar(VReg),
    Pair(VReg, VReg),
}

struct Lowerer<'a, 'tcx> {
    tcx: TyCtxt<'tcx>,
    instance: Instance<'tcx>,
    body: &'a Body<'tcx>,
    ir: FuncIr,
    locals: Vec<Option<LocalVal>>,
    splats: std::collections::HashMap<VReg, u64>,
}

pub fn lower_fn<'tcx>(tcx: TyCtxt<'tcx>, instance: Instance<'tcx>) -> Result<LoweredFn> {
    let body = instance.instantiate_mir_and_normalize_erasing_regions(
        tcx,
        TypingEnv::fully_monomorphized(),
        EarlyBinder::bind(tcx, tcx.instance_mir(instance.def).clone()),
    );
    let mut mir = Vec::new();
    with_no_trimmed_paths!(MirWriter::new(tcx).write_mir_fn(&body, &mut mir))?;

    let mut l = Lowerer {
        tcx,
        instance,
        body: &body,
        ir: FuncIr::new(),
        locals: vec![None; body.local_decls.len()],
        splats: std::collections::HashMap::new(),
    };
    l.lower()?;
    ir::optimize(&mut l.ir)?;
    egraph::optimize_with_egg(&mut l.ir)?;
    let (code, insts) = regalloc::allocate_and_emit(&l.ir)?;
    let symbol = tcx.symbol_name(instance).name.to_string();
    audit::verify_ct(&symbol, &insts)?;

    Ok(LoweredFn {
        symbol,
        code,
        insts,
        mir: String::from_utf8(mir)?,
    })
}

impl<'a, 'tcx> Lowerer<'a, 'tcx> {
    fn int_kind(&self, ty: Ty<'tcx>, span: Span) -> Result<IntKind> {
        if ty.is_simd() {
            let layout = self
                .tcx
                .layout_of(TypingEnv::fully_monomorphized().as_query_input(ty))
                .map_err(|_| CodegenError::UnsupportedType { span, ty: ty.to_string() })?;
            match layout.size.bytes() {
                16 => return Ok(ir::VEC128),
                32 => return Ok(ir::VEC256),
                64 => return Ok(ir::VEC512),
                _ => return Err(CodegenError::UnsupportedType { span, ty: ty.to_string() }),
            }
        }
        let (bits, signed, is_bool) = match ty.kind() {
            ty::Bool => (8, false, true),
            ty::Uint(u) => (u.bit_width().unwrap_or(64) as u32, false, false),
            ty::Int(i) => (i.bit_width().unwrap_or(64) as u32, true, false),
            ty::Ref(_, inner, _) | ty::RawPtr(inner, _)
                if inner.is_sized(self.tcx, TypingEnv::fully_monomorphized()) =>
            {
                (64, false, false)
            }
            _ => return Err(CodegenError::UnsupportedType { span, ty: ty.to_string() }),
        };
        if bits > 128 {
            return Err(CodegenError::UnsupportedType { span, ty: ty.to_string() });
        }
        Ok(IntKind { bits, signed, is_bool, is_vec: false })
    }

    fn local_kind(&self, local: Local, span: Span) -> Result<IntKind> {
        self.int_kind(self.body.local_decls[local].ty, span)
    }

    fn place_local(&self, place: &Place<'tcx>, span: Span) -> Result<Local> {
        place.as_local().ok_or(CodegenError::UnsupportedPlaceProjection { span })
    }

    fn const_u64_of_vreg(&self, v: VReg) -> Option<u64> {
        let mut cur = v;
        for _ in 0..8 {
            let inst = self.ir.insts.iter().find(|i| i.dst == cur)?;
            match inst.op {
                Op::Const(c) => return Some(c),
                Op::Copy(s) | Op::Norm { src: s, .. } => cur = s,
                _ => return None,
            }
        }
        None
    }

    fn resolve_place(&mut self, place: &Place<'tcx>, span: Span) -> Result<ResolvedPlace> {
        if place.projection.is_empty() {
            return Ok(ResolvedPlace::Local(place.local));
        }
        let typing_env = TypingEnv::fully_monomorphized();
        let mut curr_ty = self.body.local_decls[place.local].ty;
        let mut mem: Option<(VReg, i64)> = None;

        for elem in place.projection {
            match elem {
                PlaceElem::Deref => {
                    let ptr_vreg = match mem {
                        None => match self.locals[place.local.as_usize()]
                            .as_ref()
                            .expect("use of uninitialized local")
                        {
                            LocalVal::Scalar(v) => *v,
                            LocalVal::Pair(..) => {
                                return Err(CodegenError::UnsupportedPlaceProjection { span });
                            }
                        },
                        Some((base, off)) => {
                            let offset = i32::try_from(off)
                                .map_err(|_| CodegenError::UnsupportedPlaceProjection { span })?;
                            self.ir.push(RAW_U64, Op::Load { base, offset, kind: RAW_U64 })
                        }
                    };
                    curr_ty = curr_ty
                        .builtin_deref(true)
                        .ok_or(CodegenError::UnsupportedPlaceProjection { span })?;
                    mem = Some((ptr_vreg, 0));
                }
                PlaceElem::Field(field, field_ty) => {
                    let (base, off) =
                        mem.ok_or(CodegenError::UnsupportedPlaceProjection { span })?;
                    let layout = self
                        .tcx
                        .layout_of(typing_env.as_query_input(curr_ty))
                        .map_err(|_| CodegenError::UnsupportedPlaceProjection { span })?;
                    let field_off = layout.fields.offset(field.as_usize()).bytes() as i64;
                    curr_ty = field_ty;
                    mem = Some((base, off + field_off));
                }
                PlaceElem::ConstantIndex { offset, min_length: _, from_end: false } => {
                    let (base, off) =
                        mem.ok_or(CodegenError::UnsupportedPlaceProjection { span })?;
                    let ty::Array(elem_ty, _) = *curr_ty.kind() else {
                        return Err(CodegenError::UnsupportedPlaceProjection { span });
                    };
                    let elem_layout = self
                        .tcx
                        .layout_of(typing_env.as_query_input(elem_ty))
                        .map_err(|_| CodegenError::UnsupportedPlaceProjection { span })?;
                    let elem_bytes = elem_layout.size.bytes() as i64;
                    curr_ty = elem_ty;
                    mem = Some((base, off + (offset as i64) * elem_bytes));
                }
                PlaceElem::Index(idx_local) => {
                    let (base, off) =
                        mem.ok_or(CodegenError::UnsupportedPlaceProjection { span })?;
                    let idx_vreg = match self.locals[idx_local.as_usize()] {
                        Some(LocalVal::Scalar(v)) => v,
                        _ => return Err(CodegenError::UnsupportedPlaceProjection { span }),
                    };
                    let idx = self
                        .const_u64_of_vreg(idx_vreg)
                        .ok_or(CodegenError::UnsupportedPlaceProjection { span })?;
                    let ty::Array(elem_ty, _) = *curr_ty.kind() else {
                        return Err(CodegenError::UnsupportedPlaceProjection { span });
                    };
                    let elem_layout = self
                        .tcx
                        .layout_of(typing_env.as_query_input(elem_ty))
                        .map_err(|_| CodegenError::UnsupportedPlaceProjection { span })?;
                    let elem_bytes = elem_layout.size.bytes() as i64;
                    curr_ty = elem_ty;
                    mem = Some((base, off + (idx as i64) * elem_bytes));
                }
                _ => return Err(CodegenError::UnsupportedPlaceProjection { span }),
            }
        }

        let (base, off) = mem.unwrap();
        let offset =
            i32::try_from(off).map_err(|_| CodegenError::UnsupportedPlaceProjection { span })?;
        let kind = self.int_kind(curr_ty, span)?;
        Ok(ResolvedPlace::Mem { base, offset, kind })
    }

    fn lower(&mut self) -> Result<()> {
        let fn_span = self.body.span;
        let typing_env = TypingEnv::fully_monomorphized();
        let fn_abi = self
            .tcx
            .fn_abi_of_instance(typing_env.as_query_input((self.instance, ty::List::empty())))
            .map_err(|_| CodegenError::FnAbi { span: fn_span })?;

        let mut reg_idx = 0;
        let mut vec_reg_idx = 0;
        for (i, arg) in fn_abi.args.iter().enumerate() {
            let local = Local::from_usize(i + 1);
            match arg.mode {
                PassMode::Ignore => {}
                PassMode::Direct(_) => {
                    let kind = self.local_kind(local, fn_span)?;
                    if kind.is_vec {
                        if vec_reg_idx >= MAX_VEC_ARGS {
                            return Err(CodegenError::StackArgsUnsupported { span: fn_span });
                        }
                        let v = self.ir.push(kind, Op::VArg { reg_idx: vec_reg_idx });
                        self.locals[local.as_usize()] = Some(LocalVal::Scalar(v));
                        vec_reg_idx += 1;
                    } else if kind.bits == 128 {
                        if reg_idx + 1 >= MAX_REG_ARGS {
                            return Err(CodegenError::StackArgsUnsupported { span: fn_span });
                        }
                        let lo = self.ir.push(RAW_U64, Op::Arg { reg_idx });
                        let hi = self.ir.push(RAW_U64, Op::Arg { reg_idx: reg_idx + 1 });
                        self.locals[local.as_usize()] = Some(LocalVal::Pair(lo, hi));
                        reg_idx += 2;
                    } else {
                        if reg_idx >= MAX_REG_ARGS {
                            return Err(CodegenError::StackArgsUnsupported { span: fn_span });
                        }
                        let raw = self.ir.push(RAW_U64, Op::Arg { reg_idx });
                        let norm = self.ir.push(kind, Op::Norm { src: raw, kind });
                        self.locals[local.as_usize()] = Some(LocalVal::Scalar(norm));
                        reg_idx += 1;
                    }
                }
                _ => return Err(CodegenError::NonScalarArg { span: fn_span }),
            }
        }

        let mut bb = START_BLOCK;
        let mut visited = vec![false; self.body.basic_blocks.len()];
        loop {
            if visited[bb.as_usize()] {
                return Err(CodegenError::UnsupportedTerminator {
                    span: self.body.basic_blocks[bb].terminator().source_info.span,
                    kind: "loop",
                });
            }
            visited[bb.as_usize()] = true;
            let block = &self.body.basic_blocks[bb];
            for stmt in &block.statements {
                let span = stmt.source_info.span;
                match &stmt.kind {
                    StatementKind::Assign(assign) => {
                        let (place, rvalue) = &**assign;
                        if place.projection.is_empty()
                            && self.body.local_decls[place.local].ty.is_unit()
                        {
                            continue;
                        }
                        match self.resolve_place(place, span)? {
                            ResolvedPlace::Local(dest) => {
                                let kind = self.local_kind(dest, span)?;
                                let val = self.rvalue_val(rvalue, kind, span)?;
                                let stored = match val {
                                    LocalVal::Scalar(v) if kind.is_vec => LocalVal::Scalar(v),
                                    LocalVal::Scalar(v) => {
                                        LocalVal::Scalar(self.ir.push(kind, Op::Norm { src: v, kind }))
                                    }
                                    LocalVal::Pair(lo, hi) => LocalVal::Pair(lo, hi),
                                };
                                self.locals[dest.as_usize()] = Some(stored);
                            }
                            ResolvedPlace::Mem { base, offset, kind } => {
                                match self.rvalue_val(rvalue, kind, span)? {
                                    LocalVal::Scalar(val) if kind.is_vec => {
                                        self.ir.push(kind, Op::VStore { base, offset, val });
                                    }
                                    LocalVal::Scalar(val) => {
                                        self.ir.push(kind, Op::Store { base, offset, val, kind });
                                    }
                                    LocalVal::Pair(lo, hi) => {
                                        self.ir.push(RAW_U64, Op::Store { base, offset, val: lo, kind: RAW_U64 });
                                        self.ir.push(RAW_U64, Op::Store { base, offset: offset + 8, val: hi, kind: RAW_U64 });
                                    }
                                }
                            }
                        }
                    }
                    StatementKind::StorageLive(_)
                    | StatementKind::StorageDead(_)
                    | StatementKind::Nop => {}
                    StatementKind::Intrinsic(intr)
                        if matches!(&**intr, NonDivergingIntrinsic::Assume(_)) => {}
                    _ => return Err(CodegenError::UnsupportedStatement { span }),
                }
            }

            let term = block.terminator();
            let span = term.source_info.span;
            match &term.kind {
                TerminatorKind::Return => break,
                TerminatorKind::Goto { target, .. } => bb = *target,
                TerminatorKind::Call { func, args, destination, target: Some(next), .. } => {
                    if let Some(is_left) = self.rotate_intrinsic(func)
                        && args.len() == 2
                    {
                        let dest = self.place_local(destination, span)?;
                        let kind = self.local_kind(dest, span)?;
                        let lhs = self.load_scalar(&args[0].node, span)?;
                        let rhs = self.load_scalar(&args[1].node, span)?;
                        let op = if is_left {
                            Op::Rol { lhs, rhs, bits: kind.bits }
                        } else {
                            Op::Ror { lhs, rhs, bits: kind.bits }
                        };
                        let val = self.ir.push(kind, op);
                        let norm = self.ir.push(kind, Op::Norm { src: val, kind });
                        self.locals[dest.as_usize()] = Some(LocalVal::Scalar(norm));
                        bb = *next;
                    } else if self.try_lower_simd_call(func, args, destination, span)? {
                        bb = *next;
                    } else {
                        return Err(CodegenError::UnsupportedTerminator {
                            span,
                            kind: term.kind.name(),
                        });
                    }
                }
                _ => {
                    return Err(CodegenError::UnsupportedTerminator {
                        span,
                        kind: term.kind.name(),
                    });
                }
            }
        }
        match fn_abi.ret.mode {
            PassMode::Ignore => self.ir.ret = None,
            PassMode::Direct(_) => match self.locals[Local::ZERO.as_usize()] {
                Some(LocalVal::Scalar(v)) => self.ir.ret = Some(v),
                Some(LocalVal::Pair(lo, hi)) => {
                    self.ir.ret = Some(lo);
                    self.ir.ret2 = Some(hi);
                }
                None => {}
            },
            _ => return Err(CodegenError::NonScalarReturn { span: fn_span }),
        }
        Ok(())
    }

    fn rotate_intrinsic(&self, func: &Operand<'tcx>) -> Option<bool> {
        let Operand::Constant(c) = func else {
            return None;
        };
        let ty::FnDef(def_id, _) = *c.ty().kind() else {
            return None;
        };
        let intrinsic = self.tcx.intrinsic(def_id)?;
        match intrinsic.name {
            ty::Intrinsic::Rustc(sym::rotate_left) => Some(true),
            ty::Intrinsic::Rustc(sym::rotate_right) => Some(false),
            _ => None,
        }
    }

    fn try_lower_simd_call(
        &mut self,
        func: &Operand<'tcx>,
        args: &[rustc_span::Spanned<Operand<'tcx>>],
        destination: &Place<'tcx>,
        span: Span,
    ) -> Result<bool> {
        let Operand::Constant(c) = func else {
            return Ok(false);
        };
        let ty::FnDef(def_id, generic_args) = *c.ty().kind() else {
            return Ok(false);
        };
        let name = self.tcx.item_name(def_id);
        let op = match name.as_str() {
            "_mm_add_epi32" | "_mm256_add_epi32" | "_mm512_add_epi32" | "simd_add"
                if args.len() == 2 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAdd32(a, b)
            }
            "_mm_sub_epi32" | "_mm256_sub_epi32" | "_mm512_sub_epi32" | "simd_sub"
                if args.len() == 2 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VSub32(a, b)
            }
            "_mm_xor_si128" | "_mm256_xor_si256" | "_mm512_xor_si512" | "simd_xor"
                if args.len() == 2 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VXor(a, b)
            }
            "_mm_and_si128" | "_mm256_and_si256" | "_mm512_and_si512" | "simd_and"
                if args.len() == 2 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAnd(a, b)
            }
            "_mm_andnot_si128" | "_mm256_andnot_si256" | "_mm512_andnot_si512"
                if args.len() == 2 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAndNot(a, b)
            }
            "_mm_or_si128" | "_mm256_or_si256" | "_mm512_or_si512" | "simd_or"
                if args.len() == 2 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VOr(a, b)
            }
            "_mm_shuffle_epi8" | "_mm256_shuffle_epi8" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VPshufb { lhs: a, mask: b }
            }
            "_mm_slli_epi32"
            | "_mm256_slli_epi32"
            | "_mm512_slli_epi32"
            | "_mm_srli_epi32"
            | "_mm256_srli_epi32"
            | "_mm512_srli_epi32"
            | "_mm512_rol_epi32"
                if args.len() == 1 =>
            {
                let a = self.load_scalar(&args[0].node, span)?;
                let imm_bits = generic_args
                    .skip_binder()
                    .const_at(0)
                    .try_to_scalar()
                    .and_then(|s| s.to_u32().discard_err())
                    .ok_or(CodegenError::ConstEval { span })?;
                let imm = (imm_bits & 31) as u8;
                if name.as_str().ends_with("_slli_epi32") {
                    Op::VShl32 { lhs: a, imm }
                } else if name.as_str().ends_with("_rol_epi32") {
                    Op::VRol32 { lhs: a, imm }
                } else {
                    Op::VShr32 { lhs: a, imm }
                }
            }
            "_mm512_ternarylogic_epi32" if args.len() == 3 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                let c = self.load_scalar(&args[2].node, span)?;
                let imm_bits = generic_args
                    .skip_binder()
                    .const_at(0)
                    .try_to_scalar()
                    .and_then(|s| s.to_u32().discard_err())
                    .ok_or(CodegenError::ConstEval { span })?;
                Op::VTernlog32 { a, b, c, imm: imm_bits as u8 }
            }
            "_mm_loadu_si128" | "_mm256_loadu_si256" | "_mm512_loadu_si512" if args.len() == 1 => {
                let base = self.load_scalar(&args[0].node, span)?;
                Op::VLoad { base, offset: 0 }
            }
            "_mm_storeu_si128" | "_mm256_storeu_si256" | "_mm512_storeu_si512"
                if args.len() == 2 =>
            {
                let base = self.load_scalar(&args[0].node, span)?;
                let val = self.load_scalar(&args[1].node, span)?;
                let store_kind = if name.as_str().contains("512") {
                    ir::VEC512
                } else if name.as_str().contains("256") {
                    ir::VEC256
                } else {
                    ir::VEC128
                };
                self.ir.push(store_kind, Op::VStore { base, offset: 0, val });
                return Ok(true);
            }
            "simd_shl" | "simd_shr" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let rhs = self.load_scalar(&args[1].node, span)?;
                let k = self
                    .splats
                    .get(&rhs)
                    .copied()
                    .ok_or(CodegenError::ConstEval { span })?;
                let imm = (k & 31) as u8;
                if name.as_str() == "simd_shl" {
                    Op::VShl32 { lhs: a, imm }
                } else {
                    Op::VShr32 { lhs: a, imm }
                }
            }
            "splat" if args.len() == 1 => {
                let val = self.load_scalar(&args[0].node, span)?;
                let c = self
                    .const_u64_of_vreg(val)
                    .ok_or(CodegenError::ConstEval { span })?;
                let dest = self.place_local(destination, span)?;
                let dst_kind = self.local_kind(dest, span)?;
                let c32 = c as u32 as u64;
                let pair = (c32) | (c32 << 32);
                let v = self.ir.push(dst_kind, Op::VConst([pair, pair]));
                self.splats.insert(v, c);
                self.locals[dest.as_usize()] = Some(LocalVal::Scalar(v));
                return Ok(true);
            }
            _ if name.as_str().starts_with("as_") && args.len() == 1 => {
                let v = self.load_scalar(&args[0].node, span)?;
                let dest = self.place_local(destination, span)?;
                let dst_kind = self.local_kind(dest, span)?;
                if !dst_kind.is_vec {
                    return Ok(false);
                }
                self.locals[dest.as_usize()] = Some(LocalVal::Scalar(v));
                return Ok(true);
            }
            _ => return Ok(false),
        };
        let dest = self.place_local(destination, span)?;
        let dst_kind = self.local_kind(dest, span)?;
        let v = self.ir.push(dst_kind, op);
        self.locals[dest.as_usize()] = Some(LocalVal::Scalar(v));
        Ok(true)
    }

    fn operand_kind(&self, op: &Operand<'tcx>, span: Span) -> Result<IntKind> {
        self.int_kind(op.ty(&self.body.local_decls, self.tcx), span)
    }

    fn load_scalar(&mut self, op: &Operand<'tcx>, span: Span) -> Result<VReg> {
        match self.load_val(op, span)? {
            LocalVal::Scalar(v) => Ok(v),
            LocalVal::Pair(..) => Err(CodegenError::UnsupportedType {
                span,
                ty: op.ty(&self.body.local_decls, self.tcx).to_string(),
            }),
        }
    }

    fn load_val(&mut self, op: &Operand<'tcx>, span: Span) -> Result<LocalVal> {
        match op {
            Operand::Copy(place) | Operand::Move(place) => match self.resolve_place(place, span)? {
                ResolvedPlace::Local(local) => {
                    Ok(self.locals[local.as_usize()]
                        .as_ref()
                        .map(|v| match *v {
                            LocalVal::Scalar(x) => LocalVal::Scalar(x),
                            LocalVal::Pair(lo, hi) => LocalVal::Pair(lo, hi),
                        })
                        .expect("use of uninitialized local"))
                }
                ResolvedPlace::Mem { base, offset, kind } => {
                    if kind.is_vec {
                        Ok(LocalVal::Scalar(self.ir.push(kind, Op::VLoad { base, offset })))
                    } else if kind.bits == 128 {
                        let lo = self.ir.push(RAW_U64, Op::Load { base, offset, kind: RAW_U64 });
                        let hi = self
                            .ir
                            .push(RAW_U64, Op::Load { base, offset: offset + 8, kind: RAW_U64 });
                        Ok(LocalVal::Pair(lo, hi))
                    } else {
                        Ok(LocalVal::Scalar(self.ir.push(kind, Op::Load { base, offset, kind })))
                    }
                }
            },
            Operand::Constant(c) => {
                let kind = self.int_kind(c.ty(), span)?;
                let bits = c
                    .const_
                    .try_eval_bits(self.tcx, TypingEnv::fully_monomorphized())
                    .ok_or(CodegenError::ConstEval { span })?;
                if kind.bits == 128 {
                    let lo = self.ir.push(RAW_U64, Op::Const(bits as u64));
                    let hi = self.ir.push(RAW_U64, Op::Const((bits >> 64) as u64));
                    Ok(LocalVal::Pair(lo, hi))
                } else {
                    let value = ir::normalize_imm(bits as u64, kind)?;
                    Ok(LocalVal::Scalar(self.ir.push(kind, Op::Const(value))))
                }
            }
            Operand::RuntimeChecks(_) => Err(CodegenError::RuntimeChecksUnsupported { span }),
        }
    }

    fn rvalue_val(&mut self, rvalue: &Rvalue<'tcx>, dst_kind: IntKind, span: Span) -> Result<LocalVal> {
        match rvalue {
            Rvalue::Use(op, _)
            | Rvalue::Cast(CastKind::PtrToPtr | CastKind::PointerCoercion(..), op, _) => {
                self.load_val(op, span)
            }
            Rvalue::Cast(CastKind::Transmute, op, _) => {
                let src_kind = self.operand_kind(op, span)?;
                if src_kind.is_vec && dst_kind.is_vec && src_kind.bits == dst_kind.bits {
                    self.load_val(op, span)
                } else {
                    Err(CodegenError::UnsupportedRvalue { span })
                }
            }
            Rvalue::Cast(CastKind::IntToInt, op, _) => {
                let src_kind = self.operand_kind(op, span)?;
                match (self.load_val(op, span)?, dst_kind.bits) {
                    (LocalVal::Scalar(v), 128) => {
                        let hi = if src_kind.signed {
                            let s63 = self.ir.push(RAW_U64, Op::Const(63));
                            self.ir.push(RAW_U64, Op::Shr { lhs: v, rhs: s63, bits: 64, signed: true })
                        } else {
                            self.ir.push(RAW_U64, Op::Const(0))
                        };
                        Ok(LocalVal::Pair(v, hi))
                    }
                    (LocalVal::Pair(lo, _), b) if b <= 64 => Ok(LocalVal::Scalar(lo)),
                    (other, _) => Ok(other),
                }
            }
            Rvalue::UnaryOp(UnOp::Not, op) => {
                let kind = self.operand_kind(op, span)?;
                match self.load_val(op, span)? {
                    LocalVal::Scalar(src) => {
                        Ok(LocalVal::Scalar(self.ir.push(dst_kind, Op::Not { src, is_bool: kind.is_bool })))
                    }
                    LocalVal::Pair(lo, hi) => {
                        let nlo = self.ir.push(RAW_U64, Op::Not { src: lo, is_bool: false });
                        let nhi = self.ir.push(RAW_U64, Op::Not { src: hi, is_bool: false });
                        Ok(LocalVal::Pair(nlo, nhi))
                    }
                }
            }
            Rvalue::UnaryOp(UnOp::Neg, op) => match self.load_val(op, span)? {
                LocalVal::Scalar(src) => Ok(LocalVal::Scalar(self.ir.push(dst_kind, Op::Neg(src)))),
                LocalVal::Pair(lo, hi) => {
                    let z1 = self.ir.push(RAW_U64, Op::Const(0));
                    let z2 = self.ir.push(RAW_U64, Op::Const(0));
                    let (nlo, nhi) = self.ir.push2(RAW_U64, Op::Sub128 { lo1: z1, hi1: z2, lo2: lo, hi2: hi });
                    Ok(LocalVal::Pair(nlo, nhi))
                }
            },
            Rvalue::BinaryOp(op, operands) => {
                let (lhs, rhs) = &**operands;
                let kind = self.operand_kind(lhs, span)?;
                if kind.bits == 128 {
                    let l = self.load_val(lhs, span)?;
                    let r = self.load_val(rhs, span)?;
                    self.binop128(*op, kind, l, r, span)
                } else {
                    let l = self.load_scalar(lhs, span)?;
                    let r = self.load_scalar(rhs, span)?;
                    Ok(LocalVal::Scalar(self.binop(*op, kind, dst_kind, l, r, span)?))
                }
            }
            _ => Err(CodegenError::UnsupportedRvalue { span }),
        }
    }

    fn binop128(
        &mut self,
        op: BinOp,
        op_kind: IntKind,
        lhs: LocalVal,
        rhs: LocalVal,
        span: Span,
    ) -> Result<LocalVal> {
        let LocalVal::Pair(lo1, hi1) = lhs else {
            return Err(CodegenError::UnsupportedRvalue { span });
        };
        match op {
            BinOp::Add | BinOp::AddUnchecked => {
                let LocalVal::Pair(lo2, hi2) = rhs else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                };
                let (lo, hi) = self.ir.push2(RAW_U64, Op::Add128 { lo1, hi1, lo2, hi2 });
                Ok(LocalVal::Pair(lo, hi))
            }
            BinOp::Sub | BinOp::SubUnchecked => {
                let LocalVal::Pair(lo2, hi2) = rhs else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                };
                let (lo, hi) = self.ir.push2(RAW_U64, Op::Sub128 { lo1, hi1, lo2, hi2 });
                Ok(LocalVal::Pair(lo, hi))
            }
            BinOp::Mul | BinOp::MulUnchecked => {
                let LocalVal::Pair(lo2, hi2) = rhs else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                };
                let (lo, hi_base) = self.ir.push2(RAW_U64, Op::MulWide64(lo1, lo2));
                let p1 = self.ir.push(RAW_U64, Op::Mul(lo1, hi2));
                let p2 = self.ir.push(RAW_U64, Op::Mul(hi1, lo2));
                let cross = self.ir.push(RAW_U64, Op::Add(p1, p2));
                let hi = self.ir.push(RAW_U64, Op::Add(hi_base, cross));
                Ok(LocalVal::Pair(lo, hi))
            }
            BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor => {
                let LocalVal::Pair(lo2, hi2) = rhs else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                };
                let (lo_op, hi_op) = match op {
                    BinOp::BitAnd => (Op::And(lo1, lo2), Op::And(hi1, hi2)),
                    BinOp::BitOr => (Op::Or(lo1, lo2), Op::Or(hi1, hi2)),
                    BinOp::BitXor => (Op::Xor(lo1, lo2), Op::Xor(hi1, hi2)),
                    _ => unreachable!(),
                };
                Ok(LocalVal::Pair(self.ir.push(RAW_U64, lo_op), self.ir.push(RAW_U64, hi_op)))
            }
            BinOp::Shl | BinOp::ShlUnchecked | BinOp::Shr | BinOp::ShrUnchecked => {
                let rhs_v = match rhs {
                    LocalVal::Scalar(v) => v,
                    LocalVal::Pair(lo, _) => lo,
                };
                let k = self
                    .const_u64_of_vreg(rhs_v)
                    .ok_or_else(|| CodegenError::UnsupportedBinOp { span, op: format!("{op:?}") })?
                    & 127;
                let is_shl = matches!(op, BinOp::Shl | BinOp::ShlUnchecked);
                if k == 0 {
                    return Ok(LocalVal::Pair(lo1, hi1));
                }
                if k == 64 {
                    return if is_shl {
                        let z = self.ir.push(RAW_U64, Op::Const(0));
                        Ok(LocalVal::Pair(z, lo1))
                    } else if op_kind.signed {
                        let c63 = self.ir.push(RAW_U64, Op::Const(63));
                        let sign = self
                            .ir
                            .push(RAW_U64, Op::Shr { lhs: hi1, rhs: c63, bits: 64, signed: true });
                        Ok(LocalVal::Pair(hi1, sign))
                    } else {
                        let z = self.ir.push(RAW_U64, Op::Const(0));
                        Ok(LocalVal::Pair(hi1, z))
                    };
                }
                if k < 64 {
                    let ck = self.ir.push(RAW_U64, Op::Const(k));
                    let c_inv = self.ir.push(RAW_U64, Op::Const(64 - k));
                    if is_shl {
                        let lo = self.ir.push(RAW_U64, Op::Shl { lhs: lo1, rhs: ck, bits: 64 });
                        let h1 = self.ir.push(RAW_U64, Op::Shl { lhs: hi1, rhs: ck, bits: 64 });
                        let h2 = self
                            .ir
                            .push(RAW_U64, Op::Shr { lhs: lo1, rhs: c_inv, bits: 64, signed: false });
                        let hi = self.ir.push(RAW_U64, Op::Or(h1, h2));
                        Ok(LocalVal::Pair(lo, hi))
                    } else {
                        let l1 = self
                            .ir
                            .push(RAW_U64, Op::Shr { lhs: lo1, rhs: ck, bits: 64, signed: false });
                        let l2 = self.ir.push(RAW_U64, Op::Shl { lhs: hi1, rhs: c_inv, bits: 64 });
                        let lo = self.ir.push(RAW_U64, Op::Or(l1, l2));
                        let hi = self.ir.push(
                            RAW_U64,
                            Op::Shr { lhs: hi1, rhs: ck, bits: 64, signed: op_kind.signed },
                        );
                        Ok(LocalVal::Pair(lo, hi))
                    }
                } else {
                    let ck = self.ir.push(RAW_U64, Op::Const(k - 64));
                    if is_shl {
                        let z = self.ir.push(RAW_U64, Op::Const(0));
                        let hi = self.ir.push(RAW_U64, Op::Shl { lhs: lo1, rhs: ck, bits: 64 });
                        Ok(LocalVal::Pair(z, hi))
                    } else {
                        let lo = self.ir.push(
                            RAW_U64,
                            Op::Shr { lhs: hi1, rhs: ck, bits: 64, signed: op_kind.signed },
                        );
                        let hi = if op_kind.signed {
                            let c63 = self.ir.push(RAW_U64, Op::Const(63));
                            self.ir.push(RAW_U64, Op::Shr { lhs: hi1, rhs: c63, bits: 64, signed: true })
                        } else {
                            self.ir.push(RAW_U64, Op::Const(0))
                        };
                        Ok(LocalVal::Pair(lo, hi))
                    }
                }
            }
            _ => Err(CodegenError::UnsupportedBinOp { span, op: format!("{op:?}") }),
        }
    }

    fn binop(
        &mut self,
        op: BinOp,
        op_kind: IntKind,
        dst_kind: IntKind,
        lhs: VReg,
        rhs: VReg,
        span: Span,
    ) -> Result<VReg> {
        let ir_op = match op {
            BinOp::Add | BinOp::AddUnchecked => Op::Add(lhs, rhs),
            BinOp::Sub | BinOp::SubUnchecked => Op::Sub(lhs, rhs),
            BinOp::Mul | BinOp::MulUnchecked => Op::Mul(lhs, rhs),
            BinOp::BitAnd => Op::And(lhs, rhs),
            BinOp::BitOr => Op::Or(lhs, rhs),
            BinOp::BitXor => Op::Xor(lhs, rhs),
            BinOp::Shl | BinOp::ShlUnchecked => {
                let mask = self.ir.push(op_kind, Op::Const((op_kind.bits - 1) as u64));
                let masked = self.ir.push(op_kind, Op::And(rhs, mask));
                Op::Shl { lhs, rhs: masked, bits: op_kind.bits }
            }
            BinOp::Shr | BinOp::ShrUnchecked => {
                let mask = self.ir.push(op_kind, Op::Const((op_kind.bits - 1) as u64));
                let masked = self.ir.push(op_kind, Op::And(rhs, mask));
                Op::Shr { lhs, rhs: masked, bits: op_kind.bits, signed: op_kind.signed }
            }
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let cond = match op {
                    BinOp::Eq => CmpCond::Eq,
                    BinOp::Ne => CmpCond::Ne,
                    BinOp::Lt => CmpCond::Lt,
                    BinOp::Le => CmpCond::Le,
                    BinOp::Gt => CmpCond::Gt,
                    BinOp::Ge => CmpCond::Ge,
                    _ => unreachable!(),
                };
                Op::Cmp { cond, signed: op_kind.signed, lhs, rhs }
            }
            BinOp::Div | BinOp::Rem => return Err(CodegenError::DivisionUnsupported { span }),
            _ => return Err(CodegenError::UnsupportedBinOp { span, op: format!("{op:?}") }),
        };
        Ok(self.ir.push(dst_kind, ir_op))
    }
}
