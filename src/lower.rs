use iced_x86::Instruction;
use iced_x86::code_asm::*;
use rustc_middle::mir::{
    BinOp, Body, CastKind, Local, Operand, Place, Rvalue, START_BLOCK, StatementKind,
    TerminatorKind, UnOp,
};
use rustc_middle::mir::pretty::MirWriter;
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{self, EarlyBinder, Instance, Ty, TyCtxt, TypingEnv};
use rustc_span::Span;
use rustc_target::callconv::PassMode;

pub struct LoweredFn {
    pub symbol: String,
    pub code: Vec<u8>,
    pub insts: Vec<Instruction>,
    pub mir: String,
}

const ARG_REGS: [AsmRegister64; 6] = [rdi, rsi, rdx, rcx, r8, r9];

macro_rules! x86 {
    ($self:ident, $op:ident($($arg:expr),*)) => {
        $self.a.$op($($arg),*).expect("iced-x86 rejected instruction")
    };
}

#[derive(Clone, Copy)]
struct IntKind {
    bits: u32,
    signed: bool,
    is_bool: bool,
}

struct Lowerer<'a, 'tcx> {
    tcx: TyCtxt<'tcx>,
    instance: Instance<'tcx>,
    body: &'a Body<'tcx>,
    a: CodeAssembler,
}

pub fn lower_fn<'tcx>(tcx: TyCtxt<'tcx>, instance: Instance<'tcx>) -> LoweredFn {
    let body = instance.instantiate_mir_and_normalize_erasing_regions(
        tcx,
        TypingEnv::fully_monomorphized(),
        EarlyBinder::bind(tcx, tcx.instance_mir(instance.def).clone()),
    );
    let mut mir = Vec::new();
    with_no_trimmed_paths!(MirWriter::new(tcx).write_mir_fn(&body, &mut mir))
        .expect("writing MIR to memory");

    let mut l = Lowerer { tcx, instance, body: &body, a: CodeAssembler::new(64).unwrap() };
    l.lower();
    let insts = l.a.instructions().to_vec();
    let code = l.a.assemble(0).expect("iced-x86 failed to encode function");
    LoweredFn {
        symbol: tcx.symbol_name(instance).name.to_string(),
        code,
        insts,
        mir: String::from_utf8(mir).expect("MIR is UTF-8"),
    }
}

impl<'a, 'tcx> Lowerer<'a, 'tcx> {
    fn fatal(&self, span: Span, msg: impl Into<String>) -> ! {
        self.tcx.dcx().span_fatal(span, format!("rustc_codegen_crypto: {}", msg.into()))
    }

    fn int_kind(&self, ty: Ty<'tcx>, span: Span) -> IntKind {
        let (bits, signed, is_bool) = match ty.kind() {
            ty::Bool => (8, false, true),
            ty::Uint(u) => (u.bit_width().unwrap_or(64) as u32, false, false),
            ty::Int(i) => (i.bit_width().unwrap_or(64) as u32, true, false),
            _ => self.fatal(span, format!("unsupported type `{ty}`")),
        };
        if bits > 64 {
            self.fatal(span, format!("unsupported type `{ty}`"));
        }
        IntKind { bits, signed, is_bool }
    }

    fn local_kind(&self, local: Local, span: Span) -> IntKind {
        self.int_kind(self.body.local_decls[local].ty, span)
    }

    fn slot(local: Local) -> AsmMemoryOperand {
        qword_ptr(rbp - 8 * (local.as_u32() as i32 + 1))
    }

    fn place_local(&self, place: &Place<'tcx>, span: Span) -> Local {
        place.as_local().unwrap_or_else(|| self.fatal(span, "place projections are not supported"))
    }

    fn lower(&mut self) {
        let fn_span = self.body.span;
        let typing_env = TypingEnv::fully_monomorphized();
        let fn_abi = self
            .tcx
            .fn_abi_of_instance(typing_env.as_query_input((self.instance, ty::List::empty())))
            .unwrap_or_else(|_| self.fatal(fn_span, "could not compute fn ABI"));

        let frame = (8 * self.body.local_decls.len() as i32 + 15) & !15;
        x86!(self, push(rbp));
        x86!(self, mov(rbp, rsp));
        x86!(self, sub(rsp, frame));

        let mut regs = ARG_REGS.iter();
        for (i, arg) in fn_abi.args.iter().enumerate() {
            let local = Local::from_usize(i + 1);
            match arg.mode {
                PassMode::Ignore => {}
                PassMode::Direct(_) => {
                    let reg = *regs
                        .next()
                        .unwrap_or_else(|| self.fatal(fn_span, "stack-passed arguments are not supported"));
                    let kind = self.local_kind(local, fn_span);
                    x86!(self, mov(rax, reg));
                    self.normalize(kind);
                    x86!(self, mov(Self::slot(local), rax));
                }
                _ => self.fatal(fn_span, "only scalar arguments are supported"),
            }
        }

        let block = &self.body.basic_blocks[START_BLOCK];
        for stmt in &block.statements {
            let span = stmt.source_info.span;
            match &stmt.kind {
                StatementKind::Assign(assign) => {
                    let (place, rvalue) = &**assign;
                    let dest = self.place_local(place, span);
                    let kind = self.local_kind(dest, span);
                    self.rvalue(rvalue, span);
                    self.normalize(kind);
                    x86!(self, mov(Self::slot(dest), rax));
                }
                StatementKind::StorageLive(_) | StatementKind::StorageDead(_) | StatementKind::Nop => {}
                _ => self.fatal(span, "unsupported statement"),
            }
        }

        let term = block.terminator();
        if !matches!(term.kind, TerminatorKind::Return) {
            self.fatal(
                term.source_info.span,
                format!("unsupported terminator `{}`: control flow is not lowered yet", term.kind.name()),
            );
        }
        match fn_abi.ret.mode {
            PassMode::Ignore => {}
            PassMode::Direct(_) => x86!(self, mov(rax, Self::slot(Local::ZERO))),
            _ => self.fatal(fn_span, "only scalar return values are supported"),
        }
        x86!(self, mov(rsp, rbp));
        x86!(self, pop(rbp));
        x86!(self, ret());
    }

