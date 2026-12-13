use super::{Case, LENGTH, Measurement, X, ct_rol, ct_rol32, ct_ror, ct_ror32};
use std::arch::global_asm;

macro_rules! inputs {
    ($label:expr, $ty:ty, $kernel:ident, $feature:literal, $($code:ident)+) => {{
        const W: u64 = <$ty>::BITS as u64;
        [
            case!(concat!($label, ".zero"), $($code)+, $kernel, (0, 0), (0, 1), $feature),
            case!(concat!($label, ".nonzero"), $($code)+, $kernel, (0, 1), (0, W - 1), $feature),
            case!(concat!($label, ".masked"), $($code)+, $kernel, (0, W), (0, W + 1), $feature),
            case!(concat!($label, ".data"), $($code)+, $kernel, (X, 0), (X, 1), $feature),
        ]
    }};
}

macro_rules! rotations {
    ($(($label:literal, $ty:ty, $rotate:ident, $legacy:ident, $cl:ident, $expanded:ident,
        $single:ident, $first:ident, $second:ident, $or:ident, $body:literal)),+ $(,)?) => {
        $(
            kernel!($expanded, "", $body);
            #[cfg(test)]
            kernel!($single, "", $body, 1);
        )+

        pub(super) const CASES: &[Case] = [
            $(
                inputs!(concat!("rotate.", $label, ".cl"), $ty, $legacy, "baseline", $cl),
                inputs!(concat!("rotate.", $label, ".bmi2"), $ty, $expanded, "bmi2",
                    Mov_rm32_r32 Neg_rm32 $first $second $or),
            )+
        ].as_flattened();

        #[test]
        fn single_rotations_match_rust() {
            if !super::has_rdtscp() || !is_x86_feature_detected!("bmi2") {
                return;
            }
            $(
                for x in [0, 1, X, u64::MAX] {
                    for count in (0..=255).chain([u32::MAX]) {
                        let result = unsafe { $single(x, count as u64).destination };
                        assert_eq!(result, (x as $ty).$rotate(count) as u64, "{}", $label);
                    }
                }
            )+
        }
    };
}

#[rustfmt::skip]
rotations!(
    ("rol32", u32, rotate_left, ct_rol32, Rol_rm32_CL, ct_rolx32, once_rolx32,
        VEX_Shlx_r32_rm32_r32, VEX_Shrx_r32_rm32_r32, Or_rm32_r32,
        "mov eax, esi; neg eax; shlx r9d, edi, esi; shrx edi, edi, eax; or edi, r9d"),
    ("ror32", u32, rotate_right, ct_ror32, Ror_rm32_CL, ct_rorx32, once_rorx32,
        VEX_Shrx_r32_rm32_r32, VEX_Shlx_r32_rm32_r32, Or_rm32_r32,
        "mov eax, esi; neg eax; shrx r9d, edi, esi; shlx edi, edi, eax; or edi, r9d"),
    ("rol64", u64, rotate_left, ct_rol, Rol_rm64_CL, ct_rolx64, once_rolx64,
        VEX_Shlx_r64_rm64_r64, VEX_Shrx_r64_rm64_r64, Or_rm64_r64,
        "mov eax, esi; neg eax; shlx r9, rdi, rsi; shrx rdi, rdi, rax; or rdi, r9"),
    ("ror64", u64, rotate_right, ct_ror, Ror_rm64_CL, ct_rorx64, once_rorx64,
        VEX_Shrx_r64_rm64_r64, VEX_Shlx_r64_rm64_r64, Or_rm64_r64,
        "mov eax, esi; neg eax; shrx r9, rdi, rsi; shlx rdi, rdi, rax; or rdi, r9"),
);
