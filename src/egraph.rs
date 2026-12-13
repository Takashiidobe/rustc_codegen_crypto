use std::collections::HashMap;
use std::sync::LazyLock;

use egglog::ast::Expr;
use egglog::extract::{CostModel, Extractor};
use egglog::{EGraph, Enode, Function, Term, TermDag, TermId, Value, add_primitive};

use crate::error::{CodegenError, Result};
use crate::features::TargetFeatures;
use crate::ir::{self, CmpCond, FuncIr, Inst, IntKind, Op, Terminator, VReg};
use crate::rvsdg::{self, Region, RegionTerm, RvsdgFunc, RvsdgNode};

const RAW_U64: IntKind = IntKind { bits: 64, signed: false, is_bool: false, is_vec: false };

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

fn rol_mask_128(k: u8) -> [u64; 2] {
    let lo = match k {
        8 => 0x0605_0407_0201_0003,
        16 => 0x0504_0706_0100_0302,
        24 => 0x0407_0605_0003_0201,
        _ => unreachable!("invalid byte-aligned rotate mask"),
    };
    [lo, lo + 0x0808_0808_0808_0808]
}

fn kind_of_head(head: &str) -> IntKind {
    match head {
        "VArg" | "VConst" | "VAdd32" | "VSub32" | "VCmpEq32" | "VBroadcast32" | "VXor" | "VAnd" | "VAndNot" | "VOr"
        | "VShl32" | "VShr32" | "VRol32" | "VPshufb" | "VRolMask128" | "VLoad" | "VStore"
        | "VAesEnc" | "VAesEncLast" | "VAesDec" | "VAesDecLast" | "VAesImc"
        | "VAesKeygenAssist" | "VPclmulqdq" | "VSha256Rnds2" | "VSha256Msg1"
        | "VSha256Msg2" => ir::VEC128,
        "V256Arg" | "V256Add32" | "V256Sub32" | "V256Xor" | "V256And" | "V256AndNot"
        | "V256Or" | "V256Shl32" | "V256Shr32" | "V256Rol32" | "V256Pshufb" | "VRolMask256"
        | "V256Load" | "V256Store" => ir::VEC256,
        "V512Arg" | "V512Add32" | "V512Sub32" | "V512Xor" | "V512And" | "V512AndNot"
        | "V512Or" | "V512Shl32" | "V512Shr32" | "V512Rol32" | "V512Ternlog32" | "V512Load"
        | "V512Store" => ir::VEC512,
        "NormBool" | "BoolNot" | "CmpEq" | "CmpNe" | "CmpLtS" | "CmpLtU" | "CmpLeS"
        | "CmpLeU" | "CmpGtS" | "CmpGtU" | "CmpGeS" | "CmpGeU" => {
            IntKind { bits: 8, signed: false, is_bool: true, is_vec: false }
        }
        "NormU8" => IntKind { bits: 8, signed: false, is_bool: false, is_vec: false },
        "NormI8" => IntKind { bits: 8, signed: true, is_bool: false, is_vec: false },
        "NormU16" => IntKind { bits: 16, signed: false, is_bool: false, is_vec: false },
        "NormI16" => IntKind { bits: 16, signed: true, is_bool: false, is_vec: false },
        "NormU32" | "Neg32" | "Not32" | "LeaScale32_3" | "LeaScale32_5" | "LeaScale32_9"
        | "Add32" | "Sub32" | "Mul32" | "And32" | "Or32" | "Xor32" | "Shl32" | "Shr32"
        | "Sar32" | "Rol32" | "Ror32" | "Select32" => {
            IntKind { bits: 32, signed: false, is_bool: false, is_vec: false }
        }
        "NormI32" => IntKind { bits: 32, signed: true, is_bool: false, is_vec: false },
        "Rol16" | "Ror16" | "Shl16" | "Shr16" | "Sar16" => {
            IntKind { bits: 16, signed: false, is_bool: false, is_vec: false }
        }
        "Rol8" | "Ror8" | "Shl8" | "Shr8" | "Sar8" => {
            IntKind { bits: 8, signed: false, is_bool: false, is_vec: false }
        }
        _ => RAW_U64,
    }
}

struct CryptoCostModel;

impl CostModel<usize> for CryptoCostModel {
    fn fold(&self, _head: &str, children_cost: &[usize], head_cost: usize) -> usize {
        children_cost.iter().fold(head_cost, |acc, c| acc.saturating_add(*c))
    }

    fn enode_cost(&self, _egraph: &EGraph, func: &Function, _enode: &Enode<'_>) -> usize {
        match func.name() {
            "Mul" | "Mul32" | "VRol32" | "V256Rol32" | "MulWide64" | "CarryingMul64" => 4,
            "Ext" | "Seq" | "Mem0" | "PairLo" | "PairHi" => 0,
            "LeaScale32_3" | "LeaScale32_5" | "LeaScale32_9" | "LeaScale64_3"
            | "LeaScale64_5" | "LeaScale64_9" => 2,
            _ => 1,
        }
    }

    fn base_value_cost(
        &self,
        _egraph: &EGraph,
        _sort: &egglog::ArcSort,
        _value: Value,
    ) -> usize {
        0
    }
}

const AVX_RULES: &str = r#"
(rewrite (VRol32 x 16) (VPshufb x (VRolMask128 16)))
(rewrite (VRol32 x 8) (VPshufb x (VRolMask128 8)))
(rewrite (VRol32 x 24) (VPshufb x (VRolMask128 24)))
"#;

const AVX2_RULES: &str = r#"
(rewrite (V256Rol32 x 16) (V256Pshufb x (VRolMask256 16)))
(rewrite (V256Rol32 x 8) (V256Pshufb x (VRolMask256 8)))
(rewrite (V256Rol32 x 24) (V256Pshufb x (VRolMask256 24)))
"#;

const AVX512_RULES: &str = r#"
(rewrite (V512Xor (V512And e f) (V512AndNot e g)) (V512Ternlog32 e f g 202))
(rewrite (V512Xor (V512Xor (V512And a b) (V512And a c)) (V512And b c)) (V512Ternlog32 a b c 232))
"#;

