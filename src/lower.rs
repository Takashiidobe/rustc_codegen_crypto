use rustc_middle::mir::pretty::MirWriter;
use rustc_middle::mir::{
    AggregateKind, BasicBlock as MirBasicBlock, BinOp, Body, CastKind, Local,
    NonDivergingIntrinsic, Operand, Place, PlaceElem, Rvalue, START_BLOCK, StatementKind,
    TerminatorKind, UnOp,
};
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{self, EarlyBinder, Instance, Ty, TyCtxt, TypingEnv};
use rustc_span::{Span, sym};
use rustc_target::callconv::PassMode;
use rustc_target::spec::Arch;

mod bits;

use crate::attrs::{self, FnCryptoAttrs};
use crate::egraph;
use crate::error::{CodegenError, Result};
use crate::features::TargetFeatures;
use crate::ir::{self, BlockId, CallArg, CmpCond, FuncIr, IntKind, Op, Terminator, VReg};

pub struct OptimizedFn {
    pub symbol: String,
    pub ir: FuncIr,
    pub features: TargetFeatures,
}

#[derive(Clone, Copy)]
pub struct ScalarAbi {
    pub arg_regs: usize,
    pub pair_align: usize,
    pub indirect_result: usize,
    pub returns_pointer: bool,
}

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
    features: TargetFeatures,
    abi: ScalarAbi,
    tcx: TyCtxt<'tcx>,
    instance: Instance<'tcx>,
    body: &'a Body<'tcx>,
    ir: FuncIr,
    cur_bb: BlockId,
    sret_ptr: Option<VReg>,
    locals: Vec<Option<LocalVal>>,
    splats: std::collections::HashMap<VReg, u64>,
    rem_by_const: std::collections::HashMap<VReg, (VReg, u64, u32)>,
    pointer_args: Vec<VReg>,
    public_args: Vec<VReg>,
    attrs: FnCryptoAttrs,
    addresses_to_check: Vec<(VReg, Span)>,
}

pub fn lower_fn<'tcx>(
    tcx: TyCtxt<'tcx>,
    instance: Instance<'tcx>,
    dump: Option<&mut String>,
) -> Result<OptimizedFn> {
    let attrs = attrs::parse_fn_attrs(tcx, instance.def_id())?;
    let body = instance.instantiate_mir_and_normalize_erasing_regions(
        tcx,
        TypingEnv::fully_monomorphized(),
        EarlyBinder::bind(tcx, tcx.instance_mir(instance.def).clone()),
    );
    let symbol = tcx.symbol_name(instance).name.to_string();
    if let Some(dump) = dump {
        let mut mir = Vec::new();
        with_no_trimmed_paths!(MirWriter::new(tcx).write_mir_fn(&body, &mut mir))?;
        dump.push_str(&format!("// symbol: {symbol}\n{}\n", String::from_utf8(mir)?));
    }

    let (features, abi) = match tcx.sess.target.arch {
        Arch::AArch64 => (TargetFeatures::default(), crate::aarch64::ABI),
        Arch::X86_64 => (TargetFeatures::for_instance(tcx, instance), crate::x86_64::ABI),
        _ => unreachable!(),
    };
    let mut l = Lowerer {
        features,
        abi,
        tcx,
        instance,
        body: &body,
        ir: FuncIr::new(),
        cur_bb: BlockId(0),
        sret_ptr: None,
        locals: vec![None; body.local_decls.len()],
        splats: std::collections::HashMap::new(),
        rem_by_const: std::collections::HashMap::new(),
        pointer_args: Vec::new(),
        public_args: Vec::new(),
        attrs,
        addresses_to_check: Vec::new(),
    };
    l.lower()?;
    for block in &l.ir.blocks {
        for inst in &block.insts {
            if let Op::Load { base, .. }
            | Op::Store { base, .. }
            | Op::VLoad { base, .. }
            | Op::VStore { base, .. } = inst.op
            {
                l.addresses_to_check.push((base, body.span));
            }
        }
    }
    if !l.addresses_to_check.is_empty() {
        let mut addr_public_seeds = l.pointer_args.clone();
        addr_public_seeds.extend_from_slice(&l.public_args);
        let public = egraph::public_values_with_egglog(&l.ir, &addr_public_seeds)?;
        for &(address, span) in &l.addresses_to_check {
            if !public[address.0 as usize] {
                return Err(CodegenError::SecretDependentAddress { span });
            }
        }
    }
    ir::optimize(&mut l.ir)?;
    if features.avx && features.sse4_1 {
        ir::vectorize_byte_xor_or_loops(&mut l.ir);
        if features.avx2 {
            ir::vectorize_ct_lookup_loops(&mut l.ir);
        }
    }
    egraph::optimize_with_egg(&mut l.ir, if l.attrs.unroll { 32 } else { 8 }, features)?;
    if l.attrs.no_branches && !l.ir.is_single_block() {
        return Err(CodegenError::BranchesForbidden { span: body.span });
    }
    Ok(OptimizedFn { symbol, ir: l.ir, features })
}

impl<'a, 'tcx> Lowerer<'a, 'tcx> {
    fn push(&mut self, kind: IntKind, op: Op) -> VReg {
        self.ir.push_in(self.cur_bb, kind, op)
    }

    fn push2(&mut self, kind: IntKind, op: Op) -> (VReg, VReg) {
        self.ir.push2_in(self.cur_bb, kind, op)
    }

    fn int_kind(&self, ty: Ty<'tcx>, span: Span) -> Result<IntKind> {
        if let ty::Adt(adt_def, args) = ty.kind()
            && self.tcx.is_diagnostic_item(sym::Option, adt_def.did())
        {
            return self.int_kind(args.type_at(0), span);
        }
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
            ty::Array(elem_ty, len)
                if matches!(elem_ty.kind(), ty::Uint(ty::UintTy::U8))
                    && matches!(len.try_to_target_usize(self.tcx), Some(4 | 8)) =>
            {
                let n = len.try_to_target_usize(self.tcx).unwrap() as u32;
                (n * 8, false, false)
            }
            ty::Tuple(elems) if elems.len() == 2 => {
                let k0 = self.int_kind(elems[0], span)?;
                let k1 = self.int_kind(elems[1], span)?;
                if !k0.is_vec && !k1.is_vec && k0.bits <= 64 && k1.bits <= 64 {
                    (128, false, false)
                } else {
                    return Err(CodegenError::UnsupportedType { span, ty: ty.to_string() });
                }
            }
            ty::Adt(adt_def, args) if adt_def.is_struct() => {
                let variant = adt_def.non_enum_variant();
                if variant.fields.len() == 2 {
                    let typing_env = TypingEnv::fully_monomorphized();
                    let f0 = self.tcx.normalize_erasing_regions(
                        typing_env,
                        variant.fields.raw[0].ty(self.tcx, *args),
                    );
                    let f1 = self.tcx.normalize_erasing_regions(
                        typing_env,
                        variant.fields.raw[1].ty(self.tcx, *args),
                    );
                    let k0 = self.int_kind(f0, span)?;
                    let k1 = self.int_kind(f1, span)?;
                    if !k0.is_vec && !k1.is_vec && k0.bits <= 64 && k1.bits <= 64 {
                        (128, false, false)
                    } else {
                        return Err(CodegenError::UnsupportedType { span, ty: ty.to_string() });
                    }
                } else {
                    return Err(CodegenError::UnsupportedType { span, ty: ty.to_string() });
                }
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
            let inst = self
                .ir
                .blocks
                .iter()
                .flat_map(|b| b.insts.iter())
                .find(|i| i.dst == cur)?;
            match inst.op {
                Op::Const(c) => return Some(c),
                Op::Copy(s) | Op::Norm { src: s, .. } => cur = s,
                _ => return None,
            }
        }
        None
    }

    fn indexed_addr(&mut self, base: VReg, index: VReg, stride: u64, span: Span) -> VReg {
        let (index, scale) = if matches!(stride, 1 | 2 | 4 | 8) {
            (index, stride as u8)
        } else {
            let stride = self.push(RAW_U64, Op::Const(stride));
            (self.push(RAW_U64, Op::Mul(index, stride)), 1)
        };
        let addr = self.push(RAW_U64, Op::IndexedAddr { base, index, scale });
        self.addresses_to_check.push((addr, span));
        addr
    }

