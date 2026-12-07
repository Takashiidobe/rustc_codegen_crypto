use std::collections::HashMap;

use egg::{
    Analysis, Applier, ConditionalApplier, CostFunction, DidMerge, EGraph, Extractor, Id,
    Language, Pattern, RecExpr, Rewrite, Runner, Subst, Var, define_language, rewrite,
};

use crate::error::Result;
use crate::ir::{self, BasicBlock, CmpCond, FuncIr, IntKind, Op, Terminator, VReg};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExtVReg(pub u32);

impl std::fmt::Display for ExtVReg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ext{}", self.0)
    }
}

impl std::str::FromStr for ExtVReg {
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let rest = s.strip_prefix("ext").unwrap_or(s);
        Ok(Self(rest.parse()?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RolMask128(pub u8);

impl std::fmt::Display for RolMask128 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "vrmask128_{}", self.0)
    }
}

impl std::str::FromStr for RolMask128 {
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let rest = s.strip_prefix("vrmask128_").ok_or_else(|| "".parse::<u8>().unwrap_err())?;
        Ok(Self(rest.parse()?))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RolMask256(pub u8);

impl std::fmt::Display for RolMask256 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "vrmask256_{}", self.0)
    }
}

impl std::str::FromStr for RolMask256 {
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        let rest = s.strip_prefix("vrmask256_").ok_or_else(|| "".parse::<u8>().unwrap_err())?;
        Ok(Self(rest.parse()?))
    }
}