static EGGLOG_PRELUDE: LazyLock<String> = LazyLock::new(|| {
    let mut s = String::from(
        r#"
(datatype CryptoExpr
  (Num i64)
  (Arg i64)
  (Ext i64)
  (StackArg i64)
  (VConst i64)
  (VRolMask128 i64)
  (VRolMask256 i64)
  (Mem0)
  (Count i64 i64 CryptoExpr)
  (Bextr i64 CryptoExpr CryptoExpr)
  (LaneShift i64 i64 CryptoExpr CryptoExpr)
  (Bswap16 CryptoExpr)
  (Bswap32 CryptoExpr)
  (Bswap64 CryptoExpr)
  (Seq CryptoExpr CryptoExpr)
  (PairLo CryptoExpr)
  (PairHi CryptoExpr)
  (Add128 CryptoExpr CryptoExpr CryptoExpr CryptoExpr)
  (Sub128 CryptoExpr CryptoExpr CryptoExpr CryptoExpr)
  (MulWide64 CryptoExpr CryptoExpr)
  (Adc64 CryptoExpr CryptoExpr CryptoExpr)
  (Sbb64 CryptoExpr CryptoExpr CryptoExpr)
  (CarryingMul64 CryptoExpr CryptoExpr CryptoExpr CryptoExpr)
  (Neg CryptoExpr)
  (Neg32 CryptoExpr)
  (Not CryptoExpr)
  (Not32 CryptoExpr)
  (BoolNot CryptoExpr)
  (LeaScale32_3 CryptoExpr)
  (LeaScale32_5 CryptoExpr)
  (LeaScale32_9 CryptoExpr)
  (LeaScale64_3 CryptoExpr)
  (LeaScale64_5 CryptoExpr)
  (LeaScale64_9 CryptoExpr)
  (Add CryptoExpr CryptoExpr)
  (Add32 CryptoExpr CryptoExpr)
  (Sub CryptoExpr CryptoExpr)
  (Sub32 CryptoExpr CryptoExpr)
  (Mul CryptoExpr CryptoExpr)
  (Mul32 CryptoExpr CryptoExpr)
  (And CryptoExpr CryptoExpr)
  (And32 CryptoExpr CryptoExpr)
  (Or CryptoExpr CryptoExpr)
  (Or32 CryptoExpr CryptoExpr)
  (Xor CryptoExpr CryptoExpr)
  (Xor32 CryptoExpr CryptoExpr)
  (Shl64 CryptoExpr CryptoExpr)
  (Shl32 CryptoExpr CryptoExpr)
  (Shl16 CryptoExpr CryptoExpr)
  (Shl8 CryptoExpr CryptoExpr)
  (Shr64 CryptoExpr CryptoExpr)
  (Shr32 CryptoExpr CryptoExpr)
  (Shr16 CryptoExpr CryptoExpr)
  (Shr8 CryptoExpr CryptoExpr)
  (Sar64 CryptoExpr CryptoExpr)
  (Sar32 CryptoExpr CryptoExpr)
  (Sar16 CryptoExpr CryptoExpr)
  (Sar8 CryptoExpr CryptoExpr)
  (Rol64 CryptoExpr CryptoExpr)
  (Rol8 CryptoExpr CryptoExpr)
  (Rol16 CryptoExpr CryptoExpr)
  (Rol32 CryptoExpr CryptoExpr)
  (Ror64 CryptoExpr CryptoExpr)
  (Ror8 CryptoExpr CryptoExpr)
  (Ror16 CryptoExpr CryptoExpr)
  (Ror32 CryptoExpr CryptoExpr)
  (NormBool CryptoExpr)
  (NormU8 CryptoExpr)
  (NormI8 CryptoExpr)
  (NormU16 CryptoExpr)
  (NormI16 CryptoExpr)
  (NormU32 CryptoExpr)
  (NormI32 CryptoExpr)
  (CmpEq CryptoExpr CryptoExpr)
  (CmpNe CryptoExpr CryptoExpr)
  (CmpLtS CryptoExpr CryptoExpr)
  (CmpLtU CryptoExpr CryptoExpr)
  (CmpLeS CryptoExpr CryptoExpr)
  (CmpLeU CryptoExpr CryptoExpr)
  (CmpGtS CryptoExpr CryptoExpr)
  (CmpGtU CryptoExpr CryptoExpr)
  (CmpGeS CryptoExpr CryptoExpr)
  (CmpGeU CryptoExpr CryptoExpr)
  (Select CryptoExpr CryptoExpr CryptoExpr)
  (Select32 CryptoExpr CryptoExpr CryptoExpr)
  (IndexedAddr CryptoExpr CryptoExpr i64)
  (Load CryptoExpr CryptoExpr i64 i64)
  (Store CryptoExpr CryptoExpr CryptoExpr i64 i64)
  (VArg i64)
  (VAdd32 CryptoExpr CryptoExpr)
  (VSub32 CryptoExpr CryptoExpr)
  (VCmpEq32 CryptoExpr CryptoExpr)
  (VBroadcast32 CryptoExpr)
  (VXor CryptoExpr CryptoExpr)
  (VAnd CryptoExpr CryptoExpr)
  (VAndNot CryptoExpr CryptoExpr)
  (VOr CryptoExpr CryptoExpr)
  (VShl32 CryptoExpr i64)
  (VShr32 CryptoExpr i64)
  (VRol32 CryptoExpr i64)
  (VPshufb CryptoExpr CryptoExpr)
  (VLoad CryptoExpr CryptoExpr i64)
  (VStore CryptoExpr CryptoExpr CryptoExpr i64)
  (VAesEnc CryptoExpr CryptoExpr)
  (VAesEncLast CryptoExpr CryptoExpr)
  (VAesDec CryptoExpr CryptoExpr)
  (VAesDecLast CryptoExpr CryptoExpr)
  (VAesImc CryptoExpr)
  (VAesKeygenAssist CryptoExpr i64)
  (VPclmulqdq CryptoExpr CryptoExpr i64)
  (VSha256Rnds2 CryptoExpr CryptoExpr CryptoExpr)
  (VSha256Msg1 CryptoExpr CryptoExpr)
  (VSha256Msg2 CryptoExpr CryptoExpr)
  (VExtract64 CryptoExpr i64)
  (V256Arg i64)
  (V256Add32 CryptoExpr CryptoExpr)
  (V256Sub32 CryptoExpr CryptoExpr)
  (V256Xor CryptoExpr CryptoExpr)
  (V256And CryptoExpr CryptoExpr)
  (V256AndNot CryptoExpr CryptoExpr)
  (V256Or CryptoExpr CryptoExpr)
  (V256Shl32 CryptoExpr i64)
  (V256Shr32 CryptoExpr i64)
  (V256Rol32 CryptoExpr i64)
  (V256Pshufb CryptoExpr CryptoExpr)
  (V256Load CryptoExpr CryptoExpr i64)
  (V256Store CryptoExpr CryptoExpr CryptoExpr i64)
  (V512Arg i64)
  (V512Add32 CryptoExpr CryptoExpr)
  (V512Sub32 CryptoExpr CryptoExpr)
  (V512Xor CryptoExpr CryptoExpr)
  (V512And CryptoExpr CryptoExpr)
  (V512AndNot CryptoExpr CryptoExpr)
  (V512Or CryptoExpr CryptoExpr)
  (V512Shl32 CryptoExpr i64)
  (V512Shr32 CryptoExpr i64)
  (V512Rol32 CryptoExpr i64)
  (V512Ternlog32 CryptoExpr CryptoExpr CryptoExpr i64)
  (V512Load CryptoExpr CryptoExpr i64)
  (V512Store CryptoExpr CryptoExpr CryptoExpr i64)
)

; Constant folding rules
(rule ((= e (Neg (Num a)))) ((union e (Num (wneg64 a)))))
(rule ((= e (Neg32 (Num a)))) ((union e (Num (wneg32 a)))))
(rule ((= e (Not (Num a)))) ((union e (Num (not-i64 a)))))
(rule ((= e (Not32 (Num a)))) ((union e (Num (wnot32 a)))))
(rule ((= e (BoolNot (Num a)))) ((union e (Num (^ a 1)))))
(rule ((= e (LeaScale32_3 (Num a)))) ((union e (Num (wmul32 a 3)))))
(rule ((= e (LeaScale32_5 (Num a)))) ((union e (Num (wmul32 a 5)))))
(rule ((= e (LeaScale32_9 (Num a)))) ((union e (Num (wmul32 a 9)))))
(rule ((= e (LeaScale64_3 (Num a)))) ((union e (Num (wmul64 a 3)))))
(rule ((= e (LeaScale64_5 (Num a)))) ((union e (Num (wmul64 a 5)))))
(rule ((= e (LeaScale64_9 (Num a)))) ((union e (Num (wmul64 a 9)))))
(rule ((= e (Add (Num a) (Num b)))) ((union e (Num (wadd64 a b)))))
(rule ((= e (Add32 (Num a) (Num b)))) ((union e (Num (wadd32 a b)))))
(rule ((= e (Sub (Num a) (Num b)))) ((union e (Num (wsub64 a b)))))
(rule ((= e (Sub32 (Num a) (Num b)))) ((union e (Num (wsub32 a b)))))
(rule ((= e (Mul (Num a) (Num b)))) ((union e (Num (wmul64 a b)))))
(rule ((= e (Mul32 (Num a) (Num b)))) ((union e (Num (wmul32 a b)))))
(rule ((= e (And (Num a) (Num b)))) ((union e (Num (& a b)))))
(rule ((= e (And32 (Num a) (Num b)))) ((union e (Num (wand32 a b)))))
(rule ((= e (Or (Num a) (Num b)))) ((union e (Num (| a b)))))
(rule ((= e (Or32 (Num a) (Num b)))) ((union e (Num (wor32 a b)))))
(rule ((= e (Xor (Num a) (Num b)))) ((union e (Num (^ a b)))))
(rule ((= e (Xor32 (Num a) (Num b)))) ((union e (Num (wxor32 a b)))))
(rule ((= e (Shl64 (Num a) (Num b)))) ((union e (Num (wshl64 a b)))))
(rule ((= e (Shl32 (Num a) (Num b)))) ((union e (Num (wshl32 a b)))))
(rule ((= e (Shr64 (Num a) (Num b)))) ((union e (Num (wshr64 a b)))))
(rule ((= e (Shr32 (Num a) (Num b)))) ((union e (Num (wshr32 a b)))))
(rule ((= e (Rol64 (Num a) (Num b)))) ((union e (Num (wrol64 a b)))))
(rule ((= e (Rol32 (Num a) (Num b)))) ((union e (Num (wrol32 a b)))))
(rule ((= e (Ror64 (Num a) (Num b)))) ((union e (Num (wror64 a b)))))
(rule ((= e (Ror32 (Num a) (Num b)))) ((union e (Num (wror32 a b)))))
(rule ((= e (NormBool (Num a)))) ((union e (Num (wnorm-u8 a)))))
(rule ((= e (NormU8 (Num a)))) ((union e (Num (wnorm-u8 a)))))
(rule ((= e (NormI8 (Num a)))) ((union e (Num (wnorm-i8 a)))))
(rule ((= e (NormU16 (Num a)))) ((union e (Num (wnorm-u16 a)))))
(rule ((= e (NormI16 (Num a)))) ((union e (Num (wnorm-i16 a)))))
(rule ((= e (NormU32 (Num a)))) ((union e (Num (wnorm-u32 a)))))
(rule ((= e (NormI32 (Num a)))) ((union e (Num (wnorm-i32 a)))))
(rule ((= e (Select (Num c) t f)) (!= c 0)) ((union e t)))
(rule ((= e (Select (Num 0) t f))) ((union e f)))
(rule ((= e (Select32 (Num c) t f)) (!= c 0)) ((union e (NormU32 t))))
(rule ((= e (Select32 (Num 0) t f))) ((union e (NormU32 f))))

; Scalar 64-bit identities
(rewrite (Add x (Num 0)) x)
(rewrite (Sub x (Num 0)) x)
(rewrite (Sub x x) (Num 0))
(rewrite (Sub (Num 0) x) (Neg x))
(rewrite (Mul x (Num 0)) (Num 0))
(rewrite (Mul x (Num 1)) x)
(rewrite (And x (Num 0)) (Num 0))
(rewrite (And x (Num -1)) x)
(rewrite (And x x) x)
(rewrite (Or x (Num 0)) x)
(rewrite (Or x (Num -1)) (Num -1))
(rewrite (Or x x) x)
(rewrite (Xor x (Num 0)) x)
(rewrite (Xor x x) (Num 0))
(rewrite (Neg (Neg x)) x)
(rewrite (Not (Not x)) x)
(rewrite (BoolNot (BoolNot x)) x)
(rewrite (Shl64 x (Num 0)) x)
(rewrite (Shr64 x (Num 0)) x)
(rewrite (Sar64 x (Num 0)) x)
(rewrite (Rol64 x (Num 0)) x)
(rewrite (Ror64 x (Num 0)) x)
(rewrite (Shl32 x (Num 0)) x)
(rewrite (Shr32 x (Num 0)) x)
(rewrite (Sar32 x (Num 0)) x)
(rewrite (Rol32 x (Num 0)) x)
(rewrite (Ror32 x (Num 0)) x)

; Commutativity
(rewrite (Add a b) (Add b a))
(rewrite (Mul a b) (Mul b a))
(rewrite (And a b) (And b a))
(rewrite (Or a b) (Or b a))
(rewrite (Xor a b) (Xor b a))

; Boolean / bitwise simplifications
(rewrite (Xor (Xor a b) b) a)
(rewrite (Bswap16 (Bswap16 x)) x)
(rewrite (Bswap32 (Bswap32 x)) x)
(rewrite (Bswap64 (Bswap64 x)) x)
(rewrite (Xor x (And (Not x) y)) (Or x y))
(rewrite (Xor x (And x y)) (And x (Not y)))
(rewrite (Xor x (Not x)) (Num -1))
(rewrite (And x (Not x)) (Num 0))
(rewrite (Or x (Not x)) (Num -1))
(rewrite (Or x (And x y)) x)
(rewrite (And x (Or x y)) x)
(rewrite (Or x (And (Not x) y)) (Or x y))
(rewrite (And x (Or (Not x) y)) (And x y))
(rewrite (Xor32 x (And32 (Not32 x) y)) (Or32 x y))
(rewrite (Xor32 x (And32 x y)) (And32 x (Not32 y)))
(rewrite (Xor32 x (Not32 x)) (Num 4294967295))
(rewrite (And32 x (Not32 x)) (Num 0))
(rewrite (Or32 x (Not32 x)) (Num 4294967295))
(rewrite (Or32 x (And32 x y)) x)
(rewrite (And32 x (Or32 x y)) x)
(rewrite (Or32 x (And32 (Not32 x) y)) (Or32 x y))
(rewrite (And32 x (Or32 (Not32 x) y)) (And32 x y))
(rewrite (Xor (Xor (And a b) (And a c)) (And b c)) (Xor (And (Xor b c) a) (And b c)))
(rewrite (Xor32 (Xor32 (And32 a b) (And32 a c)) (And32 b c)) (Xor32 (And32 (Xor32 b c) a) (And32 b c)))
(rewrite (And (Not a) (Not b)) (Not (Or a b)))
(rewrite (Or (Not a) (Not b)) (Not (And a b)))
(rewrite (Or (And a m) (And a (Not m))) a)
(rewrite (Or (And a m) (And b (Not m))) (Xor b (And m (Xor a b))))

(relation is-bool (CryptoExpr))
(rule ((= e (Num 0))) ((is-bool e)))
(rule ((= e (Num 1))) ((is-bool e)))
(rule ((= e (NormBool x))) ((is-bool e)))
(rule ((= e (BoolNot x))) ((is-bool e)))
(rule ((= e (CmpEq x y))) ((is-bool e)))
(rule ((= e (CmpNe x y))) ((is-bool e)))
(rule ((= e (CmpLtS x y))) ((is-bool e)))
(rule ((= e (CmpLtU x y))) ((is-bool e)))
(rule ((= e (CmpLeS x y))) ((is-bool e)))
(rule ((= e (CmpLeU x y))) ((is-bool e)))
(rule ((= e (CmpGtS x y))) ((is-bool e)))
(rule ((= e (CmpGtU x y))) ((is-bool e)))
(rule ((= e (CmpGeS x y))) ((is-bool e)))
(rule ((= e (CmpGeU x y))) ((is-bool e)))
(rule ((= e (Or (And a (Neg c)) (And b (Not (Neg c))))) (is-bool c)) ((union e (Select c a b))))
(rule ((= e (Xor b (And (Neg c) (Xor a b)))) (is-bool c)) ((union e (Select c a b))))
(rule ((= e (Or32 (And32 a (Neg32 c)) (And32 b (Not32 (Neg32 c))))) (is-bool c)) ((union e (Select32 c a b))))
(rule ((= e (Xor32 b (And32 (Neg32 c) (Xor32 a b)))) (is-bool c)) ((union e (Select32 c a b))))

; Constant-time primitives
(rewrite (CmpEq (Shr64 (Or x (Neg x)) (Num 63)) (Num 0)) (CmpEq x (Num 0)))
(rewrite (CmpEq (Xor a b) (Num 0)) (CmpEq a b))
(rewrite (Shr64 (Xor a (Or (Xor a b) (Xor (Sub a b) b))) (Num 63)) (CmpLtU a b))
(rewrite (Sub (Xor x (Sar64 x (Num 63))) (Sar64 x (Num 63))) (Select (CmpLtS x (Num 0)) (Neg x) x))
(rewrite (CmpNe (CmpLtU a b) (Num 0)) (CmpLtU a b))

; 32-bit identities and norm_u32 absorption
(rewrite (Add32 x (Num 0)) x)
(rewrite (Sub32 x (Num 0)) x)
(rewrite (Sub32 x x) (Num 0))
(rewrite (Sub32 (Num 0) x) (Neg32 x))
(rewrite (Mul32 x (Num 0)) (Num 0))
(rewrite (Mul32 x (Num 1)) x)
(rewrite (And32 x (Num 0)) (Num 0))
(rewrite (And32 x x) x)
(rewrite (Or32 x (Num 0)) x)
(rewrite (Or32 x x) x)
(rewrite (Xor32 x (Num 0)) x)
(rewrite (Xor32 x x) (Num 0))
(rewrite (Neg32 (Neg32 x)) x)
(rewrite (Not32 (Not32 x)) x)
(rewrite (Add32 a b) (Add32 b a))
(rewrite (Mul32 a b) (Mul32 b a))
(rewrite (And32 a b) (And32 b a))
(rewrite (Or32 a b) (Or32 b a))
(rewrite (Xor32 a b) (Xor32 b a))
(rewrite (Xor32 (Xor32 a b) b) a)
(rewrite (NormU32 (Add32 a b)) (Add32 a b))
(rewrite (NormU32 (Sub32 a b)) (Sub32 a b))
(rewrite (NormU32 (Mul32 a b)) (Mul32 a b))
(rewrite (NormU32 (And32 a b)) (And32 a b))
(rewrite (NormU32 (Or32 a b)) (Or32 a b))
(rewrite (NormU32 (Xor32 a b)) (Xor32 a b))
(rewrite (NormU32 (Neg32 a)) (Neg32 a))
(rewrite (NormU32 (Not32 a)) (Not32 a))
(rewrite (NormU32 (Shl32 a b)) (Shl32 a b))
(rewrite (NormU32 (Shr32 a b)) (Shr32 a b))
(rewrite (NormU32 (Sar32 a b)) (Sar32 a b))
(rewrite (NormU32 (Rol32 a b)) (Rol32 a b))
(rewrite (NormU32 (Ror32 a b)) (Ror32 a b))
(rewrite (Add32 (NormU32 a) b) (Add32 a b))
(rewrite (Sub32 (NormU32 a) b) (Sub32 a b))
(rewrite (Sub32 a (NormU32 b)) (Sub32 a b))
(rewrite (Mul32 (NormU32 a) b) (Mul32 a b))
(rewrite (And32 (NormU32 a) b) (And32 a b))
(rewrite (Or32 (NormU32 a) b) (Or32 a b))
(rewrite (Xor32 (NormU32 a) b) (Xor32 a b))
(rewrite (Neg32 (NormU32 a)) (Neg32 a))
(rewrite (Not32 (NormU32 a)) (Not32 a))
(rewrite (Shl32 (NormU32 a) b) (Shl32 a b))
(rewrite (Shl32 a (NormU32 b)) (Shl32 a b))
(rewrite (Shr32 (NormU32 a) b) (Shr32 a b))
(rewrite (Shr32 a (NormU32 b)) (Shr32 a b))
(rewrite (Rol32 (NormU32 a) b) (Rol32 a b))
(rewrite (Rol32 a (NormU32 b)) (Rol32 a b))
(rewrite (Ror32 (NormU32 a) b) (Ror32 a b))
(rewrite (Ror32 a (NormU32 b)) (Ror32 a b))

; Strength reduction: multiply by power of 2 or 3/5/9 -> shift / lea
(rule ((= e (Mul x (Num c))) (= s (pow2-shift64 c))) ((union e (Shl64 x (Num s)))))
(rule ((= e (Mul32 x (Num c))) (= s (pow2-shift32 c))) ((union e (Shl32 x (Num s)))))
(rule ((= e (Mul x (Num 3)))) ((union e (LeaScale64_3 x))))
(rule ((= e (Mul x (Num 5)))) ((union e (LeaScale64_5 x))))
(rule ((= e (Mul x (Num 9)))) ((union e (LeaScale64_9 x))))
(rule ((= e (Mul32 x (Num 3)))) ((union e (LeaScale32_3 x))))
(rule ((= e (Mul32 x (Num 5)))) ((union e (LeaScale32_5 x))))
(rule ((= e (Mul32 x (Num 9)))) ((union e (LeaScale32_9 x))))

; Rotate recognition (constant and variable)
(rule ((= e (Or (Shl64 x (Num k1)) (Shr64 x (Num k2)))) (rot-pair k1 k2 64)) ((union e (Rol64 x (Num k1)))))
(rule ((= e (Or (Shr64 x (Num k1)) (Shl64 x (Num k2)))) (rot-pair k1 k2 64)) ((union e (Ror64 x (Num k1)))))
(rule ((= e (Or32 (Shl32 x (Num k1)) (Shr32 x (Num k2)))) (rot-pair k1 k2 32)) ((union e (Rol32 x (Num k1)))))
(rule ((= e (Or32 (Shr32 x (Num k1)) (Shl32 x (Num k2)))) (rot-pair k1 k2 32)) ((union e (Ror32 x (Num k1)))))
(rewrite (And (NormU32 x) (Num 63)) (And x (Num 63)))
(rewrite (Or (Shl64 x (And s (Num 63))) (Shr64 x (And (Sub (Num 64) s) (Num 63)))) (Rol64 x s))
(rewrite (Or (Shl64 x (And s (Num 63))) (Shr64 x (And (Sub32 (Num 64) s) (Num 63)))) (Rol64 x s))
(rewrite (Or32 (Shl32 x (And32 s (Num 31))) (Shr32 x (And32 (Sub32 (Num 32) s) (Num 31)))) (Rol32 x s))

; Normalization idempotence and mask equivalence
(rewrite (NormBool (NormBool x)) (NormBool x))
(rewrite (NormU8 (NormU8 x)) (NormU8 x))
(rewrite (NormI8 (NormI8 x)) (NormI8 x))
(rewrite (NormU16 (NormU16 x)) (NormU16 x))
(rewrite (NormI16 (NormI16 x)) (NormI16 x))
(rewrite (NormU32 (NormU32 x)) (NormU32 x))
(rewrite (NormI32 (NormI32 x)) (NormI32 x))
(rewrite (NormU32 (NormBool x)) (NormBool x))
(rewrite (NormU32 (NormU8 x)) (NormU8 x))
(rewrite (NormU32 (NormU16 x)) (NormU16 x))
(rewrite (NormI32 (NormI8 x)) (NormI8 x))
(rewrite (NormI32 (NormI16 x)) (NormI16 x))
(rewrite (And x (Num 255)) (NormU8 x))
(rewrite (And32 x (Num 255)) (NormU8 x))
(rewrite (And x (Num 65535)) (NormU16 x))
(rewrite (And32 x (Num 65535)) (NormU16 x))
(rewrite (And (NormBool x) (Num 1)) (NormBool x))
(rewrite (And32 (NormBool x) (Num 1)) (NormBool x))
(rewrite (Shl64 (NormU32 x) (Num 32)) (Shl64 x (Num 32)))

; Rotate fusion
(rule ((= e (Rol64 (Rol64 x (Num k1)) (Num k2))) (= total (rot-fuse64 k1 k2 1 1))) ((union e (Rol64 x (Num total)))))
(rule ((= e (Rol64 (Ror64 x (Num k1)) (Num k2))) (= total (rot-fuse64 k1 k2 0 1))) ((union e (Rol64 x (Num total)))))
(rule ((= e (Ror64 (Rol64 x (Num k1)) (Num k2))) (= total (rot-fuse64 k1 k2 1 0))) ((union e (Rol64 x (Num total)))))
(rule ((= e (Ror64 (Ror64 x (Num k1)) (Num k2))) (= total (rot-fuse64 k1 k2 0 0))) ((union e (Rol64 x (Num total)))))
(rule ((= e (Rol32 (Rol32 x (Num k1)) (Num k2))) (= total (rot-fuse32 k1 k2 1 1))) ((union e (Rol32 x (Num total)))))
(rule ((= e (Rol32 (Ror32 x (Num k1)) (Num k2))) (= total (rot-fuse32 k1 k2 0 1))) ((union e (Rol32 x (Num total)))))
(rule ((= e (Ror32 (Rol32 x (Num k1)) (Num k2))) (= total (rot-fuse32 k1 k2 1 0))) ((union e (Rol32 x (Num total)))))
(rule ((= e (Ror32 (Ror32 x (Num k1)) (Num k2))) (= total (rot-fuse32 k1 k2 0 0))) ((union e (Rol32 x (Num total)))))

; SIMD commutativity, rotate recognition, vpshufb, vpternlogd
(rewrite (VAdd32 a b) (VAdd32 b a))
(rewrite (VXor a b) (VXor b a))
(rewrite (VAnd a b) (VAnd b a))
(rewrite (VOr a b) (VOr b a))
(rewrite (VXor (VXor a b) b) a)
(rule ((= e (VOr (VShl32 x k1) (VShr32 x k2))) (rot-pair k1 k2 32)) ((union e (VRol32 x k1))))

(rewrite (V256Add32 a b) (V256Add32 b a))
(rewrite (V256Xor a b) (V256Xor b a))
(rewrite (V256And a b) (V256And b a))
(rewrite (V256Or a b) (V256Or b a))
(rewrite (V256Xor (V256Xor a b) b) a)
(rule ((= e (V256Or (V256Shl32 x k1) (V256Shr32 x k2))) (rot-pair k1 k2 32)) ((union e (V256Rol32 x k1))))

(rewrite (V512Add32 a b) (V512Add32 b a))
(rewrite (V512Xor a b) (V512Xor b a))
(rewrite (V512And a b) (V512And b a))
(rewrite (V512Or a b) (V512Or b a))
(rewrite (V512Xor (V512Xor a b) b) a)
(rule ((= e (V512Or (V512Shl32 x k1) (V512Shr32 x k2))) (rot-pair k1 k2 32)) ((union e (V512Rol32 x k1))))

; 128-bit identities
(rewrite (PairLo (Add128 lo1 hi1 (Num 0) (Num 0))) lo1)
(rewrite (PairHi (Add128 lo1 hi1 (Num 0) (Num 0))) hi1)
(rewrite (PairLo (Sub128 lo1 hi1 (Num 0) (Num 0))) lo1)
(rewrite (PairHi (Sub128 lo1 hi1 (Num 0) (Num 0))) hi1)
(rewrite (PairLo (MulWide64 x (Num 0))) (Num 0))
(rewrite (PairHi (MulWide64 x (Num 0))) (Num 0))
(rewrite (PairLo (MulWide64 x (Num 1))) x)
(rewrite (PairHi (MulWide64 x (Num 1))) (Num 0))
(rewrite (MulWide64 a b) (MulWide64 b a))

; Load-forwarding, load-past-non-overlapping-store, and dead-store elimination
(rule ((= e (Load (Store mem base val off k) base off k)) (is-u64-kind k)) ((union e val)))
(rule ((= e (Load (Store mem base val off k) base off k)) (is-u32-kind k)) ((union e (NormU32 val))))
(rewrite (VLoad (VStore mem base val off) base off) val)
(rewrite (V256Load (V256Store mem base val off) base off) val)
(rewrite (V512Load (V512Store mem base val off) base off) val)

(rule ((= e (Load (Store mem base val off2 k2) base off1 k1)) (non-overlap-k off1 k1 off2 k2))
      ((union e (Load mem base off1 k1))))
(rule ((= e (VLoad (VStore mem base val off2) base off1)) (non-overlap-bytes off1 16 off2 16))
      ((union e (VLoad mem base off1))))
(rule ((= e (V256Load (V256Store mem base val off2) base off1)) (non-overlap-bytes off1 32 off2 32))
      ((union e (V256Load mem base off1))))
(rule ((= e (V512Load (V512Store mem base val off2) base off1)) (non-overlap-bytes off1 64 off2 64))
      ((union e (V512Load mem base off1))))

(rewrite (Store (Store mem base v1 off k) base v2 off k) (Store mem base v2 off k))
(rewrite (VStore (VStore mem base v1 off) base v2 off) (VStore mem base v2 off))
(rewrite (V256Store (V256Store mem base v1 off) base v2 off) (V256Store mem base v2 off))
(rewrite (V512Store (V512Store mem base v1 off) base v2 off) (V512Store mem base v2 off))
(rule ((= e (Store (Store mem base v1 off1 k1) base v2 off2 k2))
       (non-overlap-k off1 k1 off2 k2)
       (< off2 off1))
      ((union e (Store (Store mem base v2 off2 k2) base v1 off1 k1))))
"#,
    );

    for cmp in [
        "CmpEq", "CmpNe", "CmpLtS", "CmpLtU", "CmpLeS", "CmpLeU", "CmpGtS", "CmpGtU", "CmpGeS",
        "CmpGeU",
    ] {
        for norm in ["NormBool", "NormU8", "NormU16", "NormU32"] {
            s.push_str(&format!("(rewrite ({norm} ({cmp} a b)) ({cmp} a b))\n"));
        }
        s.push_str(&format!("(rewrite (And ({cmp} a b) (Num 1)) ({cmp} a b))\n"));
        s.push_str(&format!("(rewrite (And32 ({cmp} a b) (Num 1)) ({cmp} a b))\n"));
    }

    s
});

