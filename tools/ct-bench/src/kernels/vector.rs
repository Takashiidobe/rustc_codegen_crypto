use super::{Case, LENGTH, MAX, Measurement, X};
use std::arch::global_asm;

kernel!(
    ct_vpshufb,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vpshufb xmm0, xmm0, xmm1"
);
kernel!(
    ct_tern_xor,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vpternlogd xmm0, xmm1, xmm2, 0x96"
);
kernel!(
    ct_tern_choose,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vpternlogd xmm0, xmm1, xmm2, 0xca"
);
kernel!(
    ct_tern_majority,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vpternlogd xmm0, xmm1, xmm2, 0xe8"
);
kernel!(
    ct_pclmul,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vpclmulqdq xmm0, xmm0, xmm1, 0"
);
kernel!(
    ct_aesenc,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vaesenc xmm0, xmm0, xmm1"
);
kernel!(
    ct_aesdec,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "vaesdec xmm0, xmm0, xmm1"
);
kernel!(
    ct_sha_msg1,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "sha256msg1 xmm0, xmm1"
);
kernel!(
    ct_sha_msg2,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "sha256msg2 xmm0, xmm1"
);
kernel!(
    ct_sha_round,
    "movq xmm0, rdi; punpcklqdq xmm0, xmm0; movq xmm1, rsi; punpcklqdq xmm1, xmm1; movabs r9, 0xd3912b6fa7035d89; movq xmm2, r9; punpcklqdq xmm2, xmm2",
    "sha256rnds2 xmm2, xmm1, xmm0"
);

#[rustfmt::skip]
pub(super) const CASES: &[Case] = &[
    case!("vector.pshufb.zero", VEX_Vpshufb_xmm_xmm_xmmm128, ct_vpshufb, (X, 0x0000000000000000), (X, 0x8080808080808080), "avx-ssse3"),
    case!("vector.pshufb.mixed", VEX_Vpshufb_xmm_xmm_xmmm128, ct_vpshufb, (X, 0x0706050403020100), (X, 0x8706850483028100), "avx-ssse3"),
    case!("vector.ternlog.xor", EVEX_Vpternlogd_xmm_k1z_xmm_xmmm128b32_imm8, ct_tern_xor, (0, 0), (MAX, MAX), "avx512vl"),
    case!("vector.ternlog.choose", EVEX_Vpternlogd_xmm_k1z_xmm_xmmm128b32_imm8, ct_tern_choose, (0, 0), (MAX, MAX), "avx512vl"),
    case!("vector.ternlog.majority", EVEX_Vpternlogd_xmm_k1z_xmm_xmmm128b32_imm8, ct_tern_majority, (0, 0), (MAX, MAX), "avx512vl"),
    case!("crypto.pclmul.density", VEX_Vpclmulqdq_xmm_xmm_xmmm128_imm8, ct_pclmul, (X, 1), (X, MAX), "avx-pclmul"),
    case!("crypto.aesenc.density", VEX_Vaesenc_xmm_xmm_xmmm128, ct_aesenc, (0, 0), (MAX, MAX), "avx-aes"),
    case!("crypto.aesdec.density", VEX_Vaesdec_xmm_xmm_xmmm128, ct_aesdec, (0, 0), (MAX, MAX), "avx-aes"),
    case!("crypto.sha256msg1.density", Sha256msg1_xmm_xmmm128, ct_sha_msg1, (0, 0), (MAX, MAX), "sha"),
    case!("crypto.sha256msg2.density", Sha256msg2_xmm_xmmm128, ct_sha_msg2, (0, 0), (MAX, MAX), "sha"),
    case!("crypto.sha256rnds2.density", Sha256rnds2_xmm_xmmm128, ct_sha_round, (0, 0), (MAX, MAX), "sha"),
];