define_language! {
    pub enum CryptoLang {
        Num(u64),
        Arg(usize),
        "neg" = Neg(Id),
        "neg32" = Neg32(Id),
        "not" = Not(Id),
        "not32" = Not32(Id),
        "bnot" = BoolNot(Id),
        "lea32_3" = LeaScale32_3(Id),
        "lea32_5" = LeaScale32_5(Id),
        "lea32_9" = LeaScale32_9(Id),
        "lea64_3" = LeaScale64_3(Id),
        "lea64_5" = LeaScale64_5(Id),
        "lea64_9" = LeaScale64_9(Id),
        "+" = Add([Id; 2]),
        "+32" = Add32([Id; 2]),
        "-" = Sub([Id; 2]),
        "-32" = Sub32([Id; 2]),
        "*" = Mul([Id; 2]),
        "*32" = Mul32([Id; 2]),
        "&" = And([Id; 2]),
        "&32" = And32([Id; 2]),
        "|" = Or([Id; 2]),
        "|32" = Or32([Id; 2]),
        "^" = Xor([Id; 2]),
        "^32" = Xor32([Id; 2]),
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
        "select" = Select([Id; 3]),
        "select32" = Select32([Id; 3]),
        "mem0" = Mem0,
        "indexed_addr" = IndexedAddr([Id; 3]),
        "load" = Load([Id; 4]),
        "store" = Store([Id; 5]),
        "seq" = Seq([Id; 2]),
        Ext(ExtVReg),
        VRolMask128(RolMask128),
        VRolMask256(RolMask256),
        // 128-bit SIMD
        "varg" = VArg(Id),
        "stack_arg" = StackArg(Id),
        "vconst" = VConst(Id),
        "vadd32" = VAdd32([Id; 2]),
        "vsub32" = VSub32([Id; 2]),
        "vxor" = VXor([Id; 2]),
        "vand" = VAnd([Id; 2]),
        "vandnot" = VAndNot([Id; 2]),
        "vor" = VOr([Id; 2]),
        "vshl32" = VShl32([Id; 2]),
        "vshr32" = VShr32([Id; 2]),
        "vrol32" = VRol32([Id; 2]),
        "vpshufb" = VPshufb([Id; 2]),
        "vload" = VLoad([Id; 3]),
        "vstore" = VStore([Id; 4]),
        "vaesenc" = VAesEnc([Id; 2]),
        "vaesenclast" = VAesEncLast([Id; 2]),
        "vaesdec" = VAesDec([Id; 2]),
        "vaesdeclast" = VAesDecLast([Id; 2]),
        "vaesimc" = VAesImc(Id),
        "vaeskeygenassist" = VAesKeygenAssist([Id; 2]),
        "vpclmulqdq" = VPclmulqdq([Id; 3]),
        "vsha256rnds2" = VSha256Rnds2([Id; 3]),
        "vsha256msg1" = VSha256Msg1([Id; 2]),
        "vsha256msg2" = VSha256Msg2([Id; 2]),
        "vextract64" = VExtract64([Id; 2]),
        // 256-bit SIMD (AVX2)
        "v256_arg" = V256Arg(Id),
        "v256_add32" = V256Add32([Id; 2]),
        "v256_sub32" = V256Sub32([Id; 2]),
        "v256_xor" = V256Xor([Id; 2]),
        "v256_and" = V256And([Id; 2]),
        "v256_andnot" = V256AndNot([Id; 2]),
        "v256_or" = V256Or([Id; 2]),
        "v256_shl32" = V256Shl32([Id; 2]),
        "v256_shr32" = V256Shr32([Id; 2]),
        "v256_rol32" = V256Rol32([Id; 2]),
        "v256_pshufb" = V256Pshufb([Id; 2]),
        "v256_load" = V256Load([Id; 3]),
        "v256_store" = V256Store([Id; 4]),
        // 512-bit SIMD (AVX-512)
        "v512_arg" = V512Arg(Id),
        "v512_add32" = V512Add32([Id; 2]),
        "v512_sub32" = V512Sub32([Id; 2]),
        "v512_xor" = V512Xor([Id; 2]),
        "v512_and" = V512And([Id; 2]),
        "v512_andnot" = V512AndNot([Id; 2]),
        "v512_or" = V512Or([Id; 2]),
        "v512_shl32" = V512Shl32([Id; 2]),
        "v512_shr32" = V512Shr32([Id; 2]),
        "v512_rol32" = V512Rol32([Id; 2]),
        "v512_ternlog32" = V512Ternlog32([Id; 4]),
        "v512_load" = V512Load([Id; 3]),
        "v512_store" = V512Store([Id; 4]),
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
            CryptoLang::Neg32(a) => x(a).map(|a| (a as u32).wrapping_neg() as u64),
            CryptoLang::Not(a) => x(a).map(|a| !a),
            CryptoLang::Not32(a) => x(a).map(|a| (!(a as u32)) as u64),
            CryptoLang::BoolNot(a) => x(a).map(|a| a ^ 1),
            CryptoLang::LeaScale32_3(a) => x(a).map(|a| (a as u32).wrapping_mul(3) as u64),
            CryptoLang::LeaScale32_5(a) => x(a).map(|a| (a as u32).wrapping_mul(5) as u64),
            CryptoLang::LeaScale32_9(a) => x(a).map(|a| (a as u32).wrapping_mul(9) as u64),
            CryptoLang::LeaScale64_3(a) => x(a).map(|a| a.wrapping_mul(3)),
            CryptoLang::LeaScale64_5(a) => x(a).map(|a| a.wrapping_mul(5)),
            CryptoLang::LeaScale64_9(a) => x(a).map(|a| a.wrapping_mul(9)),
            CryptoLang::Add([a, b]) => Some(x(a)?.wrapping_add(x(b)?)),
            CryptoLang::Add32([a, b]) => Some((x(a)? as u32).wrapping_add(x(b)? as u32) as u64),
            CryptoLang::Sub([a, b]) => Some(x(a)?.wrapping_sub(x(b)?)),
            CryptoLang::Sub32([a, b]) => Some((x(a)? as u32).wrapping_sub(x(b)? as u32) as u64),
            CryptoLang::Mul([a, b]) => Some(x(a)?.wrapping_mul(x(b)?)),
            CryptoLang::Mul32([a, b]) => Some((x(a)? as u32).wrapping_mul(x(b)? as u32) as u64),
            CryptoLang::And([a, b]) => Some(x(a)? & x(b)?),
            CryptoLang::And32([a, b]) => Some(((x(a)? as u32) & (x(b)? as u32)) as u64),
            CryptoLang::Or([a, b]) => Some(x(a)? | x(b)?),
            CryptoLang::Or32([a, b]) => Some(((x(a)? as u32) | (x(b)? as u32)) as u64),
            CryptoLang::Xor([a, b]) => Some(x(a)? ^ x(b)?),
            CryptoLang::Xor32([a, b]) => Some(((x(a)? as u32) ^ (x(b)? as u32)) as u64),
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
            CryptoLang::Select([c, t, f]) => {
                let cv = x(c)?;
                if cv != 0 { x(t) } else { x(f) }
            }
            CryptoLang::Select32([c, t, f]) => {
                let cv = x(c)?;
                let v = if cv != 0 { x(t)? } else { x(f)? };
                Some((v as u32) as u64)
            }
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

fn is_bool_eclass(v: &'static str) -> impl Fn(&mut EGraph<CryptoLang, ConstFold>, Id, &Subst) -> bool {
    let var: Var = v.parse().unwrap();
    move |egraph, _, subst| {
        egraph[subst[var]].nodes.iter().any(|n| kind_of(n).is_bool)
            || matches!(egraph[subst[var]].data, Some(0 | 1))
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

struct MulLeaApplier {
    x: Var,
    c: Var,
    is_64: bool,
}

impl Applier<CryptoLang, ConstFold> for MulLeaApplier {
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
        let x_id = subst[self.x];
        let node = match (self.is_64, c) {
            (true, 3) => CryptoLang::LeaScale64_3(x_id),
            (true, 5) => CryptoLang::LeaScale64_5(x_id),
            (true, 9) => CryptoLang::LeaScale64_9(x_id),
            (false, 3) => CryptoLang::LeaScale32_3(x_id),
            (false, 5) => CryptoLang::LeaScale32_5(x_id),
            (false, 9) => CryptoLang::LeaScale32_9(x_id),
            _ => return vec![],
        };
        let new_id = egraph.add(node);
        if egraph.union(eclass, new_id) { vec![eclass] } else { vec![] }
    }
}

struct RotFuseApplier {
    x: Var,
    k1: Var,
    k2: Var,
    width: u64,
    first_left: bool,
    second_left: bool,
}

impl Applier<CryptoLang, ConstFold> for RotFuseApplier {
    fn apply_one(
        &self,
        egraph: &mut EGraph<CryptoLang, ConstFold>,
        eclass: Id,
        subst: &Subst,
        _searcher_ast: Option<&egg::PatternAst<CryptoLang>>,
        _rule_name: egg::Symbol,
    ) -> Vec<Id> {
        let (Some(a), Some(b)) = (egraph[subst[self.k1]].data, egraph[subst[self.k2]].data) else {
            return vec![];
        };
        let mask = self.width - 1;
        let d1 = if self.first_left { a & mask } else { (self.width - (a & mask)) & mask };
        let d2 = if self.second_left { b & mask } else { (self.width - (b & mask)) & mask };
        let total = (d1 + d2) & mask;
        let x_id = subst[self.x];
        let new_id = if total == 0 {
            x_id
        } else {
            let k_id = egraph.add(CryptoLang::Num(total));
            let node = if self.width == 64 {
                CryptoLang::Rol64([x_id, k_id])
            } else {
                CryptoLang::Rol32([x_id, k_id])
            };
            egraph.add(node)
        };
        if egraph.union(eclass, new_id) { vec![eclass] } else { vec![] }
    }
}

fn rules() -> Vec<Rewrite<CryptoLang, ConstFold>> {
    let mut r = vec![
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
        rewrite!("xor-andnot-or"; "(^ ?x (& (not ?x) ?y))" => "(| ?x ?y)"),
        rewrite!("xor-and-andnot"; "(^ ?x (& ?x ?y))" => "(& ?x (not ?y))"),
        rewrite!("xor-not-self"; "(^ ?x (not ?x))" => "18446744073709551615"),
        rewrite!("and-not-self"; "(& ?x (not ?x))" => "0"),
        rewrite!("or-not-self"; "(| ?x (not ?x))" => "18446744073709551615"),
        rewrite!("or-and-absorb"; "(| ?x (& ?x ?y))" => "?x"),
        rewrite!("and-or-absorb"; "(& ?x (| ?x ?y))" => "?x"),
        rewrite!("or-andnot-absorb"; "(| ?x (& (not ?x) ?y))" => "(| ?x ?y)"),
        rewrite!("and-ornot-absorb"; "(& ?x (| (not ?x) ?y))" => "(& ?x ?y)"),
        rewrite!("xor32-andnot-or"; "(^32 ?x (&32 (not32 ?x) ?y))" => "(|32 ?x ?y)"),
        rewrite!("xor32-and-andnot"; "(^32 ?x (&32 ?x ?y))" => "(&32 ?x (not32 ?y))"),
        rewrite!("xor32-not-self"; "(^32 ?x (not32 ?x))" => "4294967295"),
        rewrite!("and32-not-self"; "(&32 ?x (not32 ?x))" => "0"),
        rewrite!("or32-not-self"; "(|32 ?x (not32 ?x))" => "4294967295"),
        rewrite!("or32-and-absorb"; "(|32 ?x (&32 ?x ?y))" => "?x"),
        rewrite!("and32-or-absorb"; "(&32 ?x (|32 ?x ?y))" => "?x"),
        rewrite!("or32-andnot-absorb"; "(|32 ?x (&32 (not32 ?x) ?y))" => "(|32 ?x ?y)"),
        rewrite!("and32-ornot-absorb"; "(&32 ?x (|32 (not32 ?x) ?y))" => "(&32 ?x ?y)"),
        rewrite!("maj64-factor"; "(^ (^ (& ?a ?b) (& ?a ?c)) (& ?b ?c))" => "(^ (& (^ ?b ?c) ?a) (& ?b ?c))"),
        rewrite!("maj32-factor"; "(^32 (^32 (&32 ?a ?b) (&32 ?a ?c)) (&32 ?b ?c))" => "(^32 (&32 (^32 ?b ?c) ?a) (&32 ?b ?c))"),
        rewrite!("demorgan-and"; "(& (not ?a) (not ?b))" => "(not (| ?a ?b))"),
        rewrite!("demorgan-or"; "(| (not ?a) (not ?b))" => "(not (& ?a ?b))"),
        rewrite!("select-same"; "(| (& ?a ?m) (& ?a (not ?m)))" => "?a"),
        rewrite!("select-xor"; "(| (& ?a ?m) (& ?b (not ?m)))" => "(^ ?b (& ?m (^ ?a ?b)))"),
        Rewrite::new(
            "select64-mask",
            "(| (& ?a (neg ?c)) (& ?b (not (neg ?c))))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_bool_eclass("?c"),
                applier: "(select ?c ?a ?b)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "select64-xor-mask",
            "(^ ?b (& (neg ?c) (^ ?a ?b)))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_bool_eclass("?c"),
                applier: "(select ?c ?a ?b)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "select32-mask",
            "(|32 (&32 ?a (neg32 ?c)) (&32 ?b (not32 (neg32 ?c))))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_bool_eclass("?c"),
                applier: "(select32 ?c ?a ?b)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "select32-xor-mask",
            "(^32 ?b (&32 (neg32 ?c) (^32 ?a ?b)))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_bool_eclass("?c"),
                applier: "(select32 ?c ?a ?b)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        rewrite!("nonzero-bit-test"; "(eq (shr64 (| ?x (neg ?x)) 63) 0)" => "(eq ?x 0)"),
        rewrite!("xor-eq-zero"; "(eq (^ ?a ?b) 0)" => "(eq ?a ?b)"),
        rewrite!("sub-borrow-bit"; "(shr64 (^ ?a (| (^ ?a ?b) (^ (- ?a ?b) ?b))) 63)" => "(ltu ?a ?b)"),
        rewrite!("abs64-select"; "(- (^ ?x (sar64 ?x 63)) (sar64 ?x 63))" => "(select (lts ?x 0) (neg ?x) ?x)"),
        rewrite!("ltu-ne-zero"; "(ne (ltu ?a ?b) 0)" => "(ltu ?a ?b)"),
        // 32-bit identities & hardware zero-extension (`norm_u32` elimination)
        rewrite!("add32-0"; "(+32 ?x 0)" => "?x"),
        rewrite!("sub32-0"; "(-32 ?x 0)" => "?x"),
        rewrite!("sub32-self"; "(-32 ?x ?x)" => "0"),
        rewrite!("zero-sub32"; "(-32 0 ?x)" => "(neg32 ?x)"),
        rewrite!("mul32-0"; "(*32 ?x 0)" => "0"),
        rewrite!("mul32-1"; "(*32 ?x 1)" => "?x"),
        rewrite!("and32-0"; "(&32 ?x 0)" => "0"),
        rewrite!("and32-self"; "(&32 ?x ?x)" => "?x"),
        rewrite!("or32-0"; "(|32 ?x 0)" => "?x"),
        rewrite!("or32-self"; "(|32 ?x ?x)" => "?x"),
        rewrite!("xor32-0"; "(^32 ?x 0)" => "?x"),
        rewrite!("xor32-self"; "(^32 ?x ?x)" => "0"),
        rewrite!("neg32-neg32"; "(neg32 (neg32 ?x))" => "?x"),
        rewrite!("not32-not32"; "(not32 (not32 ?x))" => "?x"),
        rewrite!("add32-comm"; "(+32 ?a ?b)" => "(+32 ?b ?a)"),
        rewrite!("mul32-comm"; "(*32 ?a ?b)" => "(*32 ?b ?a)"),
        rewrite!("and32-comm"; "(&32 ?a ?b)" => "(&32 ?b ?a)"),
        rewrite!("or32-comm"; "(|32 ?a ?b)" => "(|32 ?b ?a)"),
        rewrite!("xor32-comm"; "(^32 ?a ?b)" => "(^32 ?b ?a)"),
        rewrite!("xor32-cancel"; "(^32 (^32 ?a ?b) ?b)" => "?a"),
        rewrite!("norm-add32"; "(norm_u32 (+32 ?a ?b))" => "(+32 ?a ?b)"),
        rewrite!("norm-sub32"; "(norm_u32 (-32 ?a ?b))" => "(-32 ?a ?b)"),
        rewrite!("norm-mul32"; "(norm_u32 (*32 ?a ?b))" => "(*32 ?a ?b)"),
        rewrite!("norm-and32"; "(norm_u32 (&32 ?a ?b))" => "(&32 ?a ?b)"),
        rewrite!("norm-or32"; "(norm_u32 (|32 ?a ?b))" => "(|32 ?a ?b)"),
        rewrite!("norm-xor32"; "(norm_u32 (^32 ?a ?b))" => "(^32 ?a ?b)"),
        rewrite!("norm-neg32"; "(norm_u32 (neg32 ?a))" => "(neg32 ?a)"),
        rewrite!("norm-not32"; "(norm_u32 (not32 ?a))" => "(not32 ?a)"),
        rewrite!("norm-shl32"; "(norm_u32 (shl32 ?a ?b))" => "(shl32 ?a ?b)"),
        rewrite!("norm-shr32"; "(norm_u32 (shr32 ?a ?b))" => "(shr32 ?a ?b)"),
        rewrite!("norm-sar32"; "(norm_u32 (sar32 ?a ?b))" => "(sar32 ?a ?b)"),
        rewrite!("norm-rol32"; "(norm_u32 (rol32 ?a ?b))" => "(rol32 ?a ?b)"),
        rewrite!("norm-ror32"; "(norm_u32 (ror32 ?a ?b))" => "(ror32 ?a ?b)"),
        rewrite!("add32-norm-l"; "(+32 (norm_u32 ?a) ?b)" => "(+32 ?a ?b)"),
        rewrite!("sub32-norm-l"; "(-32 (norm_u32 ?a) ?b)" => "(-32 ?a ?b)"),
        rewrite!("sub32-norm-r"; "(-32 ?a (norm_u32 ?b))" => "(-32 ?a ?b)"),
        rewrite!("mul32-norm-l"; "(*32 (norm_u32 ?a) ?b)" => "(*32 ?a ?b)"),
        rewrite!("and32-norm-l"; "(&32 (norm_u32 ?a) ?b)" => "(&32 ?a ?b)"),
        rewrite!("or32-norm-l"; "(|32 (norm_u32 ?a) ?b)" => "(|32 ?a ?b)"),
        rewrite!("xor32-norm-l"; "(^32 (norm_u32 ?a) ?b)" => "(^32 ?a ?b)"),
        rewrite!("neg32-norm"; "(neg32 (norm_u32 ?a))" => "(neg32 ?a)"),
        rewrite!("not32-norm"; "(not32 (norm_u32 ?a))" => "(not32 ?a)"),
        rewrite!("shl32-norm-l"; "(shl32 (norm_u32 ?a) ?b)" => "(shl32 ?a ?b)"),
        rewrite!("shl32-norm-r"; "(shl32 ?a (norm_u32 ?b))" => "(shl32 ?a ?b)"),
        rewrite!("shr32-norm-l"; "(shr32 (norm_u32 ?a) ?b)" => "(shr32 ?a ?b)"),
        rewrite!("shr32-norm-r"; "(shr32 ?a (norm_u32 ?b))" => "(shr32 ?a ?b)"),
        rewrite!("rol32-norm-l"; "(rol32 (norm_u32 ?a) ?b)" => "(rol32 ?a ?b)"),
        rewrite!("rol32-norm-r"; "(rol32 ?a (norm_u32 ?b))" => "(rol32 ?a ?b)"),
        rewrite!("ror32-norm-l"; "(ror32 (norm_u32 ?a) ?b)" => "(ror32 ?a ?b)"),
        rewrite!("ror32-norm-r"; "(ror32 ?a (norm_u32 ?b))" => "(ror32 ?a ?b)"),
        // Strength reduction: multiply by power of 2 -> shift
        Rewrite::new(
            "mul-pow2-64",
            "(* ?x ?c)".parse::<Pattern<CryptoLang>>().unwrap(),
            Pow2MulApplier { x: "?x".parse().unwrap(), c: "?c".parse().unwrap(), is_64: true },
        )
        .unwrap(),
        Rewrite::new(
            "mul-pow2-32",
            "(*32 ?x ?c)".parse::<Pattern<CryptoLang>>().unwrap(),
            Pow2MulApplier { x: "?x".parse().unwrap(), c: "?c".parse().unwrap(), is_64: false },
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
            "(|32 (shl32 ?x ?k1) (shr32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(rol32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        Rewrite::new(
            "ror32-const",
            "(|32 (shr32 ?x ?k1) (shl32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(ror32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        // Rotate recognition (variable shifts)
        rewrite!("and-norm-u32-63"; "(& (norm_u32 ?x) 63)" => "(& ?x 63)"),
        rewrite!("rol64-var"; "(| (shl64 ?x (& ?s 63)) (shr64 ?x (& (- 64 ?s) 63)))" => "(rol64 ?x ?s)"),
        rewrite!("rol64-var-u32"; "(| (shl64 ?x (& ?s 63)) (shr64 ?x (& (-32 64 ?s) 63)))" => "(rol64 ?x ?s)"),
        rewrite!("rol32-var"; "(|32 (shl32 ?x (&32 ?s 31)) (shr32 ?x (&32 (-32 32 ?s) 31)))" => "(rol32 ?x ?s)"),
        // Normalization (zext/sext) idempotence, dominance, and mask equivalence
        rewrite!("norm-bool-idem"; "(norm_bool (norm_bool ?x))" => "(norm_bool ?x)"),
        rewrite!("norm-u8-idem"; "(norm_u8 (norm_u8 ?x))" => "(norm_u8 ?x)"),
        rewrite!("norm-i8-idem"; "(norm_i8 (norm_i8 ?x))" => "(norm_i8 ?x)"),
        rewrite!("norm-u16-idem"; "(norm_u16 (norm_u16 ?x))" => "(norm_u16 ?x)"),
        rewrite!("norm-i16-idem"; "(norm_i16 (norm_i16 ?x))" => "(norm_i16 ?x)"),
        rewrite!("norm-u32-idem"; "(norm_u32 (norm_u32 ?x))" => "(norm_u32 ?x)"),
        rewrite!("norm-i32-idem"; "(norm_i32 (norm_i32 ?x))" => "(norm_i32 ?x)"),
        rewrite!("norm-u32-bool"; "(norm_u32 (norm_bool ?x))" => "(norm_bool ?x)"),
        rewrite!("norm-u32-u8"; "(norm_u32 (norm_u8 ?x))" => "(norm_u8 ?x)"),
        rewrite!("norm-u32-u16"; "(norm_u32 (norm_u16 ?x))" => "(norm_u16 ?x)"),
        rewrite!("norm-i32-i8"; "(norm_i32 (norm_i8 ?x))" => "(norm_i8 ?x)"),
        rewrite!("norm-i32-i16"; "(norm_i32 (norm_i16 ?x))" => "(norm_i16 ?x)"),
        rewrite!("and64-255"; "(& ?x 255)" => "(norm_u8 ?x)"),
        rewrite!("and32-255"; "(&32 ?x 255)" => "(norm_u8 ?x)"),
        rewrite!("and64-65535"; "(& ?x 65535)" => "(norm_u16 ?x)"),
        rewrite!("and32-65535"; "(&32 ?x 65535)" => "(norm_u16 ?x)"),
        rewrite!("and64-norm-bool-1"; "(& (norm_bool ?x) 1)" => "(norm_bool ?x)"),
        rewrite!("and32-norm-bool-1"; "(&32 (norm_bool ?x) 1)" => "(norm_bool ?x)"),
        rewrite!("shl64-32-norm-u32"; "(shl64 (norm_u32 ?x) 32)" => "(shl64 ?x 32)"),
        // Multiply by 3, 5, 9 -> 1-cycle lea
        Rewrite::new(
            "mul-lea-64",
            "(* ?x ?c)".parse::<Pattern<CryptoLang>>().unwrap(),
            MulLeaApplier { x: "?x".parse().unwrap(), c: "?c".parse().unwrap(), is_64: true },
        )
        .unwrap(),
        Rewrite::new(
            "mul-lea-32",
            "(*32 ?x ?c)".parse::<Pattern<CryptoLang>>().unwrap(),
            MulLeaApplier { x: "?x".parse().unwrap(), c: "?c".parse().unwrap(), is_64: false },
        )
        .unwrap(),
        // Rotate fusion: (rol (rol x k1) k2) -> (rol x (k1 + k2))
        Rewrite::new(
            "fuse-rol64-rol64",
            "(rol64 (rol64 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 64, first_left: true, second_left: true },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-rol64-ror64",
            "(rol64 (ror64 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 64, first_left: false, second_left: true },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-ror64-rol64",
            "(ror64 (rol64 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 64, first_left: true, second_left: false },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-ror64-ror64",
            "(ror64 (ror64 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 64, first_left: false, second_left: false },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-rol32-rol32",
            "(rol32 (rol32 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 32, first_left: true, second_left: true },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-rol32-ror32",
            "(rol32 (ror32 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 32, first_left: false, second_left: true },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-ror32-rol32",
            "(ror32 (rol32 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 32, first_left: true, second_left: false },
        )
        .unwrap(),
        Rewrite::new(
            "fuse-ror32-ror32",
            "(ror32 (ror32 ?x ?k1) ?k2)".parse::<Pattern<CryptoLang>>().unwrap(),
            RotFuseApplier { x: "?x".parse().unwrap(), k1: "?k1".parse().unwrap(), k2: "?k2".parse().unwrap(), width: 32, first_left: false, second_left: false },
        )
        .unwrap(),
        // SIMD commutativity, rotate recognition, and rotate fusion
        rewrite!("vadd32-comm"; "(vadd32 ?a ?b)" => "(vadd32 ?b ?a)"),
        rewrite!("vxor-comm"; "(vxor ?a ?b)" => "(vxor ?b ?a)"),
        rewrite!("vand-comm"; "(vand ?a ?b)" => "(vand ?b ?a)"),
        rewrite!("vor-comm"; "(vor ?a ?b)" => "(vor ?b ?a)"),
        rewrite!("vxor-cancel"; "(vxor (vxor ?a ?b) ?b)" => "?a"),
        Rewrite::new(
            "vrol32-const",
            "(vor (vshl32 ?x ?k1) (vshr32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(vrol32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        rewrite!("vrol32-16"; "(vrol32 ?x 16)" => "(vpshufb ?x vrmask128_16)"),
        rewrite!("vrol32-8"; "(vrol32 ?x 8)" => "(vpshufb ?x vrmask128_8)"),
        rewrite!("vrol32-24"; "(vrol32 ?x 24)" => "(vpshufb ?x vrmask128_24)"),
        // 256-bit SIMD commutativity & rotate recognition
        rewrite!("v256_add32-comm"; "(v256_add32 ?a ?b)" => "(v256_add32 ?b ?a)"),
        rewrite!("v256_xor-comm"; "(v256_xor ?a ?b)" => "(v256_xor ?b ?a)"),
        rewrite!("v256_and-comm"; "(v256_and ?a ?b)" => "(v256_and ?b ?a)"),
        rewrite!("v256_or-comm"; "(v256_or ?a ?b)" => "(v256_or ?b ?a)"),
        rewrite!("v256_xor-cancel"; "(v256_xor (v256_xor ?a ?b) ?b)" => "?a"),
        Rewrite::new(
            "v256_rol32-const",
            "(v256_or (v256_shl32 ?x ?k1) (v256_shr32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(v256_rol32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        rewrite!("v256_rol32-16"; "(v256_rol32 ?x 16)" => "(v256_pshufb ?x vrmask256_16)"),
        rewrite!("v256_rol32-8"; "(v256_rol32 ?x 8)" => "(v256_pshufb ?x vrmask256_8)"),
        rewrite!("v256_rol32-24"; "(v256_rol32 ?x 24)" => "(v256_pshufb ?x vrmask256_24)"),
        // 512-bit SIMD (AVX-512): vprold + vpternlogd (Ch / Maj)
        rewrite!("v512_add32-comm"; "(v512_add32 ?a ?b)" => "(v512_add32 ?b ?a)"),
        rewrite!("v512_xor-comm"; "(v512_xor ?a ?b)" => "(v512_xor ?b ?a)"),
        rewrite!("v512_and-comm"; "(v512_and ?a ?b)" => "(v512_and ?b ?a)"),
        rewrite!("v512_or-comm"; "(v512_or ?a ?b)" => "(v512_or ?b ?a)"),
        rewrite!("v512_xor-cancel"; "(v512_xor (v512_xor ?a ?b) ?b)" => "?a"),
        Rewrite::new(
            "v512_rol32-const",
            "(v512_or (v512_shl32 ?x ?k1) (v512_shr32 ?x ?k2))".parse::<Pattern<CryptoLang>>().unwrap(),
            ConditionalApplier {
                condition: is_rot_pair("?k1", "?k2", 32),
                applier: "(v512_rol32 ?x ?k1)".parse::<Pattern<CryptoLang>>().unwrap(),
            },
        )
        .unwrap(),
        // SHA-256 Ch(e, f, g) = (e & f) ^ (!e & g) -> vpternlogd(e, f, g, 0xCA = 202)
        rewrite!("v512_ternlog-ch"; "(v512_xor (v512_and ?e ?f) (v512_andnot ?e ?g))" => "(v512_ternlog32 ?e ?f ?g 202)"),
        // SHA-256 Maj(a, b, c) = (a & b) ^ (a & c) ^ (b & c) -> vpternlogd(a, b, c, 0xE8 = 232)
        rewrite!("v512_ternlog-maj"; "(v512_xor (v512_xor (v512_and ?a ?b) (v512_and ?a ?c)) (v512_and ?b ?c))" => "(v512_ternlog32 ?a ?b ?c 232)"),
    ];
    for cmp in ["eq", "ne", "lts", "ltu", "les", "leu", "gts", "gtu", "ges", "geu"] {
        for norm in ["norm_bool", "norm_u8", "norm_u16", "norm_u32"] {
            let lhs: Pattern<CryptoLang> = format!("({norm} ({cmp} ?a ?b))").parse().unwrap();
            let rhs: Pattern<CryptoLang> = format!("({cmp} ?a ?b)").parse().unwrap();
            r.push(Rewrite::new(format!("{norm}-{cmp}"), lhs, rhs).unwrap());
        }
        for (suffix, and_op) in [("and64", "&"), ("and32", "&32")] {
            let lhs: Pattern<CryptoLang> = format!("({and_op} ({cmp} ?a ?b) 1)").parse().unwrap();
            let rhs: Pattern<CryptoLang> = format!("({cmp} ?a ?b)").parse().unwrap();
            r.push(Rewrite::new(format!("{suffix}-{cmp}-1"), lhs, rhs).unwrap());
        }
    }
    r
}

const RAW_U64: IntKind = IntKind { bits: 64, signed: false, is_bool: false, is_vec: false };

fn kind_of(node: &CryptoLang) -> IntKind {
    match node {
        CryptoLang::VArg(_)
        | CryptoLang::VConst(_)
        | CryptoLang::VAdd32(_)
        | CryptoLang::VSub32(_)
        | CryptoLang::VXor(_)
        | CryptoLang::VAnd(_)
        | CryptoLang::VAndNot(_)
        | CryptoLang::VOr(_)
        | CryptoLang::VShl32(_)
        | CryptoLang::VShr32(_)
        | CryptoLang::VRol32(_)
        | CryptoLang::VPshufb(_)
        | CryptoLang::VRolMask128(_)
        | CryptoLang::VLoad(_)
        | CryptoLang::VStore(_)
        | CryptoLang::VAesEnc(_)
        | CryptoLang::VAesEncLast(_)
        | CryptoLang::VAesDec(_)
        | CryptoLang::VAesDecLast(_)
        | CryptoLang::VAesImc(_)
        | CryptoLang::VAesKeygenAssist(_)
        | CryptoLang::VPclmulqdq(_)
        | CryptoLang::VSha256Rnds2(_)
        | CryptoLang::VSha256Msg1(_)
        | CryptoLang::VSha256Msg2(_) => ir::VEC128,
        CryptoLang::V256Arg(_)
        | CryptoLang::V256Add32(_)
        | CryptoLang::V256Sub32(_)
        | CryptoLang::V256Xor(_)
        | CryptoLang::V256And(_)
        | CryptoLang::V256AndNot(_)
        | CryptoLang::V256Or(_)
        | CryptoLang::V256Shl32(_)
        | CryptoLang::V256Shr32(_)
        | CryptoLang::V256Rol32(_)
        | CryptoLang::V256Pshufb(_)
        | CryptoLang::VRolMask256(_)
        | CryptoLang::V256Load(_)
        | CryptoLang::V256Store(_) => ir::VEC256,
        CryptoLang::V512Arg(_)
        | CryptoLang::V512Add32(_)
        | CryptoLang::V512Sub32(_)
        | CryptoLang::V512Xor(_)
        | CryptoLang::V512And(_)
        | CryptoLang::V512AndNot(_)
        | CryptoLang::V512Or(_)
        | CryptoLang::V512Shl32(_)
        | CryptoLang::V512Shr32(_)
        | CryptoLang::V512Rol32(_)
        | CryptoLang::V512Ternlog32(_)
        | CryptoLang::V512Load(_)
        | CryptoLang::V512Store(_) => ir::VEC512,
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
        | CryptoLang::CmpGeU(_) => IntKind { bits: 8, signed: false, is_bool: true, is_vec: false },
        CryptoLang::NormU8(_) => IntKind { bits: 8, signed: false, is_bool: false, is_vec: false },
        CryptoLang::NormI8(_) => IntKind { bits: 8, signed: true, is_bool: false, is_vec: false },
        CryptoLang::NormU16(_) => IntKind { bits: 16, signed: false, is_bool: false, is_vec: false },
        CryptoLang::NormI16(_) => IntKind { bits: 16, signed: true, is_bool: false, is_vec: false },
        CryptoLang::NormU32(_)
        | CryptoLang::Neg32(_)
        | CryptoLang::Not32(_)
        | CryptoLang::LeaScale32_3(_)
        | CryptoLang::LeaScale32_5(_)
        | CryptoLang::LeaScale32_9(_)
        | CryptoLang::Add32(_)
        | CryptoLang::Sub32(_)
        | CryptoLang::Mul32(_)
        | CryptoLang::And32(_)
        | CryptoLang::Or32(_)
        | CryptoLang::Xor32(_)
        | CryptoLang::Shl32(_)
        | CryptoLang::Shr32(_)
        | CryptoLang::Sar32(_)
        | CryptoLang::Rol32(_)
        | CryptoLang::Ror32(_)
        | CryptoLang::Select32(_) => IntKind { bits: 32, signed: false, is_bool: false, is_vec: false },
        CryptoLang::NormI32(_) => IntKind { bits: 32, signed: true, is_bool: false, is_vec: false },
        CryptoLang::Shl16(_) | CryptoLang::Shr16(_) | CryptoLang::Sar16(_) => {
            IntKind { bits: 16, signed: false, is_bool: false, is_vec: false }
        }
        CryptoLang::Shl8(_) | CryptoLang::Shr8(_) | CryptoLang::Sar8(_) => {
            IntKind { bits: 8, signed: false, is_bool: false, is_vec: false }
        }
        _ => RAW_U64,
    }
}

struct CryptoCost;

impl CostFunction<CryptoLang> for CryptoCost {
    type Cost = usize;

    fn cost<C>(&mut self, enode: &CryptoLang, mut costs: C) -> Self::Cost
    where
        C: FnMut(Id) -> Self::Cost,
    {
        let op_cost = match enode {
            CryptoLang::Mul(_) | CryptoLang::Mul32(_) => 4,
            CryptoLang::VRol32(_) | CryptoLang::V256Rol32(_) => 4,
            CryptoLang::Ext(_) | CryptoLang::Seq(_) | CryptoLang::Mem0 => 0,
            CryptoLang::LeaScale32_3(_)
            | CryptoLang::LeaScale32_5(_)
            | CryptoLang::LeaScale32_9(_)
            | CryptoLang::LeaScale64_3(_)
            | CryptoLang::LeaScale64_5(_)
            | CryptoLang::LeaScale64_9(_) => 2,
            _ => 1,
        };
        enode.fold(op_cost, |sum, id| sum.saturating_add(costs(id)))
    }
}

fn pack_kind(k: IntKind) -> u64 {
    (k.bits as u64)
        | ((k.signed as u64) << 8)
        | ((k.is_bool as u64) << 9)
        | ((k.is_vec as u64) << 10)
}

fn unpack_kind(v: u64) -> IntKind {
    IntKind {
        bits: (v & 0xff) as u32,
        signed: ((v >> 8) & 1) != 0,
        is_bool: ((v >> 9) & 1) != 0,
        is_vec: ((v >> 10) & 1) != 0,
    }
}

pub fn optimize_with_egg(func: &mut FuncIr) -> Result<()> {
    if !func.is_single_block() {
        let mut ext_kinds = vec![None; func.next_vreg as usize];
        for bb in &func.blocks {
            for &(v, k) in &bb.params {
                ext_kinds[v.0 as usize] = Some(k);
            }
            for inst in &bb.insts {
                ext_kinds[inst.dst.0 as usize] = Some(inst.kind);
            }
        }
        let mut cross_block_uses = vec![false; func.next_vreg as usize];
        for (bi, bb) in func.blocks.iter().enumerate() {
            let mut def_in_bb = vec![false; func.next_vreg as usize];
            for &(v, _) in &bb.params {
                def_in_bb[v.0 as usize] = true;
            }
            for inst in &bb.insts {
                def_in_bb[inst.dst.0 as usize] = true;
                if let Some(d2) = inst.dst2 {
                    def_in_bb[d2.0 as usize] = true;
                }
            }
            for (oj, obb) in func.blocks.iter().enumerate() {
                if oj == bi {
                    continue;
                }
                for inst in &obb.insts {
                    inst.op.visit_uses(|v| {
                        if def_in_bb[v.0 as usize] {
                            cross_block_uses[v.0 as usize] = true;
                        }
                    });
                }
                obb.term.visit_uses(|v| {
                    if def_in_bb[v.0 as usize] {
                        cross_block_uses[v.0 as usize] = true;
                    }
                });
            }
        }
        for bi in 0..func.blocks.len() {
            let mut bb = std::mem::replace(
                &mut func.blocks[bi],
                BasicBlock {
                    params: Vec::new(),
                    insts: Vec::new(),
                    term: Terminator::Return { ret: None, ret2: None },
                },
            );
            let remap = optimize_block_with_egg(&mut bb, &mut func.next_vreg, &ext_kinds, &cross_block_uses)?;
            func.blocks[bi] = bb;
            for (oj, obb) in func.blocks.iter_mut().enumerate() {
                if oj != bi {
                    for inst in &mut obb.insts {
                        inst.op.remap(&remap);
                    }
                    obb.term.remap(&remap);
                }
            }
        }
        return ir::optimize(func);
    }
    let bb = &mut func.blocks[0];
    let (ret, ret2) = match bb.term {
        Terminator::Return { ret, ret2 } => (ret, ret2),
        _ => return Ok(()),
    };
    if ret2.is_some() || bb.insts.iter().any(|i| i.dst2.is_some() || matches!(i.op, Op::Call { .. })) {
        return Ok(());
    }
    let has_mem = bb
        .insts
        .iter()
        .any(|i| matches!(i.op, Op::Load { .. } | Op::Store { .. } | Op::VLoad { .. } | Op::VStore { .. }));
    if ret.is_none() && !has_mem {
        bb.insts.clear();
        return Ok(());
    }

    let mut egraph = EGraph::<CryptoLang, ConstFold>::default();
    let mut vreg_to_id = vec![Id::from(0); func.next_vreg as usize];
    let mut vconsts = Vec::new();
    let mut stack_args: Vec<(i32, IntKind)> = Vec::new();
    let mut mem_id = egraph.add(CryptoLang::Mem0);

    add_insts_to_egraph(&bb.insts, &mut egraph, &mut vreg_to_id, &mut vconsts, &mut stack_args, &mut mem_id)?;

    let root = match (ret, has_mem) {
        (Some(ret), false) => vreg_to_id[ret.0 as usize],
        (Some(ret), true) => {
            let r = vreg_to_id[ret.0 as usize];
            egraph.add(CryptoLang::Seq([mem_id, r]))
        }
        (None, true) => mem_id,
        (None, false) => unreachable!(),
    };
    let runner = Runner::default()
        .with_egraph(egraph)
        .with_iter_limit(10)
        .with_node_limit(4_000)
        .run(&rules());

    let extractor = Extractor::new(&runner.egraph, CryptoCost);
    let (_, best) = extractor.find_best(root);

    let noalias_arg_regs = func.noalias_arg_regs;
    let deref_arg_bytes = func.deref_arg_bytes;
    *func = rebuild_ir(&best, ret.is_some(), &vconsts, &stack_args)?;
    func.noalias_arg_regs = noalias_arg_regs;
    func.deref_arg_bytes = deref_arg_bytes;
    ir::optimize(func)
}

fn optimize_block_with_egg(
    bb: &mut BasicBlock,
    next_vreg: &mut u32,
    _ext_kinds: &[Option<IntKind>],
    cross_block_uses: &[bool],
) -> Result<Vec<VReg>> {
    if bb.insts.is_empty()
        || bb.insts.iter().any(|i| i.dst2.is_some() || matches!(i.op, Op::Call { .. }))
    {
        return Ok((0..*next_vreg).map(VReg).collect());
    }
    let mut live_outs = Vec::new();
    for inst in &bb.insts {
        if (inst.dst.0 as usize) < cross_block_uses.len()
            && cross_block_uses[inst.dst.0 as usize]
            && !live_outs.contains(&inst.dst)
        {
            live_outs.push(inst.dst);
        }
    }
    bb.term.visit_uses(|v| {
        if !live_outs.contains(&v) {
            live_outs.push(v);
        }
    });
    let has_mem = bb
        .insts
        .iter()
        .any(|i| matches!(i.op, Op::Load { .. } | Op::Store { .. } | Op::VLoad { .. } | Op::VStore { .. }));
    if live_outs.is_empty() && !has_mem {
        bb.insts.clear();
        return Ok((0..*next_vreg).map(VReg).collect());
    }

    let mut defined_here = vec![false; *next_vreg as usize];
    for inst in &bb.insts {
        defined_here[inst.dst.0 as usize] = true;
    }

    let mut egraph = EGraph::<CryptoLang, ConstFold>::default();
    let mut vreg_to_id = vec![Id::from(0); *next_vreg as usize];
    for (v, &def) in defined_here.iter().enumerate() {
        if !def {
            vreg_to_id[v] = egraph.add(CryptoLang::Ext(ExtVReg(v as u32)));
        }
    }
    let mut vconsts = Vec::new();
    let mut stack_args: Vec<(i32, IntKind)> = Vec::new();
    let mut mem_id = egraph.add(CryptoLang::Mem0);

    add_insts_to_egraph(&bb.insts, &mut egraph, &mut vreg_to_id, &mut vconsts, &mut stack_args, &mut mem_id)?;

    let mut out_ids = Vec::with_capacity(live_outs.len() + usize::from(has_mem));
    if has_mem {
        out_ids.push(mem_id);
    }
    for &v in &live_outs {
        out_ids.push(vreg_to_id[v.0 as usize]);
    }
    let root = if out_ids.len() == 1 {
        out_ids[0]
    } else {
        let mut acc = out_ids[0];
        for &id in &out_ids[1..] {
            acc = egraph.add(CryptoLang::Seq([acc, id]));
        }
        acc
    };

    let runner = Runner::default()
        .with_egraph(egraph)
        .with_iter_limit(10)
        .with_node_limit(4_000)
        .run(&rules());
    let extractor = Extractor::new(&runner.egraph, CryptoCost);
    let (_, best) = extractor.find_best(root);

    let mut new_ir = FuncIr {
        blocks: vec![BasicBlock { params: vec![], insts: vec![], term: bb.term.clone() }],
        next_vreg: *next_vreg,
        call_syms: Vec::new(),
        noalias_arg_regs: 0,
        deref_arg_bytes: [0; 6],
    };
    let new_outs = rebuild_into(&best, &mut new_ir, &vconsts, &stack_args, out_ids.len())?;
    *next_vreg = new_ir.next_vreg;
    bb.insts = std::mem::take(&mut new_ir.blocks[0].insts);

    let mut remap: Vec<VReg> = (0..*next_vreg).map(VReg).collect();
    let offset = usize::from(has_mem);
    for (i, &old_v) in live_outs.iter().enumerate() {
        if let Some(new_v) = new_outs[offset + i] {
            remap[old_v.0 as usize] = new_v;
        }
    }
    bb.term.remap(&remap);
    Ok(remap)
}

fn add_insts_to_egraph(
    insts: &[crate::ir::Inst],
    egraph: &mut EGraph<CryptoLang, ConstFold>,
    vreg_to_id: &mut [Id],
    vconsts: &mut Vec<(IntKind, [u64; 2])>,
    stack_args: &mut Vec<(i32, IntKind)>,
    mem_id: &mut Id,
) -> Result<()> {
    for inst in insts {
        let id = match inst.op {
            Op::Arg { reg_idx } => egraph.add(CryptoLang::Arg(reg_idx)),
            Op::Call { .. } => unreachable!("blocks with Op::Call skip egg"),
            Op::StackArg { offset, kind } => {
                let idx = stack_args.len() as u64;
                stack_args.push((offset, kind));
                let idx_id = egraph.add(CryptoLang::Num(idx));
                egraph.add(CryptoLang::StackArg(idx_id))
            }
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
            Op::Neg(s) => {
                let s = vreg_to_id[s.0 as usize];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Neg32(s))
                } else {
                    egraph.add(CryptoLang::Neg(s))
                }
            }
            Op::Not { src, is_bool } => {
                let s = vreg_to_id[src.0 as usize];
                if is_bool {
                    egraph.add(CryptoLang::BoolNot(s))
                } else if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Not32(s))
                } else {
                    egraph.add(CryptoLang::Not(s))
                }
            }
            Op::LeaScale { base, scale } => {
                let b = vreg_to_id[base.0 as usize];
                match (matches!(inst.kind.bits, 8 | 16 | 32), scale) {
                    (true, 2) => egraph.add(CryptoLang::LeaScale32_3(b)),
                    (true, 4) => egraph.add(CryptoLang::LeaScale32_5(b)),
                    (true, 8) => egraph.add(CryptoLang::LeaScale32_9(b)),
                    (false, 2) => egraph.add(CryptoLang::LeaScale64_3(b)),
                    (false, 4) => egraph.add(CryptoLang::LeaScale64_5(b)),
                    (false, 8) => egraph.add(CryptoLang::LeaScale64_9(b)),
                    _ => unreachable!("invalid LeaScale"),
                }
            }
            Op::IndexedAddr { base, index, scale } => {
                let base = vreg_to_id[base.0 as usize];
                let index = vreg_to_id[index.0 as usize];
                let scale = egraph.add(CryptoLang::Num(u64::from(scale)));
                egraph.add(CryptoLang::IndexedAddr([base, index, scale]))
            }
            Op::Load { base, offset, kind } => {
                let b = vreg_to_id[base.0 as usize];
                let off = egraph.add(CryptoLang::Num(offset as i64 as u64));
                let k = egraph.add(CryptoLang::Num(pack_kind(kind)));
                egraph.add(CryptoLang::Load([*mem_id, b, off, k]))
            }
            Op::Store { base, offset, val, kind } => {
                let b = vreg_to_id[base.0 as usize];
                let v = vreg_to_id[val.0 as usize];
                let off = egraph.add(CryptoLang::Num(offset as i64 as u64));
                let k = egraph.add(CryptoLang::Num(pack_kind(kind)));
                *mem_id = egraph.add(CryptoLang::Store([*mem_id, b, v, off, k]));
                *mem_id
            }
            Op::Add128 { .. } | Op::Sub128 { .. } | Op::MulWide64(_, _) => unreachable!(),
            Op::VArg { reg_idx } => {
                let idx = egraph.add(CryptoLang::Num(reg_idx as u64));
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Arg(idx)),
                    256 => egraph.add(CryptoLang::V256Arg(idx)),
                    _ => egraph.add(CryptoLang::VArg(idx)),
                }
            }
            Op::VConst(val) => {
                let idx = vconsts.len();
                vconsts.push((inst.kind, val));
                let idx_id = egraph.add(CryptoLang::Num(idx as u64));
                egraph.add(CryptoLang::VConst(idx_id))
            }
            Op::VAdd32(a, b) => {
                let p = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Add32(p)),
                    256 => egraph.add(CryptoLang::V256Add32(p)),
                    _ => egraph.add(CryptoLang::VAdd32(p)),
                }
            }
            Op::VSub32(a, b) => {
                let p = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Sub32(p)),
                    256 => egraph.add(CryptoLang::V256Sub32(p)),
                    _ => egraph.add(CryptoLang::VSub32(p)),
                }
            }
            Op::VXor(a, b) => {
                let p = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Xor(p)),
                    256 => egraph.add(CryptoLang::V256Xor(p)),
                    _ => egraph.add(CryptoLang::VXor(p)),
                }
            }
            Op::VAnd(a, b) => {
                let p = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512And(p)),
                    256 => egraph.add(CryptoLang::V256And(p)),
                    _ => egraph.add(CryptoLang::VAnd(p)),
                }
            }
            Op::VAndNot(a, b) => {
                let p = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512AndNot(p)),
                    256 => egraph.add(CryptoLang::V256AndNot(p)),
                    _ => egraph.add(CryptoLang::VAndNot(p)),
                }
            }
            Op::VOr(a, b) => {
                let p = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Or(p)),
                    256 => egraph.add(CryptoLang::V256Or(p)),
                    _ => egraph.add(CryptoLang::VOr(p)),
                }
            }
            Op::VAesEnc(a, b) => egraph.add(CryptoLang::VAesEnc([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::VAesEncLast(a, b) => egraph.add(CryptoLang::VAesEncLast([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::VAesDec(a, b) => egraph.add(CryptoLang::VAesDec([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::VAesDecLast(a, b) => egraph.add(CryptoLang::VAesDecLast([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::VAesImc(a) => egraph.add(CryptoLang::VAesImc(vreg_to_id[a.0 as usize])),
            Op::VAesKeygenAssist { src, imm } => {
                let k = egraph.add(CryptoLang::Num(u64::from(imm)));
                egraph.add(CryptoLang::VAesKeygenAssist([vreg_to_id[src.0 as usize], k]))
            }
            Op::VPclmulqdq { lhs, rhs, imm } => {
                let k = egraph.add(CryptoLang::Num(u64::from(imm)));
                egraph.add(CryptoLang::VPclmulqdq([vreg_to_id[lhs.0 as usize], vreg_to_id[rhs.0 as usize], k]))
            }
            Op::VSha256Rnds2 { a, b, k } => egraph.add(CryptoLang::VSha256Rnds2([
                vreg_to_id[a.0 as usize],
                vreg_to_id[b.0 as usize],
                vreg_to_id[k.0 as usize],
            ])),
            Op::VSha256Msg1(a, b) => egraph.add(CryptoLang::VSha256Msg1([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::VSha256Msg2(a, b) => egraph.add(CryptoLang::VSha256Msg2([vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]])),
            Op::VExtract64 { src, lane } => {
                let k = egraph.add(CryptoLang::Num(u64::from(lane)));
                egraph.add(CryptoLang::VExtract64([vreg_to_id[src.0 as usize], k]))
            }
            Op::VShl32 { lhs, imm } => {
                let k = egraph.add(CryptoLang::Num(imm as u64));
                let p = [vreg_to_id[lhs.0 as usize], k];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Shl32(p)),
                    256 => egraph.add(CryptoLang::V256Shl32(p)),
                    _ => egraph.add(CryptoLang::VShl32(p)),
                }
            }
            Op::VShr32 { lhs, imm } => {
                let k = egraph.add(CryptoLang::Num(imm as u64));
                let p = [vreg_to_id[lhs.0 as usize], k];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Shr32(p)),
                    256 => egraph.add(CryptoLang::V256Shr32(p)),
                    _ => egraph.add(CryptoLang::VShr32(p)),
                }
            }
            Op::VRol32 { lhs, imm } => {
                let k = egraph.add(CryptoLang::Num(imm as u64));
                let p = [vreg_to_id[lhs.0 as usize], k];
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Rol32(p)),
                    256 => egraph.add(CryptoLang::V256Rol32(p)),
                    _ => egraph.add(CryptoLang::VRol32(p)),
                }
            }
            Op::VPshufb { lhs, mask } => {
                let p = [vreg_to_id[lhs.0 as usize], vreg_to_id[mask.0 as usize]];
                if inst.kind.bits == 256 { egraph.add(CryptoLang::V256Pshufb(p)) } else { egraph.add(CryptoLang::VPshufb(p)) }
            }
            Op::VTernlog32 { a, b, c, imm } => {
                let k = egraph.add(CryptoLang::Num(imm as u64));
                egraph.add(CryptoLang::V512Ternlog32([
                    vreg_to_id[a.0 as usize],
                    vreg_to_id[b.0 as usize],
                    vreg_to_id[c.0 as usize],
                    k,
                ]))
            }
            Op::VLoad { base, offset } => {
                let b = vreg_to_id[base.0 as usize];
                let off = egraph.add(CryptoLang::Num(offset as i64 as u64));
                match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Load([*mem_id, b, off])),
                    256 => egraph.add(CryptoLang::V256Load([*mem_id, b, off])),
                    _ => egraph.add(CryptoLang::VLoad([*mem_id, b, off])),
                }
            }
            Op::VStore { base, offset, val } => {
                let b = vreg_to_id[base.0 as usize];
                let v = vreg_to_id[val.0 as usize];
                let off = egraph.add(CryptoLang::Num(offset as i64 as u64));
                *mem_id = match inst.kind.bits {
                    512 => egraph.add(CryptoLang::V512Store([*mem_id, b, v, off])),
                    256 => egraph.add(CryptoLang::V256Store([*mem_id, b, v, off])),
                    _ => egraph.add(CryptoLang::VStore([*mem_id, b, v, off])),
                };
                *mem_id
            }
            Op::Add(a, b) => {
                let pair = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Add32(pair))
                } else {
                    egraph.add(CryptoLang::Add(pair))
                }
            }
            Op::Sub(a, b) => {
                let pair = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Sub32(pair))
                } else {
                    egraph.add(CryptoLang::Sub(pair))
                }
            }
            Op::Mul(a, b) => {
                let pair = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Mul32(pair))
                } else {
                    egraph.add(CryptoLang::Mul(pair))
                }
            }
            Op::And(a, b) => {
                let pair = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::And32(pair))
                } else {
                    egraph.add(CryptoLang::And(pair))
                }
            }
            Op::Or(a, b) => {
                let pair = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Or32(pair))
                } else {
                    egraph.add(CryptoLang::Or(pair))
                }
            }
            Op::Xor(a, b) => {
                let pair = [vreg_to_id[a.0 as usize], vreg_to_id[b.0 as usize]];
                if matches!(inst.kind.bits, 8 | 16 | 32) {
                    egraph.add(CryptoLang::Xor32(pair))
                } else {
                    egraph.add(CryptoLang::Xor(pair))
                }
            }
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
            Op::Select { cond, true_val, false_val, bits } => {
                let args = [
                    vreg_to_id[cond.0 as usize],
                    vreg_to_id[true_val.0 as usize],
                    vreg_to_id[false_val.0 as usize],
                ];
                if bits <= 32 {
                    egraph.add(CryptoLang::Select32(args))
                } else {
                    egraph.add(CryptoLang::Select(args))
                }
            }
        };
        vreg_to_id[inst.dst.0 as usize] = id;
    }
    Ok(())
}

