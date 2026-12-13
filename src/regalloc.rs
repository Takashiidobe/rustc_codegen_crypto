mod lanes;
use iced_x86::code_asm::*;
use iced_x86::{BlockEncoderOptions, Instruction, Register};
use regalloc2::{
    Allocation, Block, Edit, Function as _, Inst as RInst, InstRange, MachineEnv, Operand, PReg,
    PRegSet, ProgPoint, RegClass, RegallocOptions, SpillSlot, VReg as RVReg,
};

use crate::error::Result;
use crate::features::TargetFeatures;
use crate::ir::{self, CmpCond, FuncIr, IntKind, Op, Terminator, VReg};

const RAX: PReg = PReg::new(0, RegClass::Int);
const RCX: PReg = PReg::new(1, RegClass::Int);
const RDX: PReg = PReg::new(2, RegClass::Int);
const RSI: PReg = PReg::new(3, RegClass::Int);
const RDI: PReg = PReg::new(4, RegClass::Int);
const R8: PReg = PReg::new(5, RegClass::Int);
const R9: PReg = PReg::new(6, RegClass::Int);
const R10: PReg = PReg::new(7, RegClass::Int);
const R11: PReg = PReg::new(8, RegClass::Int); // dedicated scratch
const RBX: PReg = PReg::new(9, RegClass::Int);
const R12: PReg = PReg::new(10, RegClass::Int);
const R13: PReg = PReg::new(11, RegClass::Int);
const R14: PReg = PReg::new(12, RegClass::Int);
const R15: PReg = PReg::new(13, RegClass::Int);
const RBP: PReg = PReg::new(46, RegClass::Int);

const ARG_PREGS: [PReg; 6] = [RDI, RSI, RDX, RCX, R8, R9];
const CALLEE_SAVED: [PReg; 6] = [RBX, RBP, R12, R13, R14, R15];

const XMM0: PReg = PReg::new(14, RegClass::Vector);
const XMM1: PReg = PReg::new(15, RegClass::Vector);
const XMM2: PReg = PReg::new(16, RegClass::Vector);
const XMM3: PReg = PReg::new(17, RegClass::Vector);
const XMM4: PReg = PReg::new(18, RegClass::Vector);
const XMM5: PReg = PReg::new(19, RegClass::Vector);
const XMM6: PReg = PReg::new(20, RegClass::Vector);
const XMM7: PReg = PReg::new(21, RegClass::Vector);
const XMM8: PReg = PReg::new(22, RegClass::Vector);
const XMM9: PReg = PReg::new(23, RegClass::Vector);
const XMM10: PReg = PReg::new(24, RegClass::Vector);
const XMM11: PReg = PReg::new(25, RegClass::Vector);
const XMM12: PReg = PReg::new(26, RegClass::Vector);
const XMM13: PReg = PReg::new(27, RegClass::Vector);
const XMM14: PReg = PReg::new(28, RegClass::Vector);
const XMM15: PReg = PReg::new(29, RegClass::Vector); // dedicated vector scratch
const XMM16: PReg = PReg::new(30, RegClass::Vector);
const XMM17: PReg = PReg::new(31, RegClass::Vector);
const XMM18: PReg = PReg::new(32, RegClass::Vector);
const XMM19: PReg = PReg::new(33, RegClass::Vector);
const XMM20: PReg = PReg::new(34, RegClass::Vector);
const XMM21: PReg = PReg::new(35, RegClass::Vector);
const XMM22: PReg = PReg::new(36, RegClass::Vector);
const XMM23: PReg = PReg::new(37, RegClass::Vector);
const XMM24: PReg = PReg::new(38, RegClass::Vector);
const XMM25: PReg = PReg::new(39, RegClass::Vector);
const XMM26: PReg = PReg::new(40, RegClass::Vector);
const XMM27: PReg = PReg::new(41, RegClass::Vector);
const XMM28: PReg = PReg::new(42, RegClass::Vector);
const XMM29: PReg = PReg::new(43, RegClass::Vector);
const XMM30: PReg = PReg::new(44, RegClass::Vector);
const XMM31: PReg = PReg::new(45, RegClass::Vector);

const VEC_ARG_PREGS: [PReg; 8] = [XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7];

fn is_evex(p: PReg) -> bool {
    p.hw_enc() >= 30
}

fn machine_env(has_avx512: bool) -> MachineEnv {
    let mut vec_regs = PRegSet::from_iter([
        XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMM10, XMM11, XMM12, XMM13,
        XMM14,
    ]);
    if has_avx512 {
        for r in [
            XMM16, XMM17, XMM18, XMM19, XMM20, XMM21, XMM22, XMM23, XMM24, XMM25, XMM26, XMM27,
            XMM28, XMM29, XMM30, XMM31,
        ] {
            vec_regs.add(r);
        }
    }
    MachineEnv {
        preferred_regs_by_class: [
            PRegSet::from_iter([RAX, RCX, RDX, RSI, RDI, R8, R9, R10]),
            PRegSet::empty(),
            vec_regs,
        ],
        non_preferred_regs_by_class: [
            PRegSet::from_iter(CALLEE_SAVED),
            PRegSet::empty(),
            PRegSet::empty(),
        ],
        scratch_by_class: [Some(R11), None, Some(XMM15)],
        fixed_stack_slots: vec![],
    }
}

fn xmm(p: PReg) -> AsmRegisterXmm {
    match p.hw_enc() {
        14 => xmm0,
        15 => xmm1,
        16 => xmm2,
        17 => xmm3,
        18 => xmm4,
        19 => xmm5,
        20 => xmm6,
        21 => xmm7,
        22 => xmm8,
        23 => xmm9,
        24 => xmm10,
        25 => xmm11,
        26 => xmm12,
        27 => xmm13,
        28 => xmm14,
        29 => xmm15,
        30 => xmm16,
        31 => xmm17,
        32 => xmm18,
        33 => xmm19,
        34 => xmm20,
        35 => xmm21,
        36 => xmm22,
        37 => xmm23,
        38 => xmm24,
        39 => xmm25,
        40 => xmm26,
        41 => xmm27,
        42 => xmm28,
        43 => xmm29,
        44 => xmm30,
        45 => xmm31,
        _ => unreachable!("invalid XMM PReg"),
    }
}

fn ymm(p: PReg) -> AsmRegisterYmm {
    match p.hw_enc() {
        14 => ymm0,
        15 => ymm1,
        16 => ymm2,
        17 => ymm3,
        18 => ymm4,
        19 => ymm5,
        20 => ymm6,
        21 => ymm7,
        22 => ymm8,
        23 => ymm9,
        24 => ymm10,
        25 => ymm11,
        26 => ymm12,
        27 => ymm13,
        28 => ymm14,
        29 => ymm15,
        30 => ymm16,
        31 => ymm17,
        32 => ymm18,
        33 => ymm19,
        34 => ymm20,
        35 => ymm21,
        36 => ymm22,
        37 => ymm23,
        38 => ymm24,
        39 => ymm25,
        40 => ymm26,
        41 => ymm27,
        42 => ymm28,
        43 => ymm29,
        44 => ymm30,
        45 => ymm31,
        _ => unreachable!("invalid YMM PReg"),
    }
}

fn zmm(p: PReg) -> AsmRegisterZmm {
    match p.hw_enc() {
        14 => zmm0,
        15 => zmm1,
        16 => zmm2,
        17 => zmm3,
        18 => zmm4,
        19 => zmm5,
        20 => zmm6,
        21 => zmm7,
        22 => zmm8,
        23 => zmm9,
        24 => zmm10,
        25 => zmm11,
        26 => zmm12,
        27 => zmm13,
        28 => zmm14,
        29 => zmm15,
        30 => zmm16,
        31 => zmm17,
        32 => zmm18,
        33 => zmm19,
        34 => zmm20,
        35 => zmm21,
        36 => zmm22,
        37 => zmm23,
        38 => zmm24,
        39 => zmm25,
        40 => zmm26,
        41 => zmm27,
        42 => zmm28,
        43 => zmm29,
        44 => zmm30,
        45 => zmm31,
        _ => unreachable!("invalid ZMM PReg"),
    }
}

fn reg64(p: PReg) -> AsmRegister64 {
    match p.hw_enc() {
        0 => rax,
        1 => rcx,
        2 => rdx,
        3 => rsi,
        4 => rdi,
        5 => r8,
        6 => r9,
        7 => r10,
        8 => r11,
        9 => rbx,
        10 => r12,
        11 => r13,
        12 => r14,
        13 => r15,
        46 => rbp,
        _ => unreachable!("invalid PReg"),
    }
}

fn reg32(p: PReg) -> AsmRegister32 {
    match p.hw_enc() {
        0 => eax,
        1 => ecx,
        2 => edx,
        3 => esi,
        4 => edi,
        5 => r8d,
        6 => r9d,
        7 => r10d,
        8 => r11d,
        9 => ebx,
        10 => r12d,
        11 => r13d,
        12 => r14d,
        13 => r15d,
        46 => ebp,
        _ => unreachable!("invalid PReg"),
    }
}

fn reg16(p: PReg) -> AsmRegister16 {
    match p.hw_enc() {
        0 => ax,
        1 => cx,
        2 => dx,
        3 => si,
        4 => di,
        5 => r8w,
        6 => r9w,
        7 => r10w,
        8 => r11w,
        9 => bx,
        10 => r12w,
        11 => r13w,
        12 => r14w,
        13 => r15w,
        46 => bp,
        _ => unreachable!("invalid PReg"),
    }
}

fn reg8(p: PReg) -> AsmRegister8 {
    match p.hw_enc() {
        0 => al,
        1 => cl,
        2 => dl,
        3 => sil,
        4 => dil,
        5 => r8b,
        6 => r9b,
        7 => r10b,
        8 => r11b,
        9 => bl,
        10 => r12b,
        11 => r13b,
        12 => r14b,
        13 => r15b,
        46 => bpl,
        _ => unreachable!("invalid PReg"),
    }
}

#[derive(Clone, Copy)]
enum BinAlu {
    Add,
    Sub,
    Mul,
    And,
    Or,
    Xor,
}

#[derive(Clone, Copy)]
enum VBinOp {
    Add32,
    Sub32,
    Xor,
    And,
    AndNot,
    Or,
}

#[derive(Clone, Copy)]
enum ShiftKind {
    Shl,
    Shr,
    Sar,
    Rol,
    Ror,
}

#[derive(Clone, Copy)]
enum LowBit { Isolate, Mask, Reset }

enum MOp {
    Arg,
    StackArg { offset: i32, kind: IntKind },
    MovImm(u64),
    Copy,
    Norm(IntKind),
    Neg { bits: u32 },
    Not { is_bool: bool, bits: u32 },
    Bswap { bits: u32 },
    LeaScale { bits: u32, scale: u8 },
    LeaAdd { bits: u32 },
    LeaImm { bits: u32, imm: i32 },
    IndexedAddr { scale: u8 },
    Load { offset: i32, scale: Option<u8>, kind: IntKind },
    Store { offset: i32, scale: Option<u8>, kind: IntKind },
    Add128,
    Sub128,
    MulWide64,
    Mulx,
    Adc64 { carry_vreg: Option<VReg>, dst2_vreg: VReg },
    Sbb64 { borrow_vreg: Option<VReg>, dst2_vreg: VReg },
    CarryingMul64 { adx: bool },
    Count { op: ir::Count, bits: u32 },
    Bextr { bits: u32 },
    LaneShift { op: ir::LaneShift, bits: u32 },
    LowBit { op: LowBit, bits: u32 },
    Andn { bits: u32 },
    AndnMem { bits: u32, offset: i32 },
    UnsignedLtMask { imm: Option<i32> },
    Rorx { bits: u32, imm: u8 },
    RorxMem { bits: u32, imm: u8, offset: i32 },
    Bin { alu: BinAlu, bits: u32 },
    BinImm { alu: BinAlu, bits: u32, imm: i32 },
    BinMem { alu: BinAlu, bits: u32, offset: i32, scale: Option<u8>, stack_arg: bool },
    VBinMem { op: VBinOp, bits: u32, offset: i32, scale: Option<u8>, stack_arg: bool },
    ShiftX { kind: ShiftKind, bits: u32 },
    VariableShift { kind: ShiftKind, bits: u32 },
    ShiftImm { kind: ShiftKind, bits: u32, imm: u8 },
    Cmp { cond: CmpCond, signed: bool, cmp_bits: u32 },
    CmpImm { cond: CmpCond, signed: bool, imm: i32, cmp_bits: u32 },
    Select { bits: u32, is_bool8: bool },
    SelectCmp { cond: CmpCond, signed: bool, bits: u32, cmp_bits: u32 },
    SelectCmpImm { cond: CmpCond, signed: bool, imm: i32, bits: u32, cmp_bits: u32 },
    VArg,
    VConst { bits: u32, val: [u64; 2] },
    VAdd32 { bits: u32 },
    VSub32 { bits: u32 },
    VCmpEq32,
    VBroadcast32,
    VXor { bits: u32 },
    VAnd { bits: u32 },
    VAndNot { bits: u32 },
    VOr { bits: u32 },
    VShl32 { bits: u32, imm: u8 },
    VShr32 { bits: u32, imm: u8 },
    VRol32 { bits: u32, imm: u8 },
    VPshufb { bits: u32 },
    VTernlog32 { bits: u32, imm: u8 },
    VAesEnc,
    VAesEncLast,
    VAesDec,
    VAesDecLast,
    VAesImc,
    VAesKeygenAssist { imm: u8 },
    VPclmulqdq { imm: u8 },
    VSha256Rnds2,
    VSha256Msg1,
    VSha256Msg2,
    VExtract64 { lane: u8 },
    VLoad { bits: u32, offset: i32, scale: Option<u8> },
    VStore { bits: u32, offset: i32, scale: Option<u8> },
    StoreStackArg { offset: i32, kind: IntKind },
    Call { call_idx: usize },
    Jump { target: usize },
    CondJump { then_bb: usize, else_bb: usize, is_bool8: bool },
    CondJumpCmp { cond: CmpCond, signed: bool, cmp_bits: u32, then_bb: usize, else_bb: usize },
    CondJumpCmpImm { cond: CmpCond, signed: bool, imm: i32, cmp_bits: u32, then_bb: usize, else_bb: usize },
    Ret { max_vec_bits: u32, ret_is_vec: bool },
}

pub struct CallReloc {
    pub offset: u64,
    pub insn_idx: usize,
    pub target: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VectorConstant {
    pub bits: u32,
    pub lanes: [u64; 2],
}

pub struct ConstantReloc {
    pub offset: u64,
    pub insn_idx: usize,
    pub constant: VectorConstant,
}

pub struct EmittedCode {
    pub code: Vec<u8>,
    pub offsets: Vec<u32>,
    pub insts: Vec<Instruction>,
    pub relocs: Vec<CallReloc>,
    pub constants: Vec<ConstantReloc>,
    pub indexed_accesses: Vec<usize>,
    pub scrub_indices: Vec<usize>,
}

struct CallMeta {
    target: String,
}

struct MInst {
    op: MOp,
    operands: Vec<Operand>,
}

struct MBlock {
    insns: std::ops::Range<usize>,
    succs: Vec<Block>,
    preds: Vec<Block>,
    params: Vec<RVReg>,
    succ_args: Vec<Vec<RVReg>>,
}

struct MFunc {
    insts: Vec<MInst>,
    blocks: Vec<MBlock>,
    calls: Vec<CallMeta>,
    max_call_stack: i32,
    num_vregs: usize,
    max_vec_bits: u32,
}

impl regalloc2::Function for MFunc {
    fn num_insts(&self) -> usize {
        self.insts.len()
    }

    fn num_blocks(&self) -> usize {
        self.blocks.len()
    }

    fn entry_block(&self) -> Block {
        Block::new(0)
    }

    fn block_insns(&self, block: Block) -> InstRange {
        let r = &self.blocks[block.index()].insns;
        InstRange::new(RInst::new(r.start), RInst::new(r.end))
    }

    fn block_succs(&self, block: Block) -> &[Block] {
        &self.blocks[block.index()].succs
    }

    fn block_preds(&self, block: Block) -> &[Block] {
        &self.blocks[block.index()].preds
    }

    fn block_params(&self, block: Block) -> &[RVReg] {
        &self.blocks[block.index()].params
    }

    fn is_ret(&self, insn: RInst) -> bool {
        matches!(self.insts[insn.index()].op, MOp::Ret { .. })
    }

    fn is_branch(&self, insn: RInst) -> bool {
        matches!(
            self.insts[insn.index()].op,
            MOp::Jump { .. }
                | MOp::CondJump { .. }
                | MOp::CondJumpCmp { .. }
                | MOp::CondJumpCmpImm { .. }
        )
    }

    fn branch_blockparams(&self, block: Block, _insn: RInst, succ_idx: usize) -> &[RVReg] {
        &self.blocks[block.index()].succ_args[succ_idx]
    }

    fn inst_operands(&self, insn: RInst) -> &[Operand] {
        &self.insts[insn.index()].operands
    }