    fn pointer_offset(&mut self, base: &Operand<'tcx>, index: &Operand<'tcx>, span: Span) -> Result<VReg> {
        let ty::RawPtr(pointee, _) = *base.ty(&self.body.local_decls, self.tcx).kind() else {
            return Err(CodegenError::UnsupportedRvalue { span });
        };
        let layout = self.tcx
            .layout_of(TypingEnv::fully_monomorphized().as_query_input(pointee))
            .map_err(|_| CodegenError::UnsupportedRvalue { span })?;
        let base = self.load_scalar(base, span)?;
        let index = self.load_scalar(index, span)?;
        Ok(self.indexed_addr(base, index, layout.size.bytes(), span))
    }

    fn resolve_place(&mut self, place: &Place<'tcx>, span: Span) -> Result<ResolvedPlace> {
        if place.projection.is_empty() {
            return Ok(ResolvedPlace::Local(place.local));
        }
        if let [PlaceElem::Downcast(_, _), PlaceElem::Field(field, _)] = place.projection.as_ref()
            && field.as_usize() == 0
            && let ty::Adt(adt_def, _) = self.body.local_decls[place.local].ty.kind()
            && self.tcx.is_diagnostic_item(sym::Option, adt_def.did())
        {
            return Ok(ResolvedPlace::Local(place.local));
        }
        let typing_env = TypingEnv::fully_monomorphized();
        let mut curr_ty = self.body.local_decls[place.local].ty;
        let mut mem: Option<(VReg, i64)> = if place.local == Local::ZERO {
            self.sret_ptr.map(|p| (p, 0))
        } else {
            None
        };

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
                            self.push(RAW_U64, Op::Load { base, offset, kind: RAW_U64 })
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
                    let ty::Array(elem_ty, _) = *curr_ty.kind() else {
                        return Err(CodegenError::UnsupportedPlaceProjection { span });
                    };
                    let elem_layout = self
                        .tcx
                        .layout_of(typing_env.as_query_input(elem_ty))
                        .map_err(|_| CodegenError::UnsupportedPlaceProjection { span })?;
                    let elem_bytes = elem_layout.size.bytes() as i64;
                    curr_ty = elem_ty;
                    mem = Some(if let Some(idx) = self.const_u64_of_vreg(idx_vreg) {
                        (base, off + (idx as i64) * elem_bytes)
                    } else {
                        (self.indexed_addr(base, idx_vreg, elem_bytes as u64, span), off)
                    });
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

        let mut reg_idx = 0usize;
        let mut vec_reg_idx = 0;
        let mut stack_off: i32 = 0;
        if matches!(fn_abi.ret.mode, PassMode::Indirect { .. }) {
            let reg = self.abi.indirect_result;
            let sret = self.push(RAW_U64, Op::Arg { reg_idx: reg });
            self.sret_ptr = Some(sret);
            self.pointer_args.push(sret);
            self.ir.noalias_arg_regs |= 1 << reg;
            reg_idx = usize::from(reg == 0);
        }
        for (i, arg) in fn_abi.args.iter().enumerate() {
            let local = Local::from_usize(i + 1);
            let is_public_param =
                self.attrs.public_params.get(i).copied().unwrap_or(self.attrs.public.is_some());
            match arg.mode {
                PassMode::Ignore => {}
                PassMode::Direct(_) => {
                    let kind = self.local_kind(local, fn_span)?;
                    if kind.is_vec {
                        let v = if vec_reg_idx < MAX_VEC_ARGS {
                            let v = self.push(kind, Op::VArg { reg_idx: vec_reg_idx });
                            vec_reg_idx += 1;
                            v
                        } else {
                            let align = (kind.bits / 8) as i32;
                            stack_off = (stack_off + align - 1) & !(align - 1);
                            let v = self.push(kind, Op::StackArg { offset: stack_off, kind });
                            stack_off += align;
                            v
                        };
                        if is_public_param {
                            self.public_args.push(v);
                        }
                        self.locals[local.as_usize()] = Some(LocalVal::Scalar(v));
                    } else if kind.bits == 128 {
                        reg_idx = reg_idx.next_multiple_of(self.abi.pair_align);
                        let (lo, hi) = if reg_idx + 1 < self.abi.arg_regs {
                            let lo = self.push(RAW_U64, Op::Arg { reg_idx });
                            let hi = self.push(RAW_U64, Op::Arg { reg_idx: reg_idx + 1 });
                            reg_idx += 2;
                            (lo, hi)
                        } else {
                            stack_off = (stack_off + 15) & !15;
                            let lo = self.push(RAW_U64, Op::StackArg { offset: stack_off, kind: RAW_U64 });
                            let hi = self.push(RAW_U64, Op::StackArg { offset: stack_off + 8, kind: RAW_U64 });
                            stack_off += 16;
                            (lo, hi)
                        };
                        if is_public_param {
                            self.public_args.push(lo);
                            self.public_args.push(hi);
                        }
                        self.locals[local.as_usize()] = Some(LocalVal::Pair(lo, hi));
                    } else {
                        let reg_used = if reg_idx < self.abi.arg_regs {
                            let r = reg_idx;
                            let v = self.push(RAW_U64, Op::Arg { reg_idx: r });
                            reg_idx += 1;
                            (v, Some(r))
                        } else {
                            let v = self.push(RAW_U64, Op::StackArg { offset: stack_off, kind: RAW_U64 });
                            stack_off += 8;
                            (v, None)
                        };
                        let raw = reg_used.0;
                        if is_public_param {
                            self.public_args.push(raw);
                        }
                        match self.body.local_decls[local].ty.kind() {
                            ty::Ref(_, inner_ty, mutbl) => {
                                self.pointer_args.push(raw);
                                if let Some(r) = reg_used.1 {
                                    if mutbl.is_mut() || inner_ty.is_freeze(self.tcx, typing_env) {
                                        self.ir.noalias_arg_regs |= 1 << r;
                                    }
                                    if let Ok(layout) = self.tcx.layout_of(typing_env.as_query_input(*inner_ty))
                                        && layout.is_sized()
                                    {
                                        self.ir.deref_arg_bytes[r] =
                                            u32::try_from(layout.size.bytes()).unwrap_or(u32::MAX);
                                    }
                                }
                            }
                            ty::RawPtr(..) => {
                                self.pointer_args.push(raw);
                            }
                            _ => {}
                        }
                        let norm = self.push(kind, Op::Norm { src: raw, kind });
                        self.locals[local.as_usize()] = Some(LocalVal::Scalar(norm));
                    }
                }
                _ => return Err(CodegenError::NonScalarArg { span: fn_span }),
            }
        }

        self.lower_cfg(&fn_abi.ret.mode, fn_span)
    }