fn rebuild_ir(
    expr: &RecExpr<CryptoLang>,
    has_ret: bool,
    vconsts: &[(IntKind, [u64; 2])],
    stack_args: &[(i32, IntKind)],
) -> Result<FuncIr> {
    let mut out = FuncIr::new();
    let outs = rebuild_into(expr, &mut out, vconsts, stack_args, usize::from(has_ret))?;
    let ret = if has_ret { outs.last().copied().flatten() } else { None };
    out.blocks[0].term = Terminator::Return { ret, ret2: None };
    Ok(out)
}

fn rebuild_into(
    expr: &RecExpr<CryptoLang>,
    out: &mut FuncIr,
    vconsts: &[(IntKind, [u64; 2])],
    stack_args: &[(i32, IntKind)],
    out_count: usize,
) -> Result<Vec<Option<VReg>>> {
    let mut node_to_vreg: Vec<Option<VReg>> = Vec::with_capacity(expr.as_ref().len());
    let mut consts: Vec<Option<u64>> = Vec::with_capacity(expr.as_ref().len());
    let mut cse: HashMap<CryptoLang, VReg> = HashMap::new();
    let mut seq_outs: Vec<Option<VReg>> = Vec::new();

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
    let mut vargs: Vec<(usize, u32)> = expr
        .as_ref()
        .iter()
        .filter_map(|n| match *n {
            CryptoLang::VArg(id) => match expr[id] {
                CryptoLang::Num(idx) => Some((idx as usize, 128)),
                _ => None,
            },
            CryptoLang::V256Arg(id) => match expr[id] {
                CryptoLang::Num(idx) => Some((idx as usize, 256)),
                _ => None,
            },
            CryptoLang::V512Arg(id) => match expr[id] {
                CryptoLang::Num(idx) => Some((idx as usize, 512)),
                _ => None,
            },
            _ => None,
        })
        .collect();
    vargs.sort_unstable();
    vargs.dedup();
    let mut varg_vregs: HashMap<(usize, u32), VReg> = HashMap::new();
    for (reg_idx, bits) in vargs {
        let kind = match bits {
            512 => ir::VEC512,
            256 => ir::VEC256,
            _ => ir::VEC128,
        };
        let v = out.push(kind, Op::VArg { reg_idx });
        varg_vregs.insert((reg_idx, bits), v);
    }

    for node in expr.as_ref() {
        match *node {
            CryptoLang::Ext(ExtVReg(v)) => {
                node_to_vreg.push(Some(VReg(v)));
                consts.push(None);
                continue;
            }
            CryptoLang::Arg(reg_idx) => {
                node_to_vreg.push(Some(arg_vregs[&reg_idx]));
                consts.push(None);
                continue;
            }
            CryptoLang::StackArg(id) => {
                let (offset, kind) = stack_args[consts[usize::from(id)].unwrap() as usize];
                let v = out.push(kind, Op::StackArg { offset, kind });
                node_to_vreg.push(Some(v));
                consts.push(None);
                continue;
            }
            CryptoLang::VArg(id) => {
                let reg_idx = consts[usize::from(id)].unwrap() as usize;
                node_to_vreg.push(Some(varg_vregs[&(reg_idx, 128)]));
                consts.push(None);
                continue;
            }
            CryptoLang::V256Arg(id) => {
                let reg_idx = consts[usize::from(id)].unwrap() as usize;
                node_to_vreg.push(Some(varg_vregs[&(reg_idx, 256)]));
                consts.push(None);
                continue;
            }
            CryptoLang::V512Arg(id) => {
                let reg_idx = consts[usize::from(id)].unwrap() as usize;
                node_to_vreg.push(Some(varg_vregs[&(reg_idx, 512)]));
                consts.push(None);
                continue;
            }
            CryptoLang::Mem0 => {
                node_to_vreg.push(None);
                consts.push(None);
                continue;
            }
            CryptoLang::Seq([l, r]) => {
                if seq_outs.is_empty() {
                    seq_outs.push(node_to_vreg[usize::from(l)]);
                }
                seq_outs.push(node_to_vreg[usize::from(r)]);
                node_to_vreg.push(None);
                consts.push(None);
                continue;
            }
            _ => {}
        }
        let canonical = node.clone().map_children(|id| {
            let idx = node_to_vreg[usize::from(id)].map(|v| v.0 as usize).unwrap_or(usize::MAX);
            Id::from(idx)
        });
        if let Some(&existing) = cse.get(&canonical) {
            node_to_vreg.push(Some(existing));
            consts.push(if let CryptoLang::Num(c) = *node { Some(c) } else { None });
            continue;
        }
        let g = |id: Id| node_to_vreg[usize::from(id)].expect("non-value node used as VReg");
        let mut kind = kind_of(node);
        let op = match *node {
            CryptoLang::Num(c) => Op::Const(c),
            CryptoLang::Arg(_)
            | CryptoLang::VArg(_)
            | CryptoLang::V256Arg(_)
            | CryptoLang::V512Arg(_)
            | CryptoLang::Mem0
            | CryptoLang::Ext(_)
            | CryptoLang::StackArg(_)
            | CryptoLang::Seq(_) => unreachable!(),
            CryptoLang::VConst(id) => {
                let (const_kind, val) = vconsts[consts[usize::from(id)].unwrap() as usize];
                kind = const_kind;
                Op::VConst(val)
            }
            CryptoLang::VRolMask128(RolMask128(k)) | CryptoLang::VRolMask256(RolMask256(k)) => {
                Op::VConst(rol_mask_128(k))
            }
            CryptoLang::VAdd32([a, b])
            | CryptoLang::V256Add32([a, b])
            | CryptoLang::V512Add32([a, b]) => Op::VAdd32(g(a), g(b)),
            CryptoLang::VSub32([a, b])
            | CryptoLang::V256Sub32([a, b])
            | CryptoLang::V512Sub32([a, b]) => Op::VSub32(g(a), g(b)),
            CryptoLang::VXor([a, b])
            | CryptoLang::V256Xor([a, b])
            | CryptoLang::V512Xor([a, b]) => Op::VXor(g(a), g(b)),
            CryptoLang::VAnd([a, b])
            | CryptoLang::V256And([a, b])
            | CryptoLang::V512And([a, b]) => Op::VAnd(g(a), g(b)),
            CryptoLang::VAndNot([a, b])
            | CryptoLang::V256AndNot([a, b])
            | CryptoLang::V512AndNot([a, b]) => Op::VAndNot(g(a), g(b)),
            CryptoLang::VOr([a, b])
            | CryptoLang::V256Or([a, b])
            | CryptoLang::V512Or([a, b]) => Op::VOr(g(a), g(b)),
            CryptoLang::VShl32([a, k])
            | CryptoLang::V256Shl32([a, k])
            | CryptoLang::V512Shl32([a, k]) => {
                Op::VShl32 { lhs: g(a), imm: consts[usize::from(k)].unwrap() as u8 }
            }
            CryptoLang::VShr32([a, k])
            | CryptoLang::V256Shr32([a, k])
            | CryptoLang::V512Shr32([a, k]) => {
                Op::VShr32 { lhs: g(a), imm: consts[usize::from(k)].unwrap() as u8 }
            }
            CryptoLang::VRol32([a, k])
            | CryptoLang::V256Rol32([a, k])
            | CryptoLang::V512Rol32([a, k]) => {
                Op::VRol32 { lhs: g(a), imm: consts[usize::from(k)].unwrap() as u8 }
            }
            CryptoLang::VPshufb([a, m]) | CryptoLang::V256Pshufb([a, m]) => {
                Op::VPshufb { lhs: g(a), mask: g(m) }
            }
            CryptoLang::V512Ternlog32([a, b, c, k]) => Op::VTernlog32 {
                a: g(a),
                b: g(b),
                c: g(c),
                imm: consts[usize::from(k)].unwrap() as u8,
            },
            CryptoLang::VAesEnc([a, b]) => Op::VAesEnc(g(a), g(b)),
            CryptoLang::VAesEncLast([a, b]) => Op::VAesEncLast(g(a), g(b)),
            CryptoLang::VAesDec([a, b]) => Op::VAesDec(g(a), g(b)),
            CryptoLang::VAesDecLast([a, b]) => Op::VAesDecLast(g(a), g(b)),
            CryptoLang::VAesImc(a) => Op::VAesImc(g(a)),
            CryptoLang::VAesKeygenAssist([a, k]) => Op::VAesKeygenAssist {
                src: g(a),
                imm: consts[usize::from(k)].unwrap() as u8,
            },
            CryptoLang::VPclmulqdq([a, b, k]) => Op::VPclmulqdq {
                lhs: g(a),
                rhs: g(b),
                imm: consts[usize::from(k)].unwrap() as u8,
            },
            CryptoLang::VSha256Rnds2([a, b, k]) => Op::VSha256Rnds2 {
                a: g(a),
                b: g(b),
                k: g(k),
            },
            CryptoLang::VSha256Msg1([a, b]) => Op::VSha256Msg1(g(a), g(b)),
            CryptoLang::VSha256Msg2([a, b]) => Op::VSha256Msg2(g(a), g(b)),
            CryptoLang::VExtract64([s, k]) => Op::VExtract64 {
                src: g(s),
                lane: consts[usize::from(k)].unwrap() as u8,
            },
            CryptoLang::VLoad([_, base, off_id])
            | CryptoLang::V256Load([_, base, off_id])
            | CryptoLang::V512Load([_, base, off_id]) => {
                let offset = consts[usize::from(off_id)].unwrap() as i64 as i32;
                Op::VLoad { base: g(base), offset }
            }
            CryptoLang::VStore([_, base, val, off_id])
            | CryptoLang::V256Store([_, base, val, off_id])
            | CryptoLang::V512Store([_, base, val, off_id]) => {
                let offset = consts[usize::from(off_id)].unwrap() as i64 as i32;
                Op::VStore { base: g(base), offset, val: g(val) }
            }
            CryptoLang::IndexedAddr([base, index, scale]) => Op::IndexedAddr {
                base: g(base),
                index: g(index),
                scale: consts[usize::from(scale)].unwrap() as u8,
            },
            CryptoLang::Load([_, base, off_id, kind_id]) => {
                let offset = consts[usize::from(off_id)].unwrap() as i64 as i32;
                kind = unpack_kind(consts[usize::from(kind_id)].unwrap());
                Op::Load { base: g(base), offset, kind }
            }
            CryptoLang::Store([_, base, val, off_id, kind_id]) => {
                let offset = consts[usize::from(off_id)].unwrap() as i64 as i32;
                kind = unpack_kind(consts[usize::from(kind_id)].unwrap());
                Op::Store { base: g(base), offset, val: g(val), kind }
            }
            CryptoLang::Neg(a) | CryptoLang::Neg32(a) => Op::Neg(g(a)),
            CryptoLang::Not(a) | CryptoLang::Not32(a) => Op::Not { src: g(a), is_bool: false },
            CryptoLang::BoolNot(a) => Op::Not { src: g(a), is_bool: true },
            CryptoLang::LeaScale32_3(a) | CryptoLang::LeaScale64_3(a) => Op::LeaScale { base: g(a), scale: 2 },
            CryptoLang::LeaScale32_5(a) | CryptoLang::LeaScale64_5(a) => Op::LeaScale { base: g(a), scale: 4 },
            CryptoLang::LeaScale32_9(a) | CryptoLang::LeaScale64_9(a) => Op::LeaScale { base: g(a), scale: 8 },
            CryptoLang::Add([a, b]) | CryptoLang::Add32([a, b]) => Op::Add(g(a), g(b)),
            CryptoLang::Sub([a, b]) | CryptoLang::Sub32([a, b]) => Op::Sub(g(a), g(b)),
            CryptoLang::Mul([a, b]) | CryptoLang::Mul32([a, b]) => Op::Mul(g(a), g(b)),
            CryptoLang::And([a, b]) | CryptoLang::And32([a, b]) => Op::And(g(a), g(b)),
            CryptoLang::Or([a, b]) | CryptoLang::Or32([a, b]) => Op::Or(g(a), g(b)),
            CryptoLang::Xor([a, b]) | CryptoLang::Xor32([a, b]) => Op::Xor(g(a), g(b)),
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
            CryptoLang::Select([c, t, f]) => Op::Select { cond: g(c), true_val: g(t), false_val: g(f), bits: 64 },
            CryptoLang::Select32([c, t, f]) => Op::Select { cond: g(c), true_val: g(t), false_val: g(f), bits: 32 },
        };
        let v = out.push(kind, op);
        if !matches!(
            node,
            CryptoLang::Store(_)
                | CryptoLang::VStore(_)
                | CryptoLang::V256Store(_)
                | CryptoLang::V512Store(_)
        ) {
            cse.insert(canonical, v);
        }
        node_to_vreg.push(Some(v));
        consts.push(if let CryptoLang::Num(c) = *node { Some(c) } else { None });
    }

    if seq_outs.is_empty() && out_count > 0 {
        Ok(vec![node_to_vreg.last().copied().flatten()])
    } else {
        Ok(seq_outs)
    }
}

fn rol_mask_128(k: u8) -> [u64; 2] {
    let lo = match k {
        8 => 0x0605_0407_0201_0003,
        16 => 0x0504_0706_0100_0302,
        24 => 0x0407_0605_0003_0201,
        _ => unreachable!("invalid byte-aligned rotate mask"),
    };
    [lo, lo + 0x0808_0808_0808_0808]
}