    fn inst_clobbers(&self, insn: RInst) -> PRegSet {
        if !matches!(self.insts[insn.index()].op, MOp::Call { .. }) {
            return PRegSet::empty();
        }
        let mut set = PRegSet::from_iter([RAX, RCX, RDX, RSI, RDI, R8, R9, R10, R11]);
        for r in [
            XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMM10, XMM11, XMM12,
            XMM13, XMM14, XMM15,
        ] {
            set.add(r);
        }
        if self.max_vec_bits == 512 {
            for r in [
                XMM16, XMM17, XMM18, XMM19, XMM20, XMM21, XMM22, XMM23, XMM24, XMM25, XMM26,
                XMM27, XMM28, XMM29, XMM30, XMM31,
            ] {
                set.add(r);
            }
        }
        for op in &self.insts[insn.index()].operands {
            if op.kind() == regalloc2::OperandKind::Def
                && let regalloc2::OperandConstraint::FixedReg(p) = op.constraint()
            {
                set.remove(p);
            }
        }
        set
    }

    fn num_vregs(&self) -> usize {
        self.num_vregs
    }

    fn spillslot_size(&self, regclass: RegClass) -> usize {
        match regclass {
            RegClass::Vector => match self.max_vec_bits {
                512 => 8,
                256 => 4,
                _ => 2,
            },
            _ => 1,
        }
    }
}

fn rv(v: VReg) -> RVReg {
    RVReg::new(v.0 as usize, RegClass::Int)
}

fn rvv(v: VReg) -> RVReg {
    RVReg::new(v.0 as usize, RegClass::Vector)
}

fn is_order_barrier(op: &Op) -> bool {
    matches!(
        op,
        Op::Arg { .. }
            | Op::StackArg { .. }
            | Op::VArg { .. }
            | Op::Call { .. }
            | Op::Load { .. }
            | Op::Store { .. }
            | Op::VLoad { .. }
            | Op::VStore { .. }
    )
}

fn schedule_block(bb: &mut ir::BasicBlock, total_uses: &[usize], num_vregs: usize) {
    let n = bb.insts.len();
    if n <= 2 {
        return;
    }

    let mut uses_in_bb = vec![0usize; num_vregs];
    for inst in &bb.insts {
        inst.op.visit_uses(|v| uses_in_bb[v.0 as usize] += 1);
    }
    let mut live_out = vec![false; num_vregs];
    for v in 0..num_vregs {
        live_out[v] = total_uses[v] > uses_in_bb[v];
    }

    let mut def_of: Vec<Option<usize>> = vec![None; num_vregs];
    for (i, inst) in bb.insts.iter().enumerate() {
        def_of[inst.dst.0 as usize] = Some(i);
        if let Some(d2) = inst.dst2 {
            def_of[d2.0 as usize] = Some(i);
        }
    }

    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut in_deg: Vec<usize> = vec![0; n];
    let mut add_edge = |u: usize, v: usize| {
        if u != v && !succs[u].contains(&v) {
            succs[u].push(v);
            in_deg[v] += 1;
        }
    };

    let mut prev_barrier: Option<usize> = None;
    for (j, inst) in bb.insts.iter().enumerate() {
        inst.op.visit_uses(|v| {
            if let Some(i) = def_of[v.0 as usize] {
                add_edge(i, j);
            }
        });
        if is_order_barrier(&inst.op) {
            if let Some(p) = prev_barrier {
                add_edge(p, j);
            }
            prev_barrier = Some(j);
        }
    }

    let mut height = vec![0u32; n];
    for i in (0..n).rev() {
        let lat = match bb.insts[i].op {
            Op::Mul(_, _) | Op::MulWide64(_, _) => 3,
            Op::Load { .. } | Op::VLoad { .. } => 4,
            _ => 1,
        };
        let max_succ = succs[i].iter().map(|&s| height[s]).max().unwrap_or(0);
        height[i] = lat + max_succ;
    }

    let mut remaining = uses_in_bb;
    let mut ready: Vec<usize> = (0..n).filter(|&i| in_deg[i] == 0).collect();
    let mut order: Vec<usize> = Vec::with_capacity(n);

    while !ready.is_empty() {
        let best_pos = (0..ready.len())
            .min_by_key(|&pos| {
                let idx = ready[pos];
                let inst = &bb.insts[idx];
                let is_entry_arg = !matches!(inst.op, Op::Arg { .. } | Op::VArg { .. } | Op::StackArg { .. });
                let is_const = matches!(inst.op, Op::Const(_) | Op::VConst(_));
                let mut seen_uses: Vec<VReg> = Vec::new();
                inst.op.visit_uses(|v| {
                    if !seen_uses.contains(&v) {
                        seen_uses.push(v);
                    }
                });
                let mut freed = 0isize;
                for v in seen_uses {
                    if !live_out[v.0 as usize] {
                        let mut cnt = 0usize;
                        inst.op.visit_uses(|u| {
                            if u == v {
                                cnt += 1;
                            }
                        });
                        if remaining[v.0 as usize] == cnt {
                            freed += 1;
                        }
                    }
                }
                let defs = 1 + usize::from(inst.dst2.is_some());
                let net_delta = (defs as isize) - freed;
                (is_entry_arg, is_const, net_delta, -freed, -(height[idx] as isize), idx)
            })
            .unwrap();

        let chosen = ready.swap_remove(best_pos);
        order.push(chosen);
        bb.insts[chosen].op.visit_uses(|v| {
            remaining[v.0 as usize] -= 1;
        });
        for &s in &succs[chosen] {
            in_deg[s] -= 1;
            if in_deg[s] == 0 {
                ready.push(s);
            }
        }
    }

    if order.len() == n {
        let mut old: Vec<Option<ir::Inst>> = bb.insts.drain(..).map(Some).collect();
        for idx in order {
            bb.insts.push(old[idx].take().unwrap());
        }
    }
}

fn schedule_func(func: &FuncIr, features: TargetFeatures) -> Result<FuncIr> {
    let mut scheduled = func.clone();
    lanes::split_wide(&mut scheduled, features)?;
    let mut total_uses = vec![0usize; scheduled.next_vreg as usize];
    for bb in &scheduled.blocks {
        for inst in &bb.insts {
            inst.op.visit_uses(|v| total_uses[v.0 as usize] += 1);
        }
        bb.term.visit_uses(|v| total_uses[v.0 as usize] += 1);
    }
    for bb in &mut scheduled.blocks {
        schedule_block(bb, &total_uses, scheduled.next_vreg as usize);
    }
    Ok(scheduled)
}

fn legalize(func: &FuncIr, features: TargetFeatures) -> MFunc {
    let vector_bin_def = |dst| {
        if features.avx {
            Operand::reg_def(rvv(dst))
        } else {
            Operand::reg_reuse_def(rvv(dst), 1)
        }
    };
    let mut consts: Vec<Option<u64>> = vec![None; func.next_vreg as usize];
    let mut is_vec: Vec<bool> = vec![false; func.next_vreg as usize];
    let mut max_vec_bits: u32 = 0;
    for bb in &func.blocks {
        for &(v, k) in &bb.params {
            is_vec[v.0 as usize] = k.is_vec;
            if k.is_vec {
                max_vec_bits = max_vec_bits.max(k.bits);
            }
        }
        for inst in &bb.insts {
            if let Op::Const(c) = inst.op {
                consts[inst.dst.0 as usize] = Some(c);
            }
            is_vec[inst.dst.0 as usize] = inst.kind.is_vec;
            if inst.kind.is_vec {
                max_vec_bits = max_vec_bits.max(inst.kind.bits);
            }
        }
    }
    let imm32_of = |v: VReg| -> Option<i32> {
        consts[v.0 as usize].and_then(|c| i32::try_from(c as i64).ok())
    };
    let imm8_of = |v: VReg, bits: u32| -> Option<u8> {
        consts[v.0 as usize].map(|c| ((c as u32) & (bits - 1)) as u8)
    };
    let to_rv = |v: VReg| -> RVReg {
        if is_vec[v.0 as usize] { rvv(v) } else { rv(v) }
    };

    let mut total_uses = vec![0usize; func.next_vreg as usize];
    for bb in &func.blocks {
        for inst in &bb.insts {
            inst.op.visit_uses(|v| total_uses[v.0 as usize] += 1);
        }
        bb.term.visit_uses(|v| total_uses[v.0 as usize] += 1);
    }

    let mut per_block_insts: Vec<Vec<MInst>> = Vec::with_capacity(func.blocks.len());
    let mut blocks: Vec<MBlock> = Vec::with_capacity(func.blocks.len());
    let mut preds: Vec<Vec<Block>> = vec![Vec::new(); func.blocks.len()];
    let mut calls: Vec<CallMeta> = Vec::new();
    let mut max_call_stack: i32 = 0;
    let mut next_vreg = func.next_vreg as usize;

    for (bi, bb) in func.blocks.iter().enumerate() {
        // Identify single-use Load/VLoad/StackArg instructions that can fold into ALU/SIMD ops.
        let mut scalar_loads: Vec<Option<(Option<VReg>, i32, IntKind, usize, usize)>> =
            vec![None; func.next_vreg as usize];
        let mut vec_loads: Vec<Option<(Option<VReg>, i32, u32, usize, usize)>> =
            vec![None; func.next_vreg as usize];
        let mut folded_away = vec![false; bb.insts.len()];
        let mut folded_scalar: Vec<Option<(BinAlu, VReg, Option<VReg>, i32)>> = vec![None; bb.insts.len()];
        let mut folded_vec: Vec<Option<(VBinOp, VReg, Option<VReg>, i32)>> = vec![None; bb.insts.len()];
        let mut low_bits = vec![None; bb.insts.len()];
        let mut folded_not = vec![None; bb.insts.len()];
        let mut folded_not_mem: Vec<Option<(VReg, VReg, i32)>> = vec![None; bb.insts.len()];
        let mut folded_rorx_mem: Vec<Option<(VReg, i32, u8)>> = vec![None; bb.insts.len()];
        let mut single_use_nots = vec![None; func.next_vreg as usize];
        let mut folded_cmp = vec![None; bb.insts.len()];
        let mut single_use_cmps = vec![None; func.next_vreg as usize];
        let mut single_use_bool_cmps: Vec<Option<(CmpCond, bool, VReg, VReg, usize, Option<usize>)>> =
            vec![None; func.next_vreg as usize];
        let mut single_use_norm_bool: Vec<Option<(VReg, usize)>> = vec![None; func.next_vreg as usize];
        let mut single_use_norm32: Vec<Option<(VReg, bool, usize)>> = vec![None; func.next_vreg as usize];
        let mut folded_select_cmp: Vec<Option<(CmpCond, bool, VReg, VReg)>> = vec![None; bb.insts.len()];
        let mut folded_select_bool8: Vec<Option<VReg>> = vec![None; bb.insts.len()];
        let mut folded_shift_count = vec![None; bb.insts.len()];
        let mut indexed = vec![None; func.next_vreg as usize];
        let mut address_uses = vec![0; func.next_vreg as usize];
        for inst in &bb.insts {
            match inst.op {
                Op::Load { base, .. } | Op::Store { base, .. }
                | Op::VLoad { base, .. } | Op::VStore { base, .. } => {
                    address_uses[base.0 as usize] += 1;
                }
                _ => {}
            }
        }
        for (idx, inst) in bb.insts.iter().enumerate() {
            if let Op::IndexedAddr { base, index, scale } = inst.op
                && address_uses[inst.dst.0 as usize] == total_uses[inst.dst.0 as usize]
            {
                indexed[inst.dst.0 as usize] = Some((base, index, scale));
                folded_away[idx] = true;
            }
        }
        let mut uses_in_bb = vec![0usize; func.next_vreg as usize];
        for inst in &bb.insts {
            inst.op.visit_uses(|v| uses_in_bb[v.0 as usize] += 1);
        }
        let mut last_use: Vec<Option<usize>> = vec![None; func.next_vreg as usize];
        for (idx, inst) in bb.insts.iter().enumerate().rev() {
            inst.op.visit_uses(|v| {
                let vi = v.0 as usize;
                if total_uses[vi] == uses_in_bb[vi] && last_use[vi].is_none() {
                    last_use[vi] = Some(idx);
                }
            });
        }
        let is_last_use = |v: VReg, idx: usize| -> bool { last_use[v.0 as usize] == Some(idx) };

        let address = |base: VReg, operands: &mut Vec<Operand>| {
            if let Some((base, index, scale)) = indexed[base.0 as usize] {
                operands.push(Operand::reg_use(rv(base)));
                operands.push(Operand::reg_use(rv(index)));
                Some(scale)
            } else {
                operands.push(Operand::reg_use(rv(base)));
                None
            }
        };
        if features.bmi1 {
            for (idx, inst) in bb.insts.iter().enumerate() {
                let d = inst.dst.0 as usize;
                let Some(user) = last_use[d] else { continue };
                let bits = inst.kind.bits;
                if total_uses[d] != 1 || !matches!(bits, 32 | 64) || bb.insts[user].kind.bits != bits {
                    continue;
                }
                let (x, neg) = match inst.op {
                    Op::Neg(x) => (x, true),
                    Op::Sub(x, one) if imm32_of(one) == Some(1) => (x, false),
                    Op::Add(x, minus_one) if imm32_of(minus_one) == Some(-1) => (x, false),
                    _ => continue,
                };
                let pair = |a, b| (a == x && b == inst.dst) || (a == inst.dst && b == x);
                let op = match bb.insts[user].op {
                    Op::And(a, b) if pair(a, b) && neg => LowBit::Isolate,
                    Op::And(a, b) if pair(a, b) => LowBit::Reset,
                    Op::Xor(a, b) if pair(a, b) && !neg => LowBit::Mask,
                    _ => continue,
                };
                folded_away[idx] = true;
                low_bits[user] = Some((op, x));
            }
        }
        let mut epoch = 0usize;

        for (idx, inst) in bb.insts.iter().enumerate() {
            if folded_away[idx] || low_bits[idx].is_some() {
                continue;
            }
            match inst.op {
                Op::Norm { src, kind } if total_uses[inst.dst.0 as usize] == 1 => {
                    if kind.is_bool {
                        single_use_norm_bool[inst.dst.0 as usize] = Some((src, idx));
                    } else if !kind.is_vec && kind.bits == 32 {
                        single_use_norm32[inst.dst.0 as usize] = Some((src, kind.signed, idx));
                    }
                }
                Op::Cmp { cond, signed, lhs, rhs }
                    if total_uses[inst.dst.0 as usize] == 1 =>
                {
                    if cond == CmpCond::Lt && !signed {
                        single_use_cmps[inst.dst.0 as usize] = Some((lhs, rhs, idx));
                    }
                    single_use_bool_cmps[inst.dst.0 as usize] = Some((cond, signed, lhs, rhs, idx, None));
                }
                Op::Not { src, is_bool: true } if total_uses[inst.dst.0 as usize] == 1 => {
                    if let Some((cond, signed, lhs, rhs, cmp_idx, prev_not)) = single_use_bool_cmps[src.0 as usize]
                        && prev_not.is_none()
                    {
                        single_use_bool_cmps[inst.dst.0 as usize] =
                            Some((invert_cmp(cond), signed, lhs, rhs, cmp_idx, Some(idx)));
                    }
                }
                Op::Select { cond, .. } => {
                    if let Some((c, signed, lhs, rhs, cmp_idx, not_idx)) = single_use_bool_cmps[cond.0 as usize] {
                        folded_away[cmp_idx] = true;
                        if let Some(ni) = not_idx {
                            folded_away[ni] = true;
                        }
                        folded_select_cmp[idx] = Some((c, signed, lhs, rhs));
                    } else if let Some((src, norm_idx)) = single_use_norm_bool[cond.0 as usize] {
                        folded_away[norm_idx] = true;
                        folded_select_bool8[idx] = Some(src);
                    }
                }
                Op::Neg(src) if inst.kind.bits == 64 => {
                    if let Some((lhs, rhs, cmp_idx)) = single_use_cmps[src.0 as usize] {
                        folded_away[cmp_idx] = true;
                        folded_cmp[idx] = Some((lhs, rhs));
                    }
                }
                Op::Not { src, is_bool: false }
                    if features.bmi1 && total_uses[inst.dst.0 as usize] == 1 =>
                {
                    single_use_nots[inst.dst.0 as usize] = Some((src, idx));
                }
                Op::Load { base, offset, kind }
                    if total_uses[inst.dst.0 as usize] == 1 => {
                    scalar_loads[inst.dst.0 as usize] = Some((Some(base), offset, kind, idx, epoch));
                }
                Op::VLoad { base, offset }
                    if total_uses[inst.dst.0 as usize] == 1 => {
                    vec_loads[inst.dst.0 as usize] = Some((Some(base), offset, inst.kind.bits, idx, epoch));
                }
                Op::StackArg { offset, kind }
                    if total_uses[inst.dst.0 as usize] == 1 =>
                {
                    if kind.is_vec {
                        vec_loads[inst.dst.0 as usize] = Some((None, offset, kind.bits, idx, usize::MAX));
                    } else if !kind.is_bool && (!kind.signed || kind.bits == 64) && (kind.bits == 32 || kind.bits == 64) {
                        scalar_loads[inst.dst.0 as usize] = Some((None, offset, kind, idx, usize::MAX));
                    }
                }
                Op::Store { .. } | Op::VStore { .. } | Op::Call { .. } => {
                    epoch += 1;
                }
                _ => {}
            }
            let bits = inst.kind.bits;
            if !inst.kind.is_vec && (bits == 32 || bits == 64) {
                if let Op::And(a, b) = inst.op {
                    let dst = inst.dst.0 as usize;
                    if total_uses[dst] == 1
                        && let Some(user) = last_use[dst]
                        && let Op::Shl { rhs, bits, .. } | Op::Shr { rhs, bits, .. } = bb.insts[user].op
                        && rhs == inst.dst
                        && matches!(bits, 32 | 64)
                        && imm32_of(b) == Some(bits as i32 - 1)
                    {
                        folded_away[idx] = true;
                        folded_shift_count[user] = Some(a);
                        continue;
                    }
                    let pick = |not: VReg, rhs| {
                        single_use_nots[not.0 as usize].map(|(src, idx)| (src, rhs, idx))
                    };
                    if let Some((lhs, rhs, not_idx)) = pick(a, b).or_else(|| pick(b, a)) {
                        folded_away[not_idx] = true;
                        if let Some((Some(base), off, lk, lidx, le)) = scalar_loads[rhs.0 as usize]
                            && !folded_away[lidx]
                            && indexed[base.0 as usize].is_none()
                            && le == epoch
                            && lk.bits == bits
                        {
                            folded_away[lidx] = true;
                            folded_not_mem[idx] = Some((lhs, base, off));
                        } else {
                            folded_not[idx] = Some((lhs, rhs));
                        }
                        continue;
                    }
                }
                if features.bmi2
                    && let Op::Rol { lhs, rhs, bits: rbits } | Op::Ror { lhs, rhs, bits: rbits } = inst.op
                    && rbits == bits
                    && let Some(imm) = imm8_of(rhs, bits)
                    && let Some((Some(base), off, lk, lidx, le)) = scalar_loads[lhs.0 as usize]
                    && !folded_away[lidx]
                    && indexed[base.0 as usize].is_none()
                    && le == epoch
                    && lk.bits == bits
                {
                    let imm = if matches!(inst.op, Op::Rol { .. }) {
                        imm.wrapping_neg() & (bits as u8 - 1)
                    } else {
                        imm
                    };
                    folded_away[lidx] = true;
                    folded_rorx_mem[idx] = Some((base, off, imm));
                    continue;
                }
                let try_scalar = match inst.op {
                    Op::Add(a, b) => Some((BinAlu::Add, a, b, true)),
                    Op::Sub(a, b) => Some((BinAlu::Sub, a, b, false)),
                    Op::And(a, b) => Some((BinAlu::And, a, b, true)),
                    Op::Or(a, b) => Some((BinAlu::Or, a, b, true)),
                    Op::Xor(a, b) => Some((BinAlu::Xor, a, b, true)),
                    _ => None,
                };
                if let Some((alu, a, b, comm)) = try_scalar
                    && imm32_of(a).is_none()
                    && imm32_of(b).is_none()
                {
                    let pick = |cand: VReg, other: VReg| -> Option<(VReg, Option<VReg>, i32, usize)> {
                        let (base, off, lk, lidx, le) = scalar_loads[cand.0 as usize]?;
                        if (le == epoch || le == usize::MAX) && lk.bits == bits {
                            Some((other, base, off, lidx))
                        } else {
                            None
                        }
                    };
                    if let Some((lhs, base, off, lidx)) = pick(b, a).or_else(|| if comm { pick(a, b) } else { None }) {
                        folded_away[lidx] = true;
                        folded_scalar[idx] = Some((alu, lhs, base, off));
                    }
                }
            } else if inst.kind.is_vec && features.avx {
                let try_vec = match inst.op {
                    Op::VAdd32(a, b) => Some((VBinOp::Add32, a, b, true)),
                    Op::VSub32(a, b) => Some((VBinOp::Sub32, a, b, false)),
                    Op::VXor(a, b) => Some((VBinOp::Xor, a, b, true)),
                    Op::VAnd(a, b) => Some((VBinOp::And, a, b, true)),
                    Op::VAndNot(a, b) => Some((VBinOp::AndNot, a, b, false)),
                    Op::VOr(a, b) => Some((VBinOp::Or, a, b, true)),
                    _ => None,
                };
                if let Some((vop, a, b, comm)) = try_vec {
                    let pick = |cand: VReg, other: VReg| -> Option<(VReg, Option<VReg>, i32, usize)> {
                        let (base, off, lbits, lidx, le) = vec_loads[cand.0 as usize]?;
                        if (le == epoch || le == usize::MAX) && lbits == bits {
                            Some((other, base, off, lidx))
                        } else {
                            None
                        }
                    };
                    if let Some((lhs, base, off, lidx)) = pick(b, a).or_else(|| if comm { pick(a, b) } else { None }) {
                        folded_away[lidx] = true;
                        folded_vec[idx] = Some((vop, lhs, base, off));
                    }
                }
            }
        }

        let (branch_cmp, branch_bool8) = if let Terminator::Branch { cond, .. } = &bb.term {
            if let Some((c, signed, lhs, rhs, cmp_idx, not_idx)) = single_use_bool_cmps[cond.0 as usize] {
                folded_away[cmp_idx] = true;
                if let Some(ni) = not_idx {
                    folded_away[ni] = true;
                }
                (Some((c, signed, lhs, rhs)), None)
            } else if let Some((src, norm_idx)) = single_use_norm_bool[cond.0 as usize] {
                folded_away[norm_idx] = true;
                (None, Some(src))
            } else {
                (None, None)
            }
        } else {
            (None, None)
        };

        let try_cmp32 = |folded_away: &mut [bool], signed: bool, lhs: VReg, rhs: VReg| -> (u32, VReg, VReg, Option<i32>) {
            if let Some((l_src, l_signed, l_idx)) = single_use_norm32[lhs.0 as usize]
                && l_signed == signed
            {
                if let Some(c) = consts[rhs.0 as usize] {
                    let ok = if signed {
                        (c as i64) >= i32::MIN as i64 && (c as i64) <= i32::MAX as i64
                    } else {
                        c <= u32::MAX as u64
                    };
                    if ok {
                        folded_away[l_idx] = true;
                        return (32, l_src, rhs, Some(c as i32));
                    }
                } else if let Some((r_src, r_signed, r_idx)) = single_use_norm32[rhs.0 as usize]
                    && r_signed == signed
                {
                    folded_away[l_idx] = true;
                    folded_away[r_idx] = true;
                    return (32, l_src, r_src, None);
                }
            }
            (64, lhs, rhs, imm32_of(rhs))
        };

        let mut branch_cmp_resolved = branch_cmp.map(|(c, signed, lhs, rhs)| {
            let (cmp_bits, l, r, imm) = try_cmp32(&mut folded_away, signed, lhs, rhs);
            (c, signed, cmp_bits, l, r, imm)
        });

        let mut cmp_resolved: Vec<Option<(u32, VReg, VReg, Option<i32>)>> = vec![None; bb.insts.len()];
        for (idx, inst) in bb.insts.iter().enumerate() {
            if folded_away[idx] {
                continue;
            }
            if let Some((c, signed, lhs, rhs)) = folded_select_cmp[idx] {
                let (cmp_bits, l, r, imm) = try_cmp32(&mut folded_away, signed, lhs, rhs);
                folded_select_cmp[idx] = Some((c, signed, l, r));
                cmp_resolved[idx] = Some((cmp_bits, l, r, imm));
            } else if let Op::Cmp { signed, lhs, rhs, .. } = inst.op {
                cmp_resolved[idx] = Some(try_cmp32(&mut folded_away, signed, lhs, rhs));
            }
        }

        let mut binsts = Vec::with_capacity(bb.insts.len() + 1);
        for (inst_idx, inst) in bb.insts.iter().enumerate() {
            if folded_away[inst_idx] {
                continue;
            }
            let d = rv(inst.dst);
            let bits = inst.kind.bits;
            let (op, operands) = if let Some((op, src)) = low_bits[inst_idx] {
                (MOp::LowBit { op, bits }, vec![Operand::reg_def(d), Operand::reg_use(rv(src))])
            } else if let Some((lhs, base, offset)) = folded_not_mem[inst_idx] {
                (
                    MOp::AndnMem { bits, offset },
                    vec![Operand::reg_def(d), Operand::reg_use(rv(lhs)), Operand::reg_use(rv(base))],
                )
            } else if let Some((lhs, rhs)) = folded_not[inst_idx] {
                (MOp::Andn { bits }, vec![Operand::reg_def(d), Operand::reg_use(rv(lhs)), Operand::reg_use(rv(rhs))])
            } else if let Some((base, offset, imm)) = folded_rorx_mem[inst_idx] {
                (
                    MOp::RorxMem { bits, imm, offset },
                    vec![Operand::reg_def(d), Operand::reg_use(rv(base))],
                )
            } else if let Some((lhs, rhs)) = folded_cmp[inst_idx] {
                let imm = imm32_of(rhs);
                let mut operands = vec![Operand::reg_def(d), Operand::reg_use(rv(lhs))];
                if imm.is_none() {
                    operands.push(Operand::reg_use(rv(rhs)));
                }
                (MOp::UnsignedLtMask { imm }, operands)
            } else if let Some((alu, lhs, base, offset)) = folded_scalar[inst_idx] {
                let mut operands = vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(lhs))];
                let (scale, stack_arg) = match base {
                    Some(b) => (address(b, &mut operands), false),
                    None => (None, true),
                };
                (
                    MOp::BinMem { alu, bits, offset, scale, stack_arg },
                    operands,
                )
            } else if let Some((vop, lhs, base, offset)) = folded_vec[inst_idx] {
                let mut operands = vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(lhs))];
                let (scale, stack_arg) = match base {
                    Some(b) => (address(b, &mut operands), false),
                    None => (None, true),
                };
                (
                    MOp::VBinMem { op: vop, bits, offset, scale, stack_arg },
                    operands,
                )
            } else {
                match inst.op.clone() {
            Op::Arg { reg_idx } => {
                (MOp::Arg, vec![Operand::reg_fixed_def(d, ARG_PREGS[reg_idx])])
            }
            Op::StackArg { offset, kind } => {
                let dst = if kind.is_vec { rvv(inst.dst) } else { d };
                (MOp::StackArg { offset, kind }, vec![Operand::reg_def(dst)])
            }
            Op::Call { sym_idx, args, has_ret, has_ret2 } => {
                for a in &args {
                    if let Some(stack_off) = a.stack_off {
                        let size = if a.kind.is_vec { (a.kind.bits / 8) as i32 } else { 8 };
                        max_call_stack = max_call_stack.max(stack_off + size);
                        let r = if a.kind.is_vec { rvv(a.val) } else { rv(a.val) };
                        binsts.push(MInst {
                            op: MOp::StoreStackArg { offset: stack_off, kind: a.kind },
                            operands: vec![Operand::reg_use(r)],
                        });
                    }
                }
                let mut ops = Vec::new();
                if has_ret {
                    if inst.kind.is_vec {
                        ops.push(Operand::reg_fixed_def(rvv(inst.dst), XMM0));
                    } else {
                        ops.push(Operand::reg_fixed_def(d, RAX));
                    }
                }
                if has_ret2 {
                    ops.push(Operand::reg_fixed_def(rv(inst.dst2.unwrap()), RDX));
                }
                let mut seen_reg_args: Vec<RVReg> = Vec::new();
                for a in &args {
                    if let Some(reg_idx) = a.reg_idx {
                        let src = if a.kind.is_vec { rvv(a.val) } else { rv(a.val) };
                        let preg = if a.kind.is_vec {
                            VEC_ARG_PREGS[reg_idx]
                        } else {
                            ARG_PREGS[reg_idx]
                        };
                        if seen_reg_args.contains(&src) {
                            let tmp = RVReg::new(
                                next_vreg,
                                if a.kind.is_vec { RegClass::Vector } else { RegClass::Int },
                            );
                            next_vreg += 1;
                            binsts.push(MInst {
                                op: MOp::Copy,
                                operands: vec![Operand::reg_def(tmp), Operand::reg_use(src)],
                            });
                            ops.push(Operand::reg_fixed_use(tmp, preg));
                        } else {
                            seen_reg_args.push(src);
                            ops.push(Operand::reg_fixed_use(src, preg));
                        }
                    }
                }
                let call_idx = calls.len();
                calls.push(CallMeta { target: func.call_syms[sym_idx].clone() });
                (MOp::Call { call_idx }, ops)
            }
            Op::Const(c) => (MOp::MovImm(c), vec![Operand::reg_def(d)]),
            Op::Copy(s) => {
                if inst.kind.is_vec {
                    (MOp::Copy, vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(s))])
                } else {
                    (MOp::Copy, vec![Operand::reg_def(d), Operand::reg_use(rv(s))])
                }
            }
            Op::Norm { src, kind } => {
                (MOp::Norm(kind), vec![Operand::reg_def(d), Operand::reg_use(rv(src))])
            }
            Op::Neg(s) => (
                MOp::Neg { bits },
                vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(s))],
            ),
            Op::Not { src, is_bool } => (
                MOp::Not { is_bool, bits },
                vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(src))],
            ),
            Op::Bswap { src, bits } => (
                MOp::Bswap { bits },
                vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(src))],
            ),
            Op::LeaScale { base, scale } => (
                MOp::LeaScale { bits, scale },
                vec![Operand::reg_def(d), Operand::reg_use(rv(base))],
            ),
            Op::IndexedAddr { base, index, scale } => (
                MOp::IndexedAddr { scale },
                vec![Operand::reg_def(d), Operand::reg_use(rv(base)), Operand::reg_use(rv(index))],
            ),
            Op::Load { base, offset, kind } => {
                let mut operands = vec![Operand::reg_def(d)];
                let scale = address(base, &mut operands);
                (MOp::Load { offset, scale, kind }, operands)
            }
            Op::Store { base, offset, val, kind } => {
                let mut operands = Vec::new();
                let scale = address(base, &mut operands);
                operands.insert(1, Operand::reg_use(rv(val)));
                (MOp::Store { offset, scale, kind }, operands)
            }
            Op::Add128 { lo1, hi1, lo2, hi2 } => {
                let d2 = rv(inst.dst2.expect("Add128 missing dst2"));
                (
                    MOp::Add128,
                    vec![
                        Operand::reg_reuse_def(d, 2),
                        Operand::reg_reuse_def(d2, 3),
                        Operand::reg_use(rv(lo1)),
                        Operand::reg_use(rv(hi1)),
                        Operand::reg_use(rv(lo2)),
                        Operand::reg_use(rv(hi2)),
                    ],
                )
            }
            Op::Sub128 { lo1, hi1, lo2, hi2 } => {
                let d2 = rv(inst.dst2.expect("Sub128 missing dst2"));
                (
                    MOp::Sub128,
                    vec![
                        Operand::reg_reuse_def(d, 2),
                        Operand::reg_reuse_def(d2, 3),
                        Operand::reg_use(rv(lo1)),
                        Operand::reg_use(rv(hi1)),
                        Operand::reg_use(rv(lo2)),
                        Operand::reg_use(rv(hi2)),
                    ],
                )
            }
            Op::Adc64 { lhs, rhs, carry } => {
                let d2 = rv(inst.dst2.expect("Adc64 missing dst2"));
                let carry_is_zero = matches!(consts[carry.0 as usize], Some(0));
                let mut ops = vec![
                    Operand::reg_reuse_def(d, 2),
                    Operand::reg_def(d2),
                    Operand::reg_use(rv(lhs)),
                    Operand::reg_use(rv(rhs)),
                ];
                if !carry_is_zero {
                    ops.push(Operand::reg_use(rv(carry)));
                }
                (
                    MOp::Adc64 {
                        carry_vreg: if carry_is_zero { None } else { Some(carry) },
                        dst2_vreg: inst.dst2.unwrap(),
                    },
                    ops,
                )
            }
            Op::Sbb64 { lhs, rhs, borrow } => {
                let d2 = rv(inst.dst2.expect("Sbb64 missing dst2"));
                let borrow_is_zero = matches!(consts[borrow.0 as usize], Some(0));
                let mut ops = vec![
                    Operand::reg_reuse_def(d, 2),
                    Operand::reg_def(d2),
                    Operand::reg_use(rv(lhs)),
                    Operand::reg_use(rv(rhs)),
                ];
                if !borrow_is_zero {
                    ops.push(Operand::reg_use(rv(borrow)));
                }
                (
                    MOp::Sbb64 {
                        borrow_vreg: if borrow_is_zero { None } else { Some(borrow) },
                        dst2_vreg: inst.dst2.unwrap(),
                    },
                    ops,
                )
            }
            Op::CarryingMul64 { a, b, carry, add } if features.adx && features.bmi2 => {
                let d2 = rv(inst.dst2.expect("CarryingMul64 missing dst2"));
                (
                    MOp::CarryingMul64 { adx: true },
                    vec![
                        Operand::new(d, regalloc2::OperandConstraint::Any, regalloc2::OperandKind::Def, regalloc2::OperandPos::Early),
                        Operand::new(d2, regalloc2::OperandConstraint::Any, regalloc2::OperandKind::Def, regalloc2::OperandPos::Early),
                        Operand::reg_fixed_use(rv(a), RDX),
                        Operand::reg_use(rv(b)),
                        Operand::reg_use(rv(carry)),
                        Operand::reg_use(rv(add)),
                    ],
                )
            }
            Op::CarryingMul64 { a, b, carry, add } => {
                let d2 = rv(inst.dst2.expect("CarryingMul64 missing dst2"));
                (
                    MOp::CarryingMul64 { adx: false },
                    vec![
                        Operand::reg_fixed_def(d, RAX),
                        Operand::new(d2, regalloc2::OperandConstraint::FixedReg(RDX), regalloc2::OperandKind::Def, regalloc2::OperandPos::Early),
                        Operand::reg_fixed_use(rv(a), RAX),
                        Operand::reg_use(rv(b)),
                        Operand::reg_use(rv(carry)),
                        Operand::reg_use(rv(add)),
                    ],
                )
            }
            Op::MulWide64(a_v, b_v) if features.bmi2 => (
                MOp::Mulx,
                vec![
                    Operand::reg_def(d),
                    Operand::reg_def(rv(inst.dst2.unwrap())),
                    Operand::reg_fixed_use(rv(a_v), RDX),
                    Operand::reg_use(rv(b_v)),
                ],
            ),
            Op::MulWide64(a_v, b_v) => {
                let d2 = rv(inst.dst2.expect("MulWide64 missing dst2"));
                (
                    MOp::MulWide64,
                    vec![
                        Operand::reg_fixed_def(d, RAX),
                        Operand::reg_fixed_def(d2, RDX),
                        Operand::reg_fixed_use(rv(a_v), RAX),
                        Operand::reg_use(rv(b_v)),
                    ],
                )
            }
            Op::VArg { reg_idx } => (
                MOp::VArg,
                vec![Operand::reg_fixed_def(rvv(inst.dst), VEC_ARG_PREGS[reg_idx])],
            ),
            Op::VConst(val) => (
                MOp::VConst { bits, val },
                vec![Operand::reg_def(rvv(inst.dst))],
            ),
            Op::VAdd32(a, b) => (
                MOp::VAdd32 { bits },
                vec![
                    vector_bin_def(inst.dst),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::VSub32(a, b) => (
                MOp::VSub32 { bits },
                vec![
                    vector_bin_def(inst.dst),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::VXor(a, b) => (
                MOp::VXor { bits },
                vec![
                    vector_bin_def(inst.dst),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::VAnd(a, b) => (
                MOp::VAnd { bits },
                vec![
                    vector_bin_def(inst.dst),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::VAndNot(a, b) => (
                MOp::VAndNot { bits },
                vec![
                    vector_bin_def(inst.dst),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::VOr(a, b) => (
                MOp::VOr { bits },
                vec![
                    vector_bin_def(inst.dst),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::Count { op, bits, src } => (
                MOp::Count { op, bits }, vec![Operand::reg_def(d), Operand::reg_use(rv(src))],
            ),
            Op::Bextr { src, control } => (
                MOp::Bextr { bits }, vec![Operand::reg_def(d), Operand::reg_use(rv(src)), Operand::reg_use(rv(control))],
            ),
            Op::LaneShift { op, src, count } => {
                let temps = lanes::temporaries(op, bits, features);
                let dst = rvv(inst.dst);
                let mut operands = vec![
                    if temps == 0 { Operand::reg_def(dst) } else { Operand::reg_def_at_start(dst) },
                    Operand::reg_use(rvv(src)), Operand::reg_use(rvv(count)),
                ];
                for _ in 0..temps {
                    operands.push(Operand::reg_def_at_start(RVReg::new(next_vreg, RegClass::Vector)));
                    next_vreg += 1;
                }
                (MOp::LaneShift { op, bits }, operands)
            }
            Op::VShl32 { lhs, imm } => (
                MOp::VShl32 { bits, imm },
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(lhs))],
            ),
            Op::VShr32 { lhs, imm } => (
                MOp::VShr32 { bits, imm },
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(lhs))],
            ),
            Op::VRol32 { lhs, imm } => (
                MOp::VRol32 { bits, imm },
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(lhs))],
            ),
            Op::VPshufb { lhs, mask } => (
                MOp::VPshufb { bits },
                vec![
                    Operand::reg_def(rvv(inst.dst)),
                    Operand::reg_use(rvv(lhs)),
                    Operand::reg_use(rvv(mask)),
                ],
            ),
            Op::VTernlog32 { a, b, c, imm } => (
                MOp::VTernlog32 { bits, imm },
                vec![
                    Operand::reg_reuse_def(rvv(inst.dst), 1),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                    Operand::reg_use(rvv(c)),
                ],
            ),
            Op::VCmpEq32(a, b) => (
                MOp::VCmpEq32,
                vec![
                    Operand::reg_def(rvv(inst.dst)),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                ],
            ),
            Op::VBroadcast32(a) => (
                MOp::VBroadcast32,
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rv(a))],
            ),
            Op::VAesEnc(a, b) => (
                MOp::VAesEnc,
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(a)), Operand::reg_use(rvv(b))],
            ),
            Op::VAesEncLast(a, b) => (
                MOp::VAesEncLast,
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(a)), Operand::reg_use(rvv(b))],
            ),
            Op::VAesDec(a, b) => (
                MOp::VAesDec,
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(a)), Operand::reg_use(rvv(b))],
            ),
            Op::VAesDecLast(a, b) => (
                MOp::VAesDecLast,
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(a)), Operand::reg_use(rvv(b))],
            ),
            Op::VAesImc(a) => (
                MOp::VAesImc,
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(a))],
            ),
            Op::VAesKeygenAssist { src, imm } => (
                MOp::VAesKeygenAssist { imm },
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(src))],
            ),
            Op::VPclmulqdq { lhs, rhs, imm } => (
                MOp::VPclmulqdq { imm },
                vec![Operand::reg_def(rvv(inst.dst)), Operand::reg_use(rvv(lhs)), Operand::reg_use(rvv(rhs))],
            ),
            Op::VSha256Rnds2 { a, b, k } => (
                MOp::VSha256Rnds2,
                vec![
                    Operand::reg_reuse_def(rvv(inst.dst), 1),
                    Operand::reg_use(rvv(a)),
                    Operand::reg_use(rvv(b)),
                    Operand::reg_fixed_use(rvv(k), XMM0),
                ],
            ),
            Op::VSha256Msg1(a, b) => (
                MOp::VSha256Msg1,
                vec![Operand::reg_reuse_def(rvv(inst.dst), 1), Operand::reg_use(rvv(a)), Operand::reg_use(rvv(b))],
            ),
            Op::VSha256Msg2(a, b) => (
                MOp::VSha256Msg2,
                vec![Operand::reg_reuse_def(rvv(inst.dst), 1), Operand::reg_use(rvv(a)), Operand::reg_use(rvv(b))],
            ),
            Op::VExtract64 { src, lane } => (
                MOp::VExtract64 { lane },
                vec![Operand::reg_def(d), Operand::reg_use(rvv(src))],
            ),
            Op::VLoad { base, offset } => {
                let mut operands = vec![Operand::reg_def(rvv(inst.dst))];
                let scale = address(base, &mut operands);
                (MOp::VLoad { bits, offset, scale }, operands)
            }
            Op::VStore { base, offset, val } => {
                let mut operands = Vec::new();
                let scale = address(base, &mut operands);
                operands.insert(1, Operand::reg_use(rvv(val)));
                (MOp::VStore { bits, offset, scale }, operands)
            }
            Op::Add(a, b) => {
                if let Some(imm) = imm32_of(b) {
                    if is_last_use(a, inst_idx) || imm == 0 {
                        (
                            MOp::BinImm { alu: BinAlu::Add, bits, imm },
                            vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(a))],
                        )
                    } else {
                        (
                            MOp::LeaImm { bits, imm },
                            vec![Operand::reg_def(d), Operand::reg_use(rv(a))],
                        )
                    }
                } else if let Some(imm) = imm32_of(a) {
                    if is_last_use(b, inst_idx) || imm == 0 {
                        (
                            MOp::BinImm { alu: BinAlu::Add, bits, imm },
                            vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(b))],
                        )
                    } else {
                        (
                            MOp::LeaImm { bits, imm },
                            vec![Operand::reg_def(d), Operand::reg_use(rv(b))],
                        )
                    }
                } else if is_last_use(a, inst_idx) {
                    (
                        MOp::Bin { alu: BinAlu::Add, bits },
                        vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(a)), Operand::reg_use(rv(b))],
                    )
                } else if is_last_use(b, inst_idx) {
                    (
                        MOp::Bin { alu: BinAlu::Add, bits },
                        vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(b)), Operand::reg_use(rv(a))],
                    )
                } else {
                    (
                        MOp::LeaAdd { bits },
                        vec![Operand::reg_def(d), Operand::reg_use(rv(a)), Operand::reg_use(rv(b))],
                    )
                }
            }
            Op::Sub(a, b) => legal_bin(BinAlu::Sub, bits, d, a, b, &imm32_of, false, false),
            Op::Mul(a, b) => (
                MOp::Bin { alu: BinAlu::Mul, bits },
                vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(a)), Operand::reg_use(rv(b))],
            ),
            Op::And(a, b) => {
                let swap = !is_last_use(a, inst_idx) && is_last_use(b, inst_idx);
                legal_bin(BinAlu::And, bits, d, a, b, &imm32_of, true, swap)
            }
            Op::Or(a, b) => {
                let swap = !is_last_use(a, inst_idx) && is_last_use(b, inst_idx);
                legal_bin(BinAlu::Or, bits, d, a, b, &imm32_of, true, swap)
            }
            Op::Xor(a, b) => {
                let swap = !is_last_use(a, inst_idx) && is_last_use(b, inst_idx);
                legal_bin(BinAlu::Xor, bits, d, a, b, &imm32_of, true, swap)
            }
            Op::Shl { lhs, rhs, bits } | Op::Shr { lhs, rhs, bits, .. } => {
                let kind = match inst.op {
                    Op::Shl { .. } => ShiftKind::Shl,
                    Op::Shr { signed: true, .. } => ShiftKind::Sar,
                    _ => ShiftKind::Shr,
                };
                if let Some(imm) = imm8_of(rhs, bits) {
                    (
                        MOp::ShiftImm { kind, bits, imm },
                        vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(lhs))],
                    )
                } else if features.bmi2 {
                    let rhs = folded_shift_count[inst_idx].unwrap_or(rhs);
                    (
                        MOp::ShiftX { kind, bits },
                        vec![Operand::reg_def(d), Operand::reg_use(rv(lhs)), Operand::reg_use(rv(rhs))],
                    )
                } else {
                    let rhs = folded_shift_count[inst_idx].unwrap_or(rhs);
                    (
                        MOp::VariableShift { kind, bits },
                        vec![Operand::reg_def_at_start(d), Operand::reg_use(rv(lhs)), Operand::reg_use(rv(rhs))],
                    )
                }
            }
            Op::Rol { lhs, rhs, bits } | Op::Ror { lhs, rhs, bits } => {
                let kind = if matches!(inst.op, Op::Rol { .. }) {
                    ShiftKind::Rol
                } else {
                    ShiftKind::Ror
                };
                if let Some(imm) = imm8_of(rhs, bits)
                    && features.bmi2
                    && matches!(bits, 32 | 64)
                    && total_uses[lhs.0 as usize] > 1
                {
                    let imm = if matches!(kind, ShiftKind::Rol) {
                        imm.wrapping_neg() & (bits as u8 - 1)
                    } else {
                        imm
                    };
                    (MOp::Rorx { bits, imm }, vec![Operand::reg_def(d), Operand::reg_use(rv(lhs))])
                } else if let Some(imm) = imm8_of(rhs, bits) {
                    (
                        MOp::ShiftImm { kind, bits, imm },
                        vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(lhs))],
                    )
                } else {
                    (
                        MOp::VariableShift { kind, bits },
                        vec![Operand::reg_def_at_start(d), Operand::reg_use(rv(lhs)), Operand::reg_use(rv(rhs))],
                    )
                }
            }
            Op::Cmp { cond, signed, .. } => {
                let (cmp_bits, l, r, imm_opt) = cmp_resolved[inst_idx].unwrap();
                if let Some(imm) = imm_opt {
                    (
                        MOp::CmpImm { cond, signed, imm, cmp_bits },
                        vec![Operand::reg_def(d), Operand::reg_use(rv(l))],
                    )
                } else {
                    (
                        MOp::Cmp { cond, signed, cmp_bits },
                        vec![Operand::reg_def(d), Operand::reg_use(rv(l)), Operand::reg_use(rv(r))],
                    )
                }
            }
            Op::Select { cond, true_val, false_val, bits } => {
                if let Some((c, signed, _, _)) = folded_select_cmp[inst_idx] {
                    let (cmp_bits, l, r, imm_opt) = cmp_resolved[inst_idx].unwrap();
                    if let Some(imm) = imm_opt {
                        (
                            MOp::SelectCmpImm { cond: c, signed, imm, bits, cmp_bits },
                            vec![
                                Operand::reg_reuse_def(d, 1),
                                Operand::reg_use(rv(false_val)),
                                Operand::reg_use(rv(true_val)),
                                Operand::reg_use(rv(l)),
                            ],
                        )
                    } else {
                        (
                            MOp::SelectCmp { cond: c, signed, bits, cmp_bits },
                            vec![
                                Operand::reg_reuse_def(d, 1),
                                Operand::reg_use(rv(false_val)),
                                Operand::reg_use(rv(true_val)),
                                Operand::reg_use(rv(l)),
                                Operand::reg_use(rv(r)),
                            ],
                        )
                    }
                } else if let Some(bool_src) = folded_select_bool8[inst_idx] {
                    (
                        MOp::Select { bits, is_bool8: true },
                        vec![
                            Operand::reg_reuse_def(d, 1),
                            Operand::reg_use(rv(false_val)),
                            Operand::reg_use(rv(true_val)),
                            Operand::reg_use(rv(bool_src)),
                        ],
                    )
                } else {
                    (
                        MOp::Select { bits, is_bool8: false },
                        vec![
                            Operand::reg_reuse_def(d, 1),
                            Operand::reg_use(rv(false_val)),
                            Operand::reg_use(rv(true_val)),
                            Operand::reg_use(rv(cond)),
                        ],
                    )
                }
            }
                }
            };
            binsts.push(MInst { op, operands });
        }

        let mut succs = Vec::new();
        let mut succ_args = Vec::new();
        match &bb.term {
            Terminator::Return { ret, ret2 } => {
                let mut ret_operands = Vec::new();
                let ret_is_vec = ret.is_some_and(|v| is_vec[v.0 as usize]);
                if let Some(v) = *ret {
                    if is_vec[v.0 as usize] {
                        ret_operands.push(Operand::reg_fixed_use(rvv(v), XMM0));
                    } else {
                        ret_operands.push(Operand::reg_fixed_use(rv(v), RAX));
                    }
                }
                if let Some(v2) = *ret2 {
                    ret_operands.push(Operand::reg_fixed_use(rv(v2), RDX));
                }
                binsts.push(MInst {
                    op: MOp::Ret { max_vec_bits, ret_is_vec },
                    operands: ret_operands,
                });
            }
            Terminator::Goto { target, args } => {
                let t = target.0 as usize;
                succs.push(Block::new(t));
                preds[t].push(Block::new(bi));
                succ_args.push(args.iter().copied().map(to_rv).collect());
                binsts.push(MInst { op: MOp::Jump { target: t }, operands: Vec::new() });
            }
            Terminator::Branch { cond, then_bb, then_args, else_bb, else_args } => {
                let t = then_bb.0 as usize;
                let e = else_bb.0 as usize;
                succs.push(Block::new(t));
                succs.push(Block::new(e));
                preds[t].push(Block::new(bi));
                preds[e].push(Block::new(bi));
                succ_args.push(then_args.iter().copied().map(to_rv).collect());
                succ_args.push(else_args.iter().copied().map(to_rv).collect());
                let (op, operands) = if let Some((c, signed, cmp_bits, lhs, rhs, imm_opt)) = branch_cmp_resolved.take() {
                    if let Some(imm) = imm_opt {
                        (
                            MOp::CondJumpCmpImm { cond: c, signed, imm, cmp_bits, then_bb: t, else_bb: e },
                            vec![Operand::reg_use(rv(lhs))],
                        )
                    } else {
                        (
                            MOp::CondJumpCmp { cond: c, signed, cmp_bits, then_bb: t, else_bb: e },
                            vec![Operand::reg_use(rv(lhs)), Operand::reg_use(rv(rhs))],
                        )
                    }
                } else if let Some(bool_src) = branch_bool8 {
                    (
                        MOp::CondJump { then_bb: t, else_bb: e, is_bool8: true },
                        vec![Operand::reg_use(rv(bool_src))],
                    )
                } else {
                    (
                        MOp::CondJump { then_bb: t, else_bb: e, is_bool8: false },
                        vec![Operand::reg_use(rv(*cond))],
                    )
                };
                binsts.push(MInst { op, operands });
            }
        }
        per_block_insts.push(binsts);
        blocks.push(MBlock {
            insns: 0..0,
            succs,
            preds: Vec::new(),
            params: bb.params.iter().map(|&(v, _)| to_rv(v)).collect(),
            succ_args,
        });
    }

    // Drop MovImm instructions whose destination was only used as an immediate.
    let mut reg_used = vec![false; next_vreg];
    for binsts in &per_block_insts {
        for minst in binsts {
            for op in &minst.operands {
                if op.kind() == regalloc2::OperandKind::Use {
                    reg_used[op.vreg().vreg()] = true;
                }
            }
        }
    }
    for blk in &blocks {
        for args in &blk.succ_args {
            for &rv in args {
                reg_used[rv.vreg()] = true;
            }
        }
    }

    let mut insts = Vec::new();
    for (bi, mut binsts) in per_block_insts.into_iter().enumerate() {
        binsts.retain(|minst| match minst.op {
            MOp::MovImm(_) => reg_used[minst.operands[0].vreg().vreg()],
            _ => true,
        });
        let start = insts.len();
        insts.extend(binsts);
        let end = insts.len();
        blocks[bi].insns = start..end;
        blocks[bi].preds = std::mem::take(&mut preds[bi]);
    }

    MFunc { insts, blocks, calls, max_call_stack, num_vregs: next_vreg, max_vec_bits }
}