fn pow2_shift_fn(c: i64, max_bits: u32) -> Option<i64> {
    let u = c as u64;
    (u.is_power_of_two() && u > 1 && u.trailing_zeros() < max_bits).then(|| u.trailing_zeros() as i64)
}

fn rot_pair_fn(a: i64, b: i64, w: i64) -> Option<()> {
    let (a, b, w) = (a as u64, b as u64, w as u64);
    (a > 0 && a < w && a + b == w).then_some(())
}

fn rot_fuse_fn(a: i64, b: i64, fl: i64, sl: i64, width: u64) -> i64 {
    let mask = width - 1;
    let (a, b) = (a as u64, b as u64);
    let d1 = if fl != 0 { a & mask } else { (width - (a & mask)) & mask };
    let d2 = if sl != 0 { b & mask } else { (width - (b & mask)) & mask };
    ((d1 + d2) & mask) as i64
}

fn is_scalar_kind_fn(k: i64, bits: u32) -> Option<()> {
    let kind = unpack_kind(k as u64);
    (!kind.is_vec && kind.bits == bits && !kind.signed && !kind.is_bool).then_some(())
}

fn non_overlap_k_fn(off1: i64, k1: i64, off2: i64, k2: i64) -> Option<()> {
    let sz1 = (unpack_kind(k1 as u64).bits / 8).max(1) as i32;
    let sz2 = (unpack_kind(k2 as u64).bits / 8).max(1) as i32;
    (!ranges_overlap(off1 as i32, sz1, off2 as i32, sz2)).then_some(())
}

fn non_overlap_bytes_fn(off1: i64, sz1: i64, off2: i64, sz2: i64) -> Option<()> {
    (!ranges_overlap(off1 as i32, sz1 as i32, off2 as i32, sz2 as i32)).then_some(())
}

fn register_primitives(eg: &mut EGraph) {
    add_primitive!(eg, "wneg64" = |a: i64| -> i64 { (a as u64).wrapping_neg() as i64 });
    add_primitive!(eg, "wneg32" = |a: i64| -> i64 { (a as u32).wrapping_neg() as u64 as i64 });
    add_primitive!(eg, "wnot32" = |a: i64| -> i64 { (!(a as u32)) as u64 as i64 });
    add_primitive!(eg, "wadd64" = |a: i64, b: i64| -> i64 { (a as u64).wrapping_add(b as u64) as i64 });
    add_primitive!(eg, "wadd32" = |a: i64, b: i64| -> i64 { (a as u32).wrapping_add(b as u32) as u64 as i64 });
    add_primitive!(eg, "wsub64" = |a: i64, b: i64| -> i64 { (a as u64).wrapping_sub(b as u64) as i64 });
    add_primitive!(eg, "wsub32" = |a: i64, b: i64| -> i64 { (a as u32).wrapping_sub(b as u32) as u64 as i64 });
    add_primitive!(eg, "wmul64" = |a: i64, b: i64| -> i64 { (a as u64).wrapping_mul(b as u64) as i64 });
    add_primitive!(eg, "wmul32" = |a: i64, b: i64| -> i64 { (a as u32).wrapping_mul(b as u32) as u64 as i64 });
    add_primitive!(eg, "wand32" = |a: i64, b: i64| -> i64 { ((a as u32) & (b as u32)) as u64 as i64 });
    add_primitive!(eg, "wor32" = |a: i64, b: i64| -> i64 { ((a as u32) | (b as u32)) as u64 as i64 });
    add_primitive!(eg, "wxor32" = |a: i64, b: i64| -> i64 { ((a as u32) ^ (b as u32)) as u64 as i64 });
    add_primitive!(eg, "wshl64" = |a: i64, b: i64| -> i64 { (a as u64).wrapping_shl((b as u32) & 63) as i64 });
    add_primitive!(eg, "wshl32" = |a: i64, b: i64| -> i64 { (a as u32).wrapping_shl((b as u32) & 31) as u64 as i64 });
    add_primitive!(eg, "wshr64" = |a: i64, b: i64| -> i64 { (a as u64).wrapping_shr((b as u32) & 63) as i64 });
    add_primitive!(eg, "wshr32" = |a: i64, b: i64| -> i64 { (a as u32).wrapping_shr((b as u32) & 31) as u64 as i64 });
    add_primitive!(eg, "wrol64" = |a: i64, b: i64| -> i64 { (a as u64).rotate_left((b as u32) & 63) as i64 });
    add_primitive!(eg, "wrol32" = |a: i64, b: i64| -> i64 { (a as u32).rotate_left((b as u32) & 31) as u64 as i64 });
    add_primitive!(eg, "wror64" = |a: i64, b: i64| -> i64 { (a as u64).rotate_right((b as u32) & 63) as i64 });
    add_primitive!(eg, "wror32" = |a: i64, b: i64| -> i64 { (a as u32).rotate_right((b as u32) & 31) as u64 as i64 });
    add_primitive!(eg, "wnorm-u8" = |a: i64| -> i64 { (a as u8) as u64 as i64 });
    add_primitive!(eg, "wnorm-i8" = |a: i64| -> i64 { (a as i8) as i64 });
    add_primitive!(eg, "wnorm-u16" = |a: i64| -> i64 { (a as u16) as u64 as i64 });
    add_primitive!(eg, "wnorm-i16" = |a: i64| -> i64 { (a as i16) as i64 });
    add_primitive!(eg, "wnorm-u32" = |a: i64| -> i64 { (a as u32) as u64 as i64 });
    add_primitive!(eg, "wnorm-i32" = |a: i64| -> i64 { (a as i32) as i64 });
    add_primitive!(eg, "pow2-shift64" = |c: i64| -?> i64 { pow2_shift_fn(c, 64) });
    add_primitive!(eg, "pow2-shift32" = |c: i64| -?> i64 { pow2_shift_fn(c, 32) });
    add_primitive!(eg, "rot-pair" = |a: i64, b: i64, w: i64| -?> () { rot_pair_fn(a, b, w) });
    add_primitive!(eg, "rot-fuse64" = |a: i64, b: i64, fl: i64, sl: i64| -> i64 { rot_fuse_fn(a, b, fl, sl, 64) });
    add_primitive!(eg, "rot-fuse32" = |a: i64, b: i64, fl: i64, sl: i64| -> i64 { rot_fuse_fn(a, b, fl, sl, 32) });
    add_primitive!(eg, "is-u64-kind" = |k: i64| -?> () { is_scalar_kind_fn(k, 64) });
    add_primitive!(eg, "is-u32-kind" = |k: i64| -?> () { is_scalar_kind_fn(k, 32) });
    add_primitive!(eg, "non-overlap-k" = |off1: i64, k1: i64, off2: i64, k2: i64| -?> () { non_overlap_k_fn(off1, k1, off2, k2) });
    add_primitive!(eg, "non-overlap-bytes" = |off1: i64, sz1: i64, off2: i64, sz2: i64| -?> () { non_overlap_bytes_fn(off1, sz1, off2, sz2) });
}

pub fn public_values_with_egglog(ir: &FuncIr, public_args: &[VReg]) -> Result<Vec<bool>> {
    let mut prog = String::from(
        "(relation secret (i64))\n\
         (relation taint-edge (i64 i64))\n\
         (rule ((secret src) (taint-edge dst src)) ((secret dst)))\n",
    );

    for bb in &ir.blocks {
        for inst in &bb.insts {
            let dst = inst.dst.0;
            match inst.op {
                Op::Arg { .. } | Op::StackArg { .. } => {
                    if !public_args.contains(&inst.dst) {
                        prog.push_str(&format!("(secret {dst})\n"));
                    }
                }
                Op::VArg { .. } | Op::Load { .. } | Op::VLoad { .. } | Op::Call { .. } => {
                    prog.push_str(&format!("(secret {dst})\n"));
                    if let Some(d2) = inst.dst2 {
                        prog.push_str(&format!("(secret {})\n", d2.0));
                    }
                }
                Op::Const(_) | Op::VConst(_) => {}
                _ => {
                    inst.op.visit_uses(|u| {
                        prog.push_str(&format!("(taint-edge {dst} {})\n", u.0));
                        if let Some(d2) = inst.dst2 {
                            prog.push_str(&format!("(taint-edge {} {})\n", d2.0, u.0));
                        }
                    });
                }
            }
        }
        let mut add_edge = |target: crate::ir::BlockId, args: &[VReg]| {
            for (&(param, _), &arg) in ir.blocks[target.0 as usize].params.iter().zip(args) {
                prog.push_str(&format!("(taint-edge {} {})\n", param.0, arg.0));
            }
        };
        match &bb.term {
            Terminator::Goto { target, args } => add_edge(*target, args),
            Terminator::Branch {
                then_bb,
                then_args,
                else_bb,
                else_args,
                ..
            } => {
                add_edge(*then_bb, then_args);
                add_edge(*else_bb, else_args);
            }
            Terminator::Return { .. } => {}
        }
    }

    prog.push_str("(run-schedule (saturate (run)))\n");
    let mut eg = EGraph::default();
    eg.parse_and_run_program(None, &prog)
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;

    let output = eg
        .print_function(
            "secret",
            None,
            None,
            egglog::ast::Span::Panic,
            egglog::ast::PrintFunctionMode::Default,
        )
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;

    let mut public = vec![true; ir.next_vreg as usize];
    if let Some(egglog::CommandOutput::PrintFunction(_, termdag, rows, _)) = output {
        for (term_id, _) in rows {
            if let Term::App(_, children) = termdag.get(term_id)
                && children.len() == 1
            {
                let v = term_i64(&termdag, children[0]) as usize;
                if v < public.len() {
                    public[v] = false;
                }
            }
        }
    }
    Ok(public)
}

pub fn optimize_with_egg(func: &mut FuncIr, max_unroll_trips: usize, features: TargetFeatures) -> Result<()> {
    let mut rvsdg = rvsdg::func_ir_to_rvsdg(func);
    rvsdg::unroll_constant_loops(&mut rvsdg, max_unroll_trips);
    optimize_rvsdg(&mut rvsdg, features)?;
    licm_rvsdg_with_egglog(&mut rvsdg)?;
    *func = rvsdg::rvsdg_to_func_ir(&rvsdg);
    ir::cancel_xor_trees(func);
    let mut rvsdg2 = rvsdg::func_ir_to_rvsdg(func);
    dce_rvsdg_with_egglog(&mut rvsdg2)?;
    *func = rvsdg::rvsdg_to_func_ir(&rvsdg2);
    Ok(())
}

fn optimize_rvsdg(rvsdg: &mut RvsdgFunc, features: TargetFeatures) -> Result<()> {
    let mut cross_uses = vec![false; rvsdg.next_vreg as usize];
    collect_region_cross_uses(&rvsdg.root, &mut cross_uses);
    let is_single = matches!(rvsdg.root.term, RegionTerm::Return { .. })
        && rvsdg.root.nodes.iter().all(|n| matches!(n, RvsdgNode::Simple(_)));
    if is_single {
        optimize_single_region(rvsdg, features)?;
        return Ok(());
    }
    let mut remap: Vec<VReg> = (0..rvsdg.next_vreg).map(VReg).collect();
    optimize_region_nested(&mut rvsdg.root, &mut rvsdg.next_vreg, &cross_uses, &mut remap, features)?;
    Ok(())
}