    fn lower_cfg(
        &mut self,
        ret_mode: &PassMode,
        fn_span: Span,
    ) -> Result<()> {
        let num_mbb = self.body.basic_blocks.len();
        let mut rpo = Vec::new();
        let mut visited = vec![false; num_mbb];
        fn dfs_rpo(
            bb: MirBasicBlock,
            body: &Body<'_>,
            visited: &mut [bool],
            post: &mut Vec<MirBasicBlock>,
        ) {
            if visited[bb.as_usize()] {
                return;
            }
            visited[bb.as_usize()] = true;
            match &body.basic_blocks[bb].terminator().kind {
                TerminatorKind::Goto { target, .. } => dfs_rpo(*target, body, visited, post),
                TerminatorKind::Call { target: Some(next), .. } => dfs_rpo(*next, body, visited, post),
                TerminatorKind::SwitchInt { targets, .. } => {
                    for (_, t) in targets.iter() {
                        dfs_rpo(t, body, visited, post);
                    }
                    dfs_rpo(targets.otherwise(), body, visited, post);
                }
                _ => {}
            }
            post.push(bb);
        }
        dfs_rpo(START_BLOCK, self.body, &mut visited, &mut rpo);
        rpo.reverse();

        let mut preds_count = vec![0usize; num_mbb];
        for &mbb in &rpo {
            match &self.body.basic_blocks[mbb].terminator().kind {
                TerminatorKind::Goto { target, .. } => preds_count[target.as_usize()] += 1,
                TerminatorKind::Call { target: Some(next), .. } => preds_count[next.as_usize()] += 1,
                TerminatorKind::SwitchInt { targets, .. } => {
                    for (_, t) in targets.iter() {
                        preds_count[t.as_usize()] += 1;
                    }
                    preds_count[targets.otherwise().as_usize()] += 1;
                }
                _ => {}
            }
        }

        let is_linear = rpo.iter().all(|&mbb| {
            preds_count[mbb.as_usize()] <= 1
                && !matches!(
                    self.body.basic_blocks[mbb].terminator().kind,
                    TerminatorKind::SwitchInt { .. }
                )
        });

        if is_linear {
            self.cur_bb = BlockId(0);
            for &mbb in &rpo {
                let block = &self.body.basic_blocks[mbb];
                for stmt in &block.statements {
                    let span = stmt.source_info.span;
                    match &stmt.kind {
                        StatementKind::Assign(assign) => {
                            self.lower_assign(&assign.0, &assign.1, span)?;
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
                    TerminatorKind::Return => {
                        let (ret, ret2) = self.lower_return(ret_mode, fn_span)?;
                        self.ir.blocks[0].term = Terminator::Return { ret, ret2 };
                    }
                    TerminatorKind::Goto { .. } => {}
                    TerminatorKind::Call { func, args, destination, target: Some(_), .. } => {
                        if !self.lower_call_terminator(func, args, destination, span)? {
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
            return Ok(());
        }

        // Backward liveness analysis over MIR locals.
        let num_locals = self.body.local_decls.len();
        let mut live_in: Vec<Vec<bool>> = vec![vec![false; num_locals]; num_mbb];
        loop {
            let mut changed = false;
            for &mbb in rpo.iter().rev() {
                let block = &self.body.basic_blocks[mbb];
                let mut live = vec![false; num_locals];
                match &block.terminator().kind {
                    TerminatorKind::Goto { target, .. } => {
                        for l in 0..num_locals {
                            live[l] |= live_in[target.as_usize()][l];
                        }
                    }
                    TerminatorKind::Call { func, args, destination, target: Some(next), .. } => {
                        for l in 0..num_locals {
                            live[l] |= live_in[next.as_usize()][l];
                        }
                        if destination.projection.is_empty() {
                            live[destination.local.as_usize()] = false;
                        } else {
                            live[destination.local.as_usize()] = true;
                        }
                        mark_operand_uses(func, &mut live);
                        for a in args {
                            mark_operand_uses(&a.node, &mut live);
                        }
                    }
                    TerminatorKind::SwitchInt { discr, targets } => {
                        for (_, t) in targets.iter() {
                            for l in 0..num_locals {
                                live[l] |= live_in[t.as_usize()][l];
                            }
                        }
                        for l in 0..num_locals {
                            live[l] |= live_in[targets.otherwise().as_usize()][l];
                        }
                        mark_operand_uses(discr, &mut live);
                    }
                    TerminatorKind::Return => {
                        if !self.body.local_decls[Local::ZERO].ty.is_unit() {
                            live[Local::ZERO.as_usize()] = true;
                        }
                    }
                    _ => {}
                }
                for stmt in block.statements.iter().rev() {
                    if let StatementKind::Assign(assign) = &stmt.kind {
                        let (place, rvalue) = &**assign;
                        if place.projection.is_empty() {
                            live[place.local.as_usize()] = false;
                        } else {
                            live[place.local.as_usize()] = true;
                            for elem in place.projection {
                                if let PlaceElem::Index(idx) = elem {
                                    live[idx.as_usize()] = true;
                                }
                            }
                        }
                        mark_rvalue_uses(rvalue, &mut live);
                    }
                }
                if live != live_in[mbb.as_usize()] {
                    live_in[mbb.as_usize()] = live;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        // Map each reachable MIR block to an IR BlockId and allocate block parameters.
        let mut mbb_to_ir: Vec<Option<BlockId>> = vec![None; num_mbb];
        let mut live_in_locals: Vec<Vec<(Local, IntKind)>> = vec![Vec::new(); num_mbb];
        for &mbb in &rpo {
            let ir_bb = if mbb == START_BLOCK { BlockId(0) } else { self.ir.new_block() };
            mbb_to_ir[mbb.as_usize()] = Some(ir_bb);
            if mbb != START_BLOCK {
                for l in 0..num_locals {
                    if live_in[mbb.as_usize()][l] {
                        let local = Local::from_usize(l);
                        let ty = self.body.local_decls[local].ty;
                        if ty.is_unit() {
                            continue;
                        }
                        let kind = self.int_kind(ty, self.body.span)?;
                        live_in_locals[mbb.as_usize()].push((local, kind));
                        if kind.bits == 128 && !kind.is_vec {
                            let lo = self.ir.fresh();
                            let hi = self.ir.fresh();
                            self.ir.blocks[ir_bb.0 as usize].params.push((lo, RAW_U64));
                            self.ir.blocks[ir_bb.0 as usize].params.push((hi, RAW_U64));
                        } else {
                            let v = self.ir.fresh();
                            self.ir.blocks[ir_bb.0 as usize].params.push((v, kind));
                        }
                    }
                }
            }
        }

        let entry_locals = self.locals.clone();
        let mut branch_spans: Vec<(BlockId, Span)> = Vec::new();

        for &mbb in &rpo {
            let ir_bb = mbb_to_ir[mbb.as_usize()].unwrap();
            self.cur_bb = ir_bb;
            if mbb == START_BLOCK {
                self.locals = entry_locals.clone();
            } else {
                self.locals = vec![None; num_locals];
                let mut pidx = 0;
                for &(local, kind) in &live_in_locals[mbb.as_usize()] {
                    if kind.bits == 128 && !kind.is_vec {
                        let lo = self.ir.blocks[ir_bb.0 as usize].params[pidx].0;
                        let hi = self.ir.blocks[ir_bb.0 as usize].params[pidx + 1].0;
                        pidx += 2;
                        self.locals[local.as_usize()] = Some(LocalVal::Pair(lo, hi));
                    } else {
                        let v = self.ir.blocks[ir_bb.0 as usize].params[pidx].0;
                        pidx += 1;
                        self.locals[local.as_usize()] = Some(LocalVal::Scalar(v));
                    }
                }
            }

            let block = &self.body.basic_blocks[mbb];
            for stmt in &block.statements {
                let span = stmt.source_info.span;
                match &stmt.kind {
                    StatementKind::Assign(assign) => {
                        self.lower_assign(&assign.0, &assign.1, span)?;
                    }
                    StatementKind::StorageLive(_)
                    | StatementKind::StorageDead(_)
                    | StatementKind::Nop => {}
                    StatementKind::Intrinsic(intr)
                        if matches!(&**intr, NonDivergingIntrinsic::Assume(_)) => {}
                    _ => return Err(CodegenError::UnsupportedStatement { span }),
                }
            }

            let collect_args = |target: MirBasicBlock, locals: &[Option<LocalVal>]| -> Vec<VReg> {
                let mut args = Vec::new();
                for &(local, kind) in &live_in_locals[target.as_usize()] {
                    match locals[local.as_usize()].expect("live-in local uninitialized") {
                        LocalVal::Scalar(v) => args.push(v),
                        LocalVal::Pair(lo, hi) => {
                            let _ = kind;
                            args.push(lo);
                            args.push(hi);
                        }
                    }
                }
                args
            };

            let term = block.terminator();
            let span = term.source_info.span;
            match &term.kind {
                TerminatorKind::Return => {
                    let (ret, ret2) = self.lower_return(ret_mode, fn_span)?;
                    self.ir.blocks[ir_bb.0 as usize].term = Terminator::Return { ret, ret2 };
                }
                TerminatorKind::Goto { target, .. } => {
                    let target_ir = mbb_to_ir[target.as_usize()].unwrap();
                    let args = collect_args(*target, &self.locals);
                    self.ir.blocks[ir_bb.0 as usize].term =
                        Terminator::Goto { target: target_ir, args };
                }
                TerminatorKind::Call { func, args, destination, target: Some(next), .. } => {
                    if !self.lower_call_terminator(func, args, destination, span)? {
                        return Err(CodegenError::UnsupportedTerminator {
                            span,
                            kind: term.kind.name(),
                        });
                    }
                    let next_ir = mbb_to_ir[next.as_usize()].unwrap();
                    let edge_args = collect_args(*next, &self.locals);
                    self.ir.blocks[ir_bb.0 as usize].term =
                        Terminator::Goto { target: next_ir, args: edge_args };
                }
                TerminatorKind::SwitchInt { discr, targets } => {
                    let cases: Vec<(u128, MirBasicBlock)> = targets.iter().collect();
                    if cases.len() != 1 {
                        return Err(CodegenError::UnsupportedTerminator {
                            span,
                            kind: term.kind.name(),
                        });
                    }
                    let (val, target_mbb) = cases[0];
                    let else_mbb = targets.otherwise();
                    let discr_v = self.load_scalar(discr, span)?;
                    let (cond, then_mbb, else_mbb) = if val == 0 {
                        (discr_v, else_mbb, target_mbb)
                    } else {
                        let c = self.push(RAW_U64, Op::Const(val as u64));
                        let b_kind = IntKind { bits: 8, signed: false, is_bool: true, is_vec: false };
                        let eq = self.push(
                            b_kind,
                            Op::Cmp { cond: CmpCond::Eq, signed: false, lhs: discr_v, rhs: c },
                        );
                        (eq, target_mbb, else_mbb)
                    };

                    let mut then_ir = mbb_to_ir[then_mbb.as_usize()].unwrap();
                    let mut then_args = collect_args(then_mbb, &self.locals);
                    if preds_count[then_mbb.as_usize()] > 1 {
                        let tramp = self.ir.new_block();
                        self.ir.blocks[tramp.0 as usize].term =
                            Terminator::Goto { target: then_ir, args: std::mem::take(&mut then_args) };
                        then_ir = tramp;
                    }

                    let mut else_ir = mbb_to_ir[else_mbb.as_usize()].unwrap();
                    let mut else_args = collect_args(else_mbb, &self.locals);
                    if preds_count[else_mbb.as_usize()] > 1 || else_ir == then_ir {
                        let tramp = self.ir.new_block();
                        self.ir.blocks[tramp.0 as usize].term =
                            Terminator::Goto { target: else_ir, args: std::mem::take(&mut else_args) };
                        else_ir = tramp;
                    }

                    self.ir.blocks[ir_bb.0 as usize].term = Terminator::Branch {
                        cond,
                        then_bb: then_ir,
                        then_args,
                        else_bb: else_ir,
                        else_args,
                    };
                    branch_spans.push((ir_bb, span));
                }
                _ => {
                    return Err(CodegenError::UnsupportedTerminator {
                        span,
                        kind: term.kind.name(),
                    });
                }
            }
        }

        verify_public_branches(&self.ir, &branch_spans, &self.public_args)?;
        Ok(())
    }

    fn lower_call_terminator(
        &mut self,
        func: &Operand<'tcx>,
        args: &[rustc_span::Spanned<Operand<'tcx>>],
        destination: &Place<'tcx>,
        span: Span,
    ) -> Result<bool> {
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
            let val = self.push(kind, op);
            let norm = self.push(kind, Op::Norm { src: val, kind });
            self.locals[dest.as_usize()] = Some(LocalVal::Scalar(norm));
            return Ok(true);
        }
        if let [base, index] = args
            && !self.tcx.sess.ub_checks()
            && let Operand::Constant(c) = func
            && let ty::FnDef(def_id, _) = *c.ty().kind()
            && self.tcx.crate_name(def_id.krate) == sym::core
            && matches!(self.tcx.item_name(def_id).as_str(), "add" | "offset")
            && let Some(impl_id) = self.tcx.inherent_impl_of_assoc(def_id)
            && matches!(self.tcx.type_of(impl_id).instantiate_identity().skip_norm_wip().kind(), ty::RawPtr(..))
        {
            let dest = self.place_local(destination, span)?;
            let addr = self.pointer_offset(&base.node, &index.node, span)?;
            self.locals[dest.as_usize()] = Some(LocalVal::Scalar(addr));
            return Ok(true);
        }
        if self.lower_bit_operation(func, args, destination, span)? {
            return Ok(true);
        }
        if let Some(res) = self.try_lower_crypto_scalar_intrinsic(func, args, destination, span)? {
            return Ok(res);
        }
        if self.try_lower_simd_call(func, args, destination, span)? {
            return Ok(true);
        }
        self.try_lower_intra_cgu_call(func, args, destination, span)
    }

    fn try_lower_intra_cgu_call(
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
        if !def_id.is_local() {
            return Ok(false);
        }
        let typing_env = TypingEnv::fully_monomorphized();
        let Ok(Some(callee)) =
            Instance::try_resolve(self.tcx, typing_env, def_id, generic_args.skip_binder())
        else {
            return Ok(false);
        };
        if self.attrs.constant_time.is_some() {
            let callee_attrs = attrs::parse_fn_attrs(self.tcx, callee.def_id())?;
            if callee_attrs.constant_time.is_none() {
                return Err(CodegenError::NonConstantTimeCallee {
                    span,
                    callee: self.tcx.def_path_str(callee.def_id()),
                });
            }
        }
        let callee_abi = self
            .tcx
            .fn_abi_of_instance(typing_env.as_query_input((callee, ty::List::empty())))
            .map_err(|_| CodegenError::FnAbi { span })?;
        if matches!(callee_abi.ret.mode, PassMode::Indirect { .. }) {
            return Ok(false);
        }

        let mut reg_idx = 0usize;
        let mut vec_reg_idx = 0usize;
        let mut stack_off: i32 = 0;
        let mut call_args = Vec::new();
        for (i, arg_abi) in callee_abi.args.iter().enumerate() {
            match arg_abi.mode {
                PassMode::Ignore => {}
                PassMode::Direct(_) => {
                    let op = &args[i].node;
                    let kind = self.operand_kind(op, span)?;
                    if kind.is_vec {
                        let v = self.load_scalar(op, span)?;
                        if vec_reg_idx < MAX_VEC_ARGS {
                            call_args.push(CallArg {
                                val: v,
                                kind,
                                reg_idx: Some(vec_reg_idx),
                                stack_off: None,
                            });
                            vec_reg_idx += 1;
                        } else {
                            let align = (kind.bits / 8) as i32;
                            stack_off = (stack_off + align - 1) & !(align - 1);
                            call_args.push(CallArg {
                                val: v,
                                kind,
                                reg_idx: None,
                                stack_off: Some(stack_off),
                            });
                            stack_off += align;
                        }
                    } else if kind.bits == 128 {
                        let LocalVal::Pair(lo, hi) = self.load_val(op, span)? else {
                            return Err(CodegenError::UnsupportedRvalue { span });
                        };
                        reg_idx = reg_idx.next_multiple_of(self.abi.pair_align);
                        if reg_idx + 1 < self.abi.arg_regs {
                            call_args.push(CallArg {
                                val: lo,
                                kind: RAW_U64,
                                reg_idx: Some(reg_idx),
                                stack_off: None,
                            });
                            call_args.push(CallArg {
                                val: hi,
                                kind: RAW_U64,
                                reg_idx: Some(reg_idx + 1),
                                stack_off: None,
                            });
                            reg_idx += 2;
                        } else {
                            stack_off = (stack_off + 15) & !15;
                            call_args.push(CallArg {
                                val: lo,
                                kind: RAW_U64,
                                reg_idx: None,
                                stack_off: Some(stack_off),
                            });
                            call_args.push(CallArg {
                                val: hi,
                                kind: RAW_U64,
                                reg_idx: None,
                                stack_off: Some(stack_off + 8),
                            });
                            stack_off += 16;
                        }
                    } else {
                        let v = self.load_scalar(op, span)?;
                        if matches!(op.ty(&self.body.local_decls, self.tcx).kind(), ty::Ref(..) | ty::RawPtr(..)) {
                            self.addresses_to_check.push((v, span));
                        }
                        if reg_idx < self.abi.arg_regs {
                            call_args.push(CallArg {
                                val: v,
                                kind: RAW_U64,
                                reg_idx: Some(reg_idx),
                                stack_off: None,
                            });
                            reg_idx += 1;
                        } else {
                            call_args.push(CallArg {
                                val: v,
                                kind: RAW_U64,
                                reg_idx: None,
                                stack_off: Some(stack_off),
                            });
                            stack_off += 8;
                        }
                    }
                }
                _ => return Err(CodegenError::NonScalarArg { span }),
            }
        }

        let sym = self.tcx.symbol_name(callee).name.to_string();
        let sym_idx = self.ir.intern_call_sym(sym);

        let (has_ret, has_ret2, ret_kind) = match callee_abi.ret.mode {
            PassMode::Ignore => (false, false, RAW_U64),
            PassMode::Direct(_) => {
                let k = self.int_kind(self.body.local_decls[destination.local].ty, span)?;
                if k.bits == 128 && !k.is_vec {
                    (true, true, RAW_U64)
                } else {
                    (true, false, k)
                }
            }
            PassMode::Pair(_, _) => (true, true, RAW_U64),
            _ => return Err(CodegenError::NonScalarReturn { span }),
        };

        let call_op = Op::Call { sym_idx, args: call_args, has_ret, has_ret2 };
        if !has_ret {
            self.push(RAW_U64, call_op);
            return Ok(true);
        }

        let res = if has_ret2 {
            let (lo, hi) = self.push2(RAW_U64, call_op);
            LocalVal::Pair(lo, hi)
        } else {
            let v = self.push(ret_kind, call_op);
            if ret_kind.is_vec {
                LocalVal::Scalar(v)
            } else {
                LocalVal::Scalar(self.push(ret_kind, Op::Norm { src: v, kind: ret_kind }))
            }
        };

        match self.resolve_place(destination, span)? {
            ResolvedPlace::Local(dest) => {
                self.locals[dest.as_usize()] = Some(res);
            }
            ResolvedPlace::Mem { base, offset, kind } => match res {
                LocalVal::Scalar(val) if kind.is_vec => {
                    self.push(kind, Op::VStore { base, offset, val });
                }
                LocalVal::Scalar(val) => {
                    self.push(kind, Op::Store { base, offset, val, kind });
                }
                LocalVal::Pair(lo, hi) => {
                    self.push(RAW_U64, Op::Store { base, offset, val: lo, kind: RAW_U64 });
                    self.push(RAW_U64, Op::Store { base, offset: offset + 8, val: hi, kind: RAW_U64 });
                }
            },
        }
        Ok(true)
    }

    fn lower_assign(&mut self, place: &Place<'tcx>, rvalue: &Rvalue<'tcx>, span: Span) -> Result<()> {
        if place.projection.is_empty() && self.body.local_decls[place.local].ty.is_unit() {
            return Ok(());
        }
        if place.local == Local::ZERO
            && place.projection.is_empty()
            && let Some(sret) = self.sret_ptr
        {
            let Rvalue::Aggregate(_, operands) = rvalue else {
                return Err(CodegenError::UnsupportedRvalue { span });
            };
            let ty = self.body.local_decls[Local::ZERO].ty;
            let layout = self
                .tcx
                .layout_of(TypingEnv::fully_monomorphized().as_query_input(ty))
                .map_err(|_| CodegenError::UnsupportedType { span, ty: ty.to_string() })?;
            for (idx, op) in operands.raw.iter().enumerate() {
                let field_off = layout.fields.offset(idx).bytes() as i32;
                let kind = self.operand_kind(op, span)?;
                match self.load_val(op, span)? {
                    LocalVal::Scalar(val) if kind.is_vec => {
                        self.push(kind, Op::VStore { base: sret, offset: field_off, val });
                    }
                    LocalVal::Scalar(val) => {
                        self.push(kind, Op::Store { base: sret, offset: field_off, val, kind });
                    }
                    LocalVal::Pair(lo, hi) => {
                        self.push(RAW_U64, Op::Store { base: sret, offset: field_off, val: lo, kind: RAW_U64 });
                        self.push(RAW_U64, Op::Store { base: sret, offset: field_off + 8, val: hi, kind: RAW_U64 });
                    }
                }
            }
            return Ok(());
        }
        if let [PlaceElem::Field(field, _)] = place.projection.as_ref()
            && !(place.local == Local::ZERO && self.sret_ptr.is_some())
        {
            let kind = self.local_kind(place.local, span)?;
            if kind.bits == 128 && !kind.is_vec {
                let val = self.load_scalar(
                    match rvalue {
                        Rvalue::Use(op, _) => op,
                        _ => return Err(CodegenError::UnsupportedRvalue { span }),
                    },
                    span,
                )?;
                let (mut lo, mut hi) = match self.locals[place.local.as_usize()] {
                    Some(LocalVal::Pair(l, h)) => (l, h),
                    _ => {
                        let z = self.push(RAW_U64, Op::Const(0));
                        (z, z)
                    }
                };
                if field.as_usize() == 0 {
                    lo = val;
                } else {
                    hi = val;
                }
                self.locals[place.local.as_usize()] = Some(LocalVal::Pair(lo, hi));
                return Ok(());
            }
        }

        match self.resolve_place(place, span)? {
            ResolvedPlace::Local(dest) => {
                let kind = self.local_kind(dest, span)?;
                let val = self.rvalue_val(rvalue, kind, span)?;
                let stored = match val {
                    LocalVal::Scalar(v) if kind.is_vec => LocalVal::Scalar(v),
                    LocalVal::Scalar(v) => {
                        LocalVal::Scalar(self.push(kind, Op::Norm { src: v, kind }))
                    }
                    LocalVal::Pair(lo, hi) => LocalVal::Pair(lo, hi),
                };
                self.locals[dest.as_usize()] = Some(stored);
            }
            ResolvedPlace::Mem { base, offset, kind } => {
                match self.rvalue_val(rvalue, kind, span)? {
                    LocalVal::Scalar(val) if kind.is_vec => {
                        self.push(kind, Op::VStore { base, offset, val });
                    }
                    LocalVal::Scalar(val) => {
                        self.push(kind, Op::Store { base, offset, val, kind });
                    }
                    LocalVal::Pair(lo, hi) => {
                        self.push(RAW_U64, Op::Store { base, offset, val: lo, kind: RAW_U64 });
                        self.push(RAW_U64, Op::Store { base, offset: offset + 8, val: hi, kind: RAW_U64 });
                    }
                }
            }
        }
        Ok(())
    }

    fn lower_return(&self, ret_mode: &PassMode, fn_span: Span) -> Result<(Option<VReg>, Option<VReg>)> {
        match ret_mode {
            PassMode::Ignore => Ok((None, None)),
            PassMode::Indirect { .. } if !self.abi.returns_pointer => Ok((None, None)),
            PassMode::Indirect { .. } => Ok((self.sret_ptr, None)),
            PassMode::Direct(_) | PassMode::Pair(_, _) => match self.locals[Local::ZERO.as_usize()] {
                Some(LocalVal::Scalar(v)) => Ok((Some(v), None)),
                Some(LocalVal::Pair(lo, hi)) => Ok((Some(lo), Some(hi))),
                None => Ok((None, None)),
            },
            _ => Err(CodegenError::NonScalarReturn { span: fn_span }),
        }
    }

    fn try_lower_crypto_scalar_intrinsic(
        &mut self,
        func: &Operand<'tcx>,
        args: &[rustc_span::Spanned<Operand<'tcx>>],
        destination: &Place<'tcx>,
        span: Span,
    ) -> Result<Option<bool>> {
        let Operand::Constant(c) = func else {
            return Ok(None);
        };
        let ty::FnDef(def_id, _) = *c.ty().kind() else {
            return Ok(None);
        };
        if self.tcx.intrinsic(def_id).is_none() {
            return Ok(None);
        }
        match self.tcx.item_name(def_id).as_str() {
            "black_box" if args.len() == 1 => {
                let dest = self.place_local(destination, span)?;
                if !self.body.local_decls[dest].ty.is_integral() {
                    return Ok(None);
                }
                // constant-time enforcement is independent of optimizer barriers.
                self.locals[dest.as_usize()] = Some(self.load_val(&args[0].node, span)?);
                Ok(Some(true))
            }
            "bswap" if args.len() == 1 => {
                let dest = self.place_local(destination, span)?;
                let kind = self.local_kind(dest, span)?;
                if !matches!(kind.bits, 16 | 32 | 64) || kind.is_vec {
                    return Ok(None);
                }
                let src = self.load_scalar(&args[0].node, span)?;
                let val = self.push(kind, Op::Bswap { src, bits: kind.bits });
                let norm = self.push(kind, Op::Norm { src: val, kind });
                self.locals[dest.as_usize()] = Some(LocalVal::Scalar(norm));
                Ok(Some(true))
            }
            "disjoint_bitor" if args.len() == 2 => {
                let dest = self.place_local(destination, span)?;
                let kind = self.local_kind(dest, span)?;
                let lhs = self.load_scalar(&args[0].node, span)?;
                let rhs = self.load_scalar(&args[1].node, span)?;
                let val = self.push(kind, Op::Or(lhs, rhs));
                let norm = self.push(kind, Op::Norm { src: val, kind });
                self.locals[dest.as_usize()] = Some(LocalVal::Scalar(norm));
                Ok(Some(true))
            }
            "carrying_mul_add" if args.len() == 4 => {
                let dest = self.place_local(destination, span)?;
                let dest_ty = self.body.local_decls[dest].ty;
                let ty::Tuple(elems) = dest_ty.kind() else {
                    return Ok(None);
                };
                if elems.len() != 2
                    || self.int_kind(elems[0], span)?.bits != 64
                    || self.int_kind(elems[1], span)?.bits != 64
                {
                    return Ok(None);
                }
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                let carry = self.load_scalar(&args[2].node, span)?;
                let add = self.load_scalar(&args[3].node, span)?;
                let (lo, hi) = self.push2(RAW_U64, Op::CarryingMul64 { a, b, carry, add });
                self.locals[dest.as_usize()] = Some(LocalVal::Pair(lo, hi));
                Ok(Some(true))
            }
            _ => Ok(None),
        }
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
            "_mm_sllv_epi64" | "_mm256_sllv_epi64" | "_mm512_sllv_epi64"
            | "_mm_srlv_epi64" | "_mm256_srlv_epi64" | "_mm512_srlv_epi64"
            | "_mm_srav_epi32" | "_mm256_srav_epi32" | "_mm512_srav_epi32"
            | "_mm_rolv_epi64" | "_mm256_rolv_epi64" | "_mm512_rolv_epi64"
            | "_mm_rorv_epi64" | "_mm256_rorv_epi64" | "_mm512_rorv_epi64"
            | "psllvq" | "psllvq256" | "vpsllvq" | "psrlvq" | "psrlvq256" | "vpsrlvq"
            | "psravd" | "psravd256" | "vpsravd" if args.len() == 2 && self.tcx.crate_name(def_id.krate) == sym::core => {
                use ir::LaneShift::*;
                let op = match name.as_str() {
                    s if s.contains("sllv") => Left64,
                    s if s.contains("srlv") => Right64,
                    s if s.contains("srav") => Signed32,
                    s if s.contains("rolv") => Rol64,
                    _ => Ror64,
                };
                let src = self.load_scalar(&args[0].node, span)?;
                let count = self.load_scalar(&args[1].node, span)?;
                Op::LaneShift { op, src, count }
            }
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
            "_mm_aesenc_si128" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAesEnc(a, b)
            }
            "_mm_aesenclast_si128" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAesEncLast(a, b)
            }
            "_mm_aesdec_si128" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAesDec(a, b)
            }
            "_mm_aesdeclast_si128" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VAesDecLast(a, b)
            }
            "_mm_aesimc_si128" if args.len() == 1 => {
                let a = self.load_scalar(&args[0].node, span)?;
                Op::VAesImc(a)
            }
            "_mm_aeskeygenassist_si128" if args.len() == 1 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let imm_bits = generic_args
                    .skip_binder()
                    .const_at(0)
                    .try_to_scalar()
                    .and_then(|s| s.to_u32().discard_err())
                    .ok_or(CodegenError::ConstEval { span })?;
                Op::VAesKeygenAssist { src: a, imm: imm_bits as u8 }
            }
            "_mm_clmulepi64_si128" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                let imm_bits = generic_args
                    .skip_binder()
                    .const_at(0)
                    .try_to_scalar()
                    .and_then(|s| s.to_u32().discard_err())
                    .ok_or(CodegenError::ConstEval { span })?;
                Op::VPclmulqdq { lhs: a, rhs: b, imm: imm_bits as u8 }
            }
            "_mm_sha256rnds2_epu32" if args.len() == 3 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                let k = self.load_scalar(&args[2].node, span)?;
                Op::VSha256Rnds2 { a, b, k }
            }
            "_mm_sha256msg1_epu32" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VSha256Msg1(a, b)
            }
            "_mm_sha256msg2_epu32" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let b = self.load_scalar(&args[1].node, span)?;
                Op::VSha256Msg2(a, b)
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
                self.push(store_kind, Op::VStore { base, offset: 0, val });
                return Ok(true);
            }
            "simd_shl" | "simd_shr" if args.len() == 2 => {
                let a = self.load_scalar(&args[0].node, span)?;
                let rhs = self.load_scalar(&args[1].node, span)?;
                let ty = args[0].node.ty(&self.body.local_decls, self.tcx);
                let (_, lane) = ty.simd_size_and_type(self.tcx);
                let lane = self.int_kind(lane, span)?;
                let left = name.as_str() == "simd_shl";
                if (lane.bits == 64 && (left || !lane.signed)) || (lane.bits == 32 && !left && lane.signed) {
                    let op = if left { ir::LaneShift::Left64 } else if lane.signed {
                        ir::LaneShift::Signed32
                    } else { ir::LaneShift::Right64 };
                    let mask = if lane.bits == 64 { 63 } else { 0x1f_0000001f };
                    let kind = self.operand_kind(&args[0].node, span)?;
                    let mask = self.push(kind, Op::VConst([mask; 2]));
                    let count = self.push(kind, Op::VAnd(rhs, mask));
                    Op::LaneShift { op, src: a, count }
                } else if lane.bits == 32 {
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
                } else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                }
            }
            "splat" | "_mm_set1_epi32" | "_mm256_set1_epi32" | "_mm512_set1_epi32"
                if args.len() == 1 =>
            {
                let val = self.load_scalar(&args[0].node, span)?;
                let c = self
                    .const_u64_of_vreg(val)
                    .ok_or(CodegenError::ConstEval { span })?;
                let dest = self.place_local(destination, span)?;
                let dst_kind = self.local_kind(dest, span)?;
                let c32 = c as u32 as u64;
                let pair = if self.operand_kind(&args[0].node, span)?.bits == 64 { c } else { c32 | (c32 << 32) };
                let v = self.push(dst_kind, Op::VConst([pair, pair]));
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
        let v = self.push(dst_kind, op);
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
            Operand::Copy(place) | Operand::Move(place) => {
                if let [PlaceElem::Field(field, _)] = place.projection.as_ref()
                    && !(place.local == Local::ZERO && self.sret_ptr.is_some())
                    && let Some(LocalVal::Pair(lo, hi)) = self.locals[place.local.as_usize()]
                {
                    return Ok(LocalVal::Scalar(if field.as_usize() == 0 { lo } else { hi }));
                }
                match self.resolve_place(place, span)? {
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
                        Ok(LocalVal::Scalar(self.push(kind, Op::VLoad { base, offset })))
                    } else if kind.bits == 128 {
                        let lo = self.push(RAW_U64, Op::Load { base, offset, kind: RAW_U64 });
                        let hi = self.push(RAW_U64, Op::Load { base, offset: offset + 8, kind: RAW_U64 });
                        Ok(LocalVal::Pair(lo, hi))
                    } else {
                        Ok(LocalVal::Scalar(self.push(kind, Op::Load { base, offset, kind })))
                    }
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
                    let lo = self.push(RAW_U64, Op::Const(bits as u64));
                    let hi = self.push(RAW_U64, Op::Const((bits >> 64) as u64));
                    Ok(LocalVal::Pair(lo, hi))
                } else {
                    let value = ir::normalize_imm(bits as u64, kind)?;
                    Ok(LocalVal::Scalar(self.push(kind, Op::Const(value))))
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
                if src_kind.is_vec == dst_kind.is_vec && src_kind.bits == dst_kind.bits {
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
                            let s63 = self.push(RAW_U64, Op::Const(63));
                            self.push(RAW_U64, Op::Shr { lhs: v, rhs: s63, bits: 64, signed: true })
                        } else {
                            self.push(RAW_U64, Op::Const(0))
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
                        Ok(LocalVal::Scalar(self.push(dst_kind, Op::Not { src, is_bool: kind.is_bool })))
                    }
                    LocalVal::Pair(lo, hi) => {
                        let nlo = self.push(RAW_U64, Op::Not { src: lo, is_bool: false });
                        let nhi = self.push(RAW_U64, Op::Not { src: hi, is_bool: false });
                        Ok(LocalVal::Pair(nlo, nhi))
                    }
                }
            }
            Rvalue::UnaryOp(UnOp::Neg, op) => match self.load_val(op, span)? {
                LocalVal::Scalar(src) => Ok(LocalVal::Scalar(self.push(dst_kind, Op::Neg(src)))),
                LocalVal::Pair(lo, hi) => {
                    let z1 = self.push(RAW_U64, Op::Const(0));
                    let z2 = self.push(RAW_U64, Op::Const(0));
                    let (nlo, nhi) = self.push2(RAW_U64, Op::Sub128 { lo1: z1, hi1: z2, lo2: lo, hi2: hi });
                    Ok(LocalVal::Pair(nlo, nhi))
                }
            },
            Rvalue::BinaryOp(BinOp::Offset, operands) => {
                let (base, index) = &**operands;
                Ok(LocalVal::Scalar(self.pointer_offset(base, index, span)?))
            }
            Rvalue::BinaryOp(op @ (BinOp::AddWithOverflow | BinOp::SubWithOverflow), operands) => {
                let (lhs, rhs) = &**operands;
                let kind = self.operand_kind(lhs, span)?;
                if kind.bits != 64 || kind.signed {
                    return Err(CodegenError::UnsupportedBinOp { span, op: format!("{op:?}") });
                }
                let l = self.load_scalar(lhs, span)?;
                let r = self.load_scalar(rhs, span)?;
                let zero = self.push(RAW_U64, Op::Const(0));
                let ir_op = if matches!(op, BinOp::AddWithOverflow) {
                    Op::Adc64 { lhs: l, rhs: r, carry: zero }
                } else {
                    Op::Sbb64 { lhs: l, rhs: r, borrow: zero }
                };
                let (val, flag) = self.push2(RAW_U64, ir_op);
                Ok(LocalVal::Pair(val, flag))
            }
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
            Rvalue::Aggregate(kind, operands)
                if matches!(&**kind, AggregateKind::Array(_))
                    && matches!(operands.len(), 4 | 8)
                    && dst_kind.bits == (operands.len() as u32) * 8 =>
            {
                let mut acc = self.load_scalar(&operands.raw[0], span)?;
                for (i, op) in operands.raw.iter().enumerate().skip(1) {
                    let byte = self.load_scalar(op, span)?;
                    let sh = self.push(RAW_U64, Op::Const((i * 8) as u64));
                    let shifted = self.push(dst_kind, Op::Shl { lhs: byte, rhs: sh, bits: dst_kind.bits });
                    acc = self.push(dst_kind, Op::Or(acc, shifted));
                }
                Ok(LocalVal::Scalar(acc))
            }
            Rvalue::Aggregate(kind, operands)
                if matches!(&**kind, AggregateKind::Adt(..)) && operands.len() == 1 =>
            {
                self.load_val(&operands.raw[0], span)
            }
            Rvalue::Aggregate(_, operands)
                if operands.len() == 2 && dst_kind.bits == 128 && !dst_kind.is_vec =>
            {
                let lo = self.load_scalar(&operands.raw[0], span)?;
                let hi = self.load_scalar(&operands.raw[1], span)?;
                Ok(LocalVal::Pair(lo, hi))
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
                let (lo, hi) = self.push2(RAW_U64, Op::Add128 { lo1, hi1, lo2, hi2 });
                Ok(LocalVal::Pair(lo, hi))
            }
            BinOp::Sub | BinOp::SubUnchecked => {
                let LocalVal::Pair(lo2, hi2) = rhs else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                };
                let (lo, hi) = self.push2(RAW_U64, Op::Sub128 { lo1, hi1, lo2, hi2 });
                Ok(LocalVal::Pair(lo, hi))
            }
            BinOp::Mul | BinOp::MulUnchecked => {
                let LocalVal::Pair(lo2, hi2) = rhs else {
                    return Err(CodegenError::UnsupportedRvalue { span });
                };
                let (lo, hi_base) = self.push2(RAW_U64, Op::MulWide64(lo1, lo2));
                let p1 = self.push(RAW_U64, Op::Mul(lo1, hi2));
                let p2 = self.push(RAW_U64, Op::Mul(hi1, lo2));
                let cross = self.push(RAW_U64, Op::Add(p1, p2));
                let hi = self.push(RAW_U64, Op::Add(hi_base, cross));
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
                Ok(LocalVal::Pair(self.push(RAW_U64, lo_op), self.push(RAW_U64, hi_op)))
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
                        let z = self.push(RAW_U64, Op::Const(0));
                        Ok(LocalVal::Pair(z, lo1))
                    } else if op_kind.signed {
                        let c63 = self.push(RAW_U64, Op::Const(63));
                        let sign = self
                            .ir
                            .push(RAW_U64, Op::Shr { lhs: hi1, rhs: c63, bits: 64, signed: true });
                        Ok(LocalVal::Pair(hi1, sign))
                    } else {
                        let z = self.push(RAW_U64, Op::Const(0));
                        Ok(LocalVal::Pair(hi1, z))
                    };
                }
                if k < 64 {
                    let ck = self.push(RAW_U64, Op::Const(k));
                    let c_inv = self.push(RAW_U64, Op::Const(64 - k));
                    if is_shl {
                        let lo = self.push(RAW_U64, Op::Shl { lhs: lo1, rhs: ck, bits: 64 });
                        let h1 = self.push(RAW_U64, Op::Shl { lhs: hi1, rhs: ck, bits: 64 });
                        let h2 = self
                            .ir
                            .push(RAW_U64, Op::Shr { lhs: lo1, rhs: c_inv, bits: 64, signed: false });
                        let hi = self.push(RAW_U64, Op::Or(h1, h2));
                        Ok(LocalVal::Pair(lo, hi))
                    } else {
                        let l1 = self
                            .ir
                            .push(RAW_U64, Op::Shr { lhs: lo1, rhs: ck, bits: 64, signed: false });
                        let l2 = self.push(RAW_U64, Op::Shl { lhs: hi1, rhs: c_inv, bits: 64 });
                        let lo = self.push(RAW_U64, Op::Or(l1, l2));
                        let hi = self.push(
                            RAW_U64,
                            Op::Shr { lhs: hi1, rhs: ck, bits: 64, signed: op_kind.signed },
                        );
                        Ok(LocalVal::Pair(lo, hi))
                    }
                } else {
                    let ck = self.push(RAW_U64, Op::Const(k - 64));
                    if is_shl {
                        let z = self.push(RAW_U64, Op::Const(0));
                        let hi = self.push(RAW_U64, Op::Shl { lhs: lo1, rhs: ck, bits: 64 });
                        Ok(LocalVal::Pair(z, hi))
                    } else {
                        let lo = self.push(
                            RAW_U64,
                            Op::Shr { lhs: hi1, rhs: ck, bits: 64, signed: op_kind.signed },
                        );
                        let hi = if op_kind.signed {
                            let c63 = self.push(RAW_U64, Op::Const(63));
                            self.push(RAW_U64, Op::Shr { lhs: hi1, rhs: c63, bits: 64, signed: true })
                        } else {
                            self.push(RAW_U64, Op::Const(0))
                        };
                        Ok(LocalVal::Pair(lo, hi))
                    }
                }
            }
            _ => Err(CodegenError::UnsupportedBinOp { span, op: format!("{op:?}") }),
        }
    }

    fn const_udiv(&mut self, x: VReg, d: u64, bits: u32) -> VReg {
        debug_assert!(d >= 2);
        if d.is_power_of_two() {
            let ck = self.push(RAW_U64, Op::Const(d.trailing_zeros() as u64));
            return self.push(RAW_U64, Op::Shr { lhs: x, rhs: ck, bits: 64, signed: false });
        }

        let l = (d - 1).ilog2() + 1;
        let shift_total = bits + l;
        let pow_minus_1 = u128::MAX >> (128 - shift_total);
        let m = (pow_minus_1 / (d as u128)) + 1;
        let m_prime = (m - (1u128 << bits)) as u64;
        let mp = self.push(RAW_U64, Op::Const(m_prime));

        let q1 = if bits == 64 {
            let (_lo, hi) = self.push2(RAW_U64, Op::MulWide64(x, mp));
            hi
        } else {
            let prod = self.push(RAW_U64, Op::Mul(x, mp));
            let c_bits = self.push(RAW_U64, Op::Const(bits as u64));
            self.push(RAW_U64, Op::Shr { lhs: prod, rhs: c_bits, bits: 64, signed: false })
        };

        let diff = self.push(RAW_U64, Op::Sub(x, q1));
        let c1 = self.push(RAW_U64, Op::Const(1));
        let half = self.push(RAW_U64, Op::Shr { lhs: diff, rhs: c1, bits: 64, signed: false });
        let t = self.push(RAW_U64, Op::Add(half, q1));
        let cl = self.push(RAW_U64, Op::Const((l - 1) as u64));
        self.push(RAW_U64, Op::Shr { lhs: t, rhs: cl, bits: 64, signed: false })
    }

    fn const_div_rem(
        &mut self,
        is_rem: bool,
        op_kind: IntKind,
        dst_kind: IntKind,
        lhs: VReg,
        rhs: VReg,
        span: Span,
    ) -> Result<VReg> {
        let Some(c) = self.const_u64_of_vreg(rhs) else {
            return Err(CodegenError::DivisionUnsupported { span });
        };
        if c == 0 {
            return Err(CodegenError::DivisionUnsupported { span });
        }

        let q = if op_kind.signed {
            let sc = c as i64;
            if sc == 1 {
                lhs
            } else if sc == -1 {
                let z = self.push(RAW_U64, Op::Const(0));
                self.push(RAW_U64, Op::Sub(z, lhs))
            } else {
                let abs_c = sc.unsigned_abs();
                let c63 = self.push(RAW_U64, Op::Const(63));
                let sign_x = self.push(RAW_U64, Op::Shr { lhs, rhs: c63, bits: 64, signed: true });
                let x_xor = self.push(RAW_U64, Op::Xor(lhs, sign_x));
                let abs_x = self.push(RAW_U64, Op::Sub(x_xor, sign_x));
                let abs_q = self.const_udiv(abs_x, abs_c, op_kind.bits);
                let q_xor = self.push(RAW_U64, Op::Xor(abs_q, sign_x));
                let signed_q = self.push(RAW_U64, Op::Sub(q_xor, sign_x));
                if sc < 0 {
                    let z = self.push(RAW_U64, Op::Const(0));
                    self.push(RAW_U64, Op::Sub(z, signed_q))
                } else {
                    signed_q
                }
            }
        } else if c == 1 {
            lhs
        } else {
            self.const_udiv(lhs, c, op_kind.bits)
        };

        let raw = if is_rem {
            let prod = self.push(RAW_U64, Op::Mul(q, rhs));
            self.push(RAW_U64, Op::Sub(lhs, prod))
        } else {
            q
        };

        let res = if dst_kind.bits < 64 {
            self.push(dst_kind, Op::Norm { src: raw, kind: dst_kind })
        } else {
            raw
        };
        if is_rem && !op_kind.signed && !c.is_power_of_two() {
            self.rem_by_const.insert(res, (lhs, c, op_kind.bits));
        }
        Ok(res)
    }

    fn unwrap_rem_by_const(&self, mut v: VReg) -> Option<(VReg, u64, u32)> {
        for _ in 0..8 {
            if let Some(&entry) = self.rem_by_const.get(&v) {
                return Some(entry);
            }
            let inst = self
                .ir
                .blocks
                .iter()
                .flat_map(|b| b.insts.iter())
                .find(|i| i.dst == v)?;
            match inst.op {
                Op::Copy(s) | Op::Norm { src: s, .. } => v = s,
                _ => return None,
            }
        }
        None
    }

    fn try_divisibility_cmp(
        &mut self,
        cond: CmpCond,
        dst_kind: IntKind,
        lhs: VReg,
        rhs: VReg,
    ) -> Option<VReg> {
        let cmp_cond = match cond {
            CmpCond::Eq => CmpCond::Le,
            CmpCond::Ne => CmpCond::Gt,
            _ => return None,
        };
        let (x, c, bits) = if self.const_u64_of_vreg(rhs) == Some(0) {
            self.unwrap_rem_by_const(lhs)?
        } else if self.const_u64_of_vreg(lhs) == Some(0) {
            self.unwrap_rem_by_const(rhs)?
        } else {
            return None;
        };

        let k = c.trailing_zeros();
        let d = c >> k;
        let mut inv = 1u64;
        for _ in 0..6 {
            inv = inv.wrapping_mul(2u64.wrapping_sub(d.wrapping_mul(inv)));
        }
        let mask = if bits == 64 { u64::MAX } else { (1u64 << bits) - 1 };
        inv &= mask;
        let max_val = (u128::MAX >> (128 - bits)) as u64;
        let limit = max_val / c;

        let inv_v = self.push(RAW_U64, Op::Const(inv));
        let mut prod = self.push(RAW_U64, Op::Mul(x, inv_v));
        if bits < 64 {
            let uk = IntKind { bits, signed: false, is_bool: false, is_vec: false };
            prod = self.push(uk, Op::Norm { src: prod, kind: uk });
        }
        if k > 0 {
            let ck = self.push(RAW_U64, Op::Const(k as u64));
            prod = self.push(RAW_U64, Op::Ror { lhs: prod, rhs: ck, bits });
        }
        let lim_v = self.push(RAW_U64, Op::Const(limit));
        Some(self.push(dst_kind, Op::Cmp { cond: cmp_cond, signed: false, lhs: prod, rhs: lim_v }))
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
                let mask = self.push(op_kind, Op::Const((op_kind.bits - 1) as u64));
                let masked = self.push(op_kind, Op::And(rhs, mask));
                Op::Shl { lhs, rhs: masked, bits: op_kind.bits }
            }
            BinOp::Shr | BinOp::ShrUnchecked => {
                let mask = self.push(op_kind, Op::Const((op_kind.bits - 1) as u64));
                let masked = self.push(op_kind, Op::And(rhs, mask));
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
                if let Some(res) = self.try_divisibility_cmp(cond, dst_kind, lhs, rhs) {
                    return Ok(res);
                }
                Op::Cmp { cond, signed: op_kind.signed, lhs, rhs }
            }
            BinOp::Div | BinOp::Rem => {
                return self.const_div_rem(
                    matches!(op, BinOp::Rem),
                    op_kind,
                    dst_kind,
                    lhs,
                    rhs,
                    span,
                );
            }
            _ => return Err(CodegenError::UnsupportedBinOp { span, op: format!("{op:?}") }),
        };
        Ok(self.push(dst_kind, ir_op))
    }
}

