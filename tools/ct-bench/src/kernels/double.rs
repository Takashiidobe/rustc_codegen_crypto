use super::{Case, LENGTH, Measurement, X};
use std::arch::global_asm;

macro_rules! double_shifts {
    ($(($label:literal, $ty:ty, $cl:ident, $imm:ident, $carry:ident, $clear:ident, $overwrite:ident, $cl_code:ident, $imm_code:ident, $op:literal)),+ $(,)?) => {
        $(
            kernel!($cl, "mov r9, rdi; mov rcx, rsi", concat!($op, "cl"));
            kernel!($imm, "mov r9, rdi; mov rcx, rsi", concat!($op, "1"));
            kernel!($clear, "mov r9, rdi; mov rcx, rsi; clc", concat!($op, "cl; setb r10b"));
            kernel!($overwrite, "mov r9, rdi; mov rcx, rsi; clc", concat!($op, "cl; test rdi, rdi; setb r10b"));
            kernel!($carry, "mov r9, rdi; mov rcx, rsi; stc", concat!($op, "cl; setb r10b"));
        )+

        pub(super) const CASES: &[Case] = &[
            $(
                case!(concat!("double.", $label, ".zero"), $cl_code, $cl, (0,0), (0,1), "baseline"),
                case!(concat!("double.", $label, ".nonzero"), $cl_code, $cl, (0,1), (0,<$ty>::BITS as u64-1), "baseline"),
                case!(concat!("double.", $label, ".masked"), $cl_code, $cl, (0,<$ty>::BITS as u64), (0,<$ty>::BITS as u64+1), "baseline"),
                case!(concat!("double.", $label, ".data"), $cl_code, $cl, (X,0), (X,1), "baseline"),
                case!(concat!("double.", $label, ".carry"), $cl_code Setb_rm8, $carry, (0,0), (0,1), "baseline"),
                case!(concat!("double.", $label, ".clear"), $cl_code Setb_rm8, $clear, (0,0), (0,1), "baseline"),
                case!(concat!("double.", $label, ".overwrite"), $cl_code Test_rm64_r64 Setb_rm8, $overwrite, (0,0), (0,1), "baseline"),
                case!(concat!("double.", $label, ".carry_nonzero"), $cl_code Setb_rm8, $carry, (0,1), (0,<$ty>::BITS as u64-1), "baseline"),
                case!(concat!("double.", $label, ".fixed"), $imm_code, $imm, (0,0), (0,1), "baseline"),
                case!(concat!("double.", $label, ".density"), $imm_code, $imm, (0,1), (<$ty>::MAX as u64,1), "baseline"),
            )+
        ];
    };
}

#[rustfmt::skip]
double_shifts!(
    ("shld32", u32, ct_shld32, ct_shld32_imm, ct_shld32_cf,
        ct_shld32_clear, ct_shld32_overwrite, Shld_rm32_r32_CL, Shld_rm32_r32_imm8, "shld edi, r9d, "),
    ("shld64", u64, ct_shld64, ct_shld64_imm, ct_shld64_cf,
        ct_shld64_clear, ct_shld64_overwrite, Shld_rm64_r64_CL, Shld_rm64_r64_imm8, "shld rdi, r9, "),
    ("shrd32", u32, ct_shrd32, ct_shrd32_imm, ct_shrd32_cf,
        ct_shrd32_clear, ct_shrd32_overwrite, Shrd_rm32_r32_CL, Shrd_rm32_r32_imm8, "shrd edi, r9d, "),
    ("shrd64", u64, ct_shrd64, ct_shrd64_imm, ct_shrd64_cf,
        ct_shrd64_clear, ct_shrd64_overwrite, Shrd_rm64_r64_CL, Shrd_rm64_r64_imm8, "shrd rdi, r9, "),
);

#[test]
fn double_shifts_match_concatenated_limbs() {
    if !super::has_rdtscp() {
        return;
    }
    for case in CASES {
        let bits = if case.code.contains("32") { 32 } else { 64 };
        let mask = (1u128 << bits) - 1;
        for count in [0, 1, bits - 1, bits, bits + 1] {
            let n = if case.code.contains("imm8") {
                1
            } else {
                count % bits
            };
            let src = X as u128 & mask;
            let mut dst = src;
            for _ in 0..LENGTH {
                dst = if case.code.starts_with("Shld") {
                    (((dst << bits) | src) << n >> bits) & mask
                } else {
                    (((src << bits) | dst) >> n) & mask
                };
            }
            let result = unsafe { (case.kernel)(X, count).destination };
            assert_eq!(result, dst as u64, "{} count {count}", case.name);
        }
    }
}