fn legal_bin(
    alu: BinAlu,
    bits: u32,
    d: RVReg,
    a: VReg,
    b: VReg,
    imm32_of: &dyn Fn(VReg) -> Option<i32>,
    commutative: bool,
    swap_tied: bool,
) -> (MOp, Vec<Operand>) {
    if let Some(imm) = imm32_of(b) {
        return (
            MOp::BinImm { alu, bits, imm },
            vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(a))],
        );
    }
    if commutative && let Some(imm) = imm32_of(a) {
        return (
            MOp::BinImm { alu, bits, imm },
            vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(b))],
        );
    }
    let (lhs, rhs) = if commutative && swap_tied { (b, a) } else { (a, b) };
    (
        MOp::Bin { alu, bits },
        vec![Operand::reg_reuse_def(d, 1), Operand::reg_use(rv(lhs)), Operand::reg_use(rv(rhs))],
    )
}

pub fn allocate_and_emit(func: &FuncIr, features: TargetFeatures) -> Result<EmittedCode> {
    let scheduled = schedule_func(func, features)?;
    let mfunc = legalize(&scheduled, features);
    let max_vec_bits = mfunc.max_vec_bits;
    let narrow = |k: IntKind| k.is_vec && k.bits < 512;
    let all_zmm = || scheduled.blocks.iter().all(|bb| {
        !bb.params.iter().any(|p| narrow(p.1)) && !bb.insts.iter().any(|i| narrow(i.kind))
    });
    let env = machine_env(max_vec_bits == 512 && (features.avx512vl || all_zmm()));
    let out = regalloc2::run(&mfunc, &env, &RegallocOptions::default())?;

    let mut used_callee_saved = Vec::new();
    for &p in &CALLEE_SAVED {
        let used = (0..mfunc.num_insts()).any(|i| {
            out.inst_allocs(RInst::new(i))
                .iter()
                .any(|a| a.as_reg() == Some(p))
        }) || out.edits.iter().any(|(_, e)| match *e {
            Edit::Move { from, to } => from.as_reg() == Some(p) || to.as_reg() == Some(p),
        });
        if used {
            used_callee_saved.push(p);
        }
    }

    let has_calls = !mfunc.calls.is_empty();
    const CALLER_SAVED_GP: [PReg; 9] = [RAX, RCX, RDX, RSI, RDI, R8, R9, R10, R11];
    let is_preg_used = |p: PReg| -> bool {
        (0..mfunc.num_insts()).any(|i| {
            out.inst_allocs(RInst::new(i))
                .iter()
                .any(|a| a.as_reg() == Some(p))
        }) || out.edits.iter().any(|(_, e)| match *e {
            Edit::Move { from, to } => from.as_reg() == Some(p) || to.as_reg() == Some(p),
        })
    };
    let mut used_caller_gp: Vec<PReg> = CALLER_SAVED_GP
        .into_iter()
        .filter(|&p| has_calls || is_preg_used(p))
        .collect();
    let mut used_vec_regs: Vec<PReg> = Vec::new();
    let vec_limit = if max_vec_bits == 512 { 32 } else { 16 };
    let vector_scratch = mfunc.insts.iter().any(|inst| {
        matches!(inst.op, MOp::VRol32 { bits: 128 | 256, .. })
    });
    for idx in 0..vec_limit {
        let p = PReg::new(14 + idx, RegClass::Vector);
        if has_calls || is_preg_used(p) || (p == XMM15 && vector_scratch) {
            used_vec_regs.push(p);
        }
    }
    let cs_bytes = (used_callee_saved.len() as i32) * 8;
    let spill_bytes = (out.num_spillslots as i32) * 8;
    let raw_alloc = mfunc.max_call_stack + spill_bytes;
    let (spill_base, stack_alloc) = if has_calls {
        let total = (8 + cs_bytes + raw_alloc + 15) & !15;
        (mfunc.max_call_stack, total - 8 - cs_bytes)
    } else if raw_alloc <= 128 {
        // Leaf functions can use the 128-byte x86-64 SysV red zone below RSP.
        (-raw_alloc, 0)
    } else {
        (0, raw_alloc)
    };
    let scratch = mfunc.insts.iter().any(|inst| matches!(inst.op, MOp::VariableShift { .. }));
    if (scratch || spill_bytes > 0 || mfunc.max_call_stack > 0) && !used_caller_gp.contains(&R11) {
        used_caller_gp.push(R11);
    }

    let mut a = CodeAssembler::new(64)?;
    let mut pending_relocs: Vec<(usize, String)> = Vec::new();
    let mut pending_constants = Vec::new();
    let mut indexed_accesses = Vec::new();
    let mut scrub_indices = Vec::new();
    for &p in &used_callee_saved {
        a.push(reg64(p))?;
    }
    if stack_alloc > 0 {
        a.sub(rsp, stack_alloc)?;
    }

    let mut edit_idx = 0;
    let edits = &out.edits;
    let emit_edits_at = |a: &mut CodeAssembler, edit_idx: &mut usize, pos: ProgPoint| -> Result<()> {
        while *edit_idx < edits.len() && edits[*edit_idx].0 == pos {
            let (_, Edit::Move { from, to }) = edits[*edit_idx];
            emit_move(a, from, to, spill_base, max_vec_bits, features.avx)?;
            *edit_idx += 1;
        }
        Ok(())
    };

    let mut labels: Vec<CodeLabel> = (0..mfunc.blocks.len()).map(|_| a.create_label()).collect();
    let mut label_position = None;
    let mut cf_live_vreg: Option<VReg>;
    for (bi, blk) in mfunc.blocks.iter().enumerate() {
        cf_live_vreg = None;
        if bi > 0 {
            if label_position == Some(a.instructions().len()) {
                a.zero_bytes()?;
            }
            a.set_label(&mut labels[bi])?;
            label_position = Some(a.instructions().len());
        }
        for i in blk.insns.clone() {
            let rinst = RInst::new(i);
            let allocs = out.inst_allocs(rinst);
            let op = &mfunc.insts[i].op;

            // Fuse a trailing reg-to-reg `mov dst, src1` immediately before `add dst, src2`
            // (or `add dst, imm`) into a single 3-address `lea dst, [src1 + ...]`.
            let fused_lea_src: Option<PReg> = match *op {
                MOp::Bin { alu: BinAlu::Add, bits: 32 | 64 } => {
                    let dst = allocs[0].as_reg().unwrap();
                    let rhs = allocs[2].as_reg().unwrap();
                    let pos = ProgPoint::before(rinst);
                    let mut end = edit_idx;
                    while end < edits.len() && edits[end].0 == pos {
                        end += 1;
                    }
                    if end > edit_idx
                        && let Edit::Move { from, to } = edits[end - 1].1
                        && let (Some(fp), Some(tp)) = (from.as_reg(), to.as_reg())
                        && from.as_reg().is_some_and(|r| r.class() == RegClass::Int)
                        && tp == dst
                        && dst != rhs
                    {
                        while edit_idx < end - 1 {
                            let (_, Edit::Move { from, to }) = edits[edit_idx];
                            emit_move(&mut a, from, to, spill_base, max_vec_bits, features.avx)?;
                            edit_idx += 1;
                        }
                        edit_idx += 1; // skip the fused move
                        Some(fp)
                    } else {
                        emit_edits_at(&mut a, &mut edit_idx, pos)?;
                        None
                    }
                }
                _ => {
                    emit_edits_at(&mut a, &mut edit_idx, ProgPoint::before(rinst))?;
                    None
                }
            };

            if let (Some(src1), MOp::Bin { alu: BinAlu::Add, bits }) = (fused_lea_src, op) {
                let d = allocs[0].as_reg().unwrap();
                let rhs = allocs[2].as_reg().unwrap();
                if *bits == 32 {
                    a.lea(reg32(d), reg64(src1) + reg64(rhs))?;
                } else {
                    a.lea(reg64(d), reg64(src1) + reg64(rhs))?;
                }
                continue;
            }

            if !matches!(op, MOp::Adc64 { .. } | MOp::Sbb64 { .. }) {
                cf_live_vreg = None;
            }
            match *op {
            MOp::Arg => {}
            MOp::StackArg { offset, kind } => {
                let d = allocs[0].as_reg().unwrap();
                let disp = 8 + cs_bytes + stack_alloc + offset;
                if kind.is_vec {
                    let evex = is_evex(d);
                    match kind.bits {
                        512 => a.vmovdqu32(zmm(d), zmmword_ptr(rsp + disp))?,
                        256 if evex => a.vmovdqu32(ymm(d), ymmword_ptr(rsp + disp))?,
                        256 => a.vmovdqu(ymm(d), ymmword_ptr(rsp + disp))?,
                        _ if evex => a.vmovdqu32(xmm(d), xmmword_ptr(rsp + disp))?,
                        _ if !features.avx => a.movdqu(xmm(d), xmmword_ptr(rsp + disp))?,
                        _ => a.vmovdqu(xmm(d), xmmword_ptr(rsp + disp))?,
                    }
                } else {
                    emit_load(&mut a, d, rsp + disp, kind)?;
                }
            }
            MOp::MovImm(imm) => {
                let dst_p = allocs[0].as_reg().unwrap();
                if imm == 0 {
                    let d32 = reg32(dst_p);
                    a.xor(d32, d32)?;
                } else {
                    a.mov(reg64(dst_p), imm)?;
                }
            }
            MOp::Copy => {
                let dst = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                if dst != src {
                    if dst.class() == RegClass::Vector {
                        let evex = is_evex(dst) || is_evex(src);
                        match max_vec_bits {
                            512 => a.vmovdqa32(zmm(dst), zmm(src))?,
                            256 if evex => a.vmovdqa32(ymm(dst), ymm(src))?,
                            256 => a.vmovdqa(ymm(dst), ymm(src))?,
                            _ if evex => a.vmovdqa32(xmm(dst), xmm(src))?,
                            _ if !features.avx => a.movdqa(xmm(dst), xmm(src))?,
                            _ => a.vmovdqa(xmm(dst), xmm(src))?,
                        }
                    } else {
                        a.mov(reg64(dst), reg64(src))?;
                    }
                }
            }
            MOp::Norm(k) => {
                let dst = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                emit_norm(&mut a, dst, src, k)?;
            }
            MOp::Neg { bits } => {
                let dst = allocs[0].as_reg().unwrap();
                if bits == 32 {
                    a.neg(reg32(dst))?;
                } else {
                    a.neg(reg64(dst))?;
                }
            }
            MOp::Not { is_bool, bits } => {
                let dst = allocs[0].as_reg().unwrap();
                if is_bool {
                    a.xor(reg64(dst), 1)?;
                } else if bits == 32 {
                    a.not(reg32(dst))?;
                } else {
                    a.not(reg64(dst))?;
                }
            }
            MOp::Bswap { bits } => {
                let dst = allocs[0].as_reg().unwrap();
                if bits == 16 {
                    a.rol(reg16(dst), 8)?;
                } else if bits == 32 {
                    a.bswap(reg32(dst))?;
                } else {
                    a.bswap(reg64(dst))?;
                }
            }
            MOp::LeaScale { bits, scale } => {
                let dst = allocs[0].as_reg().unwrap();
                let base = reg64(allocs[1].as_reg().unwrap());
                let mem = base + base * (scale as i32);
                if bits == 32 {
                    a.lea(reg32(dst), ptr(mem))?;
                } else {
                    a.lea(reg64(dst), ptr(mem))?;
                }
            }
            MOp::LeaAdd { bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let base = reg64(allocs[1].as_reg().unwrap());
                let index = reg64(allocs[2].as_reg().unwrap());
                let mem = base + index;
                if bits == 32 {
                    a.lea(reg32(dst), ptr(mem))?;
                } else {
                    a.lea(reg64(dst), ptr(mem))?;
                }
            }
            MOp::LeaImm { bits, imm } => {
                let dst = allocs[0].as_reg().unwrap();
                let base = reg64(allocs[1].as_reg().unwrap());
                let mem = base + imm;
                if bits == 32 {
                    a.lea(reg32(dst), ptr(mem))?;
                } else {
                    a.lea(reg64(dst), ptr(mem))?;
                }
            }
            MOp::IndexedAddr { scale } => {
                let dst = reg64(allocs[0].as_reg().unwrap());
                a.lea(dst, memory_operand(allocs, 1, 2, 0, Some(scale)))?;
            }
            MOp::Load { offset, scale, kind } => {
                let dst = allocs[0].as_reg().unwrap();
                emit_load(&mut a, dst, memory_operand(allocs, 1, 2, offset, scale), kind)?;
            }
            MOp::Store { offset, scale, kind } => {
                let val = allocs[1].as_reg().unwrap();
                emit_store(&mut a, memory_operand(allocs, 0, 2, offset, scale), val, kind)?;
            }
            MOp::Add128 => {
                let d_lo = allocs[0].as_reg().unwrap();
                let d_hi = allocs[1].as_reg().unwrap();
                let lo2 = allocs[4].as_reg().unwrap();
                let hi2 = allocs[5].as_reg().unwrap();
                if d_lo == hi2 {
                    let scratch = reg64(R11);
                    a.mov(scratch, reg64(hi2))?;
                    a.add(reg64(d_lo), reg64(lo2))?;
                    a.adc(reg64(d_hi), scratch)?;
                } else {
                    a.add(reg64(d_lo), reg64(lo2))?;
                    a.adc(reg64(d_hi), reg64(hi2))?;
                }
            }
            MOp::Sub128 => {
                let d_lo = allocs[0].as_reg().unwrap();
                let d_hi = allocs[1].as_reg().unwrap();
                let lo2 = allocs[4].as_reg().unwrap();
                let hi2 = allocs[5].as_reg().unwrap();
                if d_lo == hi2 {
                    let scratch = reg64(R11);
                    a.mov(scratch, reg64(hi2))?;
                    a.sub(reg64(d_lo), reg64(lo2))?;
                    a.sbb(reg64(d_hi), scratch)?;
                } else {
                    a.sub(reg64(d_lo), reg64(lo2))?;
                    a.sbb(reg64(d_hi), reg64(hi2))?;
                }
            }
            MOp::MulWide64 => {
                let rhs = reg64(allocs[3].as_reg().unwrap());
                a.mul(rhs)?;
            }
            MOp::Mulx => {
                let lo = reg64(allocs[0].as_reg().unwrap());
                let hi = reg64(allocs[1].as_reg().unwrap());
                let rhs = reg64(allocs[3].as_reg().unwrap());
                a.mulx(hi, lo, rhs)?;
            }
            MOp::Adc64 { carry_vreg, dst2_vreg } => {
                let d = reg64(allocs[0].as_reg().unwrap());
                let d2 = allocs[1].as_reg().unwrap();
                let rhs = reg64(allocs[3].as_reg().unwrap());
                match carry_vreg {
                    None => {
                        a.add(d, rhs)?;
                    }
                    Some(cv) => {
                        if cf_live_vreg != Some(cv) {
                            let carry = reg64(allocs[4].as_reg().unwrap());
                            a.bt(carry, 0)?;
                        }
                        a.adc(d, rhs)?;
                    }
                }
                a.setb(reg8(d2))?;
                a.movzx(reg32(d2), reg8(d2))?;
                cf_live_vreg = Some(dst2_vreg);
            }
            MOp::Sbb64 { borrow_vreg, dst2_vreg } => {
                let d = reg64(allocs[0].as_reg().unwrap());
                let d2 = allocs[1].as_reg().unwrap();
                let rhs = reg64(allocs[3].as_reg().unwrap());
                match borrow_vreg {
                    None => {
                        a.sub(d, rhs)?;
                    }
                    Some(bv) => {
                        if cf_live_vreg != Some(bv) {
                            let borrow = reg64(allocs[4].as_reg().unwrap());
                            a.bt(borrow, 0)?;
                        }
                        a.sbb(d, rhs)?;
                    }
                }
                a.setb(reg8(d2))?;
                a.movzx(reg32(d2), reg8(d2))?;
                cf_live_vreg = Some(dst2_vreg);
            }
            MOp::CarryingMul64 { adx: true } => {
                let lo = reg64(allocs[0].as_reg().unwrap());
                let hi = reg64(allocs[1].as_reg().unwrap());
                let rhs = reg64(allocs[3].as_reg().unwrap());
                let carry = reg64(allocs[4].as_reg().unwrap());
                let add = reg64(allocs[5].as_reg().unwrap());
                a.mulx(hi, lo, rhs)?;
                a.xor(reg32(R11), reg32(R11))?;
                a.adcx(lo, carry)?;
                a.adox(lo, add)?;
                a.adcx(hi, reg64(R11))?;
                a.adox(hi, reg64(R11))?;
            }
            MOp::CarryingMul64 { adx: false } => {
                let lo = reg64(allocs[0].as_reg().unwrap());
                let hi = reg64(allocs[1].as_reg().unwrap());
                let rhs = reg64(allocs[3].as_reg().unwrap());
                let carry = reg64(allocs[4].as_reg().unwrap());
                let add = reg64(allocs[5].as_reg().unwrap());
                a.mul(rhs)?;
                a.add(lo, carry)?;
                a.adc(hi, 0)?;
                a.add(lo, add)?;
                a.adc(hi, 0)?;
            }
            MOp::LaneShift { op, bits } => lanes::emit(&mut a, allocs, op, bits, features)?,
            MOp::Count { op, bits } => {
                use ir::Count::*;
                let d = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                match (op, bits) {
                    (Ones, 32) => a.popcnt(reg32(d), reg32(src))?,
                    (Ones, _) => a.popcnt(reg64(d), reg64(src))?,
                    (Leading, 32) => a.lzcnt(reg32(d), reg32(src))?,
                    (Leading, _) => a.lzcnt(reg64(d), reg64(src))?,
                    (Trailing, 32) => a.tzcnt(reg32(d), reg32(src))?,
                    (Trailing, _) => a.tzcnt(reg64(d), reg64(src))?,
                }
            }
            MOp::Bextr { bits } => {
                let d = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                let control = allocs[2].as_reg().unwrap();
                if bits == 32 {
                    a.bextr(reg32(d), reg32(src), reg32(control))?;
                } else {
                    a.bextr(reg64(d), reg64(src), reg64(control))?;
                }
            }
            MOp::LowBit { op, bits } => {
                let d = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                match (op, bits) {
                    (LowBit::Isolate, 32) => a.blsi(reg32(d), reg32(src))?,
                    (LowBit::Isolate, _) => a.blsi(reg64(d), reg64(src))?,
                    (LowBit::Mask, 32) => a.blsmsk(reg32(d), reg32(src))?,
                    (LowBit::Mask, _) => a.blsmsk(reg64(d), reg64(src))?,
                    (LowBit::Reset, 32) => a.blsr(reg32(d), reg32(src))?,
                    (LowBit::Reset, _) => a.blsr(reg64(d), reg64(src))?,
                }
            }
            MOp::Andn { bits } => {
                let d = allocs[0].as_reg().unwrap();
                let lhs = allocs[1].as_reg().unwrap();
                let rhs = allocs[2].as_reg().unwrap();
                if bits == 32 {
                    a.andn(reg32(d), reg32(lhs), reg32(rhs))?;
                } else {
                    a.andn(reg64(d), reg64(lhs), reg64(rhs))?;
                }
            }
            MOp::AndnMem { bits, offset } => {
                let d = allocs[0].as_reg().unwrap();
                let lhs = allocs[1].as_reg().unwrap();
                let base = reg64(allocs[2].as_reg().unwrap());
                if bits == 32 {
                    a.andn(reg32(d), reg32(lhs), dword_ptr(base + offset))?;
                } else {
                    a.andn(reg64(d), reg64(lhs), qword_ptr(base + offset))?;
                }
            }
            MOp::UnsignedLtMask { imm } => {
                let dst = reg64(allocs[0].as_reg().unwrap());
                let lhs = reg64(allocs[1].as_reg().unwrap());
                if let Some(imm) = imm {
                    a.cmp(lhs, imm)?;
                } else {
                    a.cmp(lhs, reg64(allocs[2].as_reg().unwrap()))?;
                }
                a.sbb(dst, dst)?;
            }
            MOp::Rorx { bits, imm } => {
                let d = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                if bits == 32 {
                    a.rorx(reg32(d), reg32(src), u32::from(imm))?;
                } else {
                    a.rorx(reg64(d), reg64(src), u32::from(imm))?;
                }
            }
            MOp::RorxMem { bits, imm, offset } => {
                let d = allocs[0].as_reg().unwrap();
                let base = reg64(allocs[1].as_reg().unwrap());
                if bits == 32 {
                    a.rorx(reg32(d), dword_ptr(base + offset), u32::from(imm))?;
                } else {
                    a.rorx(reg64(d), qword_ptr(base + offset), u32::from(imm))?;
                }
            }
            MOp::VArg => {}
            MOp::VConst { bits, val } => {
                let dst = allocs[0].as_reg().unwrap();
                if val == [0, 0] {
                    if is_evex(dst) {
                        if features.avx512vl {
                            a.vpxord(xmm(dst), xmm(dst), xmm(dst))?;
                        } else {
                            a.vpxord(zmm(dst), zmm(dst), zmm(dst))?;
                        }
                    } else if !features.avx {
                        a.pxor(xmm(dst), xmm(dst))?;
                    } else {
                        a.vpxor(xmm(dst), xmm(dst), xmm(dst))?;
                    }
                } else {
                    let repeated = u64::from(val[0] as u32) * 0x1_0000_0001;
                    let broadcast = bits == 512 && val == [repeated; 2];
                    match bits {
                        512 if broadcast => a.vpbroadcastd(zmm(dst), dword_ptr(Register::RIP))?,
                        512 => a.vmovdqa32(zmm(dst), zmmword_ptr(Register::RIP))?,
                        256 if is_evex(dst) => a.vmovdqa32(ymm(dst), ymmword_ptr(Register::RIP))?,
                        256 => a.vmovdqa(ymm(dst), ymmword_ptr(Register::RIP))?,
                        _ if is_evex(dst) => a.vmovdqa32(xmm(dst), xmmword_ptr(Register::RIP))?,
                        _ if !features.avx => a.movdqa(xmm(dst), xmmword_ptr(Register::RIP))?,
                        _ => a.vmovdqa(xmm(dst), xmmword_ptr(Register::RIP))?,
                    }
                    let pool_bits = if broadcast { 32 } else { bits };
                    pending_constants.push((
                        a.instructions().len() - 1,
                        VectorConstant { bits: pool_bits, lanes: val },
                    ));
                }
            }
            MOp::VAdd32 { bits } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                match bits {
                    512 => a.vpaddd(zmm(d), zmm(l), zmm(r))?,
                    256 => a.vpaddd(ymm(d), ymm(l), ymm(r))?,
                    _ if !features.avx => a.paddd(xmm(d), xmm(r))?,
                    _ => a.vpaddd(xmm(d), xmm(l), xmm(r))?,
                }
            }
            MOp::VSub32 { bits } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                match bits {
                    512 => a.vpsubd(zmm(d), zmm(l), zmm(r))?,
                    256 => a.vpsubd(ymm(d), ymm(l), ymm(r))?,
                    _ if !features.avx => a.psubd(xmm(d), xmm(r))?,
                    _ => a.vpsubd(xmm(d), xmm(l), xmm(r))?,
                }
            }
            MOp::VXor { bits } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                let evex = is_evex(d) || is_evex(l) || is_evex(r);
                match bits {
                    512 => a.vpxord(zmm(d), zmm(l), zmm(r))?,
                    256 if evex => a.vpxord(ymm(d), ymm(l), ymm(r))?,
                    256 => a.vpxor(ymm(d), ymm(l), ymm(r))?,
                    _ if evex => a.vpxord(xmm(d), xmm(l), xmm(r))?,
                    _ if !features.avx => a.pxor(xmm(d), xmm(r))?,
                    _ => a.vpxor(xmm(d), xmm(l), xmm(r))?,
                }
            }
            MOp::VAnd { bits } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                let evex = is_evex(d) || is_evex(l) || is_evex(r);
                match bits {
                    512 => a.vpandd(zmm(d), zmm(l), zmm(r))?,
                    256 if evex => a.vpandd(ymm(d), ymm(l), ymm(r))?,
                    256 => a.vpand(ymm(d), ymm(l), ymm(r))?,
                    _ if evex => a.vpandd(xmm(d), xmm(l), xmm(r))?,
                    _ if !features.avx => a.pand(xmm(d), xmm(r))?,
                    _ => a.vpand(xmm(d), xmm(l), xmm(r))?,
                }
            }
            MOp::VAndNot { bits } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                let evex = is_evex(d) || is_evex(l) || is_evex(r);
                match bits {
                    512 => a.vpandnd(zmm(d), zmm(l), zmm(r))?,
                    256 if evex => a.vpandnd(ymm(d), ymm(l), ymm(r))?,
                    256 => a.vpandn(ymm(d), ymm(l), ymm(r))?,
                    _ if evex => a.vpandnd(xmm(d), xmm(l), xmm(r))?,
                    _ if !features.avx => a.pandn(xmm(d), xmm(r))?,
                    _ => a.vpandn(xmm(d), xmm(l), xmm(r))?,
                }
            }
            MOp::VOr { bits } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                let evex = is_evex(d) || is_evex(l) || is_evex(r);
                match bits {
                    512 => a.vpord(zmm(d), zmm(l), zmm(r))?,
                    256 if evex => a.vpord(ymm(d), ymm(l), ymm(r))?,
                    256 => a.vpor(ymm(d), ymm(l), ymm(r))?,
                    _ if evex => a.vpord(xmm(d), xmm(l), xmm(r))?,
                    _ if !features.avx => a.por(xmm(d), xmm(r))?,
                    _ => a.vpor(xmm(d), xmm(l), xmm(r))?,
                }
            }
            MOp::VShl32 { bits, imm } => {
                let (d, l) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap());
                match bits {
                    512 => a.vpslld(zmm(d), zmm(l), imm as i32)?,
                    256 => a.vpslld(ymm(d), ymm(l), imm as i32)?,
                    _ if !features.avx => {
                        a.movdqa(xmm(d), xmm(l))?;
                        a.pslld(xmm(d), imm as i32)?;
                    }
                    _ => a.vpslld(xmm(d), xmm(l), imm as i32)?,
                }
            }
            MOp::VCmpEq32 => {
                let d = xmm(allocs[0].as_reg().unwrap());
                let a_r = xmm(allocs[1].as_reg().unwrap());
                let b_r = xmm(allocs[2].as_reg().unwrap());
                a.vpcmpeqd(d, a_r, b_r)?;
            }
            MOp::VBroadcast32 => {
                let d = xmm(allocs[0].as_reg().unwrap());
                let s = reg32(allocs[1].as_reg().unwrap());
                a.vmovd(d, s)?;
                a.vpbroadcastd(d, d)?;
            }
            MOp::VShr32 { bits, imm } => {
                let (d, l) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap());
                match bits {
                    512 => a.vpsrld(zmm(d), zmm(l), imm as i32)?,
                    256 => a.vpsrld(ymm(d), ymm(l), imm as i32)?,
                    _ if !features.avx => {
                        a.movdqa(xmm(d), xmm(l))?;
                        a.psrld(xmm(d), imm as i32)?;
                    }
                    _ => a.vpsrld(xmm(d), xmm(l), imm as i32)?,
                }
            }
            MOp::VRol32 { bits, imm } => {
                let (d, l) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap());
                if bits == 512 {
                    a.vprold(zmm(d), zmm(l), imm as i32)?;
                } else if is_evex(d) || is_evex(l) {
                    if bits == 256 {
                        a.vprold(ymm(d), ymm(l), imm as i32)?;
                    } else {
                        a.vprold(xmm(d), xmm(l), imm as i32)?;
                    }
                } else if bits == 256 {
                    let s = ymm(XMM15);
                    a.vpslld(s, ymm(l), imm as i32)?;
                    a.vpsrld(ymm(d), ymm(l), (32 - imm) as i32)?;
                    a.vpor(ymm(d), ymm(d), s)?;
                } else if !features.avx {
                    let s = xmm(XMM15);
                    a.movdqa(s, xmm(l))?;
                    a.movdqa(xmm(d), xmm(l))?;
                    a.pslld(s, imm as i32)?;
                    a.psrld(xmm(d), (32 - imm) as i32)?;
                    a.por(xmm(d), s)?;
                } else {
                    let s = xmm(XMM15);
                    a.vpslld(s, xmm(l), imm as i32)?;
                    a.vpsrld(xmm(d), xmm(l), (32 - imm) as i32)?;
                    a.vpor(xmm(d), xmm(d), s)?;
                }
            }
            MOp::VPshufb { bits } => {
                let (d, l, m) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                if bits == 256 { a.vpshufb(ymm(d), ymm(l), ymm(m))?; } else { a.vpshufb(xmm(d), xmm(l), xmm(m))?; }
            }
            MOp::VTernlog32 { bits, imm } => {
                let (d, b, c) = (allocs[0].as_reg().unwrap(), allocs[2].as_reg().unwrap(), allocs[3].as_reg().unwrap());
                match bits {
                    512 => a.vpternlogd(zmm(d), zmm(b), zmm(c), imm as i32)?,
                    256 => a.vpternlogd(ymm(d), ymm(b), ymm(c), imm as i32)?,
                    _ => a.vpternlogd(xmm(d), xmm(b), xmm(c), imm as i32)?,
                }
            }
            MOp::VAesEnc => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.vaesenc(xmm(d), xmm(l), xmm(r))?;
            }
            MOp::VAesEncLast => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.vaesenclast(xmm(d), xmm(l), xmm(r))?;
            }
            MOp::VAesDec => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.vaesdec(xmm(d), xmm(l), xmm(r))?;
            }
            MOp::VAesDecLast => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.vaesdeclast(xmm(d), xmm(l), xmm(r))?;
            }
            MOp::VAesImc => {
                let (d, s) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap());
                a.vaesimc(xmm(d), xmm(s))?;
            }
            MOp::VAesKeygenAssist { imm } => {
                let (d, s) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap());
                a.vaeskeygenassist(xmm(d), xmm(s), imm as i32)?;
            }
            MOp::VPclmulqdq { imm } => {
                let (d, l, r) = (allocs[0].as_reg().unwrap(), allocs[1].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.vpclmulqdq(xmm(d), xmm(l), xmm(r), imm as i32)?;
            }
            MOp::VSha256Rnds2 => {
                let (d, b) = (allocs[0].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.sha256rnds2(xmm(d), xmm(b))?;
            }
            MOp::VSha256Msg1 => {
                let (d, b) = (allocs[0].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.sha256msg1(xmm(d), xmm(b))?;
            }
            MOp::VSha256Msg2 => {
                let (d, b) = (allocs[0].as_reg().unwrap(), allocs[2].as_reg().unwrap());
                a.sha256msg2(xmm(d), xmm(b))?;
            }
            MOp::VExtract64 { lane } => {
                let d = reg64(allocs[0].as_reg().unwrap());
                let s = xmm(allocs[1].as_reg().unwrap());
                if lane == 0 {
                    a.vmovq(d, s)?;
                } else {
                    a.vpextrq(d, s, lane as i32)?;
                }
            }
            MOp::VLoad { bits, offset, scale } => {
                let d = allocs[0].as_reg().unwrap();
                let mem = memory_operand(allocs, 1, 2, offset, scale);
                let evex = is_evex(d);
                match bits {
                    512 => a.vmovdqu32(zmm(d), zmmword_ptr(mem))?,
                    256 if evex => a.vmovdqu32(ymm(d), ymmword_ptr(mem))?,
                    256 => a.vmovdqu(ymm(d), ymmword_ptr(mem))?,
                    _ if evex => a.vmovdqu32(xmm(d), xmmword_ptr(mem))?,
                    _ if !features.avx => a.movdqu(xmm(d), xmmword_ptr(mem))?,
                    _ => a.vmovdqu(xmm(d), xmmword_ptr(mem))?,
                }
            }
            MOp::VStore { bits, offset, scale } => {
                let mem = memory_operand(allocs, 0, 2, offset, scale);
                let val = allocs[1].as_reg().unwrap();
                let evex = is_evex(val);
                match bits {
                    512 => a.vmovdqu32(zmmword_ptr(mem), zmm(val))?,
                    256 if evex => a.vmovdqu32(ymmword_ptr(mem), ymm(val))?,
                    256 => a.vmovdqu(ymmword_ptr(mem), ymm(val))?,
                    _ if evex => a.vmovdqu32(xmmword_ptr(mem), xmm(val))?,
                    _ if !features.avx => a.movdqu(xmmword_ptr(mem), xmm(val))?,
                    _ => a.vmovdqu(xmmword_ptr(mem), xmm(val))?,
                }
            }
            MOp::Bin { alu, bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let rhs = allocs[2].as_reg().unwrap();
                emit_bin(&mut a, alu, bits, dst, rhs)?;
            }
            MOp::BinImm { alu, bits, imm } => {
                let dst = allocs[0].as_reg().unwrap();
                emit_bin_imm(&mut a, alu, bits, dst, imm)?;
            }
            MOp::BinMem { alu, bits, offset, scale, stack_arg } => {
                let dst = allocs[0].as_reg().unwrap();
                let mem = if stack_arg {
                    AsmMemoryOperand::from(rsp + (8 + cs_bytes + stack_alloc + offset))
                } else {
                    memory_operand(allocs, 2, 3, offset, scale)
                };
                emit_bin_mem(&mut a, alu, bits, dst, mem)?;
            }
            MOp::VBinMem { op, bits, offset, scale, stack_arg } => {
                let d = allocs[0].as_reg().unwrap();
                let l = allocs[1].as_reg().unwrap();
                let mem = if stack_arg {
                    AsmMemoryOperand::from(rsp + (8 + cs_bytes + stack_alloc + offset))
                } else {
                    memory_operand(allocs, 2, 3, offset, scale)
                };
                emit_vbin_mem(&mut a, op, bits, d, l, mem)?;
            }
            MOp::ShiftX { kind, bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let lhs = allocs[1].as_reg().unwrap();
                let rhs = allocs[2].as_reg().unwrap();
                match (kind, bits) {
                    (ShiftKind::Shl, 64) => a.shlx(reg64(dst), reg64(lhs), reg64(rhs))?,
                    (ShiftKind::Shr, 64) => a.shrx(reg64(dst), reg64(lhs), reg64(rhs))?,
                    (ShiftKind::Sar, 64) => a.sarx(reg64(dst), reg64(lhs), reg64(rhs))?,
                    (ShiftKind::Shl, 8 | 16 | 32) => a.shlx(reg32(dst), reg32(lhs), reg32(rhs))?,
                    (ShiftKind::Shr, 8 | 16 | 32) => a.shrx(reg32(dst), reg32(lhs), reg32(rhs))?,
                    (ShiftKind::Sar, 8 | 16 | 32) => a.sarx(reg32(dst), reg32(lhs), reg32(rhs))?,
                    _ => unreachable!("invalid BMI2 shift"),
                }
            }
            MOp::VariableShift { kind, bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let src = allocs[1].as_reg().unwrap();
                let count = allocs[2].as_reg().unwrap();
                if features.bmi2 && matches!(bits, 32 | 64) {
                    emit_bmi2_rotate(&mut a, kind, bits, dst, src, count)?;
                } else {
                    emit_barrel_shift(&mut a, kind, bits, dst, src, count)?;
                }
            }
            MOp::ShiftImm { kind, bits, imm } => {
                let dst = allocs[0].as_reg().unwrap();
                emit_shift_imm(&mut a, kind, bits, dst, imm)?;
            }
            MOp::Cmp { cond, signed, cmp_bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let lhs = allocs[1].as_reg().unwrap();
                let rhs = allocs[2].as_reg().unwrap();
                if cmp_bits == 32 {
                    a.cmp(reg32(lhs), reg32(rhs))?;
                } else {
                    a.cmp(reg64(lhs), reg64(rhs))?;
                }
                emit_setcc(&mut a, cond, signed, dst)?;
            }
            MOp::CmpImm { cond, signed, imm, cmp_bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let lhs = allocs[1].as_reg().unwrap();
                if cmp_bits == 32 {
                    let l32 = reg32(lhs);
                    if imm == 0 && matches!(cond, CmpCond::Eq | CmpCond::Ne) {
                        a.test(l32, l32)?;
                    } else {
                        a.cmp(l32, imm)?;
                    }
                } else {
                    let l64 = reg64(lhs);
                    if imm == 0 && matches!(cond, CmpCond::Eq | CmpCond::Ne) {
                        a.test(l64, l64)?;
                    } else {
                        a.cmp(l64, imm)?;
                    }
                }
                emit_setcc(&mut a, cond, signed, dst)?;
            }
            MOp::Select { bits, is_bool8 } => {
                let dst = allocs[0].as_reg().unwrap();
                let src = allocs[2].as_reg().unwrap();
                let cond = allocs[3].as_reg().unwrap();
                if is_bool8 {
                    let c8 = reg8(cond);
                    a.test(c8, c8)?;
                } else {
                    let c32 = reg32(cond);
                    a.test(c32, c32)?;
                }
                emit_cmovcc(&mut a, CmpCond::Ne, false, bits, dst, src)?;
            }
            MOp::SelectCmp { cond, signed, bits, cmp_bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let src = allocs[2].as_reg().unwrap();
                let lhs = allocs[3].as_reg().unwrap();
                let rhs = allocs[4].as_reg().unwrap();
                if cmp_bits == 32 {
                    a.cmp(reg32(lhs), reg32(rhs))?;
                } else {
                    a.cmp(reg64(lhs), reg64(rhs))?;
                }
                emit_cmovcc(&mut a, cond, signed, bits, dst, src)?;
            }
            MOp::SelectCmpImm { cond, signed, imm, bits, cmp_bits } => {
                let dst = allocs[0].as_reg().unwrap();
                let src = allocs[2].as_reg().unwrap();
                let lhs = allocs[3].as_reg().unwrap();
                if cmp_bits == 32 {
                    let l32 = reg32(lhs);
                    if imm == 0 && matches!(cond, CmpCond::Eq | CmpCond::Ne) {
                        a.test(l32, l32)?;
                    } else {
                        a.cmp(l32, imm)?;
                    }
                } else {
                    let l64 = reg64(lhs);
                    if imm == 0 && matches!(cond, CmpCond::Eq | CmpCond::Ne) {
                        a.test(l64, l64)?;
                    } else {
                        a.cmp(l64, imm)?;
                    }
                }
                emit_cmovcc(&mut a, cond, signed, bits, dst, src)?;
            }
            MOp::StoreStackArg { offset, kind } => {
                let reg = allocs[0].as_reg().unwrap();
                if kind.is_vec {
                    let evex = is_evex(reg);
                    match kind.bits {
                        512 => a.vmovdqu32(zmmword_ptr(rsp + offset), zmm(reg))?,
                        256 if evex => a.vmovdqu32(ymmword_ptr(rsp + offset), ymm(reg))?,
                        256 => a.vmovdqu(ymmword_ptr(rsp + offset), ymm(reg))?,
                        _ if evex => a.vmovdqu32(xmmword_ptr(rsp + offset), xmm(reg))?,
                        _ if !features.avx => a.movdqu(xmmword_ptr(rsp + offset), xmm(reg))?,
                        _ => a.vmovdqu(xmmword_ptr(rsp + offset), xmm(reg))?,
                    }
                } else {
                    emit_store(&mut a, rsp + offset, reg, kind)?;
                }
            }
            MOp::Call { call_idx } => {
                let meta = &mfunc.calls[call_idx];
                let mut stub = a.create_label();
                a.call(stub)?;
                a.set_label(&mut stub)?;
                label_position = Some(a.instructions().len());
                pending_relocs.push((a.instructions().len() - 1, meta.target.clone()));
            }
            MOp::Jump { target } => {
                if target != bi + 1 {
                    a.jmp(labels[target])?;
                }
            }
            MOp::CondJump { then_bb, else_bb, is_bool8 } => {
                let cond = allocs[0].as_reg().unwrap();
                if is_bool8 {
                    let c8 = reg8(cond);
                    a.test(c8, c8)?;
                } else {
                    let c64 = reg64(cond);
                    a.test(c64, c64)?;
                }
                if then_bb == bi + 1 {
                    a.je(labels[else_bb])?;
                } else {
                    a.jne(labels[then_bb])?;
                    if else_bb != bi + 1 {
                        a.jmp(labels[else_bb])?;
                    }
                }
            }
            MOp::CondJumpCmp { cond, signed, cmp_bits, then_bb, else_bb } => {
                let lhs = allocs[0].as_reg().unwrap();
                let rhs = allocs[1].as_reg().unwrap();
                if cmp_bits == 32 {
                    a.cmp(reg32(lhs), reg32(rhs))?;
                } else {
                    a.cmp(reg64(lhs), reg64(rhs))?;
                }
                if then_bb == bi + 1 {
                    emit_jcc(&mut a, invert_cmp(cond), signed, labels[else_bb])?;
                } else {
                    emit_jcc(&mut a, cond, signed, labels[then_bb])?;
                    if else_bb != bi + 1 {
                        a.jmp(labels[else_bb])?;
                    }
                }
            }
            MOp::CondJumpCmpImm { cond, signed, imm, cmp_bits, then_bb, else_bb } => {
                let lhs = allocs[0].as_reg().unwrap();
                if cmp_bits == 32 {
                    let l32 = reg32(lhs);
                    if imm == 0 && matches!(cond, CmpCond::Eq | CmpCond::Ne) {
                        a.test(l32, l32)?;
                    } else {
                        a.cmp(l32, imm)?;
                    }
                } else {
                    let l64 = reg64(lhs);
                    if imm == 0 && matches!(cond, CmpCond::Eq | CmpCond::Ne) {
                        a.test(l64, l64)?;
                    } else {
                        a.cmp(l64, imm)?;
                    }
                }
                if then_bb == bi + 1 {
                    emit_jcc(&mut a, invert_cmp(cond), signed, labels[else_bb])?;
                } else {
                    emit_jcc(&mut a, cond, signed, labels[then_bb])?;
                    if else_bb != bi + 1 {
                        a.jmp(labels[else_bb])?;
                    }
                }
            }
            MOp::Ret { max_vec_bits, ret_is_vec } => {
                let ret_ops = &mfunc.insts[i].operands;
                let ret_rax = ret_ops
                    .iter()
                    .any(|o| o.constraint() == regalloc2::OperandConstraint::FixedReg(RAX));
                let ret_rdx = ret_ops
                    .iter()
                    .any(|o| o.constraint() == regalloc2::OperandConstraint::FixedReg(RDX));
                let ret_xmm0 = ret_ops
                    .iter()
                    .any(|o| o.constraint() == regalloc2::OperandConstraint::FixedReg(XMM0));

                if spill_bytes > 0 || mfunc.max_call_stack > 0 {
                    a.xor(reg32(R11), reg32(R11))?;
                    scrub_indices.push(a.instructions().len() - 1);
                    for off in (0..mfunc.max_call_stack).step_by(8) {
                        a.mov(qword_ptr(rsp + off), reg64(R11))?;
                        scrub_indices.push(a.instructions().len() - 1);
                    }
                    for off in (0..spill_bytes).step_by(8) {
                        a.mov(qword_ptr(rsp + spill_base + off), reg64(R11))?;
                        scrub_indices.push(a.instructions().len() - 1);
                    }
                }
                for &p in &used_vec_regs {
                    if p == XMM0 && ret_xmm0 {
                        continue;
                    }
                    if max_vec_bits == 512 || is_evex(p) {
                        if features.avx512vl {
                            a.vpxord(xmm(p), xmm(p), xmm(p))?;
                        } else {
                            a.vpxord(zmm(p), zmm(p), zmm(p))?;
                        }
                    } else if !features.avx {
                        a.pxor(xmm(p), xmm(p))?;
                    } else {
                        a.vpxor(xmm(p), xmm(p), xmm(p))?;
                    }
                    scrub_indices.push(a.instructions().len() - 1);
                }
                if max_vec_bits >= 256 && !ret_is_vec {
                    a.vzeroupper()?;
                }
                if stack_alloc > 0 {
                    a.add(rsp, stack_alloc)?;
                }
                for &p in used_callee_saved.iter().rev() {
                    a.pop(reg64(p))?;
                }
                let mut scrubbed_gp = false;
                for &p in &used_caller_gp {
                    if (p == RAX && ret_rax) || (p == RDX && ret_rdx) {
                        continue;
                    }
                    a.xor(reg32(p), reg32(p))?;
                    scrub_indices.push(a.instructions().len() - 1);
                    scrubbed_gp = true;
                }
                if !scrubbed_gp {
                    a.xor(ecx, ecx)?;
                    scrub_indices.push(a.instructions().len() - 1);
                }
                a.ret()?;
            }
        }

            if matches!(
                op,
                MOp::Load { scale: Some(_), .. } | MOp::Store { scale: Some(_), .. }
                    | MOp::VLoad { scale: Some(_), .. } | MOp::VStore { scale: Some(_), .. }
                    | MOp::BinMem { scale: Some(_), .. } | MOp::VBinMem { scale: Some(_), .. }
            ) {
                indexed_accesses.push(a.instructions().len() - 1);
            }
            emit_edits_at(&mut a, &mut edit_idx, ProgPoint::after(rinst))?;
        }
    }

    let insts = a.instructions().to_vec();
    let res = a.assemble_options(
        0,
        BlockEncoderOptions::RETURN_NEW_INSTRUCTION_OFFSETS | BlockEncoderOptions::RETURN_CONSTANT_OFFSETS,
    )?;
    let mut relocs = Vec::with_capacity(pending_relocs.len());
    for (insn_idx, target) in pending_relocs {
        let off = res.inner.new_instruction_offsets[insn_idx] as u64;
        relocs.push(CallReloc { offset: off + 1, insn_idx, target });
    }
    let constants = pending_constants
        .into_iter()
        .map(|(insn_idx, constant)| ConstantReloc {
            offset: u64::from(res.inner.new_instruction_offsets[insn_idx])
                + res.inner.constant_offsets[insn_idx].displacement_offset() as u64,
            insn_idx,
            constant,
        })
        .collect();
    Ok(EmittedCode {
        code: res.inner.code_buffer,
        offsets: res.inner.new_instruction_offsets,
        insts,
        relocs,
        constants,
        indexed_accesses,
        scrub_indices,
    })
}

