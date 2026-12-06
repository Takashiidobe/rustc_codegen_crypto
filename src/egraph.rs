use std::collections::HashMap;

use egg::{
    Analysis, Applier, ConditionalApplier, DidMerge, EGraph, Extractor, Id, Language, Pattern,
    RecExpr, Rewrite, Runner, Subst, Var, define_language, rewrite,
};

use crate::error::Result;
use crate::ir::{self, CmpCond, FuncIr, IntKind, Op, VReg};

define_language! {
    pub enum CryptoLang {
        Num(u64),
        Arg(usize),
        "neg" = Neg(Id),
        "not" = Not(Id),
        "bnot" = BoolNot(Id),
        "+" = Add([Id; 2]),
        "-" = Sub([Id; 2]),
        "*" = Mul([Id; 2]),
        "&" = And([Id; 2]),
        "|" = Or([Id; 2]),
        "^" = Xor([Id; 2]),
        "shl64" = Shl64([Id; 2]),
        "shl32" = Shl32([Id; 2]),
        "shl16" = Shl16([Id; 2]),
        "shl8" = Shl8([Id; 2]),
        "shr64" = Shr64([Id; 2]),
        "shr32" = Shr32([Id; 2]),
        "shr16" = Shr16([Id; 2]),
        "shr8" = Shr8([Id; 2]),
        "sar64" = Sar64([Id; 2]),
        "sar32" = Sar32([Id; 2]),
        "sar16" = Sar16([Id; 2]),
        "sar8" = Sar8([Id; 2]),
        "rol64" = Rol64([Id; 2]),
        "rol32" = Rol32([Id; 2]),
        "ror64" = Ror64([Id; 2]),
        "ror32" = Ror32([Id; 2]),
        "norm_bool" = NormBool(Id),
        "norm_u8" = NormU8(Id),
        "norm_i8" = NormI8(Id),
        "norm_u16" = NormU16(Id),
        "norm_i16" = NormI16(Id),
        "norm_u32" = NormU32(Id),
        "norm_i32" = NormI32(Id),
        "eq" = CmpEq([Id; 2]),
        "ne" = CmpNe([Id; 2]),
        "lts" = CmpLtS([Id; 2]),
        "ltu" = CmpLtU([Id; 2]),
        "les" = CmpLeS([Id; 2]),
        "leu" = CmpLeU([Id; 2]),
        "gts" = CmpGtS([Id; 2]),
        "gtu" = CmpGtU([Id; 2]),
        "ges" = CmpGeS([Id; 2]),
        "geu" = CmpGeU([Id; 2]),
    }
}

#[derive(Default)]
pub struct ConstFold;

impl Analysis<CryptoLang> for ConstFold {
    type Data = Option<u64>;

    fn make(egraph: &mut EGraph<CryptoLang, Self>, enode: &CryptoLang, _id: Id) -> Self::Data {
        let x = |i: &Id| egraph[*i].data;
        match enode {
            CryptoLang::Num(n) => Some(*n),
            CryptoLang::Neg(a) => x(a).map(|a| a.wrapping_neg()),
            CryptoLang::Not(a) => x(a).map(|a| !a),
            CryptoLang::BoolNot(a) => x(a).map(|a| a ^ 1),
            CryptoLang::Add([a, b]) => Some(x(a)?.wrapping_add(x(b)?)),
            CryptoLang::Sub([a, b]) => Some(x(a)?.wrapping_sub(x(b)?)),
            CryptoLang::Mul([a, b]) => Some(x(a)?.wrapping_mul(x(b)?)),
            CryptoLang::And([a, b]) => Some(x(a)? & x(b)?),
            CryptoLang::Or([a, b]) => Some(x(a)? | x(b)?),
            CryptoLang::Xor([a, b]) => Some(x(a)? ^ x(b)?),
            CryptoLang::Shl64([a, b]) => Some(x(a)?.wrapping_shl((x(b)? as u32) & 63)),
            CryptoLang::Shl32([a, b]) => Some((x(a)? as u32).wrapping_shl((x(b)? as u32) & 31) as u64),
            CryptoLang::Shr64([a, b]) => Some(x(a)?.wrapping_shr((x(b)? as u32) & 63)),
            CryptoLang::Shr32([a, b]) => Some((x(a)? as u32).wrapping_shr((x(b)? as u32) & 31) as u64),
            CryptoLang::Rol64([a, b]) => Some(x(a)?.rotate_left((x(b)? as u32) & 63)),
            CryptoLang::Rol32([a, b]) => Some((x(a)? as u32).rotate_left((x(b)? as u32) & 31) as u64),
            CryptoLang::Ror64([a, b]) => Some(x(a)?.rotate_right((x(b)? as u32) & 63)),
            CryptoLang::Ror32([a, b]) => Some((x(a)? as u32).rotate_right((x(b)? as u32) & 31) as u64),
            CryptoLang::NormBool(a) => Some((x(a)? as u8) as u64),
            CryptoLang::NormU8(a) => Some((x(a)? as u8) as u64),
            CryptoLang::NormI8(a) => Some(((x(a)? as i8) as i64) as u64),
            CryptoLang::NormU16(a) => Some((x(a)? as u16) as u64),
            CryptoLang::NormI16(a) => Some(((x(a)? as i16) as i64) as u64),
            CryptoLang::NormU32(a) => Some((x(a)? as u32) as u64),
            CryptoLang::NormI32(a) => Some(((x(a)? as i32) as i64) as u64),
            _ => None,
        }
    }