fn collect_region_cross_uses(root: &Region, cross_uses: &mut [bool]) {
    let mut def_region: Vec<Option<usize>> = vec![None; cross_uses.len()];
    let mut next_rid = 0usize;

    fn assign_defs(
        region: &Region,
        rid: usize,
        next_rid: &mut usize,
        def_region: &mut [Option<usize>],
    ) {
        for &(v, _) in &region.params {
            if (v.0 as usize) < def_region.len() {
                def_region[v.0 as usize] = Some(rid);
            }
        }
        for node in &region.nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    if (inst.dst.0 as usize) < def_region.len() {
                        def_region[inst.dst.0 as usize] = Some(rid);
                    }
                    if let Some(d2) = inst.dst2
                        && (d2.0 as usize) < def_region.len()
                    {
                        def_region[d2.0 as usize] = Some(rid);
                    }
                }
                RvsdgNode::Gamma {
                    then_region,
                    else_region,
                    outputs,
                    ..
                } => {
                    for &(v, _) in outputs {
                        if (v.0 as usize) < def_region.len() {
                            def_region[v.0 as usize] = Some(rid);
                        }
                    }
                    let t_rid = *next_rid;
                    *next_rid += 1;
                    assign_defs(then_region, t_rid, next_rid, def_region);
                    let e_rid = *next_rid;
                    *next_rid += 1;
                    assign_defs(else_region, e_rid, next_rid, def_region);
                }
                RvsdgNode::Loop {
                    params,
                    cond_region,
                    body_region,
                    outputs,
                    ..
                } => {
                    let c_rid = *next_rid;
                    *next_rid += 1;
                    for &(v, _) in params {
                        if (v.0 as usize) < def_region.len() {
                            def_region[v.0 as usize] = Some(c_rid);
                        }
                    }
                    assign_defs(cond_region, c_rid, next_rid, def_region);
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    assign_defs(body_region, b_rid, next_rid, def_region);
                    for &(v, _) in outputs {
                        if (v.0 as usize) < def_region.len() {
                            def_region[v.0 as usize] = Some(rid);
                        }
                    }
                }
                RvsdgNode::Theta {
                    params,
                    body_region,
                    outputs,
                    ..
                } => {
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    for &(v, _) in params {
                        if (v.0 as usize) < def_region.len() {
                            def_region[v.0 as usize] = Some(b_rid);
                        }
                    }
                    assign_defs(body_region, b_rid, next_rid, def_region);
                    for &(v, _) in outputs {
                        if (v.0 as usize) < def_region.len() {
                            def_region[v.0 as usize] = Some(rid);
                        }
                    }
                }
            }
        }
    }

    fn check_uses(
        region: &Region,
        rid: usize,
        next_rid: &mut usize,
        def_region: &[Option<usize>],
        cross_uses: &mut [bool],
    ) {
        let mark = |v: VReg, cross_uses: &mut [bool]| {
            if (v.0 as usize) < def_region.len()
                && let Some(d_rid) = def_region[v.0 as usize]
                && d_rid != rid
            {
                cross_uses[v.0 as usize] = true;
            }
        };
        for node in &region.nodes {
            match node {
                RvsdgNode::Simple(inst) => inst.op.visit_uses(|v| mark(v, cross_uses)),
                RvsdgNode::Gamma {
                    cond,
                    then_region,
                    else_region,
                    ..
                } => {
                    mark(*cond, cross_uses);
                    let t_rid = *next_rid;
                    *next_rid += 1;
                    check_uses(then_region, t_rid, next_rid, def_region, cross_uses);
                    let e_rid = *next_rid;
                    *next_rid += 1;
                    check_uses(else_region, e_rid, next_rid, def_region, cross_uses);
                }
                RvsdgNode::Loop {
                    init_args,
                    cond_region,
                    body_region,
                    ..
                } => {
                    for &v in init_args {
                        mark(v, cross_uses);
                    }
                    let c_rid = *next_rid;
                    *next_rid += 1;
                    check_uses(cond_region, c_rid, next_rid, def_region, cross_uses);
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    check_uses(body_region, b_rid, next_rid, def_region, cross_uses);
                }
                RvsdgNode::Theta {
                    init_args,
                    body_region,
                    ..
                } => {
                    for &v in init_args {
                        mark(v, cross_uses);
                    }
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    check_uses(body_region, b_rid, next_rid, def_region, cross_uses);
                }
            }
        }
        match &region.term {
            RegionTerm::Return { ret, ret2 } => {
                if let Some(v) = *ret {
                    mark(v, cross_uses);
                }
                if let Some(v) = *ret2 {
                    mark(v, cross_uses);
                }
            }
            RegionTerm::Yield { outputs } => {
                for &v in outputs {
                    mark(v, cross_uses);
                }
            }
            RegionTerm::CondYield {
                cond,
                outputs,
                exit_outputs,
                ..
            } => {
                mark(*cond, cross_uses);
                for &v in outputs {
                    mark(v, cross_uses);
                }
                for &v in exit_outputs {
                    mark(v, cross_uses);
                }
            }
        }
    }

    let root_rid = next_rid;
    next_rid += 1;
    assign_defs(root, root_rid, &mut next_rid, &mut def_region);
    let mut check_rid = 1usize;
    check_uses(root, root_rid, &mut check_rid, &def_region, cross_uses);
}

fn optimize_single_region(rvsdg: &mut RvsdgFunc, features: TargetFeatures) -> Result<()> {
    let (ret, ret2) = match rvsdg.root.term {
        RegionTerm::Return { ret, ret2 } => (ret, ret2),
        _ => return Ok(()),
    };
    let insts: Vec<Inst> = rvsdg
        .root
        .nodes
        .iter()
        .filter_map(|n| match n {
            RvsdgNode::Simple(i) => Some(i.clone()),
            _ => None,
        })
        .collect();
    if insts.iter().any(|i| matches!(i.op, Op::Call { .. })) {
        return Ok(());
    }
    let has_mem = insts.iter().any(|i| {
        matches!(
            i.op,
            Op::Load { .. } | Op::Store { .. } | Op::VLoad { .. } | Op::VStore { .. }
        )
    });
    if ret.is_none() && ret2.is_none() && !has_mem {
        rvsdg.root.nodes.clear();
        return Ok(());
    }

    let mut prog = String::new();
    let mut vreg_to_sym: Vec<String> = vec![String::new(); rvsdg.next_vreg as usize];
    let mut vconsts = Vec::new();
    let mut stack_args = Vec::new();
    let mut mem_sym = String::from("(Mem0)");

    emit_insts_to_egglog(
        &insts,
        &mut prog,
        &mut vreg_to_sym,
        &mut vconsts,
        &mut stack_args,
        &mut mem_sym,
    )?;

    let mut roots = Vec::new();
    if has_mem {
        roots.push(mem_sym);
    }
    if let Some(r) = ret {
        roots.push(vreg_to_sym[r.0 as usize].clone());
    }
    if let Some(r2) = ret2 {
        roots.push(vreg_to_sym[r2.0 as usize].clone());
    }
    let mut root_expr = roots[0].clone();
    for r in &roots[1..] {
        root_expr = format!("(Seq {root_expr} {r})");
    }
    prog.push_str(&format!("(let root {root_expr})\n(run 5)\n"));

    let (termdag, root_term) = run_egglog_and_extract(&prog, features)?;
    let mut new_insts = Vec::new();
    let mut next_vreg = 0u32;
    let outs = rebuild_from_termdag(
        &termdag,
        root_term,
        &mut new_insts,
        &mut next_vreg,
        &vconsts,
        &stack_args,
        roots.len(),
    );
    let mut idx = usize::from(has_mem);
    let new_ret = if ret.is_some() {
        let r = outs.get(idx).copied().flatten();
        idx += 1;
        r
    } else {
        None
    };
    let new_ret2 = if ret2.is_some() {
        outs.get(idx).copied().flatten()
    } else {
        None
    };
    rvsdg.root.nodes = new_insts.into_iter().map(RvsdgNode::Simple).collect();
    rvsdg.root.term = RegionTerm::Return {
        ret: new_ret,
        ret2: new_ret2,
    };
    rvsdg.next_vreg = next_vreg;
    Ok(())
}

fn collect_node_uses(node: &RvsdgNode, out: &mut Vec<VReg>) {
    let mut push = |v: VReg| {
        if !out.contains(&v) {
            out.push(v);
        }
    };
    match node {
        RvsdgNode::Simple(inst) => inst.op.visit_uses(&mut push),
        RvsdgNode::Gamma {
            cond,
            then_region,
            else_region,
            ..
        } => {
            push(*cond);
            collect_region_uses(then_region, out);
            collect_region_uses(else_region, out);
        }
        RvsdgNode::Loop {
            init_args,
            cond_region,
            body_region,
            ..
        } => {
            for &v in init_args {
                push(v);
            }
            collect_region_uses(cond_region, out);
            collect_region_uses(body_region, out);
        }
        RvsdgNode::Theta {
            init_args,
            body_region,
            ..
        } => {
            for &v in init_args {
                push(v);
            }
            collect_region_uses(body_region, out);
        }
    }
}

fn collect_region_uses(region: &Region, out: &mut Vec<VReg>) {
    for node in &region.nodes {
        collect_node_uses(node, out);
    }
    collect_term_uses(&region.term, out);
}

fn collect_term_uses(term: &RegionTerm, out: &mut Vec<VReg>) {
    let mut push = |v: VReg| {
        if !out.contains(&v) {
            out.push(v);
        }
    };
    match term {
        RegionTerm::Return { ret, ret2 } => {
            if let Some(v) = *ret {
                push(v);
            }
            if let Some(v) = *ret2 {
                push(v);
            }
        }
        RegionTerm::Yield { outputs } => {
            for &v in outputs {
                push(v);
            }
        }
        RegionTerm::CondYield {
            cond,
            outputs,
            exit_outputs,
            ..
        } => {
            push(*cond);
            for &v in outputs {
                push(v);
            }
            for &v in exit_outputs {
                push(v);
            }
        }
    }
}

fn optimize_simple_slice(
    insts: &[Inst],
    tail_uses: &[VReg],
    next_vreg: &mut u32,
    cross_uses: &[bool],
    remap: &mut Vec<VReg>,
    features: TargetFeatures,
) -> Result<Option<Vec<Inst>>> {
    if insts.is_empty() || insts.iter().any(|i| matches!(i.op, Op::Call { .. })) {
        return Ok(None);
    }

    let mut live_outs = Vec::new();
    for inst in insts {
        if (inst.dst.0 as usize) < cross_uses.len()
            && cross_uses[inst.dst.0 as usize]
            && !live_outs.contains(&inst.dst)
        {
            live_outs.push(inst.dst);
        }
        if let Some(d2) = inst.dst2
            && (d2.0 as usize) < cross_uses.len()
            && cross_uses[d2.0 as usize]
            && !live_outs.contains(&d2)
        {
            live_outs.push(d2);
        }
    }
    for &v in tail_uses {
        if !live_outs.contains(&v) {
            live_outs.push(v);
        }
    }

    let has_mem = insts.iter().any(|i| {
        matches!(
            i.op,
            Op::Load { .. } | Op::Store { .. } | Op::VLoad { .. } | Op::VStore { .. }
        )
    });
    if live_outs.is_empty() && !has_mem {
        return Ok(Some(Vec::new()));
    }

    let mut prog = String::new();
    let mut vreg_to_sym: Vec<String> = (0..*next_vreg).map(|v| format!("(Ext {v})")).collect();
    let mut vconsts = Vec::new();
    let mut stack_args = Vec::new();
    let mut mem_sym = String::from("(Mem0)");

    emit_insts_to_egglog(
        insts,
        &mut prog,
        &mut vreg_to_sym,
        &mut vconsts,
        &mut stack_args,
        &mut mem_sym,
    )?;

    let defined_here: Vec<bool> = {
        let mut d = vec![false; *next_vreg as usize];
        for i in insts {
            if (i.dst.0 as usize) < d.len() {
                d[i.dst.0 as usize] = true;
            }
            if let Some(d2) = i.dst2
                && (d2.0 as usize) < d.len()
            {
                d[d2.0 as usize] = true;
            }
        }
        d
    };
    let live_defined: Vec<VReg> = live_outs
        .into_iter()
        .filter(|v| (v.0 as usize) < defined_here.len() && defined_here[v.0 as usize])
        .collect();

    let mut roots: Vec<String> = Vec::new();
    if has_mem {
        roots.push(mem_sym);
    }
    for v in &live_defined {
        roots.push(vreg_to_sym[v.0 as usize].clone());
    }
    if roots.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let mut acc = roots[0].clone();
    for r in &roots[1..] {
        acc = format!("(Seq {acc} {r})");
    }
    prog.push_str(&format!("(let root {acc})\n(run 5)\n"));

    let (termdag, root_term) = run_egglog_and_extract(&prog, features)?;
    let mut new_insts = Vec::new();
    let outs = rebuild_from_termdag(
        &termdag,
        root_term,
        &mut new_insts,
        next_vreg,
        &vconsts,
        &stack_args,
        roots.len(),
    );
    if remap.len() < *next_vreg as usize {
        for v in remap.len() as u32..*next_vreg {
            remap.push(VReg(v));
        }
    }
    let offset = usize::from(has_mem);
    for (idx, old_v) in live_defined.iter().enumerate() {
        if let Some(Some(new_v)) = outs.get(offset + idx)
            && (old_v.0 as usize) < remap.len()
        {
            remap[old_v.0 as usize] = *new_v;
        }
    }
    Ok(Some(new_insts))
}

fn optimize_region_nested(
    region: &mut Region,
    next_vreg: &mut u32,
    cross_uses: &[bool],
    remap: &mut Vec<VReg>,
    features: TargetFeatures,
) -> Result<()> {
    let old_nodes = std::mem::take(&mut region.nodes);
    let mut new_nodes: Vec<RvsdgNode> = Vec::with_capacity(old_nodes.len());
    let mut const_vals: HashMap<VReg, u64> = HashMap::new();

    let mut i = 0;
    while i < old_nodes.len() {
        if matches!(old_nodes[i], RvsdgNode::Simple(_)) {
            let start = i;
            while i < old_nodes.len() && matches!(old_nodes[i], RvsdgNode::Simple(_)) {
                i += 1;
            }
            let mut slice_insts: Vec<Inst> = old_nodes[start..i]
                .iter()
                .map(|n| match n {
                    RvsdgNode::Simple(inst) => {
                        let mut cloned = inst.clone();
                        cloned.op.remap(remap);
                        cloned
                    }
                    _ => unreachable!(),
                })
                .collect();

            let mut tail_uses = Vec::new();
            for rem in &old_nodes[i..] {
                collect_node_uses(rem, &mut tail_uses);
            }
            collect_term_uses(&region.term, &mut tail_uses);
            for v in &mut tail_uses {
                *v = remap[v.0 as usize];
            }

            if let Some(opt_insts) =
                optimize_simple_slice(&slice_insts, &tail_uses, next_vreg, cross_uses, remap, features)?
            {
                slice_insts = opt_insts;
            }
            for inst in slice_insts {
                if let Op::Const(c) = inst.op {
                    const_vals.insert(inst.dst, c);
                }
                new_nodes.push(RvsdgNode::Simple(inst));
            }
            continue;
        }

        let mut node = old_nodes[i].clone();
        i += 1;
        match &mut node {
            RvsdgNode::Simple(_) => unreachable!(),
            RvsdgNode::Gamma {
                cond,
                then_region,
                else_region,
                outputs,
            } => {
                *cond = remap[cond.0 as usize];
                if let Some(&c) = const_vals.get(cond) {
                    let chosen = if c != 0 { then_region } else { else_region };
                    optimize_region_nested(chosen, next_vreg, cross_uses, remap, features)?;
                    for n in std::mem::take(&mut chosen.nodes) {
                        if let RvsdgNode::Simple(ref inst) = n
                            && let Op::Const(cv) = inst.op
                        {
                            const_vals.insert(inst.dst, cv);
                        }
                        new_nodes.push(n);
                    }
                    if let RegionTerm::Yield { outputs: youts } = &chosen.term {
                        for (&(out_v, kind), &src_v) in outputs.iter().zip(youts) {
                            new_nodes.push(RvsdgNode::Simple(Inst {
                                dst: out_v,
                                dst2: None,
                                kind,
                                op: Op::Copy(src_v),
                            }));
                        }
                    }
                    continue;
                }
                optimize_region_nested(then_region, next_vreg, cross_uses, remap, features)?;
                optimize_region_nested(else_region, next_vreg, cross_uses, remap, features)?;
            }
            RvsdgNode::Loop {
                init_args,
                cond_region,
                body_region,
                ..
            } => {
                for v in init_args {
                    *v = remap[v.0 as usize];
                }
                optimize_region_nested(cond_region, next_vreg, cross_uses, remap, features)?;
                optimize_region_nested(body_region, next_vreg, cross_uses, remap, features)?;
            }
            RvsdgNode::Theta {
                init_args,
                body_region,
                ..
            } => {
                for v in init_args {
                    *v = remap[v.0 as usize];
                }
                optimize_region_nested(body_region, next_vreg, cross_uses, remap, features)?;
            }
        }
        new_nodes.push(node);
    }

    region.nodes = new_nodes;
    match &mut region.term {
        RegionTerm::Return { ret, ret2 } => {
            if let Some(v) = ret {
                *v = remap[v.0 as usize];
            }
            if let Some(v) = ret2 {
                *v = remap[v.0 as usize];
            }
        }
        RegionTerm::Yield { outputs } => {
            for v in outputs {
                *v = remap[v.0 as usize];
            }
        }
        RegionTerm::CondYield {
            cond,
            outputs,
            exit_outputs,
            ..
        } => {
            *cond = remap[cond.0 as usize];
            for v in outputs {
                *v = remap[v.0 as usize];
            }
            for v in exit_outputs {
                *v = remap[v.0 as usize];
            }
        }
    }
    Ok(())
}

