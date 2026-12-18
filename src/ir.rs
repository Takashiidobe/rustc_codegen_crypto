use crate::error::{CodegenError, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VReg(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntKind {
    pub bits: u32,
    pub signed: bool,
    pub is_bool: bool,
    pub is_vec: bool,
}

pub const VEC128: IntKind = IntKind { bits: 128, signed: false, is_bool: false, is_vec: true };
pub const VEC256: IntKind = IntKind { bits: 256, signed: false, is_bool: false, is_vec: true };
pub const VEC512: IntKind = IntKind { bits: 512, signed: false, is_bool: false, is_vec: true };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpCond {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Clone, Copy, Debug)]
pub struct CallArg {
    pub val: VReg,
    pub kind: IntKind,
    pub reg_idx: Option<usize>,
    pub stack_off: Option<i32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LaneShift { Left64, Right64, Signed32, Rol64, Ror64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count { Ones, Leading, Trailing }

#[derive(Clone, Debug)]
pub enum Op {
    Count { op: Count, bits: u32, src: VReg },
    Bextr { src: VReg, control: VReg },
    LaneShift { op: LaneShift, src: VReg, count: VReg },
    Arg { reg_idx: usize },
    StackArg { offset: i32, kind: IntKind },
    Call { sym_idx: usize, args: Vec<CallArg>, has_ret: bool, has_ret2: bool },
    Const(u64),
    Copy(VReg),
    Norm { src: VReg, kind: IntKind },
    Neg(VReg),
    Not { src: VReg, is_bool: bool },
    Bswap { src: VReg, bits: u32 },
    LeaScale { base: VReg, scale: u8 },
    IndexedAddr { base: VReg, index: VReg, scale: u8 },
    Load { base: VReg, offset: i32, kind: IntKind },
    Store { base: VReg, offset: i32, val: VReg, kind: IntKind },
    Add128 { lo1: VReg, hi1: VReg, lo2: VReg, hi2: VReg },
    Sub128 { lo1: VReg, hi1: VReg, lo2: VReg, hi2: VReg },
    MulWide64(VReg, VReg),
    Adc64 { lhs: VReg, rhs: VReg, carry: VReg },
    Sbb64 { lhs: VReg, rhs: VReg, borrow: VReg },
    CarryingMul64 { a: VReg, b: VReg, carry: VReg, add: VReg },
    Add(VReg, VReg),
    Sub(VReg, VReg),
    Mul(VReg, VReg),
    And(VReg, VReg),
    Or(VReg, VReg),
    Xor(VReg, VReg),
    Shl { lhs: VReg, rhs: VReg, bits: u32 },
    Shr { lhs: VReg, rhs: VReg, bits: u32, signed: bool },
    Rol { lhs: VReg, rhs: VReg, bits: u32 },
    Ror { lhs: VReg, rhs: VReg, bits: u32 },
    Cmp { cond: CmpCond, signed: bool, lhs: VReg, rhs: VReg },
    Select { cond: VReg, true_val: VReg, false_val: VReg, bits: u32 },
    // 128-bit SIMD operations
    VArg { reg_idx: usize },
    VConst([u64; 2]),
    VAdd32(VReg, VReg),
    VSub32(VReg, VReg),
    VCmpEq32(VReg, VReg),
    VBroadcast32(VReg),
    VXor(VReg, VReg),
    VAnd(VReg, VReg),
    VAndNot(VReg, VReg),
    VOr(VReg, VReg),
    VShl32 { lhs: VReg, imm: u8 },
    VShr32 { lhs: VReg, imm: u8 },
    VRol32 { lhs: VReg, imm: u8 },
    VPshufb { lhs: VReg, mask: VReg },
    VTernlog32 { a: VReg, b: VReg, c: VReg, imm: u8 },
    VLoad { base: VReg, offset: i32 },
    VStore { base: VReg, offset: i32, val: VReg },
    // Hardware crypto ISA (128-bit)
    VAesEnc(VReg, VReg),
    VAesEncLast(VReg, VReg),
    VAesDec(VReg, VReg),
    VAesDecLast(VReg, VReg),
    VAesImc(VReg),
    VAesKeygenAssist { src: VReg, imm: u8 },
    VPclmulqdq { lhs: VReg, rhs: VReg, imm: u8 },
    VSha256Rnds2 { a: VReg, b: VReg, k: VReg },
    VSha256Msg1(VReg, VReg),
    VSha256Msg2(VReg, VReg),
    VExtract64 { src: VReg, lane: u8 },
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(pub u32);

#[derive(Clone, Debug)]
pub enum Terminator {
    Goto {
        target: BlockId,
        args: Vec<VReg>,
    },
    Branch {
        cond: VReg,
        then_bb: BlockId,
        then_args: Vec<VReg>,
        else_bb: BlockId,
        else_args: Vec<VReg>,
    },
    Return {
        ret: Option<VReg>,
        ret2: Option<VReg>,
    },
}

impl Terminator {
    pub fn remap(&mut self, map: &[VReg]) {
        match self {
            Terminator::Goto { args, .. } => {
                for v in args {
                    *v = map[v.0 as usize];
                }
            }
            Terminator::Branch { cond, then_args, else_args, .. } => {
                *cond = map[cond.0 as usize];
                for v in then_args {
                    *v = map[v.0 as usize];
                }
                for v in else_args {
                    *v = map[v.0 as usize];
                }
            }
            Terminator::Return { ret, ret2 } => {
                if let Some(v) = ret {
                    *v = map[v.0 as usize];
                }
                if let Some(v) = ret2 {
                    *v = map[v.0 as usize];
                }
            }
        }
    }

    pub fn visit_uses(&self, mut f: impl FnMut(VReg)) {
        match self {
            Terminator::Goto { args, .. } => {
                for &v in args {
                    f(v);
                }
            }
            Terminator::Branch { cond, then_args, else_args, .. } => {
                f(*cond);
                for &v in then_args {
                    f(v);
                }
                for &v in else_args {
                    f(v);
                }
            }
            Terminator::Return { ret, ret2 } => {
                if let Some(v) = *ret {
                    f(v);
                }
                if let Some(v) = *ret2 {
                    f(v);
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct BasicBlock {
    pub params: Vec<(VReg, IntKind)>,
    pub insts: Vec<Inst>,
    pub term: Terminator,
}

#[derive(Clone, Debug)]
pub struct Inst {
    pub dst: VReg,
    pub dst2: Option<VReg>,
    pub kind: IntKind,
    pub op: Op,
}

pub const ARG_SLOTS: usize = 9; // x0 through x7 and the indirect result in x8

#[derive(Clone)]
pub struct FuncIr {
    pub blocks: Vec<BasicBlock>,
    pub next_vreg: u32,
    pub call_syms: Vec<String>,
    pub noalias_arg_regs: u32,
    pub deref_arg_bytes: [u32; ARG_SLOTS],
}

impl FuncIr {
    pub fn new() -> Self {
        Self {
            blocks: vec![BasicBlock {
                params: Vec::new(),
                insts: Vec::new(),
                term: Terminator::Return { ret: None, ret2: None },
            }],
            next_vreg: 0,
            call_syms: Vec::new(),
            noalias_arg_regs: 0,
            deref_arg_bytes: [0; ARG_SLOTS],
        }
    }

    pub fn intern_call_sym(&mut self, sym: String) -> usize {
        if let Some(pos) = self.call_syms.iter().position(|s| s == &sym) {
            pos
        } else {
            let idx = self.call_syms.len();
            self.call_syms.push(sym);
            idx
        }
    }

    pub fn new_block(&mut self) -> BlockId {
        let id = BlockId(self.blocks.len() as u32);
        self.blocks.push(BasicBlock {
            params: Vec::new(),
            insts: Vec::new(),
            term: Terminator::Return { ret: None, ret2: None },
        });
        id
    }

    pub fn fresh(&mut self) -> VReg {
        let v = VReg(self.next_vreg);
        self.next_vreg += 1;
        v
    }

    pub fn push(&mut self, kind: IntKind, op: Op) -> VReg {
        self.push_in(BlockId(0), kind, op)
    }

    #[allow(dead_code)]
    pub fn push2(&mut self, kind: IntKind, op: Op) -> (VReg, VReg) {
        self.push2_in(BlockId(0), kind, op)
    }

    pub fn push_in(&mut self, bb: BlockId, kind: IntKind, op: Op) -> VReg {
        let dst = self.fresh();
        self.blocks[bb.0 as usize].insts.push(Inst { dst, dst2: None, kind, op });
        dst
    }

    pub fn push2_in(&mut self, bb: BlockId, kind: IntKind, op: Op) -> (VReg, VReg) {
        let dst = self.fresh();
        let dst2 = self.fresh();
        self.blocks[bb.0 as usize].insts.push(Inst { dst, dst2: Some(dst2), kind, op });
        (dst, dst2)
    }

    pub fn is_single_block(&self) -> bool {
        self.blocks.len() == 1
    }
}

impl Op {
    pub fn remap(&mut self, map: &[VReg]) {
        let r = |v: &mut VReg| *v = map[v.0 as usize];
        match self {
            Op::Arg { .. } | Op::StackArg { .. } | Op::Const(_) | Op::VArg { .. } | Op::VConst(_) => {}
            Op::Copy(v)
            | Op::Norm { src: v, .. }
            | Op::Neg(v)
            | Op::Not { src: v, .. }
            | Op::Count { src: v, .. }
            | Op::Bswap { src: v, .. }
            | Op::LeaScale { base: v, .. }
            | Op::Load { base: v, .. }
            | Op::VShl32 { lhs: v, .. }
            | Op::VShr32 { lhs: v, .. }
            | Op::VRol32 { lhs: v, .. }
            | Op::VLoad { base: v, .. }
            | Op::VAesImc(v)
            | Op::VAesKeygenAssist { src: v, .. }
            | Op::VBroadcast32(v)
            | Op::VExtract64 { src: v, .. } => r(v),
            Op::Store { base: a, val: b, .. }
            | Op::MulWide64(a, b)
            | Op::VStore { base: a, val: b, .. } => {
                r(a);
                r(b);
            }
            Op::Add128 { lo1, hi1, lo2, hi2 }
            | Op::Sub128 { lo1, hi1, lo2, hi2 }
            | Op::CarryingMul64 { a: lo1, b: hi1, carry: lo2, add: hi2 } => {
                r(lo1);
                r(hi1);
                r(lo2);
                r(hi2);
            }
            Op::VTernlog32 { a, b, c, .. }
            | Op::Select { cond: a, true_val: b, false_val: c, .. }
            | Op::Adc64 { lhs: a, rhs: b, carry: c }
            | Op::Sbb64 { lhs: a, rhs: b, borrow: c }
            | Op::VSha256Rnds2 { a, b, k: c } => {
                r(a);
                r(b);
                r(c);
            }
            Op::Call { args, .. } => {
                for a in args {
                    r(&mut a.val);
                }
            }
            Op::IndexedAddr { base: a, index: b, .. }
            | Op::Add(a, b)
            | Op::Sub(a, b)
            | Op::Mul(a, b)
            | Op::And(a, b)
            | Op::Or(a, b)
            | Op::Xor(a, b)
            | Op::Bextr { src: a, control: b }
            | Op::LaneShift { src: a, count: b, .. }
            | Op::Shl { lhs: a, rhs: b, .. }
            | Op::Shr { lhs: a, rhs: b, .. }
            | Op::Rol { lhs: a, rhs: b, .. }
            | Op::Ror { lhs: a, rhs: b, .. }
            | Op::Cmp { lhs: a, rhs: b, .. }
            | Op::VAdd32(a, b)
            | Op::VSub32(a, b)
            | Op::VCmpEq32(a, b)
            | Op::VXor(a, b)
            | Op::VAnd(a, b)
            | Op::VAndNot(a, b)
            | Op::VOr(a, b)
            | Op::VPshufb { lhs: a, mask: b }
            | Op::VAesEnc(a, b)
            | Op::VAesEncLast(a, b)
            | Op::VAesDec(a, b)
            | Op::VAesDecLast(a, b)
            | Op::VPclmulqdq { lhs: a, rhs: b, .. }
            | Op::VSha256Msg1(a, b)
            | Op::VSha256Msg2(a, b) => {
                r(a);
                r(b);
            }
        }
    }

    pub(crate) fn visit_uses(&self, mut f: impl FnMut(VReg)) {
        match self {
            Op::Arg { .. } | Op::StackArg { .. } | Op::Const(_) | Op::VArg { .. } | Op::VConst(_) => {}
            Op::Copy(v)
            | Op::Norm { src: v, .. }
            | Op::Neg(v)
            | Op::Not { src: v, .. }
            | Op::Count { src: v, .. }
            | Op::Bswap { src: v, .. }
            | Op::LeaScale { base: v, .. }
            | Op::Load { base: v, .. }
            | Op::VShl32 { lhs: v, .. }
            | Op::VShr32 { lhs: v, .. }
            | Op::VRol32 { lhs: v, .. }
            | Op::VLoad { base: v, .. }
            | Op::VAesImc(v)
            | Op::VAesKeygenAssist { src: v, .. }
            | Op::VBroadcast32(v)
            | Op::VExtract64 { src: v, .. } => f(*v),
            Op::Store { base: a, val: b, .. }
            | Op::MulWide64(a, b)
            | Op::VStore { base: a, val: b, .. } => {
                f(*a);
                f(*b);
            }
            Op::Add128 { lo1, hi1, lo2, hi2 }
            | Op::Sub128 { lo1, hi1, lo2, hi2 }
            | Op::CarryingMul64 { a: lo1, b: hi1, carry: lo2, add: hi2 } => {
                f(*lo1);
                f(*hi1);
                f(*lo2);
                f(*hi2);
            }
            Op::VTernlog32 { a, b, c, .. }
            | Op::Select { cond: a, true_val: b, false_val: c, .. }
            | Op::Adc64 { lhs: a, rhs: b, carry: c }
            | Op::Sbb64 { lhs: a, rhs: b, borrow: c }
            | Op::VSha256Rnds2 { a, b, k: c } => {
                f(*a);
                f(*b);
                f(*c);
            }
            Op::Call { args, .. } => {
                for a in args {
                    f(a.val);
                }
            }
            Op::IndexedAddr { base: a, index: b, .. }
            | Op::Add(a, b)
            | Op::Sub(a, b)
            | Op::Mul(a, b)
            | Op::And(a, b)
            | Op::Or(a, b)
            | Op::Xor(a, b)
            | Op::Bextr { src: a, control: b }
            | Op::LaneShift { src: a, count: b, .. }
            | Op::Shl { lhs: a, rhs: b, .. }
            | Op::Shr { lhs: a, rhs: b, .. }
            | Op::Rol { lhs: a, rhs: b, .. }
            | Op::Ror { lhs: a, rhs: b, .. }
            | Op::Cmp { lhs: a, rhs: b, .. }
            | Op::VAdd32(a, b)
            | Op::VSub32(a, b)
            | Op::VCmpEq32(a, b)
            | Op::VXor(a, b)
            | Op::VAnd(a, b)
            | Op::VAndNot(a, b)
            | Op::VOr(a, b)
            | Op::VPshufb { lhs: a, mask: b }
            | Op::VAesEnc(a, b)
            | Op::VAesEncLast(a, b)
            | Op::VAesDec(a, b)
            | Op::VAesDecLast(a, b)
            | Op::VPclmulqdq { lhs: a, rhs: b, .. }
            | Op::VSha256Msg1(a, b)
            | Op::VSha256Msg2(a, b) => {
                f(*a);
                f(*b);
            }
        }
    }
}

pub fn normalize_imm(val: u64, k: IntKind) -> Result<u64> {
    if k.bits == 0 || k.bits > 64 || !k.bits.is_power_of_two() || k.bits < 8 {
        return Err(CodegenError::UnsupportedBitWidth { bits: k.bits });
    }
    if k.bits == 64 {
        return Ok(val);
    }
    let shift = 64 - k.bits;
    if k.signed {
        Ok((((val << shift) as i64) >> shift) as u64)
    } else {
        Ok((val << shift) >> shift)
    }
}

/// Runs constant-time-preserving SSA optimizations:
#[allow(dead_code)]
fn ranges_overlap(off1: i32, size1: i32, off2: i32, size2: i32) -> bool {
    let end1 = off1.saturating_add(size1);
    let end2 = off2.saturating_add(size2);
    off1 < end2 && off2 < end1
}

#[allow(dead_code)]
fn forward_loads_and_dse(bb: &mut BasicBlock, kinds: &[Option<IntKind>]) {
    use std::collections::HashMap;
    let mut known: HashMap<(VReg, i32, u32), (VReg, IntKind)> = HashMap::new();
    let mut last_store: HashMap<(VReg, i32, u32), usize> = HashMap::new();

    for i in 0..bb.insts.len() {
        match bb.insts[i].op {
            Op::Load { base, offset, kind } => {
                if let Some(&(val, vk)) = known.get(&(base, offset, kind.bits))
                    && !kind.is_vec
                    && !vk.is_vec
                    && kind.signed == vk.signed
                    && kind.is_bool == vk.is_bool
                {
                    bb.insts[i].op = Op::Copy(val);
                } else {
                    let sz = (kind.bits / 8).max(1) as i32;
                    last_store.retain(|&(b2, off2, bits2), _| {
                        b2 == base && !ranges_overlap(offset, sz, off2, (bits2 / 8).max(1) as i32)
                    });
                    known.insert((base, offset, kind.bits), (bb.insts[i].dst, kind));
                }
            }
            Op::Store { base, offset, val, kind } => {
                let sz = (kind.bits / 8).max(1) as i32;
                if let Some(prev_idx) = last_store.remove(&(base, offset, kind.bits)) {
                    bb.insts[prev_idx].op = Op::Const(0);
                }
                last_store.retain(|&(b2, off2, bits2), _| {
                    b2 == base && !ranges_overlap(offset, sz, off2, (bits2 / 8).max(1) as i32)
                });
                last_store.insert((base, offset, kind.bits), i);
                known.retain(|&(b2, off2, bits2), _| {
                    b2 == base && !ranges_overlap(offset, sz, off2, (bits2 / 8).max(1) as i32)
                });
                if let Some(vk) = kinds[val.0 as usize]
                    && !kind.is_vec
                    && !vk.is_vec
                    && vk.bits == kind.bits
                    && vk.signed == kind.signed
                    && vk.is_bool == kind.is_bool
                {
                    known.insert((base, offset, kind.bits), (val, vk));
                }
            }
            Op::VLoad { .. } => {
                last_store.clear();
            }
            Op::VStore { .. } | Op::Call { .. } => {
                known.clear();
                last_store.clear();
            }
            _ => {}
        }
    }
}

/// Performs block merging, XOR-tree cancellation, constant folding, identity simplification,
/// copy propagation, DCE, and loop-invariant code motion.
fn fuse_carry_chains(func: &mut FuncIr) {
    use std::collections::HashMap;
    for bb in &mut func.blocks {
        let mut const_zero: HashMap<VReg, bool> = HashMap::new();
        let mut unwrap_map: HashMap<VReg, VReg> = HashMap::new();
        // dst2 -> (inst_idx, is_sub, lhs, rhs, carry_or_borrow)
        let mut step_by_c: HashMap<VReg, (usize, bool, VReg, VReg, VReg)> = HashMap::new();
        // dst -> dst2 for 0-carry step1
        let mut s1_to_c1: HashMap<VReg, VReg> = HashMap::new();

        let resolve = |mut v: VReg, map: &HashMap<VReg, VReg>| -> VReg {
            for _ in 0..8 {
                if let Some(&prev) = map.get(&v) {
                    v = prev;
                } else {
                    break;
                }
            }
            v
        };

        let mut replacements: Vec<(usize, Op, Option<VReg>)> = Vec::new();

        for (idx, inst) in bb.insts.iter().enumerate() {
            match inst.op {
                Op::Const(0) => {
                    const_zero.insert(inst.dst, true);
                }
                Op::Copy(s) | Op::Norm { src: s, .. } => {
                    unwrap_map.insert(inst.dst, s);
                    if const_zero.contains_key(&s) {
                        const_zero.insert(inst.dst, true);
                    }
                }
                Op::Adc64 { lhs, rhs, carry } if const_zero.contains_key(&carry) => {
                    if let Some(c2) = inst.dst2 {
                        let s1 = resolve(lhs, &unwrap_map);
                        if s1_to_c1.contains_key(&s1) {
                            step_by_c.insert(c2, (idx, false, s1, rhs, carry));
                        } else {
                            s1_to_c1.insert(inst.dst, c2);
                            step_by_c.insert(c2, (idx, false, lhs, rhs, carry));
                        }
                    }
                }
                Op::Sbb64 { lhs, rhs, borrow } if const_zero.contains_key(&borrow) => {
                    if let Some(c2) = inst.dst2 {
                        let s1 = resolve(lhs, &unwrap_map);
                        if s1_to_c1.contains_key(&s1) {
                            step_by_c.insert(c2, (idx, true, s1, rhs, borrow));
                        } else {
                            s1_to_c1.insert(inst.dst, c2);
                            step_by_c.insert(c2, (idx, true, lhs, rhs, borrow));
                        }
                    }
                }
                Op::Or(x, y) => {
                    let rx = resolve(x, &unwrap_map);
                    let ry = resolve(y, &unwrap_map);
                    let pair = match (step_by_c.get(&rx), step_by_c.get(&ry)) {
                        (Some(a), Some(b)) if a.0 < b.0 => Some((*a, *b)),
                        (Some(a), Some(b)) if b.0 < a.0 => Some((*b, *a)),
                        _ => None,
                    };
                    if let Some(((idx1, sub1, a, b, _), (idx2, sub2, s1, c_in_ext, _))) = pair
                        && sub1 == sub2
                        && s1 == bb.insts[idx1].dst
                        && let Some(c2) = bb.insts[idx2].dst2
                    {
                        let c_in = resolve(c_in_ext, &unwrap_map);
                        let fused = if sub1 {
                            Op::Sbb64 { lhs: a, rhs: b, borrow: c_in }
                        } else {
                            Op::Adc64 { lhs: a, rhs: b, carry: c_in }
                        };
                        replacements.push((idx2, fused, Some(c2)));
                        replacements.push((idx, Op::Copy(c2), None));
                    }
                }
                _ => {}
            }
        }

        for (idx, op, dst2) in replacements {
            bb.insts[idx].op = op;
            if dst2.is_some() {
                bb.insts[idx].dst2 = dst2;
            }
        }
    }
}

pub fn optimize(func: &mut FuncIr) -> Result<()> {
    merge_blocks(func);
    fuse_carry_chains(func);
    cancel_xor_trees(func);

    let n = func.next_vreg as usize;
    let mut remap: Vec<VReg> = (0..func.next_vreg).map(VReg).collect();
    let mut consts: Vec<Option<u64>> = vec![None; n];
    let mut kinds: Vec<Option<IntKind>> = vec![None; n];

    for bb in &func.blocks {
        for &(v, k) in &bb.params {
            kinds[v.0 as usize] = Some(k);
        }
        for inst in &bb.insts {
            kinds[inst.dst.0 as usize] = Some(inst.kind);
        }
    }

    for bb in &mut func.blocks {
        let mut defs: Vec<Option<usize>> = vec![None; n];
        for i in 0..bb.insts.len() {
            bb.insts[i].op.remap(&remap);
            let kind = bb.insts[i].kind;
            let dst = bb.insts[i].dst;
            kinds[dst.0 as usize] = Some(kind);

            let simplified = simplify_op(&bb.insts[i].op, kind, &consts, &kinds, &defs, &bb.insts)?;
            bb.insts[i].op = simplified;
            defs[dst.0 as usize] = Some(i);

            match bb.insts[i].op {
                Op::Copy(src) => remap[dst.0 as usize] = src,
                Op::Const(c) => consts[dst.0 as usize] = Some(c),
                _ => {}
            }
        }
        bb.term.remap(&remap);
    }

    // Dead code elimination (reverse pass over SSA).
    let mut used = vec![false; n];
    for bb in &func.blocks {
        bb.term.visit_uses(|v| used[v.0 as usize] = true);
    }
    // Iterate until fixed point for loop-carried uses across back-edges.
    loop {
        let mut changed = false;
        for bb in func.blocks.iter().rev() {
            for inst in bb.insts.iter().rev() {
                let dst2_used = inst.dst2.is_some_and(|d| used[d.0 as usize]);
                if used[inst.dst.0 as usize]
                    || dst2_used
                    || matches!(inst.op, Op::Store { .. } | Op::VStore { .. } | Op::Call { .. })
                {
                    inst.op.visit_uses(|v| {
                        if !used[v.0 as usize] {
                            used[v.0 as usize] = true;
                            changed = true;
                        }
                    });
                }
            }
        }
        if !changed {
            break;
        }
    }

    for bb in &mut func.blocks {
        let mut keep = vec![false; bb.insts.len()];
        for (i, inst) in bb.insts.iter().enumerate() {
            let dst2_used = inst.dst2.is_some_and(|d| used[d.0 as usize]);
            keep[i] = used[inst.dst.0 as usize]
                || dst2_used
                || matches!(inst.op, Op::Store { .. } | Op::VStore { .. } | Op::Call { .. });
        }
        let mut idx = 0;
        bb.insts.retain(|_| {
            let k = keep[idx];
            idx += 1;
            k
        });
    }

    let final_n = func.next_vreg as usize;
    for bb in &mut func.blocks {
        schedule_block(&mut bb.insts, final_n);
    }

    Ok(())
}

fn compact_blocks(func: &mut FuncIr) {
    let total = func.blocks.len();
    if total <= 1 {
        return;
    }
    let mut visited = vec![false; total];
    let mut post = Vec::with_capacity(total);
    fn dfs_post(b: usize, blocks: &[BasicBlock], visited: &mut [bool], post: &mut Vec<usize>) {
        if visited[b] {
            return;
        }
        visited[b] = true;
        match blocks[b].term {
            Terminator::Goto { target, .. } => dfs_post(target.0 as usize, blocks, visited, post),
            Terminator::Branch { then_bb, else_bb, .. } => {
                dfs_post(else_bb.0 as usize, blocks, visited, post);
                dfs_post(then_bb.0 as usize, blocks, visited, post);
            }
            Terminator::Return { .. } => {}
        }
        post.push(b);
    }
    dfs_post(0, &func.blocks, &mut visited, &mut post);
    post.reverse();
    let mut old_to_new = vec![0u32; total];
    for (new_i, &old_i) in post.iter().enumerate() {
        old_to_new[old_i] = new_i as u32;
    }
    let mut old_blocks: Vec<Option<BasicBlock>> = func.blocks.drain(..).map(Some).collect();
    for &old_i in &post {
        let mut bb = old_blocks[old_i].take().unwrap();
        match &mut bb.term {
            Terminator::Goto { target, .. } => target.0 = old_to_new[target.0 as usize],
            Terminator::Branch { then_bb, else_bb, .. } => {
                then_bb.0 = old_to_new[then_bb.0 as usize];
                else_bb.0 = old_to_new[else_bb.0 as usize];
            }
            Terminator::Return { .. } => {}
        }
        func.blocks.push(bb);
    }
}

/// Merges `bb_a -> Goto(bb_b)` when `bb_b` has a single predecessor (`bb_a`).
fn merge_blocks(func: &mut FuncIr) {
    let n = func.blocks.len();
    if n <= 1 {
        return;
    }
    let mut preds = vec![0usize; n];
    preds[0] = 1; // keep entry block as root
    for bb in &func.blocks {
        match bb.term {
            Terminator::Goto { target, .. } => preds[target.0 as usize] += 1,
            Terminator::Branch { then_bb, else_bb, .. } => {
                preds[then_bb.0 as usize] += 1;
                preds[else_bb.0 as usize] += 1;
            }
            Terminator::Return { .. } => {}
        }
    }

    let mut merged_any = false;
    let mut i = 0;
    while i < func.blocks.len() {
        if let Terminator::Goto { target, args } = func.blocks[i].term.clone() {
            let t = target.0 as usize;
            if t != i && preds[t] == 1 {
                let bb_t = std::mem::replace(
                    &mut func.blocks[t],
                    BasicBlock {
                        params: Vec::new(),
                        insts: Vec::new(),
                        term: Terminator::Return { ret: None, ret2: None },
                    },
                );
                preds[t] = 0;
                for ((param, kind), arg) in bb_t.params.into_iter().zip(args) {
                    func.blocks[i].insts.push(Inst {
                        dst: param,
                        dst2: None,
                        op: Op::Copy(arg),
                        kind,
                    });
                }
                func.blocks[i].insts.extend(bb_t.insts);
                func.blocks[i].term = bb_t.term;
                merged_any = true;
                continue;
            }
        }
        i += 1;
    }
    if merged_any {
        compact_blocks(func);
    }
}

/// Flattens intra-block `Op::Xor` trees and cancels duplicate terms mod 2.
pub(crate) fn cancel_xor_trees(func: &mut FuncIr) {
    fn mask_for(bits: u32) -> u64 {
        if bits >= 64 { u64::MAX } else { (1u64 << bits) - 1 }
    }

    for bb in &mut func.blocks {
        let mut def_idx: std::collections::HashMap<VReg, usize> = std::collections::HashMap::new();
        for (i, inst) in bb.insts.iter().enumerate() {
            def_idx.insert(inst.dst, i);
        }

        let mut new_insts = Vec::with_capacity(bb.insts.len());
        for inst in bb.insts.iter() {
            let Op::Xor(lhs, rhs) = inst.op else {
                new_insts.push(inst.clone());
                continue;
            };
            let bits = inst.kind.bits;
            let mask = mask_for(bits);
            let mut terms: Vec<VReg> = Vec::new();
            let mut const_acc: u64 = 0;
            let mut raw_leaves: usize = 0;

            fn collect(
                v: VReg,
                bits: u32,
                mask: u64,
                insts: &[Inst],
                def_idx: &std::collections::HashMap<VReg, usize>,
                terms: &mut Vec<VReg>,
                const_acc: &mut u64,
                raw_leaves: &mut usize,
                depth: usize,
            ) {
                if depth < 32
                    && let Some(&idx) = def_idx.get(&v)
                    && insts[idx].kind.bits == bits
                {
                    match insts[idx].op {
                        Op::Xor(a, b) => {
                            collect(a, bits, mask, insts, def_idx, terms, const_acc, raw_leaves, depth + 1);
                            collect(b, bits, mask, insts, def_idx, terms, const_acc, raw_leaves, depth + 1);
                            return;
                        }
                        Op::Not { src, is_bool: false } => {
                            *const_acc ^= mask;
                            collect(src, bits, mask, insts, def_idx, terms, const_acc, raw_leaves, depth + 1);
                            return;
                        }
                        Op::Const(c) => {
                            *const_acc ^= c & mask;
                            *raw_leaves += 1;
                            return;
                        }
                        _ => {}
                    }
                }
                *raw_leaves += 1;
                terms.push(v);
            }

            collect(lhs, bits, mask, &bb.insts, &def_idx, &mut terms, &mut const_acc, &mut raw_leaves, 0);
            collect(rhs, bits, mask, &bb.insts, &def_idx, &mut terms, &mut const_acc, &mut raw_leaves, 0);

            let mut odd_terms: Vec<VReg> = Vec::new();
            for &t in &terms {
                if let Some(pos) = odd_terms.iter().position(|&x| x == t) {
                    odd_terms.remove(pos);
                } else {
                    odd_terms.push(t);
                }
            }

            let new_leaves = odd_terms.len() + usize::from(const_acc != 0);
            if new_leaves >= raw_leaves {
                new_insts.push(inst.clone());
                continue;
            }

            if odd_terms.is_empty() {
                new_insts.push(Inst {
                    dst: inst.dst,
                    dst2: None,
                    op: Op::Const(const_acc),
                    kind: inst.kind,
                });
            } else if odd_terms.len() == 1 && const_acc == 0 {
                new_insts.push(Inst {
                    dst: inst.dst,
                    dst2: None,
                    op: Op::Copy(odd_terms[0]),
                    kind: inst.kind,
                });
            } else if odd_terms.len() == 1 && const_acc == mask {
                new_insts.push(Inst {
                    dst: inst.dst,
                    dst2: None,
                    op: Op::Not { src: odd_terms[0], is_bool: false },
                    kind: inst.kind,
                });
            } else {
                let mut acc = odd_terms[0];
                let need_const_tail = const_acc != 0;
                for (ti, &t) in odd_terms[1..].iter().enumerate() {
                    let is_last = ti + 2 == odd_terms.len() && !need_const_tail;
                    let dst = if is_last {
                        inst.dst
                    } else {
                        let v = VReg(func.next_vreg);
                        func.next_vreg += 1;
                        v
                    };
                    new_insts.push(Inst {
                        dst,
                        dst2: None,
                        op: Op::Xor(acc, t),
                        kind: inst.kind,
                    });
                    acc = dst;
                }
                if need_const_tail {
                    if const_acc == mask {
                        new_insts.push(Inst {
                            dst: inst.dst,
                            dst2: None,
                            op: Op::Not { src: acc, is_bool: false },
                            kind: inst.kind,
                        });
                    } else {
                        let cv = VReg(func.next_vreg);
                        func.next_vreg += 1;
                        new_insts.push(Inst {
                            dst: cv,
                            dst2: None,
                            op: Op::Const(const_acc),
                            kind: inst.kind,
                        });
                        new_insts.push(Inst {
                            dst: inst.dst,
                            dst2: None,
                            op: Op::Xor(acc, cv),
                            kind: inst.kind,
                        });
                    }
                }
            }
        }
        bb.insts = new_insts;
    }
}

/// Hoists loop-invariant pure operations (excluding scalar `Const`, which folds as an immediate)
/// and loads (when the loop has no stores/calls) into single-entry `Goto` preheaders.
#[allow(dead_code)]
pub fn licm(func: &mut FuncIr) {
    let n = func.blocks.len();
    if n <= 1 {
        return;
    }
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (bi, bb) in func.blocks.iter().enumerate() {
        match bb.term {
            Terminator::Goto { target, .. } => preds[target.0 as usize].push(bi),
            Terminator::Branch { then_bb, else_bb, .. } => {
                preds[then_bb.0 as usize].push(bi);
                preds[else_bb.0 as usize].push(bi);
            }
            Terminator::Return { .. } => {}
        }
    }

    // Compute dominator sets: dom[b][d] == true iff d dominates b.
    let mut dom = vec![vec![true; n]; n];
    for d in 1..n {
        dom[0][d] = false;
    }
    loop {
        let mut changed = false;
        for b in 1..n {
            if preds[b].is_empty() {
                continue;
            }
            for d in 0..n {
                let new_val = if d == b {
                    true
                } else {
                    preds[b].iter().all(|&p| dom[p][d])
                };
                if dom[b][d] != new_val {
                    dom[b][d] = new_val;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Collect back-edges u -> h where h dominates u.
    let mut back_edges: Vec<(usize, usize)> = Vec::new();
    for (u, bb) in func.blocks.iter().enumerate() {
        match bb.term {
            Terminator::Goto { target, .. } if dom[u][target.0 as usize] => {
                back_edges.push((u, target.0 as usize));
            }
            Terminator::Branch { then_bb, else_bb, .. } => {
                if dom[u][then_bb.0 as usize] {
                    back_edges.push((u, then_bb.0 as usize));
                }
                if dom[u][else_bb.0 as usize] {
                    back_edges.push((u, else_bb.0 as usize));
                }
            }
            _ => {}
        }
    }

    let mut base_arg: Vec<Option<usize>> = vec![None; func.next_vreg as usize];
    let mut exact_arg: Vec<Option<usize>> = vec![None; func.next_vreg as usize];
    for bb in &func.blocks {
        for inst in &bb.insts {
            exact_arg[inst.dst.0 as usize] = match inst.op {
                Op::Arg { reg_idx } => Some(reg_idx),
                Op::Copy(s) | Op::Norm { src: s, .. } => exact_arg[s.0 as usize],
                _ => None,
            };
            base_arg[inst.dst.0 as usize] = match inst.op {
                Op::Arg { reg_idx } => Some(reg_idx),
                Op::Copy(s) | Op::Norm { src: s, .. } => base_arg[s.0 as usize],
                Op::IndexedAddr { base, .. } => base_arg[base.0 as usize],
                Op::Add(a, b) => match (base_arg[a.0 as usize], base_arg[b.0 as usize]) {
                    (Some(r), None) | (None, Some(r)) => Some(r),
                    _ => None,
                },
                _ => None,
            };
        }
    }

    for (u, h) in back_edges {
        let mut in_loop = vec![false; n];
        in_loop[h] = true;
        let mut stack = vec![u];
        while let Some(b) = stack.pop() {
            if !in_loop[b] {
                in_loop[b] = true;
                for &p in &preds[b] {
                    if !in_loop[p] {
                        stack.push(p);
                    }
                }
            }
        }

        // Find unique outside predecessor `pre` ending in `Goto(h)`.
        let outside_preds: Vec<usize> = preds[h].iter().copied().filter(|&p| !in_loop[p]).collect();
        if outside_preds.len() != 1 || h == 0 {
            continue;
        }
        let pre = outside_preds[0];
        if !matches!(func.blocks[pre].term, Terminator::Goto { target, .. } if target.0 as usize == h) {
            continue;
        }

        let mut has_calls = false;
        let mut all_stored_regs: u32 = 0;
        let mut var_stored_regs: u32 = 0;
        let mut fixed_stores: Vec<(usize, i32, i32)> = Vec::new();
        let mut store_may_alias_all = false;
        for (b, &in_l) in in_loop.iter().enumerate() {
            if !in_l {
                continue;
            }
            for inst in &func.blocks[b].insts {
                match inst.op {
                    Op::Call { .. } => has_calls = true,
                    Op::Store { base, offset, kind, .. } => {
                        let sz = (kind.bits / 8).max(1) as i32;
                        if let Some(r) = exact_arg[base.0 as usize] && r < 6 {
                            all_stored_regs |= 1 << r;
                            fixed_stores.push((r, offset, sz));
                        } else if let Some(r) = base_arg[base.0 as usize] && r < 6 {
                            all_stored_regs |= 1 << r;
                            var_stored_regs |= 1 << r;
                        } else {
                            store_may_alias_all = true;
                        }
                    }
                    Op::VStore { base, offset, .. } => {
                        let sz = (inst.kind.bits / 8).max(1) as i32;
                        if let Some(r) = exact_arg[base.0 as usize] && r < 6 {
                            all_stored_regs |= 1 << r;
                            fixed_stores.push((r, offset, sz));
                        } else if let Some(r) = base_arg[base.0 as usize] && r < 6 {
                            all_stored_regs |= 1 << r;
                            var_stored_regs |= 1 << r;
                        } else {
                            store_may_alias_all = true;
                        }
                    }
                    _ => {}
                }
            }
        }

        let mut defined_in_loop = vec![false; func.next_vreg as usize];
        for (b, &in_l) in in_loop.iter().enumerate() {
            if !in_l {
                continue;
            }
            for &(p, _) in &func.blocks[b].params {
                defined_in_loop[p.0 as usize] = true;
            }
            for inst in &func.blocks[b].insts {
                defined_in_loop[inst.dst.0 as usize] = true;
                if let Some(d2) = inst.dst2 {
                    defined_in_loop[d2.0 as usize] = true;
                }
            }
        }

        loop {
            let mut hoisted_any = false;
            let mut hoisted = Vec::new();
            for b in 0..n {
                if !in_loop[b] {
                    continue;
                }
                let mut b_hoisted = false;
                let mut keep = vec![true; func.blocks[b].insts.len()];
                for (idx, inst) in func.blocks[b].insts.iter().enumerate() {
                    let is_pure = !matches!(
                        inst.op,
                        Op::Arg { .. }
                            | Op::StackArg { .. }
                            | Op::VArg { .. }
                            | Op::Const(_)
                            | Op::Store { .. }
                            | Op::VStore { .. }
                            | Op::Call { .. }
                            | Op::Load { .. }
                            | Op::VLoad { .. }
                    );
                    let can_hoist_load = |base: VReg, offset: i32, load_bytes: u32| -> bool {
                        if has_calls {
                            return false;
                        }
                        let alias_ok = if all_stored_regs == 0 && !store_may_alias_all {
                            true
                        } else if !store_may_alias_all
                            && let Some(lr) = base_arg[base.0 as usize]
                            && lr < 6
                        {
                            let other_regs = all_stored_regs & !(1 << lr);
                            let other_disjoint = other_regs == 0
                                || (func.noalias_arg_regs & (1 << lr)) != 0
                                || (other_regs & !func.noalias_arg_regs) == 0;
                            let same_disjoint = (all_stored_regs & (1 << lr)) == 0
                                || (exact_arg[base.0 as usize] == Some(lr)
                                    && (var_stored_regs & (1 << lr)) == 0
                                    && !fixed_stores.iter().any(|&(sr, soff, ssz)| {
                                        sr == lr && ranges_overlap(offset, load_bytes as i32, soff, ssz)
                                    }));
                            other_disjoint && same_disjoint
                        } else {
                            false
                        };
                        if !alias_ok {
                            return false;
                        }
                        if b == h {
                            return true;
                        }
                        offset >= 0
                            && matches!(base_arg[base.0 as usize], Some(lr) if lr < 6
                                && (offset as u64) + u64::from(load_bytes) <= u64::from(func.deref_arg_bytes[lr]))
                    };
                    let is_hoistable_load = match inst.op {
                        Op::Load { base, offset, kind } => {
                            can_hoist_load(base, offset, (kind.bits / 8).max(1))
                        }
                        Op::VLoad { base, offset } => {
                            can_hoist_load(base, offset, (inst.kind.bits / 8).max(1))
                        }
                        _ => false,
                    };
                    if !(is_pure || is_hoistable_load) || inst.dst2.is_some() {
                        continue;
                    }
                    let mut all_invariant = true;
                    inst.op.visit_uses(|v| {
                        if defined_in_loop[v.0 as usize] {
                            all_invariant = false;
                        }
                    });
                    if all_invariant {
                        keep[idx] = false;
                        defined_in_loop[inst.dst.0 as usize] = false;
                        hoisted.push(inst.clone());
                        b_hoisted = true;
                        hoisted_any = true;
                    }
                }
                if b_hoisted {
                    let mut k_idx = 0;
                    func.blocks[b].insts.retain(|_| {
                        let k = keep[k_idx];
                        k_idx += 1;
                        k
                    });
                }
            }
            func.blocks[pre].insts.extend(hoisted);
            if !hoisted_any {
                break;
            }
        }
    }
}

fn op_latency(op: &Op) -> u32 {
    match op {
        Op::Arg { .. } | Op::StackArg { .. } | Op::VArg { .. } | Op::Const(_) | Op::VConst(_) | Op::Copy(_) => 0,
        Op::Mul(_, _) | Op::MulWide64(_, _) | Op::CarryingMul64 { .. } => 3,
        Op::Load { .. } | Op::VLoad { .. } => 4,
        _ => 1,
    }
}

fn schedule_block(insts: &mut Vec<Inst>, next_vreg: usize) {
    let m = insts.len();
    if m <= 2 {
        return;
    }
    let mut def_inst = vec![usize::MAX; next_vreg];
    for (i, inst) in insts.iter().enumerate() {
        def_inst[inst.dst.0 as usize] = i;
        if let Some(d2) = inst.dst2 {
            def_inst[d2.0 as usize] = i;
        }
    }

    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); m];
    let mut indegree = vec![0usize; m];
    let mut add_edge = |u: usize, v: usize| {
        if u != v && !succs[u].contains(&v) {
            succs[u].push(v);
            indegree[v] += 1;
        }
    };

    let mut last_store: Option<usize> = None;
    let mut loads_since_store: Vec<usize> = Vec::new();
    for (i, inst) in insts.iter().enumerate() {
        inst.op.visit_uses(|v| {
            let u = def_inst[v.0 as usize];
            if u != usize::MAX {
                add_edge(u, i);
            }
        });
        match inst.op {
            Op::Load { .. } | Op::VLoad { .. } => {
                if let Some(s) = last_store {
                    add_edge(s, i);
                }
                loads_since_store.push(i);
            }
            Op::Store { .. } | Op::VStore { .. } => {
                if let Some(s) = last_store {
                    add_edge(s, i);
                }
                for &l in &loads_since_store {
                    add_edge(l, i);
                }
                loads_since_store.clear();
                last_store = Some(i);
            }
            _ => {}
        }
    }

    let mut height = vec![0u32; m];
    for i in (0..m).rev() {
        let max_succ = succs[i].iter().map(|&s| height[s]).max().unwrap_or(0);
        height[i] = op_latency(&insts[i].op) + max_succ;
    }

    let mut ready: Vec<usize> = (0..m).filter(|&i| indegree[i] == 0).collect();
    let mut order = Vec::with_capacity(m);
    while !ready.is_empty() {
        let best_pos = ready
            .iter()
            .enumerate()
            .max_by_key(|&(_, &idx)| {
                let is_arg = matches!(insts[idx].op, Op::Arg { .. } | Op::VArg { .. });
                (is_arg, height[idx], std::cmp::Reverse(idx))
            })
            .map(|(pos, _)| pos)
            .unwrap();
        let u = ready.swap_remove(best_pos);
        order.push(u);
        for &v in &succs[u] {
            indegree[v] -= 1;
            if indegree[v] == 0 {
                ready.push(v);
            }
        }
    }

    let old = std::mem::take(insts);
    let mut slots: Vec<Option<Inst>> = old.into_iter().map(Some).collect();
    *insts = order.into_iter().map(|idx| slots[idx].take().unwrap()).collect();
}

fn simplify_op(
    op: &Op,
    kind: IntKind,
    consts: &[Option<u64>],
    kinds: &[Option<IntKind>],
    defs: &[Option<usize>],
    insts: &[Inst],
) -> Result<Op> {
    let c = |v: VReg| consts[v.0 as usize];
    let def_op = |v: VReg| defs[v.0 as usize].map(|idx| &insts[idx].op);

    let out = match *op {
        Op::Norm { src, kind: target } => {
            if let Some(val) = c(src) {
                Op::Const(normalize_imm(val, target)?)
            } else if target.bits < 64 && (target.signed || target.bits < 32)
                && let Some(Op::Shl { rhs, .. } | Op::Shr { rhs, .. }) = def_op(src)
                && c(*rhs).is_none()
            {
                Op::Norm { src, kind: target }
            } else if kinds[src.0 as usize] == Some(target) {
                Op::Copy(src)
            } else {
                Op::Norm { src, kind: target }
            }
        }
        Op::Neg(v) => {
            if let Some(val) = c(v) {
                Op::Const(normalize_imm(val.wrapping_neg(), kind)?)
            } else if let Some(Op::Neg(inner)) = def_op(v) {
                Op::Copy(*inner)
            } else {
                Op::Neg(v)
            }
        }
        Op::Not { src, is_bool } => {
            if let Some(val) = c(src) {
                let res = if is_bool { val ^ 1 } else { !val };
                Op::Const(normalize_imm(res, kind)?)
            } else if let Some(Op::Not { src: inner, is_bool: inner_bool }) = def_op(src)
                && *inner_bool == is_bool
            {
                Op::Copy(*inner)
            } else {
                Op::Not { src, is_bool }
            }
        }
        Op::Add(a, b) => match (c(a), c(b)) {
            (Some(x), Some(y)) => Op::Const(normalize_imm(x.wrapping_add(y), kind)?),
            (Some(0), _) => Op::Copy(b),
            (_, Some(0)) => Op::Copy(a),
            _ => Op::Add(a, b),
        },
        Op::Sub(a, b) => match (c(a), c(b)) {
            (Some(x), Some(y)) => Op::Const(normalize_imm(x.wrapping_sub(y), kind)?),
            (_, Some(0)) => Op::Copy(a),
            (Some(0), _) => Op::Neg(b),
            _ if a == b => Op::Const(0),
            _ => Op::Sub(a, b),
        },
        Op::Mul(a, b) => match (c(a), c(b)) {
            (Some(x), Some(y)) => Op::Const(normalize_imm(x.wrapping_mul(y), kind)?),
            (Some(0), _) | (_, Some(0)) => Op::Const(0),
            (Some(1), _) => Op::Copy(b),
            (_, Some(1)) => Op::Copy(a),
            _ => Op::Mul(a, b),
        },
        Op::And(a, b) => match (c(a), c(b)) {
            (Some(x), Some(y)) => Op::Const(normalize_imm(x & y, kind)?),
            (Some(0), _) | (_, Some(0)) => Op::Const(0),
            _ if a == b => Op::Copy(a),
            _ => Op::And(a, b),
        },
        Op::Or(a, b) => match (c(a), c(b)) {
            (Some(x), Some(y)) => Op::Const(normalize_imm(x | y, kind)?),
            (Some(0), _) => Op::Copy(b),
            (_, Some(0)) => Op::Copy(a),
            _ if a == b => Op::Copy(a),
            _ => Op::Or(a, b),
        },
        Op::Xor(a, b) => match (c(a), c(b)) {
            (Some(x), Some(y)) => Op::Const(normalize_imm(x ^ y, kind)?),
            (Some(0), _) => Op::Copy(b),
            (_, Some(0)) => Op::Copy(a),
            _ if a == b => Op::Const(0),
            _ => Op::Xor(a, b),
        },
        Op::Shl { lhs, rhs, bits } => match (c(lhs), c(rhs)) {
            (Some(x), Some(y)) => {
                let sh = (y as u32) & (bits - 1);
                Op::Const(normalize_imm(x.wrapping_shl(sh), kind)?)
            }
            (_, Some(y)) if ((y as u32) & (bits - 1)) == 0 => Op::Copy(lhs),
            _ => Op::Shl { lhs, rhs, bits },
        },
        Op::Shr { lhs, rhs, bits, signed } => match (c(lhs), c(rhs)) {
            (Some(x), Some(y)) => {
                let sh = (y as u32) & (bits - 1);
                let res = if signed { ((x as i64).wrapping_shr(sh)) as u64 } else { x.wrapping_shr(sh) };
                Op::Const(normalize_imm(res, kind)?)
            }
            (_, Some(y)) if ((y as u32) & (bits - 1)) == 0 => Op::Copy(lhs),
            _ => Op::Shr { lhs, rhs, bits, signed },
        },
        _ => op.clone(),
    };
    Ok(out)
}

/// Vectorizes canonical single-block `while i < n { diff |= *a.add(i) ^ *b.add(i); i += 1; }`
/// byte-slice reduction loops into a 16-byte SSE2/AVX loop + horizontal OR + scalar tail.
pub fn vectorize_byte_xor_or_loops(func: &mut FuncIr) {
    let n_blocks = func.blocks.len();
    if n_blocks < 3 {
        return;
    }

    let u64_k = IntKind { bits: 64, signed: false, is_bool: false, is_vec: false };
    let u8_k = IntKind { bits: 8, signed: false, is_bool: false, is_vec: false };
    let bool_k = IntKind { bits: 8, signed: false, is_bool: true, is_vec: false };

    let mut consts: Vec<Option<u64>> = vec![None; func.next_vreg as usize];
    for bb in &func.blocks {
        for inst in &bb.insts {
            if let Op::Const(c) = inst.op {
                consts[inst.dst.0 as usize] = Some(c);
            }
        }
    }

    for h_idx in 0..n_blocks {
        let (h_params, cond_v, b_idx, then_args, exit_idx) = {
            let hb = &func.blocks[h_idx];
            if hb.params.len() < 2 {
                continue;
            }
            let Terminator::Branch { cond, then_bb, ref then_args, else_bb, .. } = hb.term else {
                continue;
            };
            (hb.params.clone(), cond, then_bb.0 as usize, then_args.clone(), else_bb.0 as usize)
        };
        if b_idx == h_idx || exit_idx == h_idx || b_idx >= n_blocks {
            continue;
        }
        let b_params = func.blocks[b_idx].params.clone();
        if b_params.len() != then_args.len() {
            continue;
        }
        let back_args = match func.blocks[b_idx].term {
            Terminator::Goto { target, ref args } if target.0 as usize == h_idx && args.len() == h_params.len() => {
                args.clone()
            }
            _ => continue,
        };

        let mut cmp_info = None;
        for inst in &func.blocks[h_idx].insts {
            if inst.dst == cond_v
                && let Op::Cmp { cond: CmpCond::Lt, signed: false, lhs, rhs } = inst.op
            {
                cmp_info = Some((lhs, rhs));
            }
        }
        let Some((i_param_h, n_vreg)) = cmp_info else {
            continue;
        };
        let Some(i_slot) = h_params.iter().position(|&(v, k)| v == i_param_h && k.bits == 64 && !k.is_vec) else {
            continue;
        };
        // Find the single u8 accumulator param that changes in back_args; all other params must pass through unchanged.
        let mut acc_slot = None;
        let mut all_others_invariant = true;
        for (m, &(hp, hk)) in h_params.iter().enumerate() {
            if m == i_slot {
                continue;
            }
            if then_args[m] != hp {
                all_others_invariant = false;
                break;
            }
            if back_args[m] != b_params[m].0 {
                if hk.bits == 8 && !hk.is_vec && acc_slot.is_none() {
                    acc_slot = Some(m);
                } else {
                    all_others_invariant = false;
                    break;
                }
            }
        }
        let (Some(acc_slot), true) = (acc_slot, all_others_invariant) else {
            continue;
        };

        let i_param_b = b_params[i_slot].0;
        let acc_param_b = b_params[acc_slot].0;
        let i_next_arg = back_args[i_slot];
        let acc_next_arg = back_args[acc_slot];

        let body = &func.blocks[b_idx];
        if body.insts.iter().any(|inst| {
            matches!(inst.op, Op::Store { .. } | Op::VStore { .. } | Op::Call { .. })
        }) {
            continue;
        }

        let mut def_map: Vec<Option<&Op>> = vec![None; func.next_vreg as usize];
        for inst in &body.insts {
            def_map[inst.dst.0 as usize] = Some(&inst.op);
        }

        let is_i_plus_1 = matches!(
            def_map[i_next_arg.0 as usize],
            Some(Op::Add(a, b)) if (*a == i_param_b && consts[b.0 as usize] == Some(1))
                || (*b == i_param_b && consts[a.0 as usize] == Some(1))
        );
        if !is_i_plus_1 {
            continue;
        }

        let unwrap_norm = |v: VReg| -> VReg {
            match def_map[v.0 as usize] {
                Some(Op::Norm { src, .. }) => *src,
                _ => v,
            }
        };
        let or_src = unwrap_norm(acc_next_arg);
        let Some(Op::Or(oa, ob)) = def_map[or_src.0 as usize] else {
            continue;
        };
        let xor_v = if *oa == acc_param_b {
            *ob
        } else if *ob == acc_param_b {
            *oa
        } else {
            continue;
        };
        let xor_src = unwrap_norm(xor_v);
        let Some(Op::Xor(xa, xb)) = def_map[xor_src.0 as usize] else {
            continue;
        };

        let load_base_at_i = |v: VReg| -> Option<VReg> {
            let v = unwrap_norm(v);
            let Some(Op::Load { base: addr, offset: 0, kind }) = def_map[v.0 as usize] else {
                return None;
            };
            if kind.bits != 8 || kind.is_vec {
                return None;
            }
            match def_map[addr.0 as usize] {
                Some(Op::Add(b, idx)) if *idx == i_param_b => Some(*b),
                Some(Op::Add(idx, b)) if *idx == i_param_b => Some(*b),
                Some(Op::IndexedAddr { base: b, index: idx, scale: 1 }) if *idx == i_param_b => Some(*b),
                _ => None,
            }
        };
        let (Some(base_a_b), Some(base_b_b)) = (load_base_at_i(*xa), load_base_at_i(*xb)) else {
            continue;
        };

        let mut pre_idx = None;
        let mut pre_args = Vec::new();
        for (bi, bb) in func.blocks.iter().enumerate() {
            if bi == h_idx || bi == b_idx {
                continue;
            }
            if let Terminator::Goto { target, ref args } = bb.term
                && target.0 as usize == h_idx
                && args.len() == h_params.len()
                && consts[args[i_slot].0 as usize] == Some(0)
                && consts[args[acc_slot].0 as usize] == Some(0)
            {
                pre_idx = Some(bi);
                pre_args = args.clone();
                break;
            }
        }
        let Some(pre_idx) = pre_idx else {
            continue;
        };

        // Map body-param base pointers back to preheader VRegs.
        let resolve_to_pre = |v_b: VReg| -> Option<VReg> {
            if let Some(m) = b_params.iter().position(|&(v, _)| v == v_b) {
                if m != i_slot && m != acc_slot {
                    return Some(pre_args[m]);
                }
                return None;
            }
            if def_map[v_b.0 as usize].is_none()
                && !func.blocks[h_idx].insts.iter().any(|i| i.dst == v_b)
                && !h_params.iter().any(|&(v, _)| v == v_b)
            {
                return Some(v_b);
            }
            None
        };
        let (Some(base_a), Some(base_b)) = (resolve_to_pre(base_a_b), resolve_to_pre(base_b_b)) else {
            continue;
        };
        let n_inv = consts[n_vreg.0 as usize].is_some()
            || (def_map[n_vreg.0 as usize].is_none()
                && !func.blocks[h_idx].insts.iter().any(|i| i.dst == n_vreg)
                && !h_params.iter().any(|&(v, _)| v == n_vreg));
        if !n_inv {
            continue;
        }

        let mut fresh = || {
            let v = VReg(func.next_vreg);
            func.next_vreg += 1;
            v
        };

        let vec_header_id = BlockId(func.blocks.len() as u32);
        let vec_body_id = BlockId(func.blocks.len() as u32 + 1);
        let vec_reduce_id = BlockId(func.blocks.len() as u32 + 2);

        let vi_init = fresh();
        let vacc_init = fresh();
        let vlimit = fresh();
        func.blocks[pre_idx].insts.push(Inst { dst: vi_init, dst2: None, kind: u64_k, op: Op::Const(0) });
        func.blocks[pre_idx].insts.push(Inst { dst: vacc_init, dst2: None, kind: VEC128, op: Op::VConst([0, 0]) });
        if let Some(n_c) = consts[n_vreg.0 as usize] {
            func.blocks[pre_idx].insts.push(Inst { dst: vlimit, dst2: None, kind: u64_k, op: Op::Const(n_c & !15u64) });
        } else {
            let mask_neg16 = fresh();
            func.blocks[pre_idx].insts.push(Inst { dst: mask_neg16, dst2: None, kind: u64_k, op: Op::Const(!15u64) });
            func.blocks[pre_idx].insts.push(Inst { dst: vlimit, dst2: None, kind: u64_k, op: Op::And(n_vreg, mask_neg16) });
        }
        func.blocks[pre_idx].term = Terminator::Goto {
            target: vec_header_id,
            args: vec![vi_init, vacc_init, base_a, base_b, vlimit],
        };

        let vi = fresh();
        let vacc = fresh();
        let v_ba = fresh();
        let v_bb = fresh();
        let v_lim = fresh();
        let vcond = fresh();
        let vec_header = BasicBlock {
            params: vec![(vi, u64_k), (vacc, VEC128), (v_ba, u64_k), (v_bb, u64_k), (v_lim, u64_k)],
            insts: vec![Inst {
                dst: vcond,
                dst2: None,
                kind: bool_k,
                op: Op::Cmp { cond: CmpCond::Lt, signed: false, lhs: vi, rhs: v_lim },
            }],
            term: Terminator::Branch {
                cond: vcond,
                then_bb: vec_body_id,
                then_args: Vec::new(),
                else_bb: vec_reduce_id,
                else_args: Vec::new(),
            },
        };

        let pa = fresh();
        let pb = fresh();
        let va = fresh();
        let vb = fresh();
        let vx = fresh();
        let vacc_next = fresh();
        let c16 = fresh();
        let vi_next = fresh();
        let vec_body = BasicBlock {
            params: Vec::new(),
            insts: vec![
                Inst { dst: pa, dst2: None, kind: u64_k, op: Op::Add(v_ba, vi) },
                Inst { dst: pb, dst2: None, kind: u64_k, op: Op::Add(v_bb, vi) },
                Inst { dst: va, dst2: None, kind: VEC128, op: Op::VLoad { base: pa, offset: 0 } },
                Inst { dst: vb, dst2: None, kind: VEC128, op: Op::VLoad { base: pb, offset: 0 } },
                Inst { dst: vx, dst2: None, kind: VEC128, op: Op::VXor(va, vb) },
                Inst { dst: vacc_next, dst2: None, kind: VEC128, op: Op::VOr(vacc, vx) },
                Inst { dst: c16, dst2: None, kind: u64_k, op: Op::Const(16) },
                Inst { dst: vi_next, dst2: None, kind: u64_k, op: Op::Add(vi, c16) },
            ],
            term: Terminator::Goto {
                target: vec_header_id,
                args: vec![vi_next, vacc_next, v_ba, v_bb, v_lim],
            },
        };

        let lo = fresh();
        let hi = fresh();
        let r64 = fresh();
        let sh32 = fresh();
        let s32 = fresh();
        let r32 = fresh();
        let sh16 = fresh();
        let s16 = fresh();
        let r16 = fresh();
        let sh8 = fresh();
        let s8 = fresh();
        let r8 = fresh();
        let acc_u8 = fresh();
        let mut tail_args = pre_args;
        for (m, arg) in tail_args.iter_mut().enumerate() {
            if m == i_slot {
                *arg = vi;
            } else if m == acc_slot {
                *arg = acc_u8;
            } else if *arg == base_a {
                *arg = v_ba;
            } else if *arg == base_b {
                *arg = v_bb;
            }
        }
        let vec_reduce = BasicBlock {
            params: Vec::new(),
            insts: vec![
                Inst { dst: lo, dst2: None, kind: u64_k, op: Op::VExtract64 { src: vacc, lane: 0 } },
                Inst { dst: hi, dst2: None, kind: u64_k, op: Op::VExtract64 { src: vacc, lane: 1 } },
                Inst { dst: r64, dst2: None, kind: u64_k, op: Op::Or(lo, hi) },
                Inst { dst: sh32, dst2: None, kind: u64_k, op: Op::Const(32) },
                Inst { dst: s32, dst2: None, kind: u64_k, op: Op::Shr { lhs: r64, rhs: sh32, bits: 64, signed: false } },
                Inst { dst: r32, dst2: None, kind: u64_k, op: Op::Or(r64, s32) },
                Inst { dst: sh16, dst2: None, kind: u64_k, op: Op::Const(16) },
                Inst { dst: s16, dst2: None, kind: u64_k, op: Op::Shr { lhs: r32, rhs: sh16, bits: 64, signed: false } },
                Inst { dst: r16, dst2: None, kind: u64_k, op: Op::Or(r32, s16) },
                Inst { dst: sh8, dst2: None, kind: u64_k, op: Op::Const(8) },
                Inst { dst: s8, dst2: None, kind: u64_k, op: Op::Shr { lhs: r16, rhs: sh8, bits: 64, signed: false } },
                Inst { dst: r8, dst2: None, kind: u64_k, op: Op::Or(r16, s8) },
                Inst { dst: acc_u8, dst2: None, kind: u8_k, op: Op::Norm { src: r8, kind: u8_k } },
            ],
            term: Terminator::Goto {
                target: BlockId(h_idx as u32),
                args: tail_args,
            },
        };

        func.blocks.push(vec_header);
        func.blocks.push(vec_body);
        func.blocks.push(vec_reduce);

        // Reorder blocks into Reverse Postorder (RPO) from BlockId(0) for regalloc2.
        let total = func.blocks.len();
        let mut visited = vec![false; total];
        let mut post = Vec::with_capacity(total);
        fn dfs_post(
            b: usize,
            blocks: &[BasicBlock],
            visited: &mut [bool],
            post: &mut Vec<usize>,
        ) {
            if visited[b] {
                return;
            }
            visited[b] = true;
            match blocks[b].term {
                Terminator::Goto { target, .. } => dfs_post(target.0 as usize, blocks, visited, post),
                Terminator::Branch { then_bb, else_bb, .. } => {
                    dfs_post(else_bb.0 as usize, blocks, visited, post);
                    dfs_post(then_bb.0 as usize, blocks, visited, post);
                }
                Terminator::Return { .. } => {}
            }
            post.push(b);
        }
        dfs_post(0, &func.blocks, &mut visited, &mut post);
        post.reverse();
        let mut old_to_new = vec![0u32; total];
        for (new_i, &old_i) in post.iter().enumerate() {
            old_to_new[old_i] = new_i as u32;
        }
        let mut old_blocks: Vec<Option<BasicBlock>> = func.blocks.drain(..).map(Some).collect();
        for &old_i in &post {
            let mut bb = old_blocks[old_i].take().unwrap();
            match &mut bb.term {
                Terminator::Goto { target, .. } => target.0 = old_to_new[target.0 as usize],
                Terminator::Branch { then_bb, else_bb, .. } => {
                    then_bb.0 = old_to_new[then_bb.0 as usize];
                    else_bb.0 = old_to_new[else_bb.0 as usize];
                }
                Terminator::Return { .. } => {}
            }
            func.blocks.push(bb);
        }
        return;
    }
}

pub fn vectorize_ct_lookup_loops(func: &mut FuncIr) {
    let n_blocks = func.blocks.len();
    if n_blocks < 3 {
        return;
    }

    let u64_k = IntKind { bits: 64, signed: false, is_bool: false, is_vec: false };
    let u32_k = IntKind { bits: 32, signed: false, is_bool: false, is_vec: false };
    let bool_k = IntKind { bits: 8, signed: false, is_bool: true, is_vec: false };

    let mut consts: Vec<Option<u64>> = vec![None; func.next_vreg as usize];
    for bb in &func.blocks {
        for inst in &bb.insts {
            if let Op::Const(c) = inst.op {
                consts[inst.dst.0 as usize] = Some(c);
            }
        }
    }

    for h_idx in 0..n_blocks {
        let (h_params, cond_v, b_idx, then_args, exit_idx) = {
            let hb = &func.blocks[h_idx];
            if hb.params.len() < 2 {
                continue;
            }
            let Terminator::Branch { cond, then_bb, ref then_args, else_bb, .. } = hb.term else {
                continue;
            };
            (hb.params.clone(), cond, then_bb.0 as usize, then_args.clone(), else_bb.0 as usize)
        };
        if b_idx == h_idx || exit_idx == h_idx || b_idx >= n_blocks {
            continue;
        }
        let b_params = func.blocks[b_idx].params.clone();
        if b_params.len() != then_args.len() {
            continue;
        }
        let back_args = match func.blocks[b_idx].term {
            Terminator::Goto { target, ref args }
                if target.0 as usize == h_idx && args.len() == h_params.len() =>
            {
                args.clone()
            }
            _ => continue,
        };

        let mut cmp_info = None;
        for inst in &func.blocks[h_idx].insts {
            if inst.dst == cond_v
                && let Op::Cmp { cond: CmpCond::Lt, signed: false, lhs, rhs } = inst.op
            {
                cmp_info = Some((lhs, rhs));
            }
        }
        let Some((i_param_h, n_vreg)) = cmp_info else {
            continue;
        };
        let Some(n_const) = consts[n_vreg.0 as usize] else {
            continue;
        };
        if n_const < 4 || n_const % 4 != 0 {
            continue;
        }
        let Some(i_slot) = h_params.iter().position(|&(v, k)| v == i_param_h && k.bits == 64 && !k.is_vec)
        else {
            continue;
        };

        let mut acc_slot = None;
        let mut all_others_invariant = true;
        for (m, &(hp, hk)) in h_params.iter().enumerate() {
            if m == i_slot {
                continue;
            }
            if then_args[m] != hp {
                all_others_invariant = false;
                break;
            }
            if back_args[m] != b_params[m].0 {
                if hk.bits == 32 && !hk.is_vec && acc_slot.is_none() {
                    acc_slot = Some(m);
                } else {
                    all_others_invariant = false;
                    break;
                }
            }
        }
        let (Some(acc_slot), true) = (acc_slot, all_others_invariant) else {
            continue;
        };

        // Check preheader feeding h_idx with i_init == 0 and acc_init == 0.
        let mut pre_idx = None;
        for (p_i, bb) in func.blocks.iter().enumerate() {
            if p_i != b_idx
                && let Terminator::Goto { target, .. } = bb.term
                && target.0 as usize == h_idx
            {
                if pre_idx.is_some() {
                    pre_idx = None;
                    break;
                }
                pre_idx = Some(p_i);
            }
        }
        let Some(pre_idx) = pre_idx else {
            continue;
        };
        let Terminator::Goto { args: ref pre_args, .. } = func.blocks[pre_idx].term else {
            continue;
        };
        if pre_args.len() != h_params.len()
            || consts[pre_args[i_slot].0 as usize] != Some(0)
            || consts[pre_args[acc_slot].0 as usize] != Some(0)
        {
            continue;
        }
        let pre_args = pre_args.clone();

        // Analyze body: i_next = i + 1, load table[i] (u32, scale 4), mask = -(i == idx), acc = acc |/^ (val & mask).
        let i_body = b_params[i_slot].0;
        let acc_body = b_params[acc_slot].0;
        let mut unwrap: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new();
        let mut loads: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new(); // dst -> table_base
        let mut addrs: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new(); // addr -> table_base
        let mut eq_cmps: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new(); // cmp_dst -> idx_vreg
        let mut masks: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new(); // mask_dst -> idx_vreg
        let mut masked_vals: std::collections::HashMap<VReg, (VReg, VReg)> =
            std::collections::HashMap::new(); // and_dst -> (table_base, idx_vreg)
        let mut i_next_ok = false;
        let mut acc_update: Option<(bool, VReg, VReg)> = None; // (is_xor, table_base, idx_vreg)

        let resolve = |mut v: VReg, map: &std::collections::HashMap<VReg, VReg>| -> VReg {
            for _ in 0..8 {
                if let Some(&prev) = map.get(&v) {
                    v = prev;
                } else {
                    break;
                }
            }
            v
        };

        for inst in &func.blocks[b_idx].insts {
            match inst.op {
                Op::Copy(s) | Op::Norm { src: s, .. } => {
                    unwrap.insert(inst.dst, s);
                }
                Op::IndexedAddr { base, index, scale: 4 } if resolve(index, &unwrap) == i_body => {
                    addrs.insert(inst.dst, base);
                }
                Op::Load { base, offset: 0, kind } if kind.bits == 32 && !kind.is_vec => {
                    if let Some(&tb) = addrs.get(&base) {
                        loads.insert(inst.dst, tb);
                    }
                }
                Op::Cmp { cond: CmpCond::Eq, lhs, rhs, .. } => {
                    let rl = resolve(lhs, &unwrap);
                    let rr = resolve(rhs, &unwrap);
                    if rl == i_body {
                        eq_cmps.insert(inst.dst, rr);
                    } else if rr == i_body {
                        eq_cmps.insert(inst.dst, rl);
                    }
                }
                Op::Neg(s) => {
                    let rs = resolve(s, &unwrap);
                    if let Some(&idx_v) = eq_cmps.get(&rs) {
                        masks.insert(inst.dst, idx_v);
                    }
                }
                Op::And(a, b) => {
                    let ra = resolve(a, &unwrap);
                    let rb = resolve(b, &unwrap);
                    if let (Some(&tb), Some(&idx_v)) = (loads.get(&ra), masks.get(&rb)) {
                        masked_vals.insert(inst.dst, (tb, idx_v));
                    } else if let (Some(&tb), Some(&idx_v)) = (loads.get(&rb), masks.get(&ra)) {
                        masked_vals.insert(inst.dst, (tb, idx_v));
                    }
                }
                Op::Or(a, b) | Op::Xor(a, b) if inst.dst == back_args[acc_slot]
                    || resolve(back_args[acc_slot], &unwrap) == inst.dst =>
                {
                    let is_xor = matches!(inst.op, Op::Xor(..));
                    let ra = resolve(a, &unwrap);
                    let rb = resolve(b, &unwrap);
                    if ra == acc_body
                        && let Some(&(tb, idx_v)) = masked_vals.get(&rb)
                    {
                        acc_update = Some((is_xor, tb, idx_v));
                    } else if rb == acc_body
                        && let Some(&(tb, idx_v)) = masked_vals.get(&ra)
                    {
                        acc_update = Some((is_xor, tb, idx_v));
                    }
                }
                Op::Add(a, b)
                    if (inst.dst == back_args[i_slot]
                        || resolve(back_args[i_slot], &unwrap) == inst.dst)
                        && ((resolve(a, &unwrap) == i_body && consts[b.0 as usize] == Some(1))
                            || (resolve(b, &unwrap) == i_body && consts[a.0 as usize] == Some(1))) =>
                {
                    i_next_ok = true;
                }
                _ => {}
            }
        }

        let (Some((is_xor, table_base, idx_vreg)), true) = (acc_update, i_next_ok) else {
            continue;
        };

        // Ensure table_base and idx_vreg are invariant (defined outside b_idx, or invariant h_params).
        let is_param_inv = |v: VReg| -> bool {
            if let Some(slot) = b_params.iter().position(|&(bp, _)| bp == v) {
                slot != i_slot && slot != acc_slot
            } else {
                !func.blocks[b_idx].insts.iter().any(|i| i.dst == v)
            }
        };
        if !is_param_inv(table_base) || !is_param_inv(idx_vreg) {
            continue;
        }

        let map_b_to_h = |v: VReg| -> VReg {
            if let Some(slot) = b_params.iter().position(|&(bp, _)| bp == v) {
                h_params[slot].0
            } else {
                v
            }
        };
        let table_base_h = map_b_to_h(table_base);
        let idx_h = map_b_to_h(idx_vreg);
        let table_init = if let Some(slot) = h_params.iter().position(|&(hp, _)| hp == table_base_h) {
            pre_args[slot]
        } else {
            table_base_h
        };
        let idx_init = if let Some(slot) = h_params.iter().position(|&(hp, _)| hp == idx_h) {
            pre_args[slot]
        } else {
            idx_h
        };

        let mut next_v = func.next_vreg;
        let mut fresh = || {
            let v = VReg(next_v);
            next_v += 1;
            v
        };

        let v_zero = fresh();
        let v_idx_vec = fresh();
        let v_i_init = fresh();
        let v_step = fresh();
        let v_lim = fresh();
        let v_ptr_init = fresh();

        {
            let pre_insts = &mut func.blocks[pre_idx].insts;
            pre_insts.push(Inst { dst: v_zero, dst2: None, kind: VEC128, op: Op::VConst([0, 0]) });
            pre_insts.push(Inst { dst: v_idx_vec, dst2: None, kind: VEC128, op: Op::VBroadcast32(idx_init) });
            pre_insts.push(Inst {
                dst: v_i_init,
                dst2: None,
                kind: VEC128,
                op: Op::VConst([0 | (1u64 << 32), 2 | (3u64 << 32)]),
            });
            pre_insts.push(Inst {
                dst: v_step,
                dst2: None,
                kind: VEC128,
                op: Op::VConst([4 | (4u64 << 32), 4 | (4u64 << 32)]),
            });
            pre_insts.push(Inst { dst: v_lim, dst2: None, kind: u64_k, op: Op::Const(n_const) });
            pre_insts.push(Inst { dst: v_ptr_init, dst2: None, kind: u64_k, op: Op::Copy(table_init) });
        }

        let vec_header_id = BlockId(func.blocks.len() as u32);
        let vec_body_id = BlockId(vec_header_id.0 + 1);
        let vec_exit_id = BlockId(vec_header_id.0 + 2);

        let vi = fresh();
        let vp = fresh();
        let vacc = fresh();
        let vvi = fresh();
        let v_cond = fresh();
        let vec_header = BasicBlock {
            params: vec![(vi, u64_k), (vp, u64_k), (vacc, VEC128), (vvi, VEC128)],
            insts: vec![Inst {
                dst: v_cond,
                dst2: None,
                kind: bool_k,
                op: Op::Cmp { cond: CmpCond::Lt, signed: false, lhs: vi, rhs: v_lim },
            }],
            term: Terminator::Branch {
                cond: v_cond,
                then_bb: vec_body_id,
                then_args: Vec::new(),
                else_bb: vec_exit_id,
                else_args: Vec::new(),
            },
        };

        let v_load = fresh();
        let v_eq = fresh();
        let v_masked = fresh();
        let vacc_next = fresh();
        let vvi_next = fresh();
        let c4 = fresh();
        let vi_next = fresh();
        let c16 = fresh();
        let vp_next = fresh();
        let vec_body = BasicBlock {
            params: Vec::new(),
            insts: vec![
                Inst { dst: v_load, dst2: None, kind: VEC128, op: Op::VLoad { base: vp, offset: 0 } },
                Inst { dst: v_eq, dst2: None, kind: VEC128, op: Op::VCmpEq32(vvi, v_idx_vec) },
                Inst { dst: v_masked, dst2: None, kind: VEC128, op: Op::VAnd(v_load, v_eq) },
                Inst {
                    dst: vacc_next,
                    dst2: None,
                    kind: VEC128,
                    op: if is_xor { Op::VXor(vacc, v_masked) } else { Op::VOr(vacc, v_masked) },
                },
                Inst { dst: vvi_next, dst2: None, kind: VEC128, op: Op::VAdd32(vvi, v_step) },
                Inst { dst: c4, dst2: None, kind: u64_k, op: Op::Const(4) },
                Inst { dst: vi_next, dst2: None, kind: u64_k, op: Op::Add(vi, c4) },
                Inst { dst: c16, dst2: None, kind: u64_k, op: Op::Const(16) },
                Inst { dst: vp_next, dst2: None, kind: u64_k, op: Op::Add(vp, c16) },
            ],
            term: Terminator::Goto {
                target: vec_header_id,
                args: vec![vi_next, vp_next, vacc_next, vvi_next],
            },
        };

        let lo64 = fresh();
        let hi64 = fresh();
        let r64 = fresh();
        let sh32 = fresh();
        let s32 = fresh();
        let r32 = fresh();
        let acc_res = fresh();
        let mut exit_args = pre_args.clone();
        exit_args[i_slot] = vi;
        exit_args[acc_slot] = acc_res;
        let vec_exit = BasicBlock {
            params: Vec::new(),
            insts: vec![
                Inst { dst: lo64, dst2: None, kind: u64_k, op: Op::VExtract64 { src: vacc, lane: 0 } },
                Inst { dst: hi64, dst2: None, kind: u64_k, op: Op::VExtract64 { src: vacc, lane: 1 } },
                Inst {
                    dst: r64,
                    dst2: None,
                    kind: u64_k,
                    op: if is_xor { Op::Xor(lo64, hi64) } else { Op::Or(lo64, hi64) },
                },
                Inst { dst: sh32, dst2: None, kind: u64_k, op: Op::Const(32) },
                Inst { dst: s32, dst2: None, kind: u64_k, op: Op::Shr { lhs: r64, rhs: sh32, bits: 64, signed: false } },
                Inst {
                    dst: r32,
                    dst2: None,
                    kind: u32_k,
                    op: if is_xor { Op::Xor(r64, s32) } else { Op::Or(r64, s32) },
                },
                Inst { dst: acc_res, dst2: None, kind: u32_k, op: Op::Norm { src: r32, kind: u32_k } },
            ],
            term: Terminator::Goto {
                target: BlockId(exit_idx as u32),
                args: exit_args,
            },
        };

        // Rewire exit_idx params to match what h_idx's else_args passed.
        let else_args = if let Terminator::Branch { ref else_args, .. } = func.blocks[h_idx].term {
            else_args.clone()
        } else {
            unreachable!()
        };
        let mut final_exit_args = else_args;
        for (k, arg) in final_exit_args.iter_mut().enumerate() {
            if let Some(slot) = h_params.iter().position(|&(hp, _)| hp == *arg) {
                if slot == i_slot {
                    *arg = vi;
                } else if slot == acc_slot {
                    *arg = acc_res;
                } else {
                    *arg = pre_args[slot];
                }
            } else {
                let _ = k;
            }
        }
        let mut vec_exit = vec_exit;
        vec_exit.term = Terminator::Goto {
            target: BlockId(exit_idx as u32),
            args: final_exit_args,
        };

        let c0_init = fresh();
        func.blocks[pre_idx].insts.push(Inst { dst: c0_init, dst2: None, kind: u64_k, op: Op::Const(0) });
        func.blocks[pre_idx].term = Terminator::Goto {
            target: vec_header_id,
            args: vec![c0_init, v_ptr_init, v_zero, v_i_init],
        };

        func.blocks.push(vec_header);
        func.blocks.push(vec_body);
        func.blocks.push(vec_exit);
        func.next_vreg = next_v;

        // Compact CFG in RPO (removing unreachable old h_idx and b_idx).
        let total = func.blocks.len();
        let mut visited = vec![false; total];
        let mut post = Vec::new();
        fn dfs_post(b: usize, blocks: &[BasicBlock], visited: &mut [bool], post: &mut Vec<usize>) {
            if visited[b] {
                return;
            }
            visited[b] = true;
            match &blocks[b].term {
                Terminator::Goto { target, .. } => dfs_post(target.0 as usize, blocks, visited, post),
                Terminator::Branch { then_bb, else_bb, .. } => {
                    dfs_post(then_bb.0 as usize, blocks, visited, post);
                    dfs_post(else_bb.0 as usize, blocks, visited, post);
                }
                Terminator::Return { .. } => {}
            }
            post.push(b);
        }
        dfs_post(0, &func.blocks, &mut visited, &mut post);
        post.reverse();
        let mut old_to_new = vec![0u32; total];
        for (new_i, &old_i) in post.iter().enumerate() {
            old_to_new[old_i] = new_i as u32;
        }
        let mut old_blocks: Vec<Option<BasicBlock>> = func.blocks.drain(..).map(Some).collect();
        for &old_i in &post {
            let mut bb = old_blocks[old_i].take().unwrap();
            match &mut bb.term {
                Terminator::Goto { target, .. } => target.0 = old_to_new[target.0 as usize],
                Terminator::Branch { then_bb, else_bb, .. } => {
                    then_bb.0 = old_to_new[then_bb.0 as usize];
                    else_bb.0 = old_to_new[else_bb.0 as usize];
                }
                Terminator::Return { .. } => {}
            }
            func.blocks.push(bb);
        }
        return;
    }
}