    fn merge(&mut self, to: &mut Self::Data, from: Self::Data) -> DidMerge {
        egg::merge_option(to, from, |a, b| {
            debug_assert_eq!(*a, b);
            DidMerge(false, false)
        })
    }

    fn modify(egraph: &mut EGraph<CryptoLang, Self>, id: Id) {
        if let Some(c) = egraph[id].data {
            let added = egraph.add(CryptoLang::Num(c));
            egraph.union(id, added);
        }
    }
}

fn is_rot_pair(v1: &'static str, v2: &'static str, width: u64) -> impl Fn(&mut EGraph<CryptoLang, ConstFold>, Id, &Subst) -> bool {
    let k1: Var = v1.parse().unwrap();
    let k2: Var = v2.parse().unwrap();
    move |egraph, _, subst| {
        matches!(
            (egraph[subst[k1]].data, egraph[subst[k2]].data),
            (Some(a), Some(b)) if a > 0 && a < width && a + b == width
        )
    }
}

struct Pow2MulApplier {
    x: Var,
    c: Var,
    is_64: bool,
}

impl Applier<CryptoLang, ConstFold> for Pow2MulApplier {
    fn apply_one(
        &self,
        egraph: &mut EGraph<CryptoLang, ConstFold>,
        eclass: Id,
        subst: &Subst,
        _searcher_ast: Option<&egg::PatternAst<CryptoLang>>,
        _rule_name: egg::Symbol,
    ) -> Vec<Id> {
        let Some(c) = egraph[subst[self.c]].data else {
            return vec![];
        };
        if !c.is_power_of_two() || c <= 1 {
            return vec![];
        }
        let shift = c.trailing_zeros() as u64;
        let max_bits = if self.is_64 { 64 } else { 32 };
        if shift >= max_bits {
            return vec![];
        }
        let s_id = egraph.add(CryptoLang::Num(shift));
        let x_id = subst[self.x];
        let node = if self.is_64 {
            CryptoLang::Shl64([x_id, s_id])
        } else {
            CryptoLang::Shl32([x_id, s_id])
        };
        let new_id = egraph.add(node);
        if egraph.union(eclass, new_id) { vec![eclass] } else { vec![] }
    }
}