fn run_egglog_and_extract(prog: &str, features: TargetFeatures) -> Result<(TermDag, TermId)> {
    let mut eg = EGraph::default();
    register_primitives(&mut eg);
    let mut full = EGGLOG_PRELUDE.clone();
    if features.avx {
        full.push_str(AVX_RULES);
    }
    if features.avx2 {
        full.push_str(AVX2_RULES);
    }
    if features.avx512f {
        full.push_str(AVX512_RULES);
    }
    full.push_str(prog);
    eg.parse_and_run_program(None, &full)
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;
    let (sort, val) = eg
        .eval_expr(&Expr::Var(egglog::ast::Span::Panic, "root".into()))
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;
    let extractor = Extractor::compute_costs_from_rootsorts(Some(vec![sort]), &eg, CryptoCostModel);
    let mut termdag = TermDag::default();
    let (_, root_term) = extractor
        .extract_best(&eg, &mut termdag, val)
        .ok_or_else(|| CodegenError::Egglog("extraction failed".into()))?;
    Ok((termdag, root_term))
}

fn emit_insts_to_egglog(
    insts: &[Inst],
    prog: &mut String,
    vreg_to_sym: &mut [String],
    vconsts: &mut Vec<(IntKind, [u64; 2])>,
    stack_args: &mut Vec<(i32, IntKind)>,
    mem_sym: &mut String,
) -> Result<()> {
    let mut seq = 0usize;
    let mut bind = |prog: &mut String, expr: String| -> String {
        let name = format!("v_{seq}");
        seq += 1;
        prog.push_str(&format!("(let {name} {expr})\n"));
        name
    };

    for inst in insts {
        let g = |v: VReg| vreg_to_sym[v.0 as usize].clone();
        let sym = match inst.op {
            Op::Arg { reg_idx } => bind(prog, format!("(Arg {reg_idx})")),
            Op::StackArg { offset, kind } => {
                let idx = stack_args.len();
                stack_args.push((offset, kind));
                bind(prog, format!("(StackArg {idx})"))
            }
            Op::Call { .. } => unreachable!(),
            Op::Const(c) => bind(prog, format!("(Num {})", c as i64)),
            Op::Copy(src) => g(src),
            Op::Norm { src, kind } => {
                let s = g(src);
                let op = match (kind.bits, kind.signed, kind.is_bool) {
                    (8, false, true) => "NormBool",
                    (8, false, false) => "NormU8",
                    (8, true, _) => "NormI8",
                    (16, false, _) => "NormU16",
                    (16, true, _) => "NormI16",
                    (32, false, _) => "NormU32",
                    (32, true, _) => "NormI32",
                    _ => {
                        vreg_to_sym[inst.dst.0 as usize] = s;
                        continue;
                    }
                };
                bind(prog, format!("({op} {s})"))
            }
            Op::Neg(src) => {
                let s = g(src);
                let op = if inst.kind.bits == 32 { "Neg32" } else { "Neg" };
                bind(prog, format!("({op} {s})"))
            }
            Op::Not { src, is_bool } => {
                let s = g(src);
                let op = if is_bool {
                    "BoolNot"
                } else if inst.kind.bits == 32 {
                    "Not32"
                } else {
                    "Not"
                };
                bind(prog, format!("({op} {s})"))
            }
            Op::Count { op, bits, src } => bind(prog, format!("(Count {} {bits} {})", op as u8, g(src))),
            Op::Bextr { src, control } => bind(prog, format!("(Bextr {} {} {})", inst.kind.bits, g(src), g(control))),
            Op::LaneShift { op, src, count } => bind(prog, format!("(LaneShift {} {} {} {})", op as u8, inst.kind.bits, g(src), g(count))),
            Op::Bswap { src, bits } => {
                let s = g(src);
                let op = match bits {
                    16 => "Bswap16",
                    32 => "Bswap32",
                    _ => "Bswap64",
                };
                bind(prog, format!("({op} {s})"))
            }
            Op::LeaScale { base, scale } => {
                let b = g(base);
                let op = match (inst.kind.bits == 32, scale) {
                    (true, 2) => "LeaScale32_3",
                    (true, 4) => "LeaScale32_5",
                    (true, 8) => "LeaScale32_9",
                    (false, 2) => "LeaScale64_3",
                    (false, 4) => "LeaScale64_5",
                    (false, 8) => "LeaScale64_9",
                    _ => return Err(CodegenError::Egglog(format!("unsupported lea scale {scale}"))),
                };
                bind(prog, format!("({op} {b})"))
            }
            Op::IndexedAddr { base, index, scale } => {
                let b = g(base);
                let i = g(index);
                bind(prog, format!("(IndexedAddr {b} {i} {scale})"))
            }
            Op::Load { base, offset, kind } => {
                let b = g(base);
                let off = offset as i64;
                let k = pack_kind(kind) as i64;
                bind(prog, format!("(Load {mem_sym} {b} {off} {k})"))
            }
            Op::Store { base, offset, val, kind } => {
                let b = g(base);
                let v = g(val);
                let off = offset as i64;
                let k = pack_kind(kind) as i64;
                let s = bind(prog, format!("(Store {mem_sym} {b} {v} {off} {k})"));
                *mem_sym = s.clone();
                s
            }
            Op::Add128 { lo1, hi1, lo2, hi2 } => {
                let p = bind(
                    prog,
                    format!("(Add128 {} {} {} {})", g(lo1), g(hi1), g(lo2), g(hi2)),
                );
                if let Some(d2) = inst.dst2 {
                    vreg_to_sym[d2.0 as usize] = format!("(PairHi {p})");
                }
                format!("(PairLo {p})")
            }
            Op::Sub128 { lo1, hi1, lo2, hi2 } => {
                let p = bind(
                    prog,
                    format!("(Sub128 {} {} {} {})", g(lo1), g(hi1), g(lo2), g(hi2)),
                );
                if let Some(d2) = inst.dst2 {
                    vreg_to_sym[d2.0 as usize] = format!("(PairHi {p})");
                }
                format!("(PairLo {p})")
            }
            Op::MulWide64(a, b) => {
                let p = bind(prog, format!("(MulWide64 {} {})", g(a), g(b)));
                if let Some(d2) = inst.dst2 {
                    vreg_to_sym[d2.0 as usize] = format!("(PairHi {p})");
                }
                format!("(PairLo {p})")
            }
            Op::Adc64 { lhs, rhs, carry } => {
                let p = bind(prog, format!("(Adc64 {} {} {})", g(lhs), g(rhs), g(carry)));
                if let Some(d2) = inst.dst2 {
                    vreg_to_sym[d2.0 as usize] = format!("(PairHi {p})");
                }
                format!("(PairLo {p})")
            }
            Op::Sbb64 { lhs, rhs, borrow } => {
                let p = bind(prog, format!("(Sbb64 {} {} {})", g(lhs), g(rhs), g(borrow)));
                if let Some(d2) = inst.dst2 {
                    vreg_to_sym[d2.0 as usize] = format!("(PairHi {p})");
                }
                format!("(PairLo {p})")
            }
            Op::CarryingMul64 { a, b, carry, add } => {
                let p = bind(
                    prog,
                    format!("(CarryingMul64 {} {} {} {})", g(a), g(b), g(carry), g(add)),
                );
                if let Some(d2) = inst.dst2 {
                    vreg_to_sym[d2.0 as usize] = format!("(PairHi {p})");
                }
                format!("(PairLo {p})")
            }
            Op::VArg { reg_idx } => {
                let op = match inst.kind.bits {
                    512 => "V512Arg",
                    256 => "V256Arg",
                    _ => "VArg",
                };
                bind(prog, format!("({op} {reg_idx})"))
            }
            Op::VConst(val) => {
                let idx = vconsts.len();
                vconsts.push((inst.kind, val));
                bind(prog, format!("(VConst {idx})"))
            }
            Op::VAdd32(a, b) => {
                let op = match inst.kind.bits {
                    512 => "V512Add32",
                    256 => "V256Add32",
                    _ => "VAdd32",
                };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::VCmpEq32(a, b) => bind(prog, format!("(VCmpEq32 {} {})", g(a), g(b))),
            Op::VBroadcast32(a) => bind(prog, format!("(VBroadcast32 {})", g(a))),
            Op::VSub32(a, b) => {
                let op = match inst.kind.bits {
                    512 => "V512Sub32",
                    256 => "V256Sub32",
                    _ => "VSub32",
                };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::VXor(a, b) => {
                let op = match inst.kind.bits {
                    512 => "V512Xor",
                    256 => "V256Xor",
                    _ => "VXor",
                };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::VAnd(a, b) => {
                let op = match inst.kind.bits {
                    512 => "V512And",
                    256 => "V256And",
                    _ => "VAnd",
                };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::VAndNot(a, b) => {
                let op = match inst.kind.bits {
                    512 => "V512AndNot",
                    256 => "V256AndNot",
                    _ => "VAndNot",
                };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::VOr(a, b) => {
                let op = match inst.kind.bits {
                    512 => "V512Or",
                    256 => "V256Or",
                    _ => "VOr",
                };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::VAesEnc(a, b) => bind(prog, format!("(VAesEnc {} {})", g(a), g(b))),
            Op::VAesEncLast(a, b) => bind(prog, format!("(VAesEncLast {} {})", g(a), g(b))),
            Op::VAesDec(a, b) => bind(prog, format!("(VAesDec {} {})", g(a), g(b))),
            Op::VAesDecLast(a, b) => bind(prog, format!("(VAesDecLast {} {})", g(a), g(b))),
            Op::VAesImc(a) => bind(prog, format!("(VAesImc {})", g(a))),
            Op::VAesKeygenAssist { src, imm } => {
                bind(prog, format!("(VAesKeygenAssist {} {imm})", g(src)))
            }
            Op::VPclmulqdq { lhs, rhs, imm } => {
                bind(prog, format!("(VPclmulqdq {} {} {imm})", g(lhs), g(rhs)))
            }
            Op::VSha256Rnds2 { a, b, k } => {
                bind(prog, format!("(VSha256Rnds2 {} {} {})", g(a), g(b), g(k)))
            }
            Op::VSha256Msg1(a, b) => bind(prog, format!("(VSha256Msg1 {} {})", g(a), g(b))),
            Op::VSha256Msg2(a, b) => bind(prog, format!("(VSha256Msg2 {} {})", g(a), g(b))),
            Op::VExtract64 { src, lane } => bind(prog, format!("(VExtract64 {} {lane})", g(src))),
            Op::VShl32 { lhs, imm } => {
                let op = match inst.kind.bits {
                    512 => "V512Shl32",
                    256 => "V256Shl32",
                    _ => "VShl32",
                };
                bind(prog, format!("({op} {} {imm})", g(lhs)))
            }
            Op::VShr32 { lhs, imm } => {
                let op = match inst.kind.bits {
                    512 => "V512Shr32",
                    256 => "V256Shr32",
                    _ => "VShr32",
                };
                bind(prog, format!("({op} {} {imm})", g(lhs)))
            }
            Op::VRol32 { lhs, imm } => {
                let op = match inst.kind.bits {
                    512 => "V512Rol32",
                    256 => "V256Rol32",
                    _ => "VRol32",
                };
                bind(prog, format!("({op} {} {imm})", g(lhs)))
            }
            Op::VPshufb { lhs, mask } => {
                let op = if inst.kind.bits == 256 { "V256Pshufb" } else { "VPshufb" };
                bind(prog, format!("({op} {} {})", g(lhs), g(mask)))
            }
            Op::VTernlog32 { a, b, c, imm } => {
                bind(prog, format!("(V512Ternlog32 {} {} {} {imm})", g(a), g(b), g(c)))
            }
            Op::VLoad { base, offset } => {
                let op = match inst.kind.bits {
                    512 => "V512Load",
                    256 => "V256Load",
                    _ => "VLoad",
                };
                bind(prog, format!("({op} {mem_sym} {} {})", g(base), offset as i64))
            }
            Op::VStore { base, offset, val } => {
                let op = match inst.kind.bits {
                    512 => "V512Store",
                    256 => "V256Store",
                    _ => "VStore",
                };
                let s = bind(
                    prog,
                    format!("({op} {mem_sym} {} {} {})", g(base), g(val), offset as i64),
                );
                *mem_sym = s.clone();
                s
            }
            Op::Add(a, b) => {
                let op = if inst.kind.bits == 32 { "Add32" } else { "Add" };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::Sub(a, b) => {
                let op = if inst.kind.bits == 32 { "Sub32" } else { "Sub" };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::Mul(a, b) => {
                let op = if inst.kind.bits == 32 { "Mul32" } else { "Mul" };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::And(a, b) => {
                let op = if inst.kind.bits == 32 { "And32" } else { "And" };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::Or(a, b) => {
                let op = if inst.kind.bits == 32 { "Or32" } else { "Or" };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::Xor(a, b) => {
                let op = if inst.kind.bits == 32 { "Xor32" } else { "Xor" };
                bind(prog, format!("({op} {} {})", g(a), g(b)))
            }
            Op::Shl { lhs, rhs, bits } => {
                let op = match bits {
                    64 => "Shl64",
                    32 => "Shl32",
                    16 => "Shl16",
                    8 => "Shl8",
                    _ => return Err(CodegenError::Egglog(format!("unsupported shl bits {bits}"))),
                };
                bind(prog, format!("({op} {} {})", g(lhs), g(rhs)))
            }
            Op::Shr { lhs, rhs, bits, signed } => {
                let op = match (bits, signed) {
                    (64, false) => "Shr64",
                    (32, false) => "Shr32",
                    (16, false) => "Shr16",
                    (8, false) => "Shr8",
                    (64, true) => "Sar64",
                    (32, true) => "Sar32",
                    (16, true) => "Sar16",
                    (8, true) => "Sar8",
                    _ => return Err(CodegenError::Egglog(format!("unsupported shr bits {bits}"))),
                };
                bind(prog, format!("({op} {} {})", g(lhs), g(rhs)))
            }
            Op::Rol { lhs, rhs, bits } => {
                let op = match bits { 8 => "Rol8", 16 => "Rol16", 32 => "Rol32", _ => "Rol64" };
                bind(prog, format!("({op} {} {})", g(lhs), g(rhs)))
            }
            Op::Ror { lhs, rhs, bits } => {
                let op = match bits { 8 => "Ror8", 16 => "Ror16", 32 => "Ror32", _ => "Ror64" };
                bind(prog, format!("({op} {} {})", g(lhs), g(rhs)))
            }
            Op::Cmp { cond, signed, lhs, rhs } => {
                let op = match (cond, signed) {
                    (CmpCond::Eq, _) => "CmpEq",
                    (CmpCond::Ne, _) => "CmpNe",
                    (CmpCond::Lt, true) => "CmpLtS",
                    (CmpCond::Lt, false) => "CmpLtU",
                    (CmpCond::Le, true) => "CmpLeS",
                    (CmpCond::Le, false) => "CmpLeU",
                    (CmpCond::Gt, true) => "CmpGtS",
                    (CmpCond::Gt, false) => "CmpGtU",
                    (CmpCond::Ge, true) => "CmpGeS",
                    (CmpCond::Ge, false) => "CmpGeU",
                };
                bind(prog, format!("({op} {} {})", g(lhs), g(rhs)))
            }
            Op::Select { cond, true_val, false_val, bits } => {
                let op = if bits == 32 { "Select32" } else { "Select" };
                bind(prog, format!("({op} {} {} {})", g(cond), g(true_val), g(false_val)))
            }
        };
        vreg_to_sym[inst.dst.0 as usize] = sym;
    }
    Ok(())
}

fn term_i64(termdag: &TermDag, id: TermId) -> i64 {
    match termdag.get(id) {
        Term::Lit(egglog::ast::Literal::Int(v)) => *v,
        other => panic!("expected integer literal in TermDag, got {other:?}"),
    }
}

fn collect_args_from_termdag(
    termdag: &TermDag,
    id: TermId,
    visited: &mut Vec<bool>,
    args: &mut Vec<usize>,
    vargs: &mut Vec<(usize, u32)>,
) {
    if visited[id] {
        return;
    }
    visited[id] = true;
    if let Term::App(head, children) = termdag.get(id) {
        for &c in children {
            collect_args_from_termdag(termdag, c, visited, args, vargs);
        }
        match head.as_str() {
            "Arg" => args.push(term_i64(termdag, children[0]) as usize),
            "VArg" => vargs.push((term_i64(termdag, children[0]) as usize, 128)),
            "V256Arg" => vargs.push((term_i64(termdag, children[0]) as usize, 256)),
            "V512Arg" => vargs.push((term_i64(termdag, children[0]) as usize, 512)),
            _ => {}
        }
    }
}

fn rebuild_from_termdag(
    termdag: &TermDag,
    root: TermId,
    out_insts: &mut Vec<Inst>,
    next_vreg: &mut u32,
    vconsts: &[(IntKind, [u64; 2])],
    stack_args: &[(i32, IntKind)],
    out_count: usize,
) -> Vec<Option<VReg>> {
    let mut visited = vec![false; termdag.size()];
    let mut args = Vec::new();
    let mut vargs = Vec::new();
    collect_args_from_termdag(termdag, root, &mut visited, &mut args, &mut vargs);

    args.sort_unstable();
    args.dedup();
    let mut arg_vregs = HashMap::new();
    for reg_idx in args {
        let dst = VReg(*next_vreg);
        *next_vreg += 1;
        out_insts.push(Inst { dst, dst2: None, kind: RAW_U64, op: Op::Arg { reg_idx } });
        arg_vregs.insert(reg_idx, dst);
    }

    vargs.sort_unstable();
    vargs.dedup();
    let mut varg_vregs = HashMap::new();
    for (reg_idx, bits) in vargs {
        let kind = match bits {
            512 => ir::VEC512,
            256 => ir::VEC256,
            _ => ir::VEC128,
        };
        let dst = VReg(*next_vreg);
        *next_vreg += 1;
        out_insts.push(Inst { dst, dst2: None, kind, op: Op::VArg { reg_idx } });
        varg_vregs.insert((reg_idx, bits), dst);
    }

    let mut memo: Vec<Option<Option<VReg>>> = vec![None; termdag.size()];
    let mut seq_outs: Vec<Option<VReg>> = Vec::new();
    let mut pair_memo: HashMap<TermId, (VReg, VReg)> = HashMap::new();

    #[allow(clippy::too_many_arguments)]
    fn emit_term(
        termdag: &TermDag,
        id: TermId,
        memo: &mut [Option<Option<VReg>>],
        pair_memo: &mut HashMap<TermId, (VReg, VReg)>,
        seq_outs: &mut Vec<Option<VReg>>,
        out_insts: &mut Vec<Inst>,
        next_vreg: &mut u32,
        vconsts: &[(IntKind, [u64; 2])],
        stack_args: &[(i32, IntKind)],
        arg_vregs: &HashMap<usize, VReg>,
        varg_vregs: &HashMap<(usize, u32), VReg>,
    ) -> Option<VReg> {
        if let Some(cached) = memo[id] {
            return cached;
        }
        let res = match termdag.get(id) {
            Term::Lit(_) | Term::Var(_) => None,
            Term::App(head, children) => match head.as_str() {
                "Mem0" => None,
                "Ext" => Some(VReg(term_i64(termdag, children[0]) as u32)),
                "Arg" => Some(arg_vregs[&(term_i64(termdag, children[0]) as usize)]),
                "VArg" => Some(varg_vregs[&(term_i64(termdag, children[0]) as usize, 128)]),
                "V256Arg" => Some(varg_vregs[&(term_i64(termdag, children[0]) as usize, 256)]),
                "V512Arg" => Some(varg_vregs[&(term_i64(termdag, children[0]) as usize, 512)]),
                "StackArg" => {
                    let (offset, kind) = stack_args[term_i64(termdag, children[0]) as usize];
                    let dst = VReg(*next_vreg);
                    *next_vreg += 1;
                    out_insts.push(Inst {
                        dst,
                        dst2: None,
                        kind,
                        op: Op::StackArg { offset, kind },
                    });
                    Some(dst)
                }
                "PairLo" | "PairHi" => {
                    let pair_id = children[0];
                    let (lo, hi) = if let Some(&p) = pair_memo.get(&pair_id) {
                        p
                    } else {
                        let (phead, pchildren) = match termdag.get(pair_id) {
                            Term::App(h, c) => (h.as_str(), c),
                            other => panic!("expected pair op in TermDag, got {other:?}"),
                        };
                        let mut g = |child_idx: usize| -> VReg {
                            emit_term(
                                termdag,
                                pchildren[child_idx],
                                memo,
                                pair_memo,
                                seq_outs,
                                out_insts,
                                next_vreg,
                                vconsts,
                                stack_args,
                                arg_vregs,
                                varg_vregs,
                            )
                            .expect("expected value VReg")
                        };
                        let op = match phead {
                            "Add128" => Op::Add128 {
                                lo1: g(0),
                                hi1: g(1),
                                lo2: g(2),
                                hi2: g(3),
                            },
                            "Sub128" => Op::Sub128 {
                                lo1: g(0),
                                hi1: g(1),
                                lo2: g(2),
                                hi2: g(3),
                            },
                            "MulWide64" => Op::MulWide64(g(0), g(1)),
                            "Adc64" => Op::Adc64 { lhs: g(0), rhs: g(1), carry: g(2) },
                            "Sbb64" => Op::Sbb64 { lhs: g(0), rhs: g(1), borrow: g(2) },
                            "CarryingMul64" => Op::CarryingMul64 {
                                a: g(0),
                                b: g(1),
                                carry: g(2),
                                add: g(3),
                            },
                            other => panic!("unexpected pair op: {other}"),
                        };
                        let dst = VReg(*next_vreg);
                        let dst2 = VReg(*next_vreg + 1);
                        *next_vreg += 2;
                        out_insts.push(Inst {
                            dst,
                            dst2: Some(dst2),
                            kind: RAW_U64,
                            op,
                        });
                        pair_memo.insert(pair_id, (dst, dst2));
                        (dst, dst2)
                    };
                    Some(if head == "PairLo" { lo } else { hi })
                }
                "Seq" => {
                    let l = emit_term(
                        termdag, children[0], memo, pair_memo, seq_outs, out_insts, next_vreg,
                        vconsts, stack_args, arg_vregs, varg_vregs,
                    );
                    if seq_outs.is_empty() {
                        seq_outs.push(l);
                    }
                    let r = emit_term(
                        termdag, children[1], memo, pair_memo, seq_outs, out_insts, next_vreg,
                        vconsts, stack_args, arg_vregs, varg_vregs,
                    );
                    seq_outs.push(r);
                    None
                }
                _ => {
                    if matches!(
                        head.as_str(),
                        "VLoad" | "V256Load" | "V512Load" | "VStore" | "V256Store" | "V512Store"
                            | "Load" | "Store"
                    ) {
                        let _ = emit_term(
                            termdag, children[0], memo, pair_memo, seq_outs, out_insts, next_vreg,
                            vconsts, stack_args, arg_vregs, varg_vregs,
                        );
                    }
                    let mut g = |child_idx: usize| -> VReg {
                        emit_term(
                            termdag,
                            children[child_idx],
                            memo,
                            pair_memo,
                            seq_outs,
                            out_insts,
                            next_vreg,
                            vconsts,
                            stack_args,
                            arg_vregs,
                            varg_vregs,
                        )
                        .expect("expected value VReg")
                    };
                    let mut kind = kind_of_head(head);
                    let op = match head.as_str() {
                        "Num" => Op::Const(term_i64(termdag, children[0]) as u64),
                        "VConst" => {
                            let (ck, val) = vconsts[term_i64(termdag, children[0]) as usize];
                            kind = ck;
                            Op::VConst(val)
                        }
                        "VRolMask128" | "VRolMask256" => {
                            Op::VConst(rol_mask_128(term_i64(termdag, children[0]) as u8))
                        }
                        "VAdd32" | "V256Add32" | "V512Add32" => Op::VAdd32(g(0), g(1)),
                        "VCmpEq32" => Op::VCmpEq32(g(0), g(1)),
                        "VBroadcast32" => Op::VBroadcast32(g(0)),
                        "VSub32" | "V256Sub32" | "V512Sub32" => Op::VSub32(g(0), g(1)),
                        "VXor" | "V256Xor" | "V512Xor" => Op::VXor(g(0), g(1)),
                        "VAnd" | "V256And" | "V512And" => Op::VAnd(g(0), g(1)),
                        "VAndNot" | "V256AndNot" | "V512AndNot" => Op::VAndNot(g(0), g(1)),
                        "VOr" | "V256Or" | "V512Or" => Op::VOr(g(0), g(1)),
                        "VShl32" | "V256Shl32" | "V512Shl32" => {
                            Op::VShl32 { lhs: g(0), imm: term_i64(termdag, children[1]) as u8 }
                        }
                        "VShr32" | "V256Shr32" | "V512Shr32" => {
                            Op::VShr32 { lhs: g(0), imm: term_i64(termdag, children[1]) as u8 }
                        }
                        "VRol32" | "V256Rol32" | "V512Rol32" => {
                            Op::VRol32 { lhs: g(0), imm: term_i64(termdag, children[1]) as u8 }
                        }
                        "VPshufb" | "V256Pshufb" => Op::VPshufb { lhs: g(0), mask: g(1) },
                        "V512Ternlog32" => Op::VTernlog32 {
                            a: g(0),
                            b: g(1),
                            c: g(2),
                            imm: term_i64(termdag, children[3]) as u8,
                        },
                        "VAesEnc" => Op::VAesEnc(g(0), g(1)),
                        "VAesEncLast" => Op::VAesEncLast(g(0), g(1)),
                        "VAesDec" => Op::VAesDec(g(0), g(1)),
                        "VAesDecLast" => Op::VAesDecLast(g(0), g(1)),
                        "VAesImc" => Op::VAesImc(g(0)),
                        "VAesKeygenAssist" => Op::VAesKeygenAssist {
                            src: g(0),
                            imm: term_i64(termdag, children[1]) as u8,
                        },
                        "VPclmulqdq" => Op::VPclmulqdq {
                            lhs: g(0),
                            rhs: g(1),
                            imm: term_i64(termdag, children[2]) as u8,
                        },
                        "VSha256Rnds2" => Op::VSha256Rnds2 { a: g(0), b: g(1), k: g(2) },
                        "VSha256Msg1" => Op::VSha256Msg1(g(0), g(1)),
                        "VSha256Msg2" => Op::VSha256Msg2(g(0), g(1)),
                        "VExtract64" => {
                            Op::VExtract64 { src: g(0), lane: term_i64(termdag, children[1]) as u8 }
                        }
                        "VLoad" | "V256Load" | "V512Load" => {
                            Op::VLoad { base: g(1), offset: term_i64(termdag, children[2]) as i32 }
                        }
                        "VStore" | "V256Store" | "V512Store" => {
                            Op::VStore {
                                base: g(1),
                                offset: term_i64(termdag, children[3]) as i32,
                                val: g(2),
                            }
                        }
                        "IndexedAddr" => Op::IndexedAddr {
                            base: g(0),
                            index: g(1),
                            scale: term_i64(termdag, children[2]) as u8,
                        },
                        "Load" => {
                            kind = unpack_kind(term_i64(termdag, children[3]) as u64);
                            Op::Load {
                                base: g(1),
                                offset: term_i64(termdag, children[2]) as i32,
                                kind,
                            }
                        }
                        "Store" => {
                            kind = unpack_kind(term_i64(termdag, children[4]) as u64);
                            Op::Store {
                                base: g(1),
                                offset: term_i64(termdag, children[3]) as i32,
                                val: g(2),
                                kind,
                            }
                        }
                        "Neg" | "Neg32" => Op::Neg(g(0)),
                        "Not" | "Not32" => Op::Not { src: g(0), is_bool: false },
                        "BoolNot" => Op::Not { src: g(0), is_bool: true },
                        "Count" => {
                            use crate::ir::Count::*;
                            let op = [Ones, Leading, Trailing][term_i64(termdag, children[0]) as usize];
                            kind.bits = 32;
                            Op::Count { op, bits: term_i64(termdag, children[1]) as u32, src: g(2) }
                        }
                        "Bextr" => {
                            kind.bits = term_i64(termdag, children[0]) as u32;
                            Op::Bextr { src: g(1), control: g(2) }
                        }
                        "LaneShift" => {
                            use crate::ir::LaneShift::*;
                            let op = [Left64, Right64, Signed32, Rol64, Ror64][term_i64(termdag, children[0]) as usize];
                            kind.is_vec = true;
                            kind.bits = term_i64(termdag, children[1]) as u32;
                            Op::LaneShift { op, src: g(2), count: g(3) }
                        }
                        "Bswap16" => Op::Bswap { src: g(0), bits: 16 },
                        "Bswap32" => Op::Bswap { src: g(0), bits: 32 },
                        "Bswap64" => Op::Bswap { src: g(0), bits: 64 },
                        "LeaScale32_3" | "LeaScale64_3" => Op::LeaScale { base: g(0), scale: 2 },
                        "LeaScale32_5" | "LeaScale64_5" => Op::LeaScale { base: g(0), scale: 4 },
                        "LeaScale32_9" | "LeaScale64_9" => Op::LeaScale { base: g(0), scale: 8 },
                        "Add" | "Add32" => Op::Add(g(0), g(1)),
                        "Sub" | "Sub32" => Op::Sub(g(0), g(1)),
                        "Mul" | "Mul32" => Op::Mul(g(0), g(1)),
                        "And" | "And32" => Op::And(g(0), g(1)),
                        "Or" | "Or32" => Op::Or(g(0), g(1)),
                        "Xor" | "Xor32" => Op::Xor(g(0), g(1)),
                        "Shl64" => Op::Shl { lhs: g(0), rhs: g(1), bits: 64 },
                        "Shl32" => Op::Shl { lhs: g(0), rhs: g(1), bits: 32 },
                        "Shl16" => Op::Shl { lhs: g(0), rhs: g(1), bits: 16 },
                        "Shl8" => Op::Shl { lhs: g(0), rhs: g(1), bits: 8 },
                        "Shr64" => Op::Shr { lhs: g(0), rhs: g(1), bits: 64, signed: false },
                        "Shr32" => Op::Shr { lhs: g(0), rhs: g(1), bits: 32, signed: false },
                        "Shr16" => Op::Shr { lhs: g(0), rhs: g(1), bits: 16, signed: false },
                        "Shr8" => Op::Shr { lhs: g(0), rhs: g(1), bits: 8, signed: false },
                        "Sar64" => Op::Shr { lhs: g(0), rhs: g(1), bits: 64, signed: true },
                        "Sar32" => Op::Shr { lhs: g(0), rhs: g(1), bits: 32, signed: true },
                        "Sar16" => Op::Shr { lhs: g(0), rhs: g(1), bits: 16, signed: true },
                        "Sar8" => Op::Shr { lhs: g(0), rhs: g(1), bits: 8, signed: true },
                        "Rol64" => Op::Rol { lhs: g(0), rhs: g(1), bits: 64 },
                        "Rol8" => Op::Rol { lhs: g(0), rhs: g(1), bits: 8 },
                        "Rol16" => Op::Rol { lhs: g(0), rhs: g(1), bits: 16 },
                        "Rol32" => Op::Rol { lhs: g(0), rhs: g(1), bits: 32 },
                        "Ror64" => Op::Ror { lhs: g(0), rhs: g(1), bits: 64 },
                        "Ror8" => Op::Ror { lhs: g(0), rhs: g(1), bits: 8 },
                        "Ror16" => Op::Ror { lhs: g(0), rhs: g(1), bits: 16 },
                        "Ror32" => Op::Ror { lhs: g(0), rhs: g(1), bits: 32 },
                        "NormBool" | "NormU8" | "NormI8" | "NormU16" | "NormI16"
                        | "NormU32" | "NormI32" => Op::Norm { src: g(0), kind },
                        "CmpEq" => Op::Cmp { cond: CmpCond::Eq, signed: false, lhs: g(0), rhs: g(1) },
                        "CmpNe" => Op::Cmp { cond: CmpCond::Ne, signed: false, lhs: g(0), rhs: g(1) },
                        "CmpLtS" => Op::Cmp { cond: CmpCond::Lt, signed: true, lhs: g(0), rhs: g(1) },
                        "CmpLtU" => Op::Cmp { cond: CmpCond::Lt, signed: false, lhs: g(0), rhs: g(1) },
                        "CmpLeS" => Op::Cmp { cond: CmpCond::Le, signed: true, lhs: g(0), rhs: g(1) },
                        "CmpLeU" => Op::Cmp { cond: CmpCond::Le, signed: false, lhs: g(0), rhs: g(1) },
                        "CmpGtS" => Op::Cmp { cond: CmpCond::Gt, signed: true, lhs: g(0), rhs: g(1) },
                        "CmpGtU" => Op::Cmp { cond: CmpCond::Gt, signed: false, lhs: g(0), rhs: g(1) },
                        "CmpGeS" => Op::Cmp { cond: CmpCond::Ge, signed: true, lhs: g(0), rhs: g(1) },
                        "CmpGeU" => Op::Cmp { cond: CmpCond::Ge, signed: false, lhs: g(0), rhs: g(1) },
                        "Select" => {
                            Op::Select { cond: g(0), true_val: g(1), false_val: g(2), bits: 64 }
                        }
                        "Select32" => {
                            Op::Select { cond: g(0), true_val: g(1), false_val: g(2), bits: 32 }
                        }
                        other => panic!("unexpected egglog term head: {other}"),
                    };
                    let dst = VReg(*next_vreg);
                    *next_vreg += 1;
                    out_insts.push(Inst { dst, dst2: None, kind, op });
                    Some(dst)
                }
            },
        };
        memo[id] = Some(res);
        res
    }

    let last = emit_term(
        termdag,
        root,
        &mut memo,
        &mut pair_memo,
        &mut seq_outs,
        out_insts,
        next_vreg,
        vconsts,
        stack_args,
        &arg_vregs,
        &varg_vregs,
    );
    if seq_outs.is_empty() && out_count > 0 {
        vec![last]
    } else {
        seq_outs
    }
}

static LICM_EGGLOG_PRELUDE: &str = r#"
(relation loop-preheader (i64 i64))
(relation in-loop (i64 i64))
(relation inst-candidate (i64 i64))
(relation inst-def (i64 i64))
(relation inst-hoistable (i64 i64))
(relation inst-uses-0 (i64))
(relation inst-uses-1 (i64 i64))
(relation inst-uses-2 (i64 i64 i64))
(relation inst-uses-3 (i64 i64 i64 i64))
(relation inst-uses-4 (i64 i64 i64 i64 i64))
(relation vreg-invariant (i64 i64))
(relation hoist (i64 i64))

(rule ((inst-candidate iid r) (in-loop r lid) (loop-preheader lid pre) (inst-hoistable iid lid)
       (inst-uses-0 iid))
      ((hoist iid pre) (inst-candidate iid pre)))
(rule ((inst-candidate iid r) (in-loop r lid) (loop-preheader lid pre) (inst-hoistable iid lid)
       (inst-uses-1 iid v0) (vreg-invariant v0 lid))
      ((hoist iid pre) (inst-candidate iid pre)))
(rule ((inst-candidate iid r) (in-loop r lid) (loop-preheader lid pre) (inst-hoistable iid lid)
       (inst-uses-2 iid v0 v1) (vreg-invariant v0 lid) (vreg-invariant v1 lid))
      ((hoist iid pre) (inst-candidate iid pre)))
(rule ((inst-candidate iid r) (in-loop r lid) (loop-preheader lid pre) (inst-hoistable iid lid)
       (inst-uses-3 iid v0 v1 v2) (vreg-invariant v0 lid) (vreg-invariant v1 lid) (vreg-invariant v2 lid))
      ((hoist iid pre) (inst-candidate iid pre)))
(rule ((inst-candidate iid r) (in-loop r lid) (loop-preheader lid pre) (inst-hoistable iid lid)
       (inst-uses-4 iid v0 v1 v2 v3) (vreg-invariant v0 lid) (vreg-invariant v1 lid) (vreg-invariant v2 lid) (vreg-invariant v3 lid))
      ((hoist iid pre) (inst-candidate iid pre)))

(rule ((hoist iid pre) (loop-preheader lid pre) (inst-def iid v))
      ((vreg-invariant v lid)))
"#;

fn has_any_loop(region: &Region) -> bool {
    region.nodes.iter().any(|n| match n {
        RvsdgNode::Loop { .. } | RvsdgNode::Theta { .. } => true,
        RvsdgNode::Gamma {
            then_region,
            else_region,
            ..
        } => has_any_loop(then_region) || has_any_loop(else_region),
        RvsdgNode::Simple(_) => false,
    })
}

fn ranges_overlap(a_off: i32, a_sz: i32, b_off: i32, b_sz: i32) -> bool {
    let a_end = i64::from(a_off) + i64::from(a_sz);
    let b_end = i64::from(b_off) + i64::from(b_sz);
    i64::from(a_off) < b_end && i64::from(b_off) < a_end
}

struct LicmInstInfo<'a> {
    inst: &'a Inst,
    rid: usize,
    in_header_of: Option<usize>,
}

struct LicmLoopInfo {
    pre_rid: usize,
    child_rids: Vec<usize>,
    header_rid: usize,
    has_calls: bool,
    all_stored_regs: u32,
    var_stored_regs: u32,
    fixed_stores: Vec<(usize, i32, i32)>,
    store_may_alias_all: bool,
}

fn licm_rvsdg_with_egglog(rvsdg: &mut RvsdgFunc) -> Result<()> {
    if !has_any_loop(&rvsdg.root) {
        return Ok(());
    }

    // 1. Compute exact_arg and base_arg across all Simple instructions.
    let n_vregs = rvsdg.next_vreg as usize;
    let mut exact_arg: Vec<Option<usize>> = vec![None; n_vregs];
    let mut base_arg: Vec<Option<usize>> = vec![None; n_vregs];
    fn scan_args(region: &Region, exact_arg: &mut [Option<usize>], base_arg: &mut [Option<usize>]) {
        for node in &region.nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    let d = inst.dst.0 as usize;
                    if d < exact_arg.len() {
                        exact_arg[d] = match inst.op {
                            Op::Arg { reg_idx } => Some(reg_idx),
                            Op::Copy(s) | Op::Norm { src: s, .. } => exact_arg[s.0 as usize],
                            _ => None,
                        };
                        base_arg[d] = match inst.op {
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
                RvsdgNode::Gamma {
                    then_region,
                    else_region,
                    ..
                } => {
                    scan_args(then_region, exact_arg, base_arg);
                    scan_args(else_region, exact_arg, base_arg);
                }
                RvsdgNode::Loop {
                    cond_region,
                    body_region,
                    ..
                } => {
                    scan_args(cond_region, exact_arg, base_arg);
                    scan_args(body_region, exact_arg, base_arg);
                }
                RvsdgNode::Theta { body_region, .. } => scan_args(body_region, exact_arg, base_arg),
            }
        }
    }
    scan_args(&rvsdg.root, &mut exact_arg, &mut base_arg);

    // 2. Collect regions, loops, instructions, and vreg defining regions.
    let mut loops: Vec<LicmLoopInfo> = Vec::new();
    let mut insts: Vec<LicmInstInfo<'_>> = Vec::new();
    let mut vreg_def_rid: Vec<Option<usize>> = vec![None; n_vregs];
    let mut next_rid = 0usize;

    #[allow(clippy::too_many_arguments)]
    fn collect_region<'a>(
        region: &'a Region,
        rid: usize,
        header_of: Option<usize>,
        next_rid: &mut usize,
        active_loops: &mut Vec<usize>,
        loops: &mut Vec<LicmLoopInfo>,
        insts: &mut Vec<LicmInstInfo<'a>>,
        vreg_def_rid: &mut [Option<usize>],
        exact_arg: &[Option<usize>],
        base_arg: &[Option<usize>],
    ) {
        for &lid in active_loops.iter() {
            loops[lid].child_rids.push(rid);
        }
        for &(v, _) in &region.params {
            if (v.0 as usize) < vreg_def_rid.len() {
                vreg_def_rid[v.0 as usize] = Some(rid);
            }
        }
        for node in &region.nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    if (inst.dst.0 as usize) < vreg_def_rid.len() {
                        vreg_def_rid[inst.dst.0 as usize] = Some(rid);
                    }
                    if let Some(d2) = inst.dst2
                        && (d2.0 as usize) < vreg_def_rid.len()
                    {
                        vreg_def_rid[d2.0 as usize] = Some(rid);
                    }
                    for &lid in active_loops.iter() {
                        let lp = &mut loops[lid];
                        match inst.op {
                            Op::Call { .. } => lp.has_calls = true,
                            Op::Store { base, offset, kind, .. } => {
                                let sz = (kind.bits / 8).max(1) as i32;
                                if let Some(r) = exact_arg[base.0 as usize]
                                    && r < 6
                                {
                                    lp.all_stored_regs |= 1 << r;
                                    lp.fixed_stores.push((r, offset, sz));
                                } else if let Some(r) = base_arg[base.0 as usize]
                                    && r < 6
                                {
                                    lp.all_stored_regs |= 1 << r;
                                    lp.var_stored_regs |= 1 << r;
                                } else {
                                    lp.store_may_alias_all = true;
                                }
                            }
                            Op::VStore { base, offset, .. } => {
                                let sz = (inst.kind.bits / 8).max(1) as i32;
                                if let Some(r) = exact_arg[base.0 as usize]
                                    && r < 6
                                {
                                    lp.all_stored_regs |= 1 << r;
                                    lp.fixed_stores.push((r, offset, sz));
                                } else if let Some(r) = base_arg[base.0 as usize]
                                    && r < 6
                                {
                                    lp.all_stored_regs |= 1 << r;
                                    lp.var_stored_regs |= 1 << r;
                                } else {
                                    lp.store_may_alias_all = true;
                                }
                            }
                            _ => {}
                        }
                    }
                    insts.push(LicmInstInfo {
                        inst,
                        rid,
                        in_header_of: header_of,
                    });
                }
                RvsdgNode::Gamma {
                    then_region,
                    else_region,
                    outputs,
                    ..
                } => {
                    for &(v, _) in outputs {
                        if (v.0 as usize) < vreg_def_rid.len() {
                            vreg_def_rid[v.0 as usize] = Some(rid);
                        }
                    }
                    let t_rid = *next_rid;
                    *next_rid += 1;
                    collect_region(
                        then_region, t_rid, None, next_rid, active_loops, loops, insts,
                        vreg_def_rid, exact_arg, base_arg,
                    );
                    let e_rid = *next_rid;
                    *next_rid += 1;
                    collect_region(
                        else_region, e_rid, None, next_rid, active_loops, loops, insts,
                        vreg_def_rid, exact_arg, base_arg,
                    );
                }
                RvsdgNode::Loop {
                    params,
                    cond_region,
                    body_region,
                    outputs,
                    ..
                } => {
                    let c_rid = *next_rid;
                    *next_rid += 1;
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    let lid = loops.len();
                    loops.push(LicmLoopInfo {
                        pre_rid: rid,
                        child_rids: Vec::new(),
                        header_rid: c_rid,
                        has_calls: false,
                        all_stored_regs: 0,
                        var_stored_regs: 0,
                        fixed_stores: Vec::new(),
                        store_may_alias_all: false,
                    });
                    for &(v, _) in params {
                        if (v.0 as usize) < vreg_def_rid.len() {
                            vreg_def_rid[v.0 as usize] = Some(c_rid);
                        }
                    }
                    active_loops.push(lid);
                    collect_region(
                        cond_region, c_rid, Some(lid), next_rid, active_loops, loops, insts,
                        vreg_def_rid, exact_arg, base_arg,
                    );
                    collect_region(
                        body_region, b_rid, None, next_rid, active_loops, loops, insts,
                        vreg_def_rid, exact_arg, base_arg,
                    );
                    active_loops.pop();
                    for &(v, _) in outputs {
                        if (v.0 as usize) < vreg_def_rid.len() {
                            vreg_def_rid[v.0 as usize] = Some(rid);
                        }
                    }
                }
                RvsdgNode::Theta {
                    params,
                    body_region,
                    outputs,
                    ..
                } => {
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    let lid = loops.len();
                    loops.push(LicmLoopInfo {
                        pre_rid: rid,
                        child_rids: Vec::new(),
                        header_rid: b_rid,
                        has_calls: false,
                        all_stored_regs: 0,
                        var_stored_regs: 0,
                        fixed_stores: Vec::new(),
                        store_may_alias_all: false,
                    });
                    for &(v, _) in params {
                        if (v.0 as usize) < vreg_def_rid.len() {
                            vreg_def_rid[v.0 as usize] = Some(b_rid);
                        }
                    }
                    active_loops.push(lid);
                    collect_region(
                        body_region, b_rid, Some(lid), next_rid, active_loops, loops, insts,
                        vreg_def_rid, exact_arg, base_arg,
                    );
                    active_loops.pop();
                    for &(v, _) in outputs {
                        if (v.0 as usize) < vreg_def_rid.len() {
                            vreg_def_rid[v.0 as usize] = Some(rid);
                        }
                    }
                }
            }
        }
    }

    let root_rid = next_rid;
    next_rid += 1;
    let mut active_loops = Vec::new();
    collect_region(
        &rvsdg.root,
        root_rid,
        None,
        &mut next_rid,
        &mut active_loops,
        &mut loops,
        &mut insts,
        &mut vreg_def_rid,
        &exact_arg,
        &base_arg,
    );

    if loops.is_empty() || insts.is_empty() {
        return Ok(());
    }

    // 3. Emit egglog LICM facts and run fixed-point rules.
    let mut prog = String::from(LICM_EGGLOG_PRELUDE);
    for (lid, lp) in loops.iter().enumerate() {
        prog.push_str(&format!("(loop-preheader {lid} {})\n", lp.pre_rid));
        for &crid in &lp.child_rids {
            prog.push_str(&format!("(in-loop {crid} {lid})\n"));
        }
    }
    for (v, def_r) in vreg_def_rid.iter().enumerate() {
        if let Some(dr) = def_r {
            for (lid, lp) in loops.iter().enumerate() {
                if !lp.child_rids.contains(dr) {
                    prog.push_str(&format!("(vreg-invariant {v} {lid})\n"));
                }
            }
        }
    }

    for (iid, info) in insts.iter().enumerate() {
        let inst = info.inst;
        prog.push_str(&format!("(inst-candidate {iid} {})\n", info.rid));
        if inst.dst2.is_none() {
            prog.push_str(&format!("(inst-def {iid} {})\n", inst.dst.0));
        }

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
        ) && inst.dst2.is_none();

        let load_spec = match inst.op {
            Op::Load { base, offset, kind } => Some((base, offset, (kind.bits / 8).max(1))),
            Op::VLoad { base, offset } => Some((base, offset, (inst.kind.bits / 8).max(1))),
            _ => None,
        };

        for (lid, lp) in loops.iter().enumerate() {
            if !lp.child_rids.contains(&info.rid) {
                continue;
            }
            let hoistable = if is_pure {
                true
            } else if let Some((base, offset, load_bytes)) = load_spec
                && inst.dst2.is_none()
            {
                if lp.has_calls {
                    false
                } else {
                    let alias_ok = if lp.all_stored_regs == 0 && !lp.store_may_alias_all {
                        true
                    } else if !lp.store_may_alias_all
                        && let Some(lr) = base_arg[base.0 as usize]
                        && lr < 6
                    {
                        let other_regs = lp.all_stored_regs & !(1 << lr);
                        let other_disjoint = other_regs == 0
                            || (rvsdg.noalias_arg_regs & (1 << lr)) != 0
                            || (other_regs & !rvsdg.noalias_arg_regs) == 0;
                        let same_disjoint = (lp.all_stored_regs & (1 << lr)) == 0
                            || (exact_arg[base.0 as usize] == Some(lr)
                                && (lp.var_stored_regs & (1 << lr)) == 0
                                && !lp.fixed_stores.iter().any(|&(sr, soff, ssz)| {
                                    sr == lr && ranges_overlap(offset, load_bytes as i32, soff, ssz)
                                }));
                        other_disjoint && same_disjoint
                    } else {
                        false
                    };
                    if !alias_ok {
                        false
                    } else if info.rid == lp.header_rid || info.in_header_of == Some(lid) {
                        true
                    } else {
                        offset >= 0
                            && matches!(base_arg[base.0 as usize], Some(lr) if lr < 6
                                && (offset as u64) + u64::from(load_bytes) <= u64::from(rvsdg.deref_arg_bytes[lr]))
                    }
                }
            } else {
                false
            };
            if hoistable {
                prog.push_str(&format!("(inst-hoistable {iid} {lid})\n"));
            }
        }

        let mut uses = Vec::new();
        inst.op.visit_uses(|v| uses.push(v.0));
        match uses.as_slice() {
            [] => prog.push_str(&format!("(inst-uses-0 {iid})\n")),
            [a] => prog.push_str(&format!("(inst-uses-1 {iid} {a})\n")),
            [a, b] => prog.push_str(&format!("(inst-uses-2 {iid} {a} {b})\n")),
            [a, b, c] => prog.push_str(&format!("(inst-uses-3 {iid} {a} {b} {c})\n")),
            [a, b, c, d] => prog.push_str(&format!("(inst-uses-4 {iid} {a} {b} {c} {d})\n")),
            _ => {}
        }
    }

    prog.push_str("(run 10)\n");

    let mut eg = EGraph::default();
    eg.parse_and_run_program(None, &prog)
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;

    let output = eg
        .print_function(
            "hoist",
            None,
            None,
            egglog::ast::Span::Panic,
            egglog::ast::PrintFunctionMode::Default,
        )
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;

    let mut hoist_target: Vec<Option<usize>> = vec![None; insts.len()];
    if let Some(egglog::CommandOutput::PrintFunction(_, termdag, rows, _)) = output {
        for (term_id, _) in rows {
            if let Term::App(_, children) = termdag.get(term_id)
                && children.len() == 2
            {
                let iid = term_i64(&termdag, children[0]) as usize;
                let target_rid = term_i64(&termdag, children[1]) as usize;
                if iid < hoist_target.len() {
                    // Pick the outermost target region (smallest rid in pre-order).
                    let replace = match hoist_target[iid] {
                        None => true,
                        Some(prev) => target_rid < prev,
                    };
                    if replace {
                        hoist_target[iid] = Some(target_rid);
                    }
                }
            }
        }
    }

    if hoist_target.iter().all(Option::is_none) {
        return Ok(());
    }

    // 4. Move hoisted Simple instructions out of loop regions into their target preheader
    // right before the Loop/Theta node containing them.
    let mut hoisted_by_rid: Vec<Vec<(usize, Inst)>> = vec![Vec::new(); next_rid];
    for (iid, target) in hoist_target.iter().enumerate() {
        if let Some(trid) = target {
            hoisted_by_rid[*trid].push((iid, insts[iid].inst.clone()));
        }
    }
    drop(insts);

    fn apply_hoists(
        region: &mut Region,
        rid: usize,
        next_rid: &mut usize,
        hoisted_by_rid: &[Vec<(usize, Inst)>],
        hoist_target: &[Option<usize>],
        cur_iid: &mut usize,
    ) {
        let mut new_nodes = Vec::with_capacity(region.nodes.len());
        let old_nodes = std::mem::take(&mut region.nodes);
        for node in old_nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    let iid = *cur_iid;
                    *cur_iid += 1;
                    if hoist_target[iid].is_none() {
                        new_nodes.push(RvsdgNode::Simple(inst));
                    }
                }
                RvsdgNode::Gamma {
                    cond,
                    mut then_region,
                    mut else_region,
                    outputs,
                } => {
                    let t_rid = *next_rid;
                    *next_rid += 1;
                    apply_hoists(
                        &mut then_region, t_rid, next_rid, hoisted_by_rid, hoist_target, cur_iid,
                    );
                    let e_rid = *next_rid;
                    *next_rid += 1;
                    apply_hoists(
                        &mut else_region, e_rid, next_rid, hoisted_by_rid, hoist_target, cur_iid,
                    );
                    new_nodes.push(RvsdgNode::Gamma {
                        cond,
                        then_region,
                        else_region,
                        outputs,
                    });
                }
                RvsdgNode::Loop {
                    params,
                    init_args,
                    mut cond_region,
                    mut body_region,
                    outputs,
                } => {
                    let c_rid = *next_rid;
                    *next_rid += 1;
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    let start_iid = *cur_iid;
                    apply_hoists(
                        &mut cond_region, c_rid, next_rid, hoisted_by_rid, hoist_target, cur_iid,
                    );
                    apply_hoists(
                        &mut body_region, b_rid, next_rid, hoisted_by_rid, hoist_target, cur_iid,
                    );
                    let end_iid = *cur_iid;
                    for &(hiid, ref hinst) in &hoisted_by_rid[rid] {
                        if hiid >= start_iid && hiid < end_iid {
                            new_nodes.push(RvsdgNode::Simple(hinst.clone()));
                        }
                    }
                    new_nodes.push(RvsdgNode::Loop {
                        params,
                        init_args,
                        cond_region,
                        body_region,
                        outputs,
                    });
                }
                RvsdgNode::Theta {
                    params,
                    init_args,
                    mut body_region,
                    outputs,
                } => {
                    let b_rid = *next_rid;
                    *next_rid += 1;
                    let start_iid = *cur_iid;
                    apply_hoists(
                        &mut body_region, b_rid, next_rid, hoisted_by_rid, hoist_target, cur_iid,
                    );
                    let end_iid = *cur_iid;
                    for &(hiid, ref hinst) in &hoisted_by_rid[rid] {
                        if hiid >= start_iid && hiid < end_iid {
                            new_nodes.push(RvsdgNode::Simple(hinst.clone()));
                        }
                    }
                    new_nodes.push(RvsdgNode::Theta {
                        params,
                        init_args,
                        body_region,
                        outputs,
                    });
                }
            }
        }
        region.nodes = new_nodes;
    }

    let mut apply_next_rid = 1usize;
    let mut cur_iid = 0usize;
    apply_hoists(
        &mut rvsdg.root,
        0,
        &mut apply_next_rid,
        &hoisted_by_rid,
        &hoist_target,
        &mut cur_iid,
    );
    Ok(())
}

static DCE_EGGLOG_PRELUDE: &str = r#"
(relation live-vreg (i64))
(relation inst-def (i64 i64))
(relation inst-use (i64 i64))
(relation inst-keep (i64))

(rule ((live-vreg d) (inst-def iid d)) ((inst-keep iid)))
(rule ((inst-keep iid) (inst-use iid u)) ((live-vreg u)))
"#;

fn dce_rvsdg_with_egglog(rvsdg: &mut RvsdgFunc) -> Result<()> {
    // 1. Resolve Copy chains across the RVSDG so unused Copy instructions become dead.
    let mut copy_map: Vec<VReg> = (0..rvsdg.next_vreg).map(VReg).collect();
    fn collect_copies(region: &Region, copy_map: &mut [VReg]) {
        for node in &region.nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    if let Op::Copy(src) = inst.op
                        && (inst.dst.0 as usize) < copy_map.len()
                    {
                        let mut root = src;
                        while (root.0 as usize) < copy_map.len() && copy_map[root.0 as usize] != root {
                            root = copy_map[root.0 as usize];
                        }
                        copy_map[inst.dst.0 as usize] = root;
                    }
                }
                RvsdgNode::Gamma {
                    then_region,
                    else_region,
                    ..
                } => {
                    collect_copies(then_region, copy_map);
                    collect_copies(else_region, copy_map);
                }
                RvsdgNode::Loop {
                    cond_region,
                    body_region,
                    ..
                } => {
                    collect_copies(cond_region, copy_map);
                    collect_copies(body_region, copy_map);
                }
                RvsdgNode::Theta { body_region, .. } => collect_copies(body_region, copy_map),
            }
        }
    }
    fn remap_region(region: &mut Region, copy_map: &[VReg]) {
        for node in &mut region.nodes {
            match node {
                RvsdgNode::Simple(inst) => inst.op.remap(copy_map),
                RvsdgNode::Gamma {
                    cond,
                    then_region,
                    else_region,
                    ..
                } => {
                    *cond = copy_map[cond.0 as usize];
                    remap_region(then_region, copy_map);
                    remap_region(else_region, copy_map);
                }
                RvsdgNode::Loop {
                    init_args,
                    cond_region,
                    body_region,
                    ..
                } => {
                    for v in init_args {
                        *v = copy_map[v.0 as usize];
                    }
                    remap_region(cond_region, copy_map);
                    remap_region(body_region, copy_map);
                }
                RvsdgNode::Theta {
                    init_args,
                    body_region,
                    ..
                } => {
                    for v in init_args {
                        *v = copy_map[v.0 as usize];
                    }
                    remap_region(body_region, copy_map);
                }
            }
        }
        match &mut region.term {
            RegionTerm::Return { ret, ret2 } => {
                if let Some(v) = ret {
                    *v = copy_map[v.0 as usize];
                }
                if let Some(v) = ret2 {
                    *v = copy_map[v.0 as usize];
                }
            }
            RegionTerm::Yield { outputs } => {
                for v in outputs {
                    *v = copy_map[v.0 as usize];
                }
            }
            RegionTerm::CondYield {
                cond,
                outputs,
                exit_outputs,
                ..
            } => {
                *cond = copy_map[cond.0 as usize];
                for v in outputs {
                    *v = copy_map[v.0 as usize];
                }
                for v in exit_outputs {
                    *v = copy_map[v.0 as usize];
                }
            }
        }
    }
    collect_copies(&rvsdg.root, &mut copy_map);
    remap_region(&mut rvsdg.root, &copy_map);

    // 2. Emit egglog DCE facts and saturate liveness.
    let mut prog = String::from(DCE_EGGLOG_PRELUDE);
    let mut num_insts = 0usize;

    fn emit_dce_region(region: &Region, prog: &mut String, cur_iid: &mut usize) {
        for node in &region.nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    let iid = *cur_iid;
                    *cur_iid += 1;
                    prog.push_str(&format!("(inst-def {iid} {})\n", inst.dst.0));
                    if let Some(d2) = inst.dst2 {
                        prog.push_str(&format!("(inst-def {iid} {})\n", d2.0));
                    }
                    inst.op.visit_uses(|u| {
                        prog.push_str(&format!("(inst-use {iid} {})\n", u.0));
                    });
                    if matches!(
                        inst.op,
                        Op::Store { .. } | Op::VStore { .. } | Op::Call { .. }
                    ) {
                        prog.push_str(&format!("(inst-keep {iid})\n"));
                    }
                }
                RvsdgNode::Gamma {
                    cond,
                    then_region,
                    else_region,
                    ..
                } => {
                    prog.push_str(&format!("(live-vreg {})\n", cond.0));
                    emit_dce_region(then_region, prog, cur_iid);
                    emit_dce_region(else_region, prog, cur_iid);
                }
                RvsdgNode::Loop {
                    init_args,
                    cond_region,
                    body_region,
                    ..
                } => {
                    for &v in init_args {
                        prog.push_str(&format!("(live-vreg {})\n", v.0));
                    }
                    emit_dce_region(cond_region, prog, cur_iid);
                    emit_dce_region(body_region, prog, cur_iid);
                }
                RvsdgNode::Theta {
                    init_args,
                    body_region,
                    ..
                } => {
                    for &v in init_args {
                        prog.push_str(&format!("(live-vreg {})\n", v.0));
                    }
                    emit_dce_region(body_region, prog, cur_iid);
                }
            }
        }
        match &region.term {
            RegionTerm::Return { ret, ret2 } => {
                if let Some(v) = *ret {
                    prog.push_str(&format!("(live-vreg {})\n", v.0));
                }
                if let Some(v) = *ret2 {
                    prog.push_str(&format!("(live-vreg {})\n", v.0));
                }
            }
            RegionTerm::Yield { outputs } => {
                for &v in outputs {
                    prog.push_str(&format!("(live-vreg {})\n", v.0));
                }
            }
            RegionTerm::CondYield {
                cond,
                outputs,
                exit_outputs,
                ..
            } => {
                prog.push_str(&format!("(live-vreg {})\n", cond.0));
                for &v in outputs {
                    prog.push_str(&format!("(live-vreg {})\n", v.0));
                }
                for &v in exit_outputs {
                    prog.push_str(&format!("(live-vreg {})\n", v.0));
                }
            }
        }
    }

    emit_dce_region(&rvsdg.root, &mut prog, &mut num_insts);
    if num_insts == 0 {
        return Ok(());
    }

    prog.push_str("(run-schedule (saturate (run)))\n");
    let mut eg = EGraph::default();
    eg.parse_and_run_program(None, &prog)
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;

    let output = eg
        .print_function(
            "inst-keep",
            None,
            None,
            egglog::ast::Span::Panic,
            egglog::ast::PrintFunctionMode::Default,
        )
        .map_err(|e| CodegenError::Egglog(format!("{e}")))?;

    let mut keep = vec![false; num_insts];
    if let Some(egglog::CommandOutput::PrintFunction(_, termdag, rows, _)) = output {
        for (term_id, _) in rows {
            if let Term::App(_, children) = termdag.get(term_id)
                && children.len() == 1
            {
                let iid = term_i64(&termdag, children[0]) as usize;
                if iid < keep.len() {
                    keep[iid] = true;
                }
            }
        }
    }

    fn prune_region(region: &mut Region, keep: &[bool], cur_iid: &mut usize) {
        let old_nodes = std::mem::take(&mut region.nodes);
        let mut new_nodes = Vec::with_capacity(old_nodes.len());
        for node in old_nodes {
            match node {
                RvsdgNode::Simple(inst) => {
                    let iid = *cur_iid;
                    *cur_iid += 1;
                    if keep[iid] {
                        new_nodes.push(RvsdgNode::Simple(inst));
                    }
                }
                RvsdgNode::Gamma {
                    cond,
                    mut then_region,
                    mut else_region,
                    outputs,
                } => {
                    prune_region(&mut then_region, keep, cur_iid);
                    prune_region(&mut else_region, keep, cur_iid);
                    new_nodes.push(RvsdgNode::Gamma {
                        cond,
                        then_region,
                        else_region,
                        outputs,
                    });
                }
                RvsdgNode::Loop {
                    params,
                    init_args,
                    mut cond_region,
                    mut body_region,
                    outputs,
                } => {
                    prune_region(&mut cond_region, keep, cur_iid);
                    prune_region(&mut body_region, keep, cur_iid);
                    new_nodes.push(RvsdgNode::Loop {
                        params,
                        init_args,
                        cond_region,
                        body_region,
                        outputs,
                    });
                }
                RvsdgNode::Theta {
                    params,
                    init_args,
                    mut body_region,
                    outputs,
                } => {
                    prune_region(&mut body_region, keep, cur_iid);
                    new_nodes.push(RvsdgNode::Theta {
                        params,
                        init_args,
                        body_region,
                        outputs,
                    });
                }
            }
        }
        region.nodes = new_nodes;
    }

    let mut prune_iid = 0usize;
    prune_region(&mut rvsdg.root, &keep, &mut prune_iid);
    Ok(())
}
