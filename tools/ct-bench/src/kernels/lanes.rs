use super::{Case, LENGTH, Measurement};
use std::arch::global_asm;

const DATA: u64 = 0x8123_4567_7654_3210;

const fn alternating(a: u8, b: u8) -> u64 {
    u64::from_le_bytes([a, b, a, b, a, b, a, b])
}

const fn uniform(n: u8) -> u64 {
    alternating(n, n)
}

#[rustfmt::skip]
macro_rules! inputs {
    ($name:literal, $width:literal, $feature:literal, $kernel:ident, $code:ident) => {{
        const W: u8 = $width;
        [
            case!(concat!($name, ".zero"), $code, $kernel, (0, 0), (0, uniform(1)), $feature),
            case!(concat!($name, ".nonzero"), $code, $kernel, (0, uniform(1)), (0, uniform(W - 1)), $feature),
            case!(concat!($name, ".boundary"), $code, $kernel, (0, uniform(W - 1)), (0, uniform(W)), $feature),
            case!(concat!($name, ".beyond"), $code, $kernel, (0, uniform(W)), (0, uniform(W + 1)), $feature),
            case!(concat!($name, ".mixed_zero"), $code, $kernel, (0, uniform(1)), (0, alternating(0, 1)), $feature),
            case!(concat!($name, ".mixed_width"), $code, $kernel, (0, uniform(1)), (0, alternating(W, 1)), $feature),
            case!(concat!($name, ".data"), $code, $kernel, (DATA, 0), (DATA, uniform(1)), $feature),
            case!(concat!($name, ".mixed_data"), $code, $kernel, (DATA, alternating(0, W - 1)), (DATA, alternating(W, 255)), $feature),
        ]
    }};
}

macro_rules! setup {
    ($reg:literal, $expand:literal) => {
        concat!(
            "vmovq xmm0, rdi; vpbroadcastq ",
            $reg,
            "0, xmm0; ",
            "vmovq xmm1, rsi; vpunpcklqdq xmm1, xmm1, xmm1; ",
            $expand,
            " ",
            $reg,
            "1, xmm1"
        )
    };
}

macro_rules! body {
    ($op:literal, $reg:literal) => {
        concat!($op, " ", $reg, "0, ", $reg, "0, ", $reg, "1")
    };
}

macro_rules! lanes {
    ($(($name:literal, $feature:literal, $kernel:ident, $code:ident, $op:literal,
        $reg:literal, $size:literal, $width:literal, $expand:literal, $store:literal)),+ $(,)?) => {
        $(
            kernel!($kernel, setup!($reg, $expand), body!($op, $reg));
        )+

        pub(super) const CASES: &[Case] = [
            $(inputs!($name, $width, $feature, $kernel, $code),)+
        ].as_flattened();

        #[test]
        fn every_lane_matches_rust() {
            $(
                if CASES.iter().find(|c| c.name.starts_with($name)).unwrap().supported() {
                    for counts in [
                        0, uniform(1), uniform($width-1), uniform($width), uniform($width+1),
                        alternating(0,1), alternating($width,1), alternating($width,255),
                        u64::MAX, 0xff41_403f_2120_1f00,
                    ] {
                        let mut output = [0u8; $size / 8];
                        unsafe {
                            std::arch::asm!(
                                setup!($reg, $expand),
                                body!($op, $reg),
                                concat!($store, " [rdx], ", $reg, "0"),
                                in("rdi") DATA, in("rsi") counts, in("rdx") output.as_mut_ptr(),
                                out("xmm0") _, out("xmm1") _, options(nostack)
                            );
                        }
                        check_lanes($op, counts, &output);
                    }
                }
            )+
        }
    };
}