fn spill_slot(slot: SpillSlot, spill_base: i32) -> AsmMemoryOperand {
    qword_ptr(rsp + spill_base + 8 * (slot.index() as i32))
}

fn vec_spill_slot(slot: SpillSlot, spill_base: i32, max_vec_bits: u32) -> AsmMemoryOperand {
    let off = spill_base + 8 * (slot.index() as i32);
    match max_vec_bits {
        512 => zmmword_ptr(rsp + off),
        256 => ymmword_ptr(rsp + off),
        _ => xmmword_ptr(rsp + off),
    }
}

fn emit_move(
    a: &mut CodeAssembler,
    from: Allocation,
    to: Allocation,
    spill_base: i32,
    max_vec_bits: u32,
    avx: bool,
) -> Result<()> {
    if from == to {
        return Ok(());
    }
    let is_vec = from.as_reg().is_some_and(|p| p.class() == RegClass::Vector)
        || to.as_reg().is_some_and(|p| p.class() == RegClass::Vector);
    match (is_vec, from.as_reg(), from.as_stack(), to.as_reg(), to.as_stack()) {
        (true, Some(s), _, Some(d), _) => {
            let evex = is_evex(s) || is_evex(d);
            match max_vec_bits {
                512 => a.vmovdqa32(zmm(d), zmm(s))?,
                256 if evex => a.vmovdqa32(ymm(d), ymm(s))?,
                256 => a.vmovdqa(ymm(d), ymm(s))?,
                _ if evex => a.vmovdqa32(xmm(d), xmm(s))?,
                _ if !avx => a.movdqa(xmm(d), xmm(s))?,
                _ => a.vmovdqa(xmm(d), xmm(s))?,
            }
        }
        (true, Some(s), _, _, Some(slot)) => {
            let mem = vec_spill_slot(slot, spill_base, max_vec_bits);
            let evex = is_evex(s);
            match max_vec_bits {
                512 => a.vmovdqu32(mem, zmm(s))?,
                256 if evex => a.vmovdqu32(mem, ymm(s))?,
                256 => a.vmovdqu(mem, ymm(s))?,
                _ if evex => a.vmovdqu32(mem, xmm(s))?,
                _ if !avx => a.movdqu(mem, xmm(s))?,
                _ => a.vmovdqu(mem, xmm(s))?,
            }
        }
        (true, _, Some(slot), Some(d), _) => {
            let mem = vec_spill_slot(slot, spill_base, max_vec_bits);
            let evex = is_evex(d);
            match max_vec_bits {
                512 => a.vmovdqu32(zmm(d), mem)?,
                256 if evex => a.vmovdqu32(ymm(d), mem)?,
                256 => a.vmovdqu(ymm(d), mem)?,
                _ if evex => a.vmovdqu32(xmm(d), mem)?,
                _ if !avx => a.movdqu(xmm(d), mem)?,
                _ => a.vmovdqu(xmm(d), mem)?,
            }
        }
        (true, _, Some(s), _, Some(d)) => {
            let ms = vec_spill_slot(s, spill_base, max_vec_bits);
            let md = vec_spill_slot(d, spill_base, max_vec_bits);
            match max_vec_bits {
                512 => {
                    a.vmovdqu32(zmm(XMM15), ms)?;
                    a.vmovdqu32(md, zmm(XMM15))?;
                }
                256 => {
                    a.vmovdqu(ymm(XMM15), ms)?;
                    a.vmovdqu(md, ymm(XMM15))?;
                }
                _ if !avx => {
                    a.movdqu(xmm(XMM15), ms)?;
                    a.movdqu(md, xmm(XMM15))?;
                }
                _ => {
                    a.vmovdqu(xmm(XMM15), ms)?;
                    a.vmovdqu(md, xmm(XMM15))?;
                }
            }
        }
        (false, Some(s), _, Some(d), _) => a.mov(reg64(d), reg64(s))?,
        (false, Some(s), _, _, Some(slot)) => a.mov(spill_slot(slot, spill_base), reg64(s))?,
        (false, _, Some(slot), Some(d), _) => a.mov(reg64(d), spill_slot(slot, spill_base))?,
        (false, _, Some(s), _, Some(d)) => {
            let scratch = reg64(R11);
            a.mov(scratch, spill_slot(s, spill_base))?;
            a.mov(spill_slot(d, spill_base), scratch)?;
        }
        _ => unreachable!("unsupported regalloc2 move"),
    }
    Ok(())
}

