use super::{Case, LENGTH, Measurement};
use std::arch::global_asm;

const fn field(start: u64, len: u64) -> u64 {
    (len << 8) | start
}

#[rustfmt::skip]
macro_rules! extract {
    ($name:literal, $kernel:ident, $code:ident, $width:literal) => {{
        const W: u64 = $width;
        const FULL: u64 = u64::MAX >> (64 - W);
        [
            case!(concat!($name, ".data"), $code, $kernel, (0, field(0, W)), (FULL, field(0, W)), "bmi1"),
            case!(concat!($name, ".empty"), $code, $kernel, (0, field(0, 0)), (0, field(0, 1)), "bmi1"),
            case!(concat!($name, ".length"), $code, $kernel, (0, field(0, 1)), (0, field(0, W)), "bmi1"),
            case!(concat!($name, ".long"), $code, $kernel, (FULL, field(0, W)), (FULL, field(0, 255)), "bmi1"),
            case!(concat!($name, ".position"), $code, $kernel, (FULL, field(0, 1)), (FULL, field(W - 1, 1)), "bmi1"),
            case!(concat!($name, ".cross"), $code, $kernel, (FULL, field(W - 1, 1)), (FULL, field(W - 1, 2)), "bmi1"),
            case!(concat!($name, ".outside"), $code, $kernel, (0, field(W - 1, 1)), (0, field(W, 1)), "bmi1"),
            case!(concat!($name, ".start"), $code, $kernel, (FULL, field(W, 1)), (FULL, field(255, 1)), "bmi1"),
        ]
    }};
}

#[rustfmt::skip]
macro_rules! low_bit {
    ($name:literal, $kernel:ident, $code:ident, $width:literal) => {{
        const FULL: u64 = u64::MAX >> (64 - $width);
        [
            case!(concat!($name, ".zero"), $code, $kernel, (0, 0), (1, 0), "bmi1"),
            case!(concat!($name, ".position"), $code, $kernel, (1, 0), (1 << ($width - 1), 0), "bmi1"),
            case!(concat!($name, ".density"), $code, $kernel, (1, 0), (FULL, 0), "bmi1"),
        ]
    }};
}

kernel!(ct_bextr32, "mov r9, rdi", "bextr edi, r9d, esi");
kernel!(ct_bextr64, "mov r9, rdi", "bextr rdi, r9, rsi");
kernel!(ct_blsi32, "mov r9, rdi", "blsi edi, r9d");
kernel!(ct_blsi64, "mov r9, rdi", "blsi rdi, r9");
kernel!(ct_blsmsk32, "mov r9, rdi", "blsmsk edi, r9d");
kernel!(ct_blsmsk64, "mov r9, rdi", "blsmsk rdi, r9");
kernel!(ct_blsr32, "mov r9, rdi", "blsr edi, r9d");
kernel!(ct_blsr64, "mov r9, rdi", "blsr rdi, r9");

pub(super) const EXTRACT: &[Case] = [
    extract!("bmi1.bextr32", ct_bextr32, VEX_Bextr_r32_rm32_r32, 32),
    extract!("bmi1.bextr64", ct_bextr64, VEX_Bextr_r64_rm64_r64, 64),
]
.as_flattened();

pub(super) const LOW_BIT: &[Case] = [
    low_bit!("bmi1.blsi32", ct_blsi32, VEX_Blsi_r32_rm32, 32),
    low_bit!("bmi1.blsi64", ct_blsi64, VEX_Blsi_r64_rm64, 64),
    low_bit!("bmi1.blsmsk32", ct_blsmsk32, VEX_Blsmsk_r32_rm32, 32),
    low_bit!("bmi1.blsmsk64", ct_blsmsk64, VEX_Blsmsk_r64_rm64, 64),
    low_bit!("bmi1.blsr32", ct_blsr32, VEX_Blsr_r32_rm32, 32),
    low_bit!("bmi1.blsr64", ct_blsr64, VEX_Blsr_r64_rm64, 64),
]
.as_flattened();

#[test]
fn fixed_sources_match_rust() {
    if !super::has_rdtscp() || !is_x86_feature_detected!("bmi1") {
        return;
    }
    for case in EXTRACT.iter().chain(LOW_BIT) {
        let mask = if case.code.contains("32") {
            u32::MAX as u64
        } else {
            u64::MAX
        };
        for (x, control) in [case.a, case.b, (0xd391_2b6f, field(5, 12))] {
            let result = match case.code.split('_').nth(1).unwrap() {
                "Bextr" => {
                    let start = control & 255;
                    let len = control >> 8;
                    let bits = 1u64.checked_shl(len as u32).unwrap_or(0).wrapping_sub(1);
                    (x & mask).checked_shr(start as u32).unwrap_or(0) & bits
                }
                "Blsi" => x & x.wrapping_neg(),
                "Blsmsk" => x ^ x.wrapping_sub(1),
                "Blsr" => x & x.wrapping_sub(1),
                _ => unreachable!(),
            };
            assert_eq!(
                unsafe { (case.kernel)(x, control).destination },
                result & mask,
                "{}",
                case.name
            );
        }
    }
}
