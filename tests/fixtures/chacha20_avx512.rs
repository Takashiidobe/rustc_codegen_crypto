use std::arch::x86_64::*;

macro_rules! vrotl32_512 {
    ($x:expr, $k:literal, $inv:literal) => {
        _mm512_or_si512(_mm512_slli_epi32::<$k>($x), _mm512_srli_epi32::<$inv>($x))
    };
}

// 16-way parallel ChaCha20 quarter-round (vprold) + SHA-256 Ch/Maj (vpternlogd) on AVX-512.
#[target_feature(enable = "avx512f")]
pub unsafe fn chacha20_qr_x16_and_ch_maj(s: &mut [__m512i; 4]) {
    unsafe {
        let mut a = s[0];
        let mut b = s[1];
        let mut c = s[2];
        let mut d = s[3];
        a = _mm512_add_epi32(a, b);
        d = _mm512_xor_si512(d, a);
        d = vrotl32_512!(d, 16, 16);
        c = _mm512_add_epi32(c, d);
        b = _mm512_xor_si512(b, c);
        b = vrotl32_512!(b, 12, 20);
        a = _mm512_add_epi32(a, b);
        d = _mm512_xor_si512(d, a);
        d = vrotl32_512!(d, 8, 24);
        c = _mm512_add_epi32(c, d);
        b = _mm512_xor_si512(b, c);
        b = vrotl32_512!(b, 7, 25);

        // SHA-256 Ch(a, b, c) and Maj(a, b, c) -> collapsed by egg to single vpternlogd ops!
        let ch = _mm512_xor_si512(_mm512_and_si512(a, b), _mm512_andnot_si512(a, c));
        let maj = _mm512_xor_si512(
            _mm512_xor_si512(_mm512_and_si512(a, b), _mm512_and_si512(a, c)),
            _mm512_and_si512(b, c),
        );
        s[0] = a;
        s[1] = b;
        s[2] = ch;
        s[3] = maj;
    }
}

macro_rules! qr512 {
    ($a:expr, $b:expr, $c:expr, $d:expr) => {
        $a = _mm512_add_epi32($a, $b);
        $d = vrotl32_512!(_mm512_xor_si512($d, $a), 16, 16);
        $c = _mm512_add_epi32($c, $d);
        $b = vrotl32_512!(_mm512_xor_si512($b, $c), 12, 20);
        $a = _mm512_add_epi32($a, $b);
        $d = vrotl32_512!(_mm512_xor_si512($d, $a), 8, 24);
        $c = _mm512_add_epi32($c, $d);
        $b = vrotl32_512!(_mm512_xor_si512($b, $c), 7, 25);
    };
}

// Full 16-word ChaCha20 double-round across 16 blocks: exercises zmm0..zmm31 with zero spills.
#[target_feature(enable = "avx512f")]
pub unsafe fn chacha20_double_round_x16(s: &mut [__m512i; 16]) {
    unsafe {
        let mut x0 = s[0];
        let mut x1 = s[1];
        let mut x2 = s[2];
        let mut x3 = s[3];
        let mut x4 = s[4];
        let mut x5 = s[5];
        let mut x6 = s[6];
        let mut x7 = s[7];
        let mut x8 = s[8];
        let mut x9 = s[9];
        let mut x10 = s[10];
        let mut x11 = s[11];
        let mut x12 = s[12];
        let mut x13 = s[13];
        let mut x14 = s[14];
        let mut x15 = s[15];

        // Column round
        qr512!(x0, x4, x8, x12);
        qr512!(x1, x5, x9, x13);
        qr512!(x2, x6, x10, x14);
        qr512!(x3, x7, x11, x15);

        // Diagonal round
        qr512!(x0, x5, x10, x15);
        qr512!(x1, x6, x11, x12);
        qr512!(x2, x7, x8, x13);
        qr512!(x3, x4, x9, x14);

        s[0] = x0;
        s[1] = x1;
        s[2] = x2;
        s[3] = x3;
        s[4] = x4;
        s[5] = x5;
        s[6] = x6;
        s[7] = x7;
        s[8] = x8;
        s[9] = x9;
        s[10] = x10;
        s[11] = x11;
        s[12] = x12;
        s[13] = x13;
        s[14] = x14;
        s[15] = x15;
    }
}