fn memory_operand(
    allocs: &[Allocation],
    base_slot: usize,
    index_slot: usize,
    offset: i32,
    scale: Option<u8>,
) -> AsmMemoryOperand {
    let base = reg64(allocs[base_slot].as_reg().unwrap());
    if let Some(scale) = scale {
        let index = reg64(allocs[index_slot].as_reg().unwrap());
        base + index * u32::from(scale) + offset
    } else {
        base + offset
    }
}

fn emit_load(
    a: &mut CodeAssembler,
    dst: PReg,
    mem: AsmMemoryOperand,
    k: IntKind,
) -> Result<()> {
    match (k.bits, k.signed) {
        (64, _) => a.mov(reg64(dst), qword_ptr(mem))?,
        (32, false) => a.mov(reg32(dst), dword_ptr(mem))?,
        (32, true) => a.movsxd(reg64(dst), dword_ptr(mem))?,
        (16, false) => a.movzx(reg64(dst), word_ptr(mem))?,
        (16, true) => a.movsx(reg64(dst), word_ptr(mem))?,
        (8, false) => a.movzx(reg64(dst), byte_ptr(mem))?,
        (8, true) => a.movsx(reg64(dst), byte_ptr(mem))?,
        _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits: k.bits }),
    }
    Ok(())
}

