use super::{Case, LENGTH, MAX, Measurement};
use std::arch::global_asm;

macro_rules! scans {
    ($(($label:literal, $bits:literal, $feature:literal, $code:ident, $reuse:ident, $reset:ident, $body:literal)),+ $(,)?) => {
        $(
            kernel!($reuse, "", $body);
            kernel!($reset, "mov r9, rdi", concat!("mov rdi, r9; ", $body));
        )+

        pub(super) const CASES: &[Case] = &[
            $(
                case!(concat!("scan.", $label, ".reuse.zero"), $code, $reuse, (0,0), (0,1), $feature),
                case!(concat!("scan.", $label, ".reuse.position"), $code, $reuse, (0,1), (0,1 << ($bits-1)), $feature),
                case!(concat!("scan.", $label, ".reset.zero"), Mov_rm64_r64 $code, $reset, (0,0), (0,1), $feature),
                case!(concat!("scan.", $label, ".reset.position"), Mov_rm64_r64 $code, $reset, (0,1), (0,1 << ($bits-1)), $feature),
                case!(concat!("scan.", $label, ".reset.dest0"), Mov_rm64_r64 $code, $reset, (0,0), (MAX,0), $feature),
                case!(concat!("scan.", $label, ".reset.dest1"), Mov_rm64_r64 $code, $reset, (0,1), (MAX,1), $feature),
            )+
        ];
    };
}

#[rustfmt::skip]
scans!(
    ("bsf32", 32, "baseline", Bsf_r32_rm32, ct_bsf32, ct_reset_bsf32, "bsf edi, esi"),
    ("bsf64", 64, "baseline", Bsf_r64_rm64, ct_bsf64, ct_reset_bsf64, "bsf rdi, rsi"),
    ("bsr32", 32, "baseline", Bsr_r32_rm32, ct_bsr32, ct_reset_bsr32, "bsr edi, esi"),
    ("bsr64", 64, "baseline", Bsr_r64_rm64, ct_bsr64, ct_reset_bsr64, "bsr rdi, rsi"),
    ("tzcnt32", 32, "bmi1", Tzcnt_r32_rm32, ct_tzcnt32, ct_reset_tzcnt32, "tzcnt edi, esi"),
    ("tzcnt64", 64, "bmi1", Tzcnt_r64_rm64, ct_tzcnt64, ct_reset_tzcnt64, "tzcnt rdi, rsi"),
    ("lzcnt32", 32, "lzcnt", Lzcnt_r32_rm32, ct_lzcnt32, ct_reset_lzcnt32, "lzcnt edi, esi"),
    ("lzcnt64", 64, "lzcnt", Lzcnt_r64_rm64, ct_lzcnt64, ct_reset_lzcnt64, "lzcnt rdi, rsi"),
);

#[test]
fn scans_keep_source_fixed() {
    if !super::has_rdtscp() {
        return;
    }
    for case in CASES.iter().filter(|c| c.supported()) {
        let code = case.code.split_whitespace().last().unwrap();
        let bits = if code.contains("32") { 32 } else { 64 };
        for (dst, src) in [case.a, case.b] {
            let result = unsafe { (case.kernel)(dst, src).destination };
            let expected = match code.split_once('_').unwrap().0 {
                "Bsf" | "Bsr" if src == 0 => continue,
                "Bsf" | "Tzcnt" => src.trailing_zeros().min(bits),
                "Bsr" => 63 - src.leading_zeros(),
                "Lzcnt" => src.leading_zeros() - (64 - bits),
                _ => unreachable!(),
            };
            assert_eq!(result, u64::from(expected), "{}", case.name);
        }
    }
}
