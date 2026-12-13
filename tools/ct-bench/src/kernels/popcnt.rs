use super::{Case, LENGTH, MAX, Measurement};
use std::arch::global_asm;

kernel!(ct_popcnt32, "", "popcnt edi, esi");
kernel!(ct_popcnt64, "", "popcnt rdi, rsi");
kernel!(ct_popcnt32_self, "", "popcnt edi, edi");
kernel!(ct_popcnt64_self, "", "popcnt rdi, rdi");

#[rustfmt::skip]
pub(super) const CASES: &[Case] = &[
    case!("popcnt.32.zero", Popcnt_r32_rm32, ct_popcnt32, (0, 0), (0, 1), "popcnt"),
    case!("popcnt.32.full", Popcnt_r32_rm32, ct_popcnt32, (0, 0), (0, 0xffff_ffff), "popcnt"),
    case!("popcnt.32.density", Popcnt_r32_rm32, ct_popcnt32, (0, 1), (0, 0xffff_fffe), "popcnt"),
    case!("popcnt.32.position", Popcnt_r32_rm32, ct_popcnt32, (0, 1), (0, 1 << 31), "popcnt"),
    case!("popcnt.32.layout", Popcnt_r32_rm32, ct_popcnt32, (0, 0xffff), (0, 0x5555_5555), "popcnt"),
    case!("popcnt.32.self", Popcnt_r32_rm32, ct_popcnt32_self, (0, 0), (1, 0), "popcnt"),
    case!("popcnt.64.zero", Popcnt_r64_rm64, ct_popcnt64, (0, 0), (0, 1), "popcnt"),
    case!("popcnt.64.full", Popcnt_r64_rm64, ct_popcnt64, (0, 0), (0, MAX), "popcnt"),
    case!("popcnt.64.density", Popcnt_r64_rm64, ct_popcnt64, (0, 1), (0, MAX - 1), "popcnt"),
    case!("popcnt.64.position", Popcnt_r64_rm64, ct_popcnt64, (0, 1), (0, 1 << 63), "popcnt"),
    case!("popcnt.64.layout", Popcnt_r64_rm64, ct_popcnt64, (0, 0xffff_ffff), (0, 0x5555_5555_5555_5555), "popcnt"),
    case!("popcnt.64.self", Popcnt_r64_rm64, ct_popcnt64_self, (0, 0), (1, 0), "popcnt"),
];

#[test]
fn counts_match_rust() {
    if !super::has_rdtscp() {
        return;
    }
    for case in CASES.iter().filter(|c| c.supported()) {
        for (dst, src) in [case.a, case.b] {
            let input = if case.name.ends_with(".self") {
                dst
            } else {
                src
            };
            let result = unsafe { (case.kernel)(dst, src).destination };
            assert_eq!(result, u64::from(input.count_ones()), "{}", case.name);
        }
    }
}
