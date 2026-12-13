use super::{Case, LENGTH, MAX, Measurement, X, Y};
use std::arch::global_asm;

const RAMP: u64 = 0x0706_0504_0302_0100;

macro_rules! comparisons {
    (($name:literal, $feature:literal, $kernel:ident, $code:ident), $(($a:expr, $b:expr, $suffix:literal)),+ $(,)?) => {
        [$(case!(concat!("wide.", $name, ".", $suffix), $code, $kernel, $a, $b, $feature),)+]
    };
}

#[rustfmt::skip]
macro_rules! inputs {
    (perm, $meta:tt, $last:expr) => {
        comparisons!($meta,
            ((0, 0), (0, $last), "fixed_data"),
            ((X, 0), (X, $last), "broadcast"),
            ((X, RAMP), (X, RAMP ^ $last), "reverse"),
            ((X, 0), (X, Y), "mixed"),
            ((X, RAMP), (X, RAMP | !$last), "ignored"),
            ((X, RAMP), (X, 0), "repeat"),
        )
    };
    (mask, $meta:tt, $full:expr) => {{
        const FULL: u64 = $full;
        const HALF: u64 = FULL >> (FULL.count_ones() / 2);
        comparisons!($meta,
            ((X, 0), (X, FULL), "empty_full"),
            ((X, 0), (X, 1), "empty_one"),
            ((X, 1), (X, HALF), "one_half"),
            ((X, HALF), (X, FULL), "half_full"),
            ((X, FULL - 1), (X, FULL), "dense"),
            ((X, HALF), (X, FULL & 0x5555_5555_5555_5555), "layout"),
        )
    }};
    (mul, $meta:tt, $bits:expr) => {
        comparisons!($meta,
            ((X, 0), (X, Y), "zero"),
            ((X, 1), (X, $bits), "density"),
            ((X, 1), (X, 1 | (1 << ($bits.count_ones() - 1))), "sparse"),
            ((0, Y), (X, Y), "lhs"),
            ((1, 1), ($bits, $bits), "both"),
            ((X, Y), (X, Y ^ (MAX << ($bits.count_ones() - 1))), "top"),
        )
    };
}

macro_rules! setup {
    (bytes) => { "vpbroadcastq zmm0, rdi; vpbroadcastq zmm1, rsi" };
    (dwords) => { "vmovq xmm0, rdi; vpunpcklqdq xmm0, xmm0, xmm0; vpmovzxbd zmm0, xmm0; vmovq xmm1, rsi; vpunpcklqdq xmm1, xmm1, xmm1; vpmovzxbd zmm1, xmm1" };
    (qwords) => { "vmovq xmm0, rdi; vpmovzxbq zmm0, xmm0; vmovq xmm1, rsi; vpmovzxbq zmm1, xmm1" };
    (mask64) => { "vpbroadcastq zmm0, rdi; kmovq k1, rsi" };
    (mask16) => { "vpbroadcastq zmm0, rdi; kmovw k1, esi" };
    (mask8) => { "vmovq xmm0, rdi; vpmovzxbq zmm0, xmm0; kmovw k1, esi" };
    (ymm) => { "vmovq xmm0, rdi; vpbroadcastq ymm0, xmm0; vmovq xmm1, rsi; vpbroadcastq ymm1, xmm1" };
    (ifma) => { "vpxord zmm0, zmm0, zmm0; vpbroadcastq zmm1, rdi; vpbroadcastq zmm2, rsi" };
}

#[cfg(test)]
macro_rules! store {
    (ymm) => {
        "vmovdqu [rdx], ymm0"
    };
    ($other:ident) => {
        "vmovdqu64 [rdx], zmm0"
    };
}

macro_rules! wide {
    ($(($name:literal, $feature:literal, $kernel:ident, $code:ident, $setup:tt, $body:expr,
        $kind:ident, $arg:expr)),+ $(,)?) => {
        $(kernel!($kernel, setup!($setup), $body);)+

        pub(super) const CASES: &[Case] = [
            $(
                inputs!($kind, ($name, $feature, $kernel, $code), $arg),
            )+
        ].as_flattened();

        #[test]
        fn every_lane_matches_rust() {
            $(
                for case in CASES.iter().filter(|c| c.symbol == stringify!($kernel) && c.supported()) {
                    for (a,b) in [case.a, case.b] {
                        let mut output = [0u8; 64];
                        unsafe {
                            std::arch::asm!(
                                setup!($setup), $body,
                                store!($setup),
                                in("rdi") a, in("rsi") b, in("rdx") output.as_mut_ptr(),
                                out("xmm0") _, out("xmm1") _, out("xmm2") _, out("k1") _,
                                options(nostack)
                            );
                        }
                        check(case.name, a, b, output);
                    }
                }
            )+
        }
    };
}