    fn normalize(&mut self, k: IntKind) {
        match (k.bits, k.signed) {
            (64, _) => {}
            (32, false) => x86!(self, mov(eax, eax)),
            (32, true) => x86!(self, movsxd(rax, eax)),
            (16, false) => x86!(self, movzx(rax, ax)),
            (16, true) => x86!(self, movsx(rax, ax)),
            (8, false) => x86!(self, movzx(rax, al)),
            (8, true) => x86!(self, movsx(rax, al)),
            _ => unreachable!(),
        }
    }

    fn operand_kind(&self, op: &Operand<'tcx>, span: Span) -> IntKind {
        self.int_kind(op.ty(&self.body.local_decls, self.tcx), span)
    }

    fn load(&mut self, op: &Operand<'tcx>, reg: AsmRegister64, span: Span) {
        match op {
            Operand::Copy(place) | Operand::Move(place) => {
                let local = self.place_local(place, span);
                x86!(self, mov(reg, Self::slot(local)));
            }
            Operand::Constant(c) => {
                let kind = self.int_kind(c.ty(), span);
                let bits = c
                    .const_
                    .try_eval_bits(self.tcx, TypingEnv::fully_monomorphized())
                    .unwrap_or_else(|| self.fatal(span, "could not evaluate constant"));
                let shift = 64 - kind.bits;
                let value = if kind.signed {
                    (((bits as u64) << shift) as i64 >> shift) as u64
                } else {
                    bits as u64
                };
                x86!(self, mov(reg, value));
            }
            Operand::RuntimeChecks(_) => self.fatal(span, "runtime checks are not supported"),
        }
    }

    fn rvalue(&mut self, rvalue: &Rvalue<'tcx>, span: Span) {
        match rvalue {
            Rvalue::Use(op, _) => self.load(op, rax, span),
            Rvalue::Cast(CastKind::IntToInt, op, _) => self.load(op, rax, span),
            Rvalue::UnaryOp(UnOp::Not, op) => {
                let kind = self.operand_kind(op, span);
                self.load(op, rax, span);
                if kind.is_bool {
                    x86!(self, xor(rax, 1));
                } else {
                    x86!(self, not(rax));
                }
            }
            Rvalue::UnaryOp(UnOp::Neg, op) => {
                self.load(op, rax, span);
                x86!(self, neg(rax));
            }
            Rvalue::BinaryOp(op, operands) => {
                let (lhs, rhs) = &**operands;
                let kind = self.operand_kind(lhs, span);
                self.load(lhs, rax, span);
                self.load(rhs, rcx, span);
                self.binop(*op, kind, span);
            }
            _ => self.fatal(span, "unsupported rvalue"),
        }
    }

    fn binop(&mut self, op: BinOp, kind: IntKind, span: Span) {
        match op {
            BinOp::Add | BinOp::AddUnchecked => x86!(self, add(rax, rcx)),
            BinOp::Sub | BinOp::SubUnchecked => x86!(self, sub(rax, rcx)),
            BinOp::Mul | BinOp::MulUnchecked => x86!(self, imul_2(rax, rcx)),
            BinOp::BitAnd => x86!(self, and(rax, rcx)),
            BinOp::BitOr => x86!(self, or(rax, rcx)),
            BinOp::BitXor => x86!(self, xor(rax, rcx)),
            BinOp::Shl | BinOp::ShlUnchecked => {
                x86!(self, and(ecx, kind.bits as i32 - 1));
                x86!(self, shl(rax, cl));
            }
            BinOp::Shr | BinOp::ShrUnchecked => {
                x86!(self, and(ecx, kind.bits as i32 - 1));
                if kind.signed {
                    x86!(self, sar(rax, cl));
                } else {
                    x86!(self, shr(rax, cl));
                }
            }
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                x86!(self, cmp(rax, rcx));
                match (op, kind.signed) {
                    (BinOp::Eq, _) => x86!(self, sete(al)),
                    (BinOp::Ne, _) => x86!(self, setne(al)),
                    (BinOp::Lt, true) => x86!(self, setl(al)),
                    (BinOp::Le, true) => x86!(self, setle(al)),
                    (BinOp::Gt, true) => x86!(self, setg(al)),
                    (BinOp::Ge, true) => x86!(self, setge(al)),
                    (BinOp::Lt, false) => x86!(self, setb(al)),
                    (BinOp::Le, false) => x86!(self, setbe(al)),
                    (BinOp::Gt, false) => x86!(self, seta(al)),
                    (BinOp::Ge, false) => x86!(self, setae(al)),
                    _ => unreachable!(),
                }
            }
            BinOp::Div | BinOp::Rem => {
                self.fatal(span, "division is not lowered: div/idiv latency depends on operand values")
            }
            _ => self.fatal(span, format!("unsupported binary operator `{op:?}`")),
        }
    }
}