fn emit_store(
    a: &mut CodeAssembler,
    mem: AsmMemoryOperand,
    val: PReg,
    k: IntKind,
) -> Result<()> {
    match k.bits {
        64 => a.mov(qword_ptr(mem), reg64(val))?,
        32 => a.mov(dword_ptr(mem), reg32(val))?,
        16 => a.mov(word_ptr(mem), reg16(val))?,
        8 => a.mov(byte_ptr(mem), reg8(val))?,
        _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits: k.bits }),
    }
    Ok(())
}

fn emit_norm(a: &mut CodeAssembler, dst: PReg, src: PReg, k: IntKind) -> Result<()> {
    let _ = ir::normalize_imm(0, k)?;
    match (k.bits, k.signed) {
        (64, _) => {
            if dst != src {
                a.mov(reg64(dst), reg64(src))?;
            }
        }
        (32, false) => a.mov(reg32(dst), reg32(src))?,
        (32, true) => a.movsxd(reg64(dst), reg32(src))?,
        (16, false) => a.movzx(reg64(dst), reg16(src))?,
        (16, true) => a.movsx(reg64(dst), reg16(src))?,
        (8, false) => a.movzx(reg64(dst), reg8(src))?,
        (8, true) => a.movsx(reg64(dst), reg8(src))?,
        _ => unreachable!(),
    }
    Ok(())
}