const LIMB: u64 = (1 << 52) - 1;

#[rustfmt::skip]
wide!(
    ("vpermb", "avx512vbmi", ct_vpermb, EVEX_Vpermb_zmm_k1z_zmm_zmmm512, bytes, "vpermb zmm0, zmm1, zmm0", perm, pack(63)),
    ("vpermd", "avx512f", ct_vpermd, EVEX_Vpermd_zmm_k1z_zmm_zmmm512b32, dwords, "vpermd zmm0, zmm1, zmm0", perm, pack(15)),
    ("vpermq", "avx512f", ct_vpermq, EVEX_Vpermq_zmm_k1z_zmm_zmmm512b64, qwords, "vpermq zmm0, zmm1, zmm0", perm, pack(7)),
    ("vpcompressb.merge", "avx512vbmi2-bw", ct_vpcompressb_merge, EVEX_Vpcompressb_zmmm512_k1z_zmm, mask64, "vpcompressb zmm0 {{k1}}, zmm0", mask, MAX),
    ("vpcompressb.zero", "avx512vbmi2-bw", ct_vpcompressb_zero, EVEX_Vpcompressb_zmmm512_k1z_zmm, mask64, "vpcompressb zmm0 {{k1}}{{z}}, zmm0", mask, MAX),
    ("vpcompressw.merge", "avx512vbmi2-bw", ct_vpcompressw_merge, EVEX_Vpcompressw_zmmm512_k1z_zmm, mask64, "vpcompressw zmm0 {{k1}}, zmm0", mask, u32::MAX as u64),
    ("vpcompressw.zero", "avx512vbmi2-bw", ct_vpcompressw_zero, EVEX_Vpcompressw_zmmm512_k1z_zmm, mask64, "vpcompressw zmm0 {{k1}}{{z}}, zmm0", mask, u32::MAX as u64),
    ("vpcompressd.merge", "avx512f", ct_vpcompressd_merge, EVEX_Vpcompressd_zmmm512_k1z_zmm, mask16, "vpcompressd zmm0 {{k1}}, zmm0", mask, u16::MAX as u64),
    ("vpcompressd.zero", "avx512f", ct_vpcompressd_zero, EVEX_Vpcompressd_zmmm512_k1z_zmm, mask16, "vpcompressd zmm0 {{k1}}{{z}}, zmm0", mask, u16::MAX as u64),
    ("vpcompressq.merge", "avx512f", ct_vpcompressq_merge, EVEX_Vpcompressq_zmmm512_k1z_zmm, mask8, "vpcompressq zmm0 {{k1}}, zmm0", mask, u8::MAX as u64),
    ("vpcompressq.zero", "avx512f", ct_vpcompressq_zero, EVEX_Vpcompressq_zmmm512_k1z_zmm, mask8, "vpcompressq zmm0 {{k1}}{{z}}, zmm0", mask, u8::MAX as u64),
    ("vpexpandb.merge", "avx512vbmi2-bw", ct_vpexpandb_merge, EVEX_Vpexpandb_zmm_k1z_zmmm512, mask64, "vpexpandb zmm0 {{k1}}, zmm0", mask, MAX),
    ("vpexpandb.zero", "avx512vbmi2-bw", ct_vpexpandb_zero, EVEX_Vpexpandb_zmm_k1z_zmmm512, mask64, "vpexpandb zmm0 {{k1}}{{z}}, zmm0", mask, MAX),
    ("vpexpandw.merge", "avx512vbmi2-bw", ct_vpexpandw_merge, EVEX_Vpexpandw_zmm_k1z_zmmm512, mask64, "vpexpandw zmm0 {{k1}}, zmm0", mask, u32::MAX as u64),
    ("vpexpandw.zero", "avx512vbmi2-bw", ct_vpexpandw_zero, EVEX_Vpexpandw_zmm_k1z_zmmm512, mask64, "vpexpandw zmm0 {{k1}}{{z}}, zmm0", mask, u32::MAX as u64),
    ("vpexpandd.merge", "avx512f", ct_vpexpandd_merge, EVEX_Vpexpandd_zmm_k1z_zmmm512, mask16, "vpexpandd zmm0 {{k1}}, zmm0", mask, u16::MAX as u64),
    ("vpexpandd.zero", "avx512f", ct_vpexpandd_zero, EVEX_Vpexpandd_zmm_k1z_zmmm512, mask16, "vpexpandd zmm0 {{k1}}{{z}}, zmm0", mask, u16::MAX as u64),
    ("vpexpandq.merge", "avx512f", ct_vpexpandq_merge, EVEX_Vpexpandq_zmm_k1z_zmmm512, mask8, "vpexpandq zmm0 {{k1}}, zmm0", mask, u8::MAX as u64),
    ("vpexpandq.zero", "avx512f", ct_vpexpandq_zero, EVEX_Vpexpandq_zmm_k1z_zmmm512, mask8, "vpexpandq zmm0 {{k1}}{{z}}, zmm0", mask, u8::MAX as u64),
    ("vpclmulqdq.256", "avx2-vpclmulqdq", ct_vpclmulqdq_256, VEX_Vpclmulqdq_ymm_ymm_ymmm256_imm8, ymm, "vpclmulqdq ymm0, ymm0, ymm1, 0", mul, MAX),
    ("vpclmulqdq.512", "avx512f-vpclmulqdq", ct_vpclmulqdq_512, EVEX_Vpclmulqdq_zmm_zmm_zmmm512_imm8, bytes, "vpclmulqdq zmm0, zmm0, zmm1, 0", mul, MAX),
    ("vpmadd52luq", "avx512ifma", ct_vpmadd52luq, EVEX_Vpmadd52luq_zmm_k1z_zmm_zmmm512b64, ifma, "vpmadd52luq zmm0, zmm1, zmm2", mul, LIMB),
    ("vpmadd52huq", "avx512ifma", ct_vpmadd52huq, EVEX_Vpmadd52huq_zmm_k1z_zmm_zmmm512b64, ifma, "vpmadd52huq zmm0, zmm1, zmm2", mul, LIMB),
);