#[rustfmt::skip]
lanes!(
    ("vshift.vpsllvq.128", "avx2", ct_vpsllvq128, VEX_Vpsllvq_xmm_xmm_xmmm128, "vpsllvq", "xmm", 128, 64, "vpmovzxbq", "vmovdqu"),
    ("vshift.vpsllvq.256", "avx2", ct_vpsllvq256, VEX_Vpsllvq_ymm_ymm_ymmm256, "vpsllvq", "ymm", 256, 64, "vpmovzxbq", "vmovdqu"),
    ("vshift.vpsllvq.512", "avx512f", ct_vpsllvq512, EVEX_Vpsllvq_zmm_k1z_zmm_zmmm512b64, "vpsllvq", "zmm", 512, 64, "vpmovzxbq", "vmovdqu64"),
    ("vshift.vpsrlvq.128", "avx2", ct_vpsrlvq128, VEX_Vpsrlvq_xmm_xmm_xmmm128, "vpsrlvq", "xmm", 128, 64, "vpmovzxbq", "vmovdqu"),
    ("vshift.vpsrlvq.256", "avx2", ct_vpsrlvq256, VEX_Vpsrlvq_ymm_ymm_ymmm256, "vpsrlvq", "ymm", 256, 64, "vpmovzxbq", "vmovdqu"),
    ("vshift.vpsrlvq.512", "avx512f", ct_vpsrlvq512, EVEX_Vpsrlvq_zmm_k1z_zmm_zmmm512b64, "vpsrlvq", "zmm", 512, 64, "vpmovzxbq", "vmovdqu64"),
    ("vshift.vpsravd.128", "avx2", ct_vpsravd128, VEX_Vpsravd_xmm_xmm_xmmm128, "vpsravd", "xmm", 128, 32, "vpmovzxbd", "vmovdqu"),
    ("vshift.vpsravd.256", "avx2", ct_vpsravd256, VEX_Vpsravd_ymm_ymm_ymmm256, "vpsravd", "ymm", 256, 32, "vpmovzxbd", "vmovdqu"),
    ("vshift.vpsravd.512", "avx512f", ct_vpsravd512, EVEX_Vpsravd_zmm_k1z_zmm_zmmm512b32, "vpsravd", "zmm", 512, 32, "vpmovzxbd", "vmovdqu64"),
    ("vrot.vprolvq.128", "avx2-avx512vl", ct_vprolvq128, EVEX_Vprolvq_xmm_k1z_xmm_xmmm128b64, "vprolvq", "xmm", 128, 64, "vpmovzxbq", "vmovdqu"),
    ("vrot.vprolvq.256", "avx2-avx512vl", ct_vprolvq256, EVEX_Vprolvq_ymm_k1z_ymm_ymmm256b64, "vprolvq", "ymm", 256, 64, "vpmovzxbq", "vmovdqu"),
    ("vrot.vprolvq.512", "avx512f", ct_vprolvq512, EVEX_Vprolvq_zmm_k1z_zmm_zmmm512b64, "vprolvq", "zmm", 512, 64, "vpmovzxbq", "vmovdqu64"),
    ("vrot.vprorvq.128", "avx2-avx512vl", ct_vprorvq128, EVEX_Vprorvq_xmm_k1z_xmm_xmmm128b64, "vprorvq", "xmm", 128, 64, "vpmovzxbq", "vmovdqu"),
    ("vrot.vprorvq.256", "avx2-avx512vl", ct_vprorvq256, EVEX_Vprorvq_ymm_k1z_ymm_ymmm256b64, "vprorvq", "ymm", 256, 64, "vpmovzxbq", "vmovdqu"),
    ("vrot.vprorvq.512", "avx512f", ct_vprorvq512, EVEX_Vprorvq_zmm_k1z_zmm_zmmm512b64, "vprorvq", "zmm", 512, 64, "vpmovzxbq", "vmovdqu64"),
);

#[cfg(test)]
fn check_lanes(op: &str, counts: u64, output: &[u8]) {
    let width = if op == "vpsravd" { 4 } else { 8 };
    for (i, lane) in output.chunks_exact(width).enumerate() {
        let n = counts.to_le_bytes()[i % 8] as u32;
        let expected = match op {
            "vpsllvq" => DATA.checked_shl(n).unwrap_or(0),
            "vpsrlvq" => DATA.checked_shr(n).unwrap_or(0),
            "vpsravd" => {
                let value = (DATA >> (32 * (i % 2))) as i32;
                (value >> n.min(31)) as u64
            }
            "vprolvq" => DATA.rotate_left(n),
            "vprorvq" => DATA.rotate_right(n),
            _ => unreachable!(),
        };
        assert_eq!(
            lane,
            &expected.to_le_bytes()[..width],
            "{op} lane {i} count {n}"
        );
    }
}

macro_rules! scalar_rotates {
    ($(($name:literal, $kernel:ident, $single:ident, $op:literal, $code:ident, $rotate:ident)),+ $(,)?) => {
        $(
            kernel!($kernel, "", concat!("vmovq xmm0, rdi; vmovq xmm1, rsi; ", $op, " xmm0, xmm0, xmm1; vmovq rdi, xmm0"));
            #[cfg(test)]
            kernel!($single, "", concat!("vmovq xmm0, rdi; vmovq xmm1, rsi; ", $op, " xmm0, xmm0, xmm1; vmovq rdi, xmm0"), 1);
        )+
        pub(super) const SCALAR: &[Case] = &[
            $(
                case!(concat!($name, ".zero"), VEX_Vmovq_xmm_rm64 VEX_Vmovq_xmm_rm64 $code VEX_Vmovq_rm64_xmm, $kernel, (0,0), (0,1), "avx512vl"),
                case!(concat!($name, ".nonzero"), VEX_Vmovq_xmm_rm64 VEX_Vmovq_xmm_rm64 $code VEX_Vmovq_rm64_xmm, $kernel, (0,1), (0,63), "avx512vl"),
                case!(concat!($name, ".masked"), VEX_Vmovq_xmm_rm64 VEX_Vmovq_xmm_rm64 $code VEX_Vmovq_rm64_xmm, $kernel, (0,64), (0,65), "avx512vl"),
                case!(concat!($name, ".data"), VEX_Vmovq_xmm_rm64 VEX_Vmovq_xmm_rm64 $code VEX_Vmovq_rm64_xmm, $kernel, (super::X,0), (super::X,1), "avx512vl"),
            )+
        ];
        #[test]
        fn scalar_rotates_match_rust() {
            if !super::has_rdtscp() || !SCALAR[0].supported() {
                return;
            }
            $(
                for n in (0..=255).chain([u64::MAX]) {
                    let actual = unsafe { $single(super::X, n).destination };
                    assert_eq!(actual, super::X.$rotate(n as u32), "{}", $name);
                }
            )+
        }
    };
}

#[rustfmt::skip]
scalar_rotates!(
    ("vrot.vprolvq.scalar", ct_vprolvq_scalar, once_vprolvq, "vprolvq", EVEX_Vprolvq_xmm_k1z_xmm_xmmm128b64, rotate_left),
    ("vrot.vprorvq.scalar", ct_vprorvq_scalar, once_vprorvq, "vprorvq", EVEX_Vprorvq_xmm_k1z_xmm_xmmm128b64, rotate_right),
);
