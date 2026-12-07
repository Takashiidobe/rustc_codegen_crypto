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

#[derive(Clone, Debug)]
pub enum Op {
    Arg { reg_idx: usize },
    StackArg { offset: i32, kind: IntKind },
    Call { sym_idx: usize, args: Vec<CallArg>, has_ret: bool, has_ret2: bool },
    Const(u64),
    Copy(VReg),
    Norm { src: VReg, kind: IntKind },
    Neg(VReg),
    Not { src: VReg, is_bool: bool },
    LeaScale { base: VReg, scale: u8 },
    IndexedAddr { base: VReg, index: VReg, scale: u8 },
    Load { base: VReg, offset: i32, kind: IntKind },
    Store { base: VReg, offset: i32, val: VReg, kind: IntKind },
    Add128 { lo1: VReg, hi1: VReg, lo2: VReg, hi2: VReg },
    Sub128 { lo1: VReg, hi1: VReg, lo2: VReg, hi2: VReg },
    MulWide64(VReg, VReg),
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

#[derive(Clone)]
pub struct FuncIr {
    pub blocks: Vec<BasicBlock>,
    pub next_vreg: u32,
    pub call_syms: Vec<String>,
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
    fn remap(&mut self, map: &[VReg]) {
        let r = |v: &mut VReg| *v = map[v.0 as usize];
        match self {
            Op::Arg { .. } | Op::StackArg { .. } | Op::Const(_) | Op::VArg { .. } | Op::VConst(_) => {}
            Op::Copy(v)
            | Op::Norm { src: v, .. }
            | Op::Neg(v)
            | Op::Not { src: v, .. }
            | Op::LeaScale { base: v, .. }
            | Op::Load { base: v, .. }
            | Op::VShl32 { lhs: v, .. }
            | Op::VShr32 { lhs: v, .. }
            | Op::VRol32 { lhs: v, .. }
            | Op::VLoad { base: v, .. }
            | Op::VAesImc(v)
            | Op::VAesKeygenAssist { src: v, .. } => r(v),
            Op::Store { base: a, val: b, .. }
            | Op::MulWide64(a, b)
            | Op::VStore { base: a, val: b, .. } => {
                r(a);
                r(b);
            }
            Op::Add128 { lo1, hi1, lo2, hi2 } | Op::Sub128 { lo1, hi1, lo2, hi2 } => {
                r(lo1);
                r(hi1);
                r(lo2);
                r(hi2);
            }
            Op::VTernlog32 { a, b, c, .. }
            | Op::Select { cond: a, true_val: b, false_val: c, .. }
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
            | Op::Shl { lhs: a, rhs: b, .. }
            | Op::Shr { lhs: a, rhs: b, .. }
            | Op::Rol { lhs: a, rhs: b, .. }
            | Op::Ror { lhs: a, rhs: b, .. }
            | Op::Cmp { lhs: a, rhs: b, .. }
            | Op::VAdd32(a, b)
            | Op::VSub32(a, b)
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
            | Op::LeaScale { base: v, .. }
            | Op::Load { base: v, .. }
            | Op::VShl32 { lhs: v, .. }
            | Op::VShr32 { lhs: v, .. }
            | Op::VRol32 { lhs: v, .. }
            | Op::VLoad { base: v, .. }
            | Op::VAesImc(v)
            | Op::VAesKeygenAssist { src: v, .. } => f(*v),
            Op::Store { base: a, val: b, .. }
            | Op::MulWide64(a, b)
            | Op::VStore { base: a, val: b, .. } => {
                f(*a);
                f(*b);
            }
            Op::Add128 { lo1, hi1, lo2, hi2 } | Op::Sub128 { lo1, hi1, lo2, hi2 } => {
                f(*lo1);
                f(*hi1);
                f(*lo2);
                f(*hi2);
            }
            Op::VTernlog32 { a, b, c, .. }
            | Op::Select { cond: a, true_val: b, false_val: c, .. }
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
            | Op::Shl { lhs: a, rhs: b, .. }
            | Op::Shr { lhs: a, rhs: b, .. }
            | Op::Rol { lhs: a, rhs: b, .. }
            | Op::Ror { lhs: a, rhs: b, .. }
            | Op::Cmp { lhs: a, rhs: b, .. }
            | Op::VAdd32(a, b)
            | Op::VSub32(a, b)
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
fn ranges_overlap(off1: i32, size1: i32, off2: i32, size2: i32) -> bool {
    let end1 = off1.saturating_add(size1);
    let end2 = off2.saturating_add(size2);
    off1 < end2 && off2 < end1
}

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

/// Performs constant folding, identity simplification, copy propagation, and DCE.
pub fn optimize(func: &mut FuncIr) -> Result<()> {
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
        forward_loads_and_dse(bb, &kinds);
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
        schedule_block(&mut bb.insts, n);
    }

    Ok(())
}

fn op_latency(op: &Op) -> u32 {
    match op {
        Op::Arg { .. } | Op::StackArg { .. } | Op::VArg { .. } | Op::Const(_) | Op::VConst(_) | Op::Copy(_) => 0,
        Op::Mul(_, _) | Op::MulWide64(_, _) => 3,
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