fn mark_operand_uses(op: &Operand<'_>, live: &mut [bool]) {
    if let Operand::Copy(p) | Operand::Move(p) = op {
        live[p.local.as_usize()] = true;
        for elem in p.projection {
            if let PlaceElem::Index(idx) = elem {
                live[idx.as_usize()] = true;
            }
        }
    }
}

fn mark_rvalue_uses(rv: &Rvalue<'_>, live: &mut [bool]) {
    match rv {
        Rvalue::Use(op, _) | Rvalue::Cast(_, op, _) | Rvalue::UnaryOp(_, op) => {
            mark_operand_uses(op, live);
        }
        Rvalue::BinaryOp(_, ops) => {
            mark_operand_uses(&ops.0, live);
            mark_operand_uses(&ops.1, live);
        }
        Rvalue::Aggregate(_, ops) => {
            for op in ops {
                mark_operand_uses(op, live);
            }
        }
        _ => {}
    }
}

fn verify_public_branches(
    ir: &FuncIr,
    branch_spans: &[(BlockId, Span)],
    public_args: &[VReg],
) -> Result<()> {
    if branch_spans.is_empty() {
        return Ok(());
    }
    let public = egraph::public_values_with_egglog(ir, public_args)?;
    for &(bb_id, span) in branch_spans {
        if let Terminator::Branch { cond, .. } = ir.blocks[bb_id.0 as usize].term
            && !public[cond.0 as usize]
        {
            return Err(CodegenError::SecretDependentBranch { span });
        }
    }
    Ok(())
}