#[target_feature(enable = "avx512f")]
pub fn add_chacha_constant(s: &mut __m512i) {
    *s = _mm512_add_epi32(*s, _mm512_set1_epi32(0x6170_7865));
}

#[cfg(ct_driver)]
fn main() {
    unsafe {
        let mut state: [__m512i; 4] = std::mem::transmute([
            [0x1111_1111u32, 0x6170_7865, 0, u32::MAX, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            [0x0102_0304, 0x3320_646e, 1, 2, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
            [0x9b8d_6f43, 0x7962_2d32, 2, u32::MAX >> 1, 9, 10, 11, 12, 1, 2, 3, 4, 5, 6, 7, 8],
            [0x0123_4567, 0x6b20_6574, 3, 0xdead_beef, 13, 14, 15, 16, 1, 2, 3, 4, 5, 6, 7, 8],
        ]);
        fixture::chacha20_qr_x16_and_ch_maj(&mut state);
        let out: [[u32; 16]; 4] = std::mem::transmute(state);
        for row in out {
            println!(
                "{:#x} {:#x} {:#x} {:#x} {:#x} {:#x} {:#x} {:#x}",
                row[0], row[1], row[2], row[3], row[12], row[13], row[14], row[15]
            );
        }

        let mut full: [__m512i; 16] = std::mem::transmute(core::array::from_fn::<[u32; 16], 16, _>(|w| {
            core::array::from_fn(|lane| (w as u32).wrapping_mul(0x9e37_79b9) ^ (lane as u32))
        }));
        fixture::chacha20_double_round_x16(&mut full);
        fixture::add_chacha_constant(&mut full[0]);
        let full_out: [[u32; 16]; 16] = std::mem::transmute(full);
        for w in [0, 5, 10, 15] {
            println!("{:#x} {:#x}", full_out[w][0], full_out[w][15]);
        }
    }
}

// X86_64_CT-LABEL: {{.*}}chacha20_double_round_x16:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT-NOT: rbp
// X86_64_CT: vpaddd zmm
// X86_64_CT: vpxord zmm
// X86_64_CT: vprold zmm
// X86_64_CT: vzeroupper
// X86_64_CT: ret
//
// X86_64_CT-LABEL: {{.*}}chacha20_qr_x16_and_ch_maj:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: vpaddd zmm
// X86_64_CT: vpxord zmm
// X86_64_CT: vprold zmm
// X86_64_CT: vpternlogd zmm
// X86_64_CT: vzeroupper
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture19add_chacha_constant:
// X86_64-NEXT:      vpbroadcastd zmm0, dword ptr [rip + .Lcrypto_const0]
// X86_64-NEXT:      vpaddd zmm0, zmm0, zmmword ptr [rdi]
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm0
// X86_64-NEXT:      vpxord zmm0, zmm0, zmm0
// X86_64-NEXT:      vzeroupper
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture25chacha20_double_round_x16:
// X86_64-NEXT:      vmovdqu32 zmm2, zmmword ptr [rdi+0x100]
// X86_64-NEXT:      vpaddd zmm1, zmm2, zmmword ptr [rdi]
// X86_64-NEXT:      vpxord zmm0, zmm1, zmmword ptr [rdi+0x300]
// X86_64-NEXT:      vprold zmm3, zmm0, 0x10
// X86_64-NEXT:      vpaddd zmm0, zmm3, zmmword ptr [rdi+0x200]
// X86_64-NEXT:      vpxord zmm2, zmm2, zmm0
// X86_64-NEXT:      vprold zmm2, zmm2, 0xc
// X86_64-NEXT:      vpaddd zmm4, zmm1, zmm2
// X86_64-NEXT:      vpxord zmm1, zmm3, zmm4
// X86_64-NEXT:      vprold zmm3, zmm1, 8
// X86_64-NEXT:      vpaddd zmm0, zmm0, zmm3
// X86_64-NEXT:      vpxord zmm7, zmm2, zmm0
// X86_64-NEXT:      vprold zmm9, zmm7, 7
// X86_64-NEXT:      vmovdqu32 zmm10, zmmword ptr [rdi+0x140]
// X86_64-NEXT:      vpaddd zmm11, zmm10, zmmword ptr [rdi+0x40]
// X86_64-NEXT:      vpxord zmm13, zmm11, zmmword ptr [rdi+0x340]
// X86_64-NEXT:      vprold zmm16, zmm13, 0x10
// X86_64-NEXT:      vpaddd zmm17, zmm16, zmmword ptr [rdi+0x240]
// X86_64-NEXT:      vpxord zmm19, zmm10, zmm17
// X86_64-NEXT:      vprold zmm21, zmm19, 0xc
// X86_64-NEXT:      vpaddd zmm23, zmm11, zmm21
// X86_64-NEXT:      vpxord zmm25, zmm16, zmm23
// X86_64-NEXT:      vprold zmm27, zmm25, 8
// X86_64-NEXT:      vpaddd zmm29, zmm17, zmm27
// X86_64-NEXT:      vpxord zmm31, zmm21, zmm29
// X86_64-NEXT:      vprold zmm2, zmm31, 7
// X86_64-NEXT:      vpaddd zmm1, zmm4, zmm2
// X86_64-NEXT:      vmovdqu32 zmm7, zmmword ptr [rdi+0x180]
// X86_64-NEXT:      vpaddd zmm4, zmm7, zmmword ptr [rdi+0x80]
// X86_64-NEXT:      vpxord zmm5, zmm4, zmmword ptr [rdi+0x380]
// X86_64-NEXT:      vprold zmm6, zmm5, 0x10
// X86_64-NEXT:      vpaddd zmm5, zmm6, zmmword ptr [rdi+0x280]
// X86_64-NEXT:      vpxord zmm7, zmm7, zmm5
// X86_64-NEXT:      vprold zmm7, zmm7, 0xc
// X86_64-NEXT:      vpaddd zmm4, zmm4, zmm7
// X86_64-NEXT:      vpxord zmm6, zmm6, zmm4
// X86_64-NEXT:      vprold zmm6, zmm6, 8
// X86_64-NEXT:      vpaddd zmm5, zmm5, zmm6
// X86_64-NEXT:      vpxord zmm12, zmm7, zmm5
// X86_64-NEXT:      vprold zmm14, zmm12, 7
// X86_64-NEXT:      vpaddd zmm16, zmm23, zmm14
// X86_64-NEXT:      vpxord zmm21, zmm3, zmm16
// X86_64-NEXT:      vprold zmm23, zmm21, 0x10
// X86_64-NEXT:      vmovdqu32 zmm8, zmmword ptr [rdi+0x1c0]
// X86_64-NEXT:      vpaddd zmm3, zmm8, zmmword ptr [rdi+0xc0]
// X86_64-NEXT:      vpxord zmm7, zmm3, zmmword ptr [rdi+0x3c0]
// X86_64-NEXT:      vprold zmm7, zmm7, 0x10
// X86_64-NEXT:      vpaddd zmm10, zmm7, zmmword ptr [rdi+0x2c0]
// X86_64-NEXT:      vpxord zmm11, zmm8, zmm10
// X86_64-NEXT:      vprold zmm13, zmm11, 0xc
// X86_64-NEXT:      vpaddd zmm17, zmm3, zmm13
// X86_64-NEXT:      vpxord zmm18, zmm7, zmm17
// X86_64-NEXT:      vprold zmm19, zmm18, 8
// X86_64-NEXT:      vpaddd zmm31, zmm10, zmm19
// X86_64-NEXT:      vpaddd zmm10, zmm17, zmm9
// X86_64-NEXT:      vpxord zmm7, zmm13, zmm31
// X86_64-NEXT:      vpxord zmm3, zmm6, zmm10
// X86_64-NEXT:      vpxord zmm25, zmm19, zmm1
// X86_64-NEXT:      vprold zmm12, zmm7, 7
// X86_64-NEXT:      vprold zmm11, zmm3, 0x10
// X86_64-NEXT:      vprold zmm30, zmm25, 0x10
// X86_64-NEXT:      vpaddd zmm8, zmm4, zmm12
// X86_64-NEXT:      vpaddd zmm7, zmm29, zmm11
// X86_64-NEXT:      vpaddd zmm4, zmm5, zmm30
// X86_64-NEXT:      vpxord zmm6, zmm27, zmm8
// X86_64-NEXT:      vpxord zmm5, zmm9, zmm7
// X86_64-NEXT:      vpxord zmm2, zmm2, zmm4
// X86_64-NEXT:      vpaddd zmm3, zmm31, zmm23
// X86_64-NEXT:      vprold zmm6, zmm6, 0x10
// X86_64-NEXT:      vprold zmm9, zmm5, 0xc
// X86_64-NEXT:      vprold zmm5, zmm2, 0xc
// X86_64-NEXT:      vpxord zmm13, zmm14, zmm3
// X86_64-NEXT:      vpaddd zmm2, zmm0, zmm6
// X86_64-NEXT:      vpaddd zmm14, zmm10, zmm9
// X86_64-NEXT:      vpaddd zmm0, zmm1, zmm5
// X86_64-NEXT:      vprold zmm1, zmm13, 0xc
// X86_64-NEXT:      vpxord zmm10, zmm12, zmm2
// X86_64-NEXT:      vpxord zmm19, zmm11, zmm14
// X86_64-NEXT:      vpaddd zmm11, zmm16, zmm1
// X86_64-NEXT:      vprold zmm10, zmm10, 0xc
// X86_64-NEXT:      vprold zmm24, zmm19, 8
// X86_64-NEXT:      vpxord zmm29, zmm30, zmm0
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm0
// X86_64-NEXT:      vpaddd zmm16, zmm8, zmm10
// X86_64-NEXT:      vpaddd zmm28, zmm7, zmm24
// X86_64-NEXT:      vprold zmm0, zmm29, 8
// X86_64-NEXT:      vpxord zmm12, zmm23, zmm11
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x40], zmm11
// X86_64-NEXT:      vpxord zmm8, zmm9, zmm28
// X86_64-NEXT:      vpaddd zmm7, zmm4, zmm0
// X86_64-NEXT:      vprold zmm4, zmm12, 8
// X86_64-NEXT:      vpxord zmm6, zmm6, zmm16
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x80], zmm16
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0xc0], zmm14
// X86_64-NEXT:      vprold zmm9, zmm8, 7
// X86_64-NEXT:      vpxord zmm8, zmm5, zmm7
// X86_64-NEXT:      vpaddd zmm5, zmm3, zmm4
// X86_64-NEXT:      vprold zmm3, zmm6, 8
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x100], zmm9
// X86_64-NEXT:      vprold zmm8, zmm8, 7
// X86_64-NEXT:      vpxord zmm6, zmm1, zmm5
// X86_64-NEXT:      vpaddd zmm1, zmm2, zmm3
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x140], zmm8
// X86_64-NEXT:      vprold zmm6, zmm6, 7
// X86_64-NEXT:      vpxord zmm2, zmm10, zmm1
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x180], zmm6
// X86_64-NEXT:      vprold zmm6, zmm2, 7
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x1c0], zmm6
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x200], zmm1
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x240], zmm28
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x280], zmm7
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x2c0], zmm5
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x300], zmm4
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x340], zmm3
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x380], zmm24
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x3c0], zmm0
// X86_64-NEXT:      vpxord zmm0, zmm0, zmm0
// X86_64-NEXT:      vpxord zmm1, zmm1, zmm1
// X86_64-NEXT:      vpxord zmm2, zmm2, zmm2
// X86_64-NEXT:      vpxord zmm3, zmm3, zmm3
// X86_64-NEXT:      vpxord zmm4, zmm4, zmm4
// X86_64-NEXT:      vpxord zmm5, zmm5, zmm5
// X86_64-NEXT:      vpxord zmm6, zmm6, zmm6
// X86_64-NEXT:      vpxord zmm7, zmm7, zmm7
// X86_64-NEXT:      vpxord zmm8, zmm8, zmm8
// X86_64-NEXT:      vpxord zmm9, zmm9, zmm9
// X86_64-NEXT:      vpxord zmm10, zmm10, zmm10
// X86_64-NEXT:      vpxord zmm11, zmm11, zmm11
// X86_64-NEXT:      vpxord zmm12, zmm12, zmm12
// X86_64-NEXT:      vpxord zmm13, zmm13, zmm13
// X86_64-NEXT:      vpxord zmm14, zmm14, zmm14
// X86_64-NEXT:      vpxord zmm16, zmm16, zmm16
// X86_64-NEXT:      vpxord zmm17, zmm17, zmm17
// X86_64-NEXT:      vpxord zmm18, zmm18, zmm18
// X86_64-NEXT:      vpxord zmm19, zmm19, zmm19
// X86_64-NEXT:      vpxord zmm21, zmm21, zmm21
// X86_64-NEXT:      vpxord zmm23, zmm23, zmm23
// X86_64-NEXT:      vpxord zmm24, zmm24, zmm24
// X86_64-NEXT:      vpxord zmm25, zmm25, zmm25
// X86_64-NEXT:      vpxord zmm27, zmm27, zmm27
// X86_64-NEXT:      vpxord zmm28, zmm28, zmm28
// X86_64-NEXT:      vpxord zmm29, zmm29, zmm29
// X86_64-NEXT:      vpxord zmm30, zmm30, zmm30
// X86_64-NEXT:      vpxord zmm31, zmm31, zmm31
// X86_64-NEXT:      vzeroupper
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// X86_64-NEXT:      vmovdqu32 zmm2, zmmword ptr [rdi+0x40]
// X86_64-NEXT:      vpaddd zmm1, zmm2, zmmword ptr [rdi]
// X86_64-NEXT:      vpxord zmm0, zmm1, zmmword ptr [rdi+0xc0]
// X86_64-NEXT:      vprold zmm3, zmm0, 0x10
// X86_64-NEXT:      vpaddd zmm0, zmm3, zmmword ptr [rdi+0x80]
// X86_64-NEXT:      vpxord zmm2, zmm2, zmm0
// X86_64-NEXT:      vprold zmm2, zmm2, 0xc
// X86_64-NEXT:      vpaddd zmm9, zmm1, zmm2
// X86_64-NEXT:      vpxord zmm4, zmm3, zmm9
// X86_64-NEXT:      vprold zmm6, zmm4, 8
// X86_64-NEXT:      vpaddd zmm8, zmm0, zmm6
// X86_64-NEXT:      vpxord zmm10, zmm2, zmm8
// X86_64-NEXT:      vprold zmm12, zmm10, 7
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm9
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x40], zmm12
// X86_64-NEXT:      vmovdqa32 zmm16, zmm9
// X86_64-NEXT:      vpternlogd zmm16, zmm12, zmm8, 0xca
// X86_64-NEXT:      vpternlogd zmm9, zmm12, zmm8, 0xe8
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0x80], zmm16
// X86_64-NEXT:      vmovdqu32 zmmword ptr [rdi+0xc0], zmm9
// X86_64-NEXT:      vpxord zmm0, zmm0, zmm0
// X86_64-NEXT:      vpxord zmm1, zmm1, zmm1
// X86_64-NEXT:      vpxord zmm2, zmm2, zmm2
// X86_64-NEXT:      vpxord zmm3, zmm3, zmm3
// X86_64-NEXT:      vpxord zmm4, zmm4, zmm4
// X86_64-NEXT:      vpxord zmm6, zmm6, zmm6
// X86_64-NEXT:      vpxord zmm8, zmm8, zmm8
// X86_64-NEXT:      vpxord zmm9, zmm9, zmm9
// X86_64-NEXT:      vpxord zmm10, zmm10, zmm10
// X86_64-NEXT:      vpxord zmm12, zmm12, zmm12
// X86_64-NEXT:      vpxord zmm16, zmm16, zmm16
// X86_64-NEXT:      vzeroupper
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture19add_chacha_constant:
// RUSTC-ASM-NEXT:      vmovdqa64 zmm0, zmmword ptr [rdi]
// RUSTC-ASM-NEXT:      vpaddd zmm0, zmm0, dword ptr [rip + .LCPI0_0]{1to16}
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi], zmm0
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture25chacha20_double_round_x16:
// RUSTC-ASM-NEXT:      vmovdqa64 zmm0, zmmword ptr [rdi + 256]
// RUSTC-ASM-NEXT:      vmovdqa64 zmm2, zmmword ptr [rdi + 320]
// RUSTC-ASM-NEXT:      vmovdqa64 zmm3, zmmword ptr [rdi + 384]
// RUSTC-ASM-NEXT:      vmovdqa64 zmm4, zmmword ptr [rdi + 448]
// RUSTC-ASM-NEXT:      vpaddd zmm1, zmm0, zmmword ptr [rdi]
// RUSTC-ASM-NEXT:      vpxord zmm5, zmm1, zmmword ptr [rdi + 768]
// RUSTC-ASM-NEXT:      vprold zmm5, zmm5, 16
// RUSTC-ASM-NEXT:      vpaddd zmm6, zmm5, zmmword ptr [rdi + 512]
// RUSTC-ASM-NEXT:      vpxord zmm0, zmm6, zmm0
// RUSTC-ASM-NEXT:      vprold zmm0, zmm0, 12
// RUSTC-ASM-NEXT:      vpaddd zmm7, zmm0, zmm1
// RUSTC-ASM-NEXT:      vpxord zmm1, zmm7, zmm5
// RUSTC-ASM-NEXT:      vprold zmm5, zmm1, 8
// RUSTC-ASM-NEXT:      vpaddd zmm1, zmm5, zmm6
// RUSTC-ASM-NEXT:      vpxord zmm0, zmm1, zmm0
// RUSTC-ASM-NEXT:      vpaddd zmm6, zmm2, zmmword ptr [rdi + 64]
// RUSTC-ASM-NEXT:      vprold zmm0, zmm0, 7
// RUSTC-ASM-NEXT:      vpxord zmm8, zmm6, zmmword ptr [rdi + 832]
// RUSTC-ASM-NEXT:      vprold zmm8, zmm8, 16
// RUSTC-ASM-NEXT:      vpaddd zmm9, zmm8, zmmword ptr [rdi + 576]
// RUSTC-ASM-NEXT:      vpxord zmm2, zmm9, zmm2
// RUSTC-ASM-NEXT:      vprold zmm10, zmm2, 12
// RUSTC-ASM-NEXT:      vpaddd zmm6, zmm10, zmm6
// RUSTC-ASM-NEXT:      vpxord zmm2, zmm6, zmm8
// RUSTC-ASM-NEXT:      vprold zmm8, zmm2, 8
// RUSTC-ASM-NEXT:      vpaddd zmm2, zmm8, zmm9
// RUSTC-ASM-NEXT:      vpaddd zmm9, zmm3, zmmword ptr [rdi + 128]
// RUSTC-ASM-NEXT:      vpxord zmm11, zmm9, zmmword ptr [rdi + 896]
// RUSTC-ASM-NEXT:      vpxord zmm10, zmm2, zmm10
// RUSTC-ASM-NEXT:      vprold zmm11, zmm11, 16
// RUSTC-ASM-NEXT:      vpaddd zmm12, zmm11, zmmword ptr [rdi + 640]
// RUSTC-ASM-NEXT:      vprold zmm10, zmm10, 7
// RUSTC-ASM-NEXT:      vpxord zmm3, zmm12, zmm3
// RUSTC-ASM-NEXT:      vprold zmm3, zmm3, 12
// RUSTC-ASM-NEXT:      vpaddd zmm9, zmm3, zmm9
// RUSTC-ASM-NEXT:      vpxord zmm11, zmm9, zmm11
// RUSTC-ASM-NEXT:      vprold zmm11, zmm11, 8
// RUSTC-ASM-NEXT:      vpaddd zmm12, zmm11, zmm12
// RUSTC-ASM-NEXT:      vpxord zmm3, zmm12, zmm3
// RUSTC-ASM-NEXT:      vpaddd zmm13, zmm4, zmmword ptr [rdi + 192]
// RUSTC-ASM-NEXT:      vpxord zmm14, zmm13, zmmword ptr [rdi + 960]
// RUSTC-ASM-NEXT:      vprold zmm3, zmm3, 7
// RUSTC-ASM-NEXT:      vprold zmm14, zmm14, 16
// RUSTC-ASM-NEXT:      vpaddd zmm15, zmm14, zmmword ptr [rdi + 704]
// RUSTC-ASM-NEXT:      vpxord zmm4, zmm15, zmm4
// RUSTC-ASM-NEXT:      vprold zmm4, zmm4, 12
// RUSTC-ASM-NEXT:      vpaddd zmm13, zmm4, zmm13
// RUSTC-ASM-NEXT:      vpxord zmm14, zmm13, zmm14
// RUSTC-ASM-NEXT:      vprold zmm14, zmm14, 8
// RUSTC-ASM-NEXT:      vpaddd zmm15, zmm14, zmm15
// RUSTC-ASM-NEXT:      vpxord zmm4, zmm15, zmm4
// RUSTC-ASM-NEXT:      vprold zmm4, zmm4, 7
// RUSTC-ASM-NEXT:      vpaddd zmm7, zmm10, zmm7
// RUSTC-ASM-NEXT:      vpxord zmm14, zmm7, zmm14
// RUSTC-ASM-NEXT:      vprold zmm14, zmm14, 16
// RUSTC-ASM-NEXT:      vpaddd zmm12, zmm14, zmm12
// RUSTC-ASM-NEXT:      vpxord zmm10, zmm12, zmm10
// RUSTC-ASM-NEXT:      vprold zmm10, zmm10, 12
// RUSTC-ASM-NEXT:      vpaddd zmm7, zmm10, zmm7
// RUSTC-ASM-NEXT:      vpxord zmm14, zmm7, zmm14
// RUSTC-ASM-NEXT:      vprold zmm14, zmm14, 8
// RUSTC-ASM-NEXT:      vpaddd zmm12, zmm14, zmm12
// RUSTC-ASM-NEXT:      vpxord zmm10, zmm12, zmm10
// RUSTC-ASM-NEXT:      vprold zmm10, zmm10, 7
// RUSTC-ASM-NEXT:      vpaddd zmm6, zmm3, zmm6
// RUSTC-ASM-NEXT:      vpxord zmm5, zmm6, zmm5
// RUSTC-ASM-NEXT:      vprold zmm5, zmm5, 16
// RUSTC-ASM-NEXT:      vpaddd zmm15, zmm5, zmm15
// RUSTC-ASM-NEXT:      vpxord zmm3, zmm15, zmm3
// RUSTC-ASM-NEXT:      vprold zmm3, zmm3, 12
// RUSTC-ASM-NEXT:      vpaddd zmm6, zmm3, zmm6
// RUSTC-ASM-NEXT:      vpxord zmm5, zmm6, zmm5
// RUSTC-ASM-NEXT:      vprold zmm5, zmm5, 8
// RUSTC-ASM-NEXT:      vpaddd zmm15, zmm5, zmm15
// RUSTC-ASM-NEXT:      vpxord zmm3, zmm15, zmm3
// RUSTC-ASM-NEXT:      vprold zmm3, zmm3, 7
// RUSTC-ASM-NEXT:      vpaddd zmm9, zmm4, zmm9
// RUSTC-ASM-NEXT:      vpxord zmm8, zmm9, zmm8
// RUSTC-ASM-NEXT:      vprold zmm8, zmm8, 16
// RUSTC-ASM-NEXT:      vpaddd zmm1, zmm8, zmm1
// RUSTC-ASM-NEXT:      vpxord zmm4, zmm1, zmm4
// RUSTC-ASM-NEXT:      vprold zmm4, zmm4, 12
// RUSTC-ASM-NEXT:      vpaddd zmm9, zmm4, zmm9
// RUSTC-ASM-NEXT:      vpxord zmm8, zmm9, zmm8
// RUSTC-ASM-NEXT:      vprold zmm8, zmm8, 8
// RUSTC-ASM-NEXT:      vpaddd zmm1, zmm8, zmm1
// RUSTC-ASM-NEXT:      vpxord zmm4, zmm1, zmm4
// RUSTC-ASM-NEXT:      vprold zmm4, zmm4, 7
// RUSTC-ASM-NEXT:      vpaddd zmm13, zmm0, zmm13
// RUSTC-ASM-NEXT:      vpxord zmm11, zmm13, zmm11
// RUSTC-ASM-NEXT:      vprold zmm11, zmm11, 16
// RUSTC-ASM-NEXT:      vpaddd zmm2, zmm11, zmm2
// RUSTC-ASM-NEXT:      vpxord zmm0, zmm2, zmm0
// RUSTC-ASM-NEXT:      vprold zmm0, zmm0, 12
// RUSTC-ASM-NEXT:      vpaddd zmm13, zmm0, zmm13
// RUSTC-ASM-NEXT:      vpxord zmm11, zmm13, zmm11
// RUSTC-ASM-NEXT:      vprold zmm11, zmm11, 8
// RUSTC-ASM-NEXT:      vpaddd zmm2, zmm11, zmm2
// RUSTC-ASM-NEXT:      vpxord zmm0, zmm2, zmm0
// RUSTC-ASM-NEXT:      vprold zmm0, zmm0, 7
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi], zmm7
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 64], zmm6
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 128], zmm9
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 192], zmm13
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 256], zmm0
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 320], zmm10
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 384], zmm3
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 448], zmm4
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 512], zmm1
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 576], zmm2
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 640], zmm12
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 704], zmm15
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 768], zmm5
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 832], zmm8
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 896], zmm11
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 960], zmm14
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// RUSTC-ASM-NEXT:      vmovdqa64 zmm0, zmmword ptr [rdi + 64]
// RUSTC-ASM-NEXT:      vpaddd zmm1, zmm0, zmmword ptr [rdi]
// RUSTC-ASM-NEXT:      vpxord zmm2, zmm1, zmmword ptr [rdi + 192]
// RUSTC-ASM-NEXT:      vprold zmm2, zmm2, 16
// RUSTC-ASM-NEXT:      vpaddd zmm3, zmm2, zmmword ptr [rdi + 128]
// RUSTC-ASM-NEXT:      vpxord zmm0, zmm3, zmm0
// RUSTC-ASM-NEXT:      vprold zmm0, zmm0, 12
// RUSTC-ASM-NEXT:      vpaddd zmm1, zmm0, zmm1
// RUSTC-ASM-NEXT:      vpxord zmm2, zmm1, zmm2
// RUSTC-ASM-NEXT:      vprold zmm2, zmm2, 8
// RUSTC-ASM-NEXT:      vpaddd zmm2, zmm2, zmm3
// RUSTC-ASM-NEXT:      vpxord zmm0, zmm2, zmm0
// RUSTC-ASM-NEXT:      vprold zmm0, zmm0, 7
// RUSTC-ASM-NEXT:      vmovdqa64 zmm3, zmm1
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi], zmm1
// RUSTC-ASM-NEXT:      vpternlogd zmm1, zmm0, zmm2, 202
// RUSTC-ASM-NEXT:      vpternlogd zmm3, zmm0, zmm2, 96
// RUSTC-ASM-NEXT:      vpternlogd zmm3, zmm0, zmm2, 120
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 64], zmm0
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 128], zmm1
// RUSTC-ASM-NEXT:      vmovdqa64 zmmword ptr [rdi + 192], zmm3
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture19add_chacha_constant:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 400
// MCA-NEXT:      Total Cycles: 210
// MCA-NEXT:      Total uOps: 1000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.76
// MCA-NEXT:      IPC: 1.90
// MCA-NEXT:      Block RThroughput: 1.7
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture25chacha20_double_round_x16:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 11700
// MCA-NEXT:      Total Cycles: 4718
// MCA-NEXT:      Total uOps: 15200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.22
// MCA-NEXT:      IPC: 2.48
// MCA-NEXT:      Block RThroughput: 32.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2100
// MCA-NEXT:      Total Cycles: 771
// MCA-NEXT:      Total uOps: 3200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.15
// MCA-NEXT:      IPC: 2.72
// MCA-NEXT:      Block RThroughput: 5.3
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture19add_chacha_constant:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 210
// RUSTC-MCA-NEXT:      Total uOps: 1000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 4.76
// RUSTC-MCA-NEXT:      IPC: 1.90
// RUSTC-MCA-NEXT:      Block RThroughput: 1.7
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture25chacha20_double_round_x16:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 11700
// RUSTC-MCA-NEXT:      Total Cycles: 4625
// RUSTC-MCA-NEXT:      Total uOps: 15200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.29
// RUSTC-MCA-NEXT:      IPC: 2.53
// RUSTC-MCA-NEXT:      Block RThroughput: 32.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 2200
// RUSTC-MCA-NEXT:      Total Cycles: 771
// RUSTC-MCA-NEXT:      Total uOps: 3300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 4.28
// RUSTC-MCA-NEXT:      IPC: 2.85
// RUSTC-MCA-NEXT:      Block RThroughput: 5.5
// FILECHECK-END RUSTC-MCA