const fn pack(n: u8) -> u64 {
    u64::from_le_bytes([n; 8])
}

#[cfg(test)]
fn check(name: &str, a: u64, b: u64, output: [u8; 64]) {
    let op = name.split('.').nth(1).unwrap();
    if op == "vpclmulqdq" {
        let mut product = 0u128;
        for bit in 0..64 {
            if b >> bit & 1 != 0 {
                product ^= (a as u128) << bit;
            }
        }
        let size = if name.contains(".256.") { 32 } else { 64 };
        for lane in output[..size].chunks_exact(16) {
            assert_eq!(lane, product.to_le_bytes(), "{name}");
        }
        return;
    }
    if op.starts_with("vpmadd52") {
        let product = (a & LIMB) as u128 * (b & LIMB) as u128;
        let shift = if op == "vpmadd52huq" { 52 } else { 0 };
        let part = (product >> shift) as u64 & LIMB;
        for lane in output.chunks_exact(8) {
            assert_eq!(lane, part.to_le_bytes(), "{name}");
        }
        return;
    }

    let width = match op.as_bytes().last().unwrap() {
        b'b' => 1,
        b'w' => 2,
        b'd' => 4,
        b'q' => 8,
        _ => unreachable!(),
    };
    let perm = op.starts_with("vperm");
    let mut source = [0u8; 64];
    for (i, lane) in source.chunks_exact_mut(width).enumerate() {
        if perm || width == 8 {
            lane[0] = a.to_le_bytes()[i % 8];
        } else {
            let start = i * width % 8;
            lane.copy_from_slice(&a.to_le_bytes()[start..start + width]);
        }
    }
    let mut expected = if name.contains(".zero.") {
        [0; 64]
    } else {
        source
    };
    let mut packed = 0;
    for i in 0..64 / width {
        let (dst, src) = if perm {
            (i, b.to_le_bytes()[i % 8] as usize % (64 / width))
        } else if b >> i & 1 == 0 {
            continue;
        } else {
            let j = packed;
            packed += 1;
            if op.starts_with("vpcompress") {
                (j, i)
            } else {
                (i, j)
            }
        };
        expected[dst * width..(dst + 1) * width]
            .copy_from_slice(&source[src * width..(src + 1) * width]);
    }
    assert_eq!(output, expected, "{name} {a:x} {b:x}");
}