fn emit_bin(a: &mut CodeAssembler, alu: BinAlu, bits: u32, dst: PReg, rhs: PReg) -> Result<()> {
    if bits == 32 {
        let (d, r) = (reg32(dst), reg32(rhs));
        match alu {
            BinAlu::Add => a.add(d, r)?,
            BinAlu::Sub => a.sub(d, r)?,
            BinAlu::Mul => a.imul_2(d, r)?,
            BinAlu::And => a.and(d, r)?,
            BinAlu::Or => a.or(d, r)?,
            BinAlu::Xor => a.xor(d, r)?,
        }
    } else {
        let (d, r) = (reg64(dst), reg64(rhs));
        match alu {
            BinAlu::Add => a.add(d, r)?,
            BinAlu::Sub => a.sub(d, r)?,
            BinAlu::Mul => a.imul_2(d, r)?,
            BinAlu::And => a.and(d, r)?,
            BinAlu::Or => a.or(d, r)?,
            BinAlu::Xor => a.xor(d, r)?,
        }
    }
    Ok(())
}

fn emit_bin_mem(
    a: &mut CodeAssembler,
    alu: BinAlu,
    bits: u32,
    dst: PReg,
    mem: AsmMemoryOperand,
) -> Result<()> {
    if bits == 32 {
        let d = reg32(dst);
        let mem = dword_ptr(mem);
        match alu {
            BinAlu::Add => a.add(d, mem)?,
            BinAlu::Sub => a.sub(d, mem)?,
            BinAlu::Mul => a.imul_2(d, mem)?,
            BinAlu::And => a.and(d, mem)?,
            BinAlu::Or => a.or(d, mem)?,
            BinAlu::Xor => a.xor(d, mem)?,
        }
    } else {
        let d = reg64(dst);
        let mem = qword_ptr(mem);
        match alu {
            BinAlu::Add => a.add(d, mem)?,
            BinAlu::Sub => a.sub(d, mem)?,
            BinAlu::Mul => a.imul_2(d, mem)?,
            BinAlu::And => a.and(d, mem)?,
            BinAlu::Or => a.or(d, mem)?,
            BinAlu::Xor => a.xor(d, mem)?,
        }
    }
    Ok(())
}