fn rules() -> Vec<Rewrite<CryptoLang, ConstFold>> {
    vec![
        // Algebraic identities
        rewrite!("add-0"; "(+ ?x 0)" => "?x"),
        rewrite!("sub-0"; "(- ?x 0)" => "?x"),
        rewrite!("sub-self"; "(- ?x ?x)" => "0"),
        rewrite!("zero-sub"; "(- 0 ?x)" => "(neg ?x)"),
        rewrite!("mul-0"; "(* ?x 0)" => "0"),
        rewrite!("mul-1"; "(* ?x 1)" => "?x"),
        rewrite!("and-0"; "(& ?x 0)" => "0"),
        rewrite!("and-all1"; "(& ?x 18446744073709551615)" => "?x"),
        rewrite!("and-self"; "(& ?x ?x)" => "?x"),
        rewrite!("or-0"; "(| ?x 0)" => "?x"),
        rewrite!("or-all1"; "(| ?x 18446744073709551615)" => "18446744073709551615"),
        rewrite!("or-self"; "(| ?x ?x)" => "?x"),
        rewrite!("xor-0"; "(^ ?x 0)" => "?x"),
        rewrite!("xor-self"; "(^ ?x ?x)" => "0"),
        rewrite!("neg-neg"; "(neg (neg ?x))" => "?x"),
        rewrite!("not-not"; "(not (not ?x))" => "?x"),
        rewrite!("bnot-bnot"; "(bnot (bnot ?x))" => "?x"),
        rewrite!("shl64-0"; "(shl64 ?x 0)" => "?x"),
        rewrite!("shr64-0"; "(shr64 ?x 0)" => "?x"),
        rewrite!("sar64-0"; "(sar64 ?x 0)" => "?x"),
        rewrite!("rol64-0"; "(rol64 ?x 0)" => "?x"),
        rewrite!("ror64-0"; "(ror64 ?x 0)" => "?x"),
        rewrite!("shl32-0"; "(shl32 ?x 0)" => "?x"),
        rewrite!("shr32-0"; "(shr32 ?x 0)" => "?x"),
        rewrite!("sar32-0"; "(sar32 ?x 0)" => "?x"),
        rewrite!("rol32-0"; "(rol32 ?x 0)" => "?x"),
        rewrite!("ror32-0"; "(ror32 ?x 0)" => "?x"),
        // Commutativity
        rewrite!("add-comm"; "(+ ?a ?b)" => "(+ ?b ?a)"),
        rewrite!("mul-comm"; "(* ?a ?b)" => "(* ?b ?a)"),
        rewrite!("and-comm"; "(& ?a ?b)" => "(& ?b ?a)"),
        rewrite!("or-comm"; "(| ?a ?b)" => "(| ?b ?a)"),
        rewrite!("xor-comm"; "(^ ?a ?b)" => "(^ ?b ?a)"),
        // Crypto / masking idioms
        rewrite!("xor-cancel"; "(^ (^ ?a ?b) ?b)" => "?a"),
        rewrite!("demorgan-and"; "(& (not ?a) (not ?b))" => "(not (| ?a ?b))"),
        rewrite!("demorgan-or"; "(| (not ?a) (not ?b))" => "(not (& ?a ?b))"),
        rewrite!("select-same"; "(| (& ?a ?m) (& ?a (not ?m)))" => "?a"),
        // Strength reduction: multiply by power of 2 -> shift
        Rewrite::new(
            "mul-pow2-64",
            "(* ?x ?c)".parse::<Pattern<CryptoLang>>().unwrap(),
            Pow2MulApplier { x: "?x".parse().unwrap(), c: "?c".parse().unwrap(), is_64: true },
        )
        .unwrap(),
        // Rotate recognition (constant shifts)
        Rewrite::new(
            "rol64-const",
            "(| (shl64 ?x ?k1) (shr64 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 64),
                applier: "(rol64 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "ror64-const",
            "(| (shr64 ?x ?k1) (shl64 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 64),
                applier: "(ror64 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "rol32-const",
            "(| (shl32 ?x ?k1) (shr32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(rol32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "ror32-const",
            "(| (shr32 ?x ?k1) (shl32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(ror32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        // Rotate recognition (variable shifts)
        rewrite!("and-norm-u32-63"; "(& (norm_u32 ?x) 63)" => "(& ?x 63)"),
        rewrite!("rol64-var"; "(| (shl64 ?x (& ?s 63)) (shr64 ?x (& (- 64 ?s) 63)))" => "(rol64 ?x ?s)"),
        rewrite!("rol32-var"; "(| (shl32 ?x (& ?s 31)) (shr32 ?x (& (- 32 ?s) 31)))" => "(rol32 ?x ?s)"),
    ]
}

const RAW_U64: IntKind = IntKind { bits: 64, signed: false, is_bool: false };

fn kind_of(node: &CryptoLang) -> IntKind {
    match node {
        CryptoLang::NormBool(_)
        | CryptoLang::BoolNot(_)
        | CryptoLang::CmpEq(_)
        | CryptoLang::CmpNe(_)
        | CryptoLang::CmpLtS(_)
        | CryptoLang::CmpLtU(_)
        | CryptoLang::CmpLeS(_)
        | CryptoLang::CmpLeU(_)
        | CryptoLang::CmpGtS(_)
        | CryptoLang::CmpGtU(_)
        | CryptoLang::CmpGeS(_)
        | CryptoLang::CmpGeU(_) => IntKind { bits: 8, signed: false, is_bool: true },
        CryptoLang::NormU8(_) => IntKind { bits: 8, signed: false, is_bool: false },
        CryptoLang::NormI8(_) => IntKind { bits: 8, signed: true, is_bool: false },
        CryptoLang::NormU16(_) => IntKind { bits: 16, signed: false, is_bool: false },
        CryptoLang::NormI16(_) => IntKind { bits: 16, signed: true, is_bool: false },
        CryptoLang::NormU32(_)
        | CryptoLang::Shl32(_)
        | CryptoLang::Shr32(_)
        | CryptoLang::Sar32(_)
        | CryptoLang::Rol32(_)
        | CryptoLang::Ror32(_) => IntKind { bits: 32, signed: false, is_bool: false },
        CryptoLang::NormI32(_) => IntKind { bits: 32, signed: true, is_bool: false },
        CryptoLang::Shl16(_) | CryptoLang::Shr16(_) | CryptoLang::Sar16(_) => {
            IntKind { bits: 16, signed: false, is_bool: false }
        }
        CryptoLang::Shl8(_) | CryptoLang::Shr8(_) | CryptoLang::Sar8(_) => {
            IntKind { bits: 8, signed: false, is_bool: false }
        }
        _ => RAW_U64,
    }
}

pub fn optimize_with_egg(func: &mut FuncIr) -> Result<()> {
    let Some(ret) = func.ret else {
        func.insts.clear();
        return Ok(());
    };

    let mut egraph = EGraph::<CryptoLang, ConstFold>::default();
    let mut vreg_to_id = vec![Id::from(0); func.next_vreg as usize];

    for inst in &func.insts {
        let id = match inst.op {
            Op::Arg { reg_idx } => egraph.add(CryptoLang::Arg(reg_idx)),
            Op::Const(c) => egraph.add(CryptoLang::Num(c)),
            Op::Copy(s) => vreg_to_id[s.0 as usize],
            Op::Norm { src, kind } => {
                let s = vreg_to_id[src.0 as usize];
                match (kind.bits, kind.signed, kind.is_bool) {
                    (64, _, _) => s,
                    (8, false, true) => egraph.add(CryptoLang::NormBool(s)),
                    (8, false, false) => egraph.add(CryptoLang::NormU8(s)),
                    (8, true, _) => egraph.add(CryptoLang::NormI8(s)),
                    (16, false, _) => egraph.add(CryptoLang::NormU16(s)),
                    (16, true, _) => egraph.add(CryptoLang::NormI16(s)),
                    (32, false, _) => egraph.add(CryptoLang::NormU32(s)),
                    (32, true, _) => egraph.add(CryptoLang::NormI32(s)),
                    _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits: kind.bits }),
                }
            }
            Op::Neg(s) => egraph.add(CryptoLang::Neg(vreg_to_id[s.0 as usize])),
            Op::Not { src, is_bool } => {
                let s = vreg_to_id[src.0 as usize];
                if is_bool {
                    egraph.add(CryptoLang::BoolNot(s))
                } else {
                    egraph.add(CryptoLang::Not(s))
                }
            }
            Op::Add(a, b) => egraph.add(CryptoLang::Add([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::Sub(a, b) => egraph.add(CryptoLang::Sub([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::Mul(a, b) => egraph.add(CryptoLang::Mul([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::And(a, b) => egraph.add(CryptoLang::And([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::Or(a, b) => egraph.add(CryptoLang::Or([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::Xor(a, b) => egraph.add(CryptoLang::Xor([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::Shl { lhs, rhs, bits } => {
                let pair = [vreg_to_id[lhs.0 as usize], vreg_to_id[rhs.0 as usize]];
                match bits {
                    64 => egraph.add(CryptoLang::Shl64(pair)),
                    32 => egraph.add(CryptoLang::Shl32(pair)),
                    16 => egraph.add(CryptoLang::Shl16(pair)),
                    8 => egraph.add(CryptoLang::Shl8(pair)),
                    _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits }),
                }
            }
            Op::Shr { lhs, rhs, bits, signed } => {
                let pair = [vreg_to_id[lhs.0 as usize], vreg_to_id[rhs.0 as usize]];
                match (bits, signed) {
                    (64, false) => egraph.add(CryptoLang::Shr64(pair)),
                    (32, false) => egraph.add(CryptoLang::Shr32(pair)),
                    (16, false) => egraph.add(CryptoLang::Shr16(pair)),
                    (8, false) => egraph.add(CryptoLang::Shr8(pair)),
                    (64, true) => egraph.add(CryptoLang::Sar64(pair)),
                    (32, true) => egraph.add(CryptoLang::Sar32(pair)),
                    (16, true) => egraph.add(CryptoLang::Sar16(pair)),
                    (8, true) => egraph.add(CryptoLang::Sar8(pair)),
                    _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits }),
                }
            }
            Op::Rol { lhs, rhs, bits } => {
                let pair = [vreg_to_id[lhs.0 as usize], vreg_to_id[rhs.0 as usize]];
                match bits {
                    64 => egraph.add(CryptoLang::Rol64(pair)),
                    32 => egraph.add(CryptoLang::Rol32(pair)),
                    _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits }),
                }
            }
            Op::Ror { lhs, rhs, bits } => {
                let pair = [vreg_to_id[lhs.0 as usize], vreg_to_id[rhs.0 as usize]];
                match bits {
                    64 => egraph.add(CryptoLang::Ror64(pair)),
                    32 => egraph.add(CryptoLang::Ror32(pair)),
                    _ => return Err(crate::error::CodegenError::UnsupportedBitWidth { bits }),
                }
            }
            Op::Cmp { cond, signed, lhs, rhs } => {
                let pair = [vreg_to_id[lhs.0 as usize], vreg_to_id[rhs.0 as usize]];
                match (cond, signed) {
                    (CmpCond::Eq, _) => egraph.add(CryptoLang::CmpEq(pair)),
                    (CmpCond::Ne, _) => egraph.add(CryptoLang::CmpNe(pair)),
                    (CmpCond::Lt, true) => egraph.add(CryptoLang::CmpLtS(pair)),
                    (CmpCond::Lt, false) => egraph.add(CryptoLang::CmpLtU(pair)),
                    (CmpCond::Le, true) => egraph.add(CryptoLang::CmpLeS(pair)),
                    (CmpCond::Le, false) => egraph.add(CryptoLang::CmpLeU(pair)),
                    (CmpCond::Gt, true) => egraph.add(CryptoLang::CmpGtS(pair)),
                    (CmpCond::Gt, false) => egraph.add(CryptoLang::CmpGtU(pair)),
                    (CmpCond::Ge, true) => egraph.add(CryptoLang::CmpGeS(pair)),
                    (CmpCond::Ge, false) => egraph.add(CryptoLang::CmpGeU(pair)),
                }
            }
        };
        vreg_to_id[inst.dst.0 as usize] = id;
    }

    let root = vreg_to_id[ret.0 as usize];
    let runner = Runner::default()
        .with_egraph(egraph)
        .with_iter_limit(10)
        .with_node_limit(4_000)
        .run(&rules());

    let extractor = Extractor::new(&runner.egraph, egg::AstSize);
    let (_, best) = extractor.find_best(root);

    *func = rebuild_ir(&best)?;
    ir::optimize(func)
}

fn rebuild_ir(expr: &RecExpr<CryptoLang>) -> Result<FuncIr> {
    let mut out = FuncIr::new();
    let mut node_to_vreg: Vec<VReg> = Vec::with_capacity(expr.as_ref().len());
    let mut cse: HashMap<CryptoLang, VReg> = HashMap::new();

    // Emit all `Arg` definitions at the function entry so `regalloc2` knows
    // incoming ABI registers are live from instruction 0.
    let mut args: Vec<usize> = expr
        .as_ref()
        .iter()
        .filter_map(|n| match *n {
            CryptoLang::Arg(idx) => Some(idx),
            _ => None,
        })
        .collect();
    args.sort_unstable();
    args.dedup();
    let mut arg_vregs: HashMap<usize, VReg> = HashMap::new();
    for reg_idx in args {
        let v = out.push(RAW_U64, Op::Arg { reg_idx });
        arg_vregs.insert(reg_idx, v);
    }

    for node in expr.as_ref() {
        if let CryptoLang::Arg(reg_idx) = *node {
            node_to_vreg.push(arg_vregs[&reg_idx]);
            continue;
        }
        let canonical = node.clone().map_children(|id| Id::from(node_to_vreg[usize::from(id)].0 as usize));
        if let Some(&existing) = cse.get(&canonical) {
            node_to_vreg.push(existing);
            continue;
        }
        let g = |id: Id| node_to_vreg[usize::from(id)];
        let kind = kind_of(node);
        let op = match *node {
            CryptoLang::Num(c) => Op::Const(c),
            CryptoLang::Arg(_) => unreachable!(),
            CryptoLang::Neg(a) => Op::Neg(g(a)),
            CryptoLang::Not(a) => Op::Not { src: g(a), is_bool: false },
            CryptoLang::BoolNot(a) => Op::Not { src: g(a), is_bool: true },
            CryptoLang::Add([a, b]) => Op::Add(g(a), g(b)),
            CryptoLang::Sub([a, b]) => Op::Sub(g(a), g(b)),
            CryptoLang::Mul([a, b]) => Op::Mul(g(a), g(b)),
            CryptoLang::And([a, b]) => Op::And(g(a), g(b)),
            CryptoLang::Or([a, b]) => Op::Or(g(a), g(b)),
            CryptoLang::Xor([a, b]) => Op::Xor(g(a), g(b)),
            CryptoLang::Shl64([a, b]) => Op::Shl { lhs: g(a), rhs: g(b), bits: 64 },
            CryptoLang::Shl32([a, b]) => Op::Shl { lhs: g(a), rhs: g(b), bits: 32 },
            CryptoLang::Shl16([a, b]) => Op::Shl { lhs: g(a), rhs: g(b), bits: 16 },
            CryptoLang::Shl8([a, b]) => Op::Shl { lhs: g(a), rhs: g(b), bits: 8 },
            CryptoLang::Shr64([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 64, signed: false },
            CryptoLang::Shr32([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 32, signed: false },
            CryptoLang::Shr16([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 16, signed: false },
            CryptoLang::Shr8([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 8, signed: false },
            CryptoLang::Sar64([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 64, signed: true },
            CryptoLang::Sar32([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 32, signed: true },
            CryptoLang::Sar16([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 16, signed: true },
            CryptoLang::Sar8([a, b]) => Op::Shr { lhs: g(a), rhs: g(b), bits: 8, signed: true },
            CryptoLang::Rol64([a, b]) => Op::Rol { lhs: g(a), rhs: g(b), bits: 64 },
            CryptoLang::Rol32([a, b]) => Op::Rol { lhs: g(a), rhs: g(b), bits: 32 },
            CryptoLang::Ror64([a, b]) => Op::Ror { lhs: g(a), rhs: g(b), bits: 64 },
            CryptoLang::Ror32([a, b]) => Op::Ror { lhs: g(a), rhs: g(b), bits: 32 },
            CryptoLang::NormBool(a)
            | CryptoLang::NormU8(a)
            | CryptoLang::NormI8(a)
            | CryptoLang::NormU16(a)
            | CryptoLang::NormI16(a)
            | CryptoLang::NormU32(a)
            | CryptoLang::NormI32(a) => Op::Norm { src: g(a), kind },
            CryptoLang::CmpEq([a, b]) => Op::Cmp { cond: CmpCond::Eq, signed: false, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpNe([a, b]) => Op::Cmp { cond: CmpCond::Ne, signed: false, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpLtS([a, b]) => Op::Cmp { cond: CmpCond::Lt, signed: true, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpLtU([a, b]) => Op::Cmp { cond: CmpCond::Lt, signed: false, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpLeS([a, b]) => Op::Cmp { cond: CmpCond::Le, signed: true, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpLeU([a, b]) => Op::Cmp { cond: CmpCond::Le, signed: false, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpGtS([a, b]) => Op::Cmp { cond: CmpCond::Gt, signed: true, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpGtU([a, b]) => Op::Cmp { cond: CmpCond::Gt, signed: false, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpGeS([a, b]) => Op::Cmp { cond: CmpCond::Ge, signed: true, lhs: g(a), rhs: g(b) },
            CryptoLang::CmpGeU([a, b]) => Op::Cmp { cond: CmpCond::Ge, signed: false, lhs: g(a), rhs: g(b) },
        };
        let v = out.push(kind, op);
        cse.insert(canonical, v);
        node_to_vreg.push(v);
    }

    out.ret = node_to_vreg.last().copied();
    Ok(out)
}