fn emit_vbin_mem(
    a: &mut CodeAssembler,
    op: VBinOp,
    bits: u32,
    d: PReg,
    l: PReg,
    mem: AsmMemoryOperand,
) -> Result<()> {
    let evex = is_evex(d) || is_evex(l);
    match bits {
        512 => {
            let mem = zmmword_ptr(mem);
            match op {
                VBinOp::Add32 => a.vpaddd(zmm(d), zmm(l), mem)?,
                VBinOp::Sub32 => a.vpsubd(zmm(d), zmm(l), mem)?,
                VBinOp::Xor => a.vpxord(zmm(d), zmm(l), mem)?,
                VBinOp::And => a.vpandd(zmm(d), zmm(l), mem)?,
                VBinOp::AndNot => a.vpandnd(zmm(d), zmm(l), mem)?,
                VBinOp::Or => a.vpord(zmm(d), zmm(l), mem)?,
            }
        }
        256 => {
            let mem = ymmword_ptr(mem);
            match op {
                VBinOp::Add32 => a.vpaddd(ymm(d), ymm(l), mem)?,
                VBinOp::Sub32 => a.vpsubd(ymm(d), ymm(l), mem)?,
                VBinOp::Xor if evex => a.vpxord(ymm(d), ymm(l), mem)?,
                VBinOp::Xor => a.vpxor(ymm(d), ymm(l), mem)?,
                VBinOp::And if evex => a.vpandd(ymm(d), ymm(l), mem)?,
                VBinOp::And => a.vpand(ymm(d), ymm(l), mem)?,
                VBinOp::AndNot if evex => a.vpandnd(ymm(d), ymm(l), mem)?,
                VBinOp::AndNot => a.vpandn(ymm(d), ymm(l), mem)?,
                VBinOp::Or if evex => a.vpord(ymm(d), ymm(l), mem)?,
                VBinOp::Or => a.vpor(ymm(d), ymm(l), mem)?,
            }
        }
        _ => {
            let mem = xmmword_ptr(mem);
            match op {
                VBinOp::Add32 => a.vpaddd(xmm(d), xmm(l), mem)?,
                VBinOp::Sub32 => a.vpsubd(xmm(d), xmm(l), mem)?,
                VBinOp::Xor if evex => a.vpxord(xmm(d), xmm(l), mem)?,
                VBinOp::Xor => a.vpxor(xmm(d), xmm(l), mem)?,
                VBinOp::And if evex => a.vpandd(xmm(d), xmm(l), mem)?,
                VBinOp::And => a.vpand(xmm(d), xmm(l), mem)?,
                VBinOp::AndNot if evex => a.vpandnd(xmm(d), xmm(l), mem)?,
                VBinOp::AndNot => a.vpandn(xmm(d), xmm(l), mem)?,
                VBinOp::Or if evex => a.vpord(xmm(d), xmm(l), mem)?,
                VBinOp::Or => a.vpor(xmm(d), xmm(l), mem)?,
            }
        }
    }
    Ok(())
}

fn emit_bin_imm(a: &mut CodeAssembler, alu: BinAlu, bits: u32, dst: PReg, imm: i32) -> Result<()> {
    if bits == 32 {
        let d = reg32(dst);
        match alu {
            BinAlu::Add => a.add(d, imm)?,
            BinAlu::Sub => a.sub(d, imm)?,
            BinAlu::Mul => a.imul_3(d, d, imm)?,
            BinAlu::And => a.and(d, imm)?,
            BinAlu::Or => a.or(d, imm)?,
            BinAlu::Xor => a.xor(d, imm)?,
        }
    } else {
        let d = reg64(dst);
        match alu {
            BinAlu::Add => a.add(d, imm)?,
            BinAlu::Sub => a.sub(d, imm)?,
            BinAlu::Mul => a.imul_3(d, d, imm)?,
            BinAlu::And => a.and(d, imm)?,
            BinAlu::Or => a.or(d, imm)?,
            BinAlu::Xor => a.xor(d, imm)?,
        }
    }
    Ok(())
}

fn emit_barrel_shift(
    a: &mut CodeAssembler, kind: ShiftKind, bits: u32, dst: PReg, src: PReg, count: PReg,
) -> Result<()> {
    a.mov(reg64(dst), reg64(src))?;
    for bit in 0..bits.ilog2() {
        a.mov(r11, reg64(dst))?;
        emit_shift_imm(a, kind, bits, R11, 1 << bit)?;
        a.bt(reg64(count), bit as i32)?;
        a.cmovb(reg64(dst), r11)?;
    }
    Ok(())
}

fn emit_bmi2_rotate(
    a: &mut CodeAssembler, kind: ShiftKind, bits: u32, dst: PReg, src: PReg, count: PReg,
) -> Result<()> {
    a.mov(reg32(dst), reg32(count))?;
    a.neg(reg32(dst))?;
    let (left, right) = match kind {
        ShiftKind::Rol => (count, dst),
        ShiftKind::Ror => (dst, count),
        _ => unreachable!(),
    };
    if bits == 64 {
        a.shlx(r11, reg64(src), reg64(left))?;
        a.shrx(reg64(dst), reg64(src), reg64(right))?;
        a.or(reg64(dst), r11)?;
    } else {
        a.shlx(r11d, reg32(src), reg32(left))?;
        a.shrx(reg32(dst), reg32(src), reg32(right))?;
        a.or(reg32(dst), r11d)?;
    }
    Ok(())
}

fn emit_shift_imm(
    a: &mut CodeAssembler,
    kind: ShiftKind,
    bits: u32,
    dst: PReg,
    imm: u8,
) -> Result<()> {
    let imm = imm as i32;
    match (kind, bits) {
        (ShiftKind::Shl, 32) => a.shl(reg32(dst), imm)?,
        (ShiftKind::Shr, 32) => a.shr(reg32(dst), imm)?,
        (ShiftKind::Sar, 32) => a.sar(reg32(dst), imm)?,
        (ShiftKind::Shl, _) => a.shl(reg64(dst), imm)?,
        (ShiftKind::Shr, _) => a.shr(reg64(dst), imm)?,
        (ShiftKind::Sar, _) => a.sar(reg64(dst), imm)?,
        (ShiftKind::Rol, 64) => a.rol(reg64(dst), imm)?,
        (ShiftKind::Rol, 32) => a.rol(reg32(dst), imm)?,
        (ShiftKind::Rol, 16) => a.rol(reg16(dst), imm)?,
        (ShiftKind::Rol, 8) => a.rol(reg8(dst), imm)?,
        (ShiftKind::Ror, 64) => a.ror(reg64(dst), imm)?,
        (ShiftKind::Ror, 32) => a.ror(reg32(dst), imm)?,
        (ShiftKind::Ror, 16) => a.ror(reg16(dst), imm)?,
        (ShiftKind::Ror, 8) => a.ror(reg8(dst), imm)?,
        _ => unreachable!("unsupported rotate bit width"),
    }
    Ok(())
}

fn invert_cmp(cond: CmpCond) -> CmpCond {
    match cond {
        CmpCond::Eq => CmpCond::Ne,
        CmpCond::Ne => CmpCond::Eq,
        CmpCond::Lt => CmpCond::Ge,
        CmpCond::Le => CmpCond::Gt,
        CmpCond::Gt => CmpCond::Le,
        CmpCond::Ge => CmpCond::Lt,
    }
}

fn emit_jcc(a: &mut CodeAssembler, cond: CmpCond, signed: bool, target: CodeLabel) -> Result<()> {
    match (cond, signed) {
        (CmpCond::Eq, _) => a.je(target)?,
        (CmpCond::Ne, _) => a.jne(target)?,
        (CmpCond::Lt, true) => a.jl(target)?,
        (CmpCond::Le, true) => a.jle(target)?,
        (CmpCond::Gt, true) => a.jg(target)?,
        (CmpCond::Ge, true) => a.jge(target)?,
        (CmpCond::Lt, false) => a.jb(target)?,
        (CmpCond::Le, false) => a.jbe(target)?,
        (CmpCond::Gt, false) => a.ja(target)?,
        (CmpCond::Ge, false) => a.jae(target)?,
    }
    Ok(())
}

fn emit_cmovcc(
    a: &mut CodeAssembler,
    cond: CmpCond,
    signed: bool,
    bits: u32,
    dst: PReg,
    src: PReg,
) -> Result<()> {
    if bits == 64 {
        let (d, s) = (reg64(dst), reg64(src));
        match (cond, signed) {
            (CmpCond::Eq, _) => a.cmove(d, s)?,
            (CmpCond::Ne, _) => a.cmovne(d, s)?,
            (CmpCond::Lt, true) => a.cmovl(d, s)?,
            (CmpCond::Le, true) => a.cmovle(d, s)?,
            (CmpCond::Gt, true) => a.cmovg(d, s)?,
            (CmpCond::Ge, true) => a.cmovge(d, s)?,
            (CmpCond::Lt, false) => a.cmovb(d, s)?,
            (CmpCond::Le, false) => a.cmovbe(d, s)?,
            (CmpCond::Gt, false) => a.cmova(d, s)?,
            (CmpCond::Ge, false) => a.cmovae(d, s)?,
        }
    } else {
        let (d, s) = (reg32(dst), reg32(src));
        match (cond, signed) {
            (CmpCond::Eq, _) => a.cmove(d, s)?,
            (CmpCond::Ne, _) => a.cmovne(d, s)?,
            (CmpCond::Lt, true) => a.cmovl(d, s)?,
            (CmpCond::Le, true) => a.cmovle(d, s)?,
            (CmpCond::Gt, true) => a.cmovg(d, s)?,
            (CmpCond::Ge, true) => a.cmovge(d, s)?,
            (CmpCond::Lt, false) => a.cmovb(d, s)?,
            (CmpCond::Le, false) => a.cmovbe(d, s)?,
            (CmpCond::Gt, false) => a.cmova(d, s)?,
            (CmpCond::Ge, false) => a.cmovae(d, s)?,
        }
    }
    Ok(())
}

fn emit_setcc(a: &mut CodeAssembler, cond: CmpCond, signed: bool, dst: PReg) -> Result<()> {
    let d8 = reg8(dst);
    match (cond, signed) {
        (CmpCond::Eq, _) => a.sete(d8)?,
        (CmpCond::Ne, _) => a.setne(d8)?,
        (CmpCond::Lt, true) => a.setl(d8)?,
        (CmpCond::Le, true) => a.setle(d8)?,
        (CmpCond::Gt, true) => a.setg(d8)?,
        (CmpCond::Ge, true) => a.setge(d8)?,
        (CmpCond::Lt, false) => a.setb(d8)?,
        (CmpCond::Le, false) => a.setbe(d8)?,
        (CmpCond::Gt, false) => a.seta(d8)?,
        (CmpCond::Ge, false) => a.setae(d8)?,
    }
    a.movzx(reg64(dst), d8)?;
    Ok(())
}
