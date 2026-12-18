use std::arch::x86_64::*;

#[inline(always)]
#[target_feature(enable = "avx2")]
unsafe fn vrotl32<const K: i32, const INV: i32>(x: __m128i) -> __m128i {
    unsafe { _mm_or_si128(_mm_slli_epi32::<K>(x), _mm_srli_epi32::<INV>(x)) }
}

// 4-way parallel ChaCha20 quarter-round using 128-bit SIMD (__m128i / AVX2).
#[target_feature(enable = "avx2")]
pub unsafe fn chacha20_qr_x4(
    mut a: __m128i,
    mut b: __m128i,
    mut c: __m128i,
    mut d: __m128i,
) -> __m128i {
    unsafe {
        a = _mm_add_epi32(a, b);
        d = _mm_xor_si128(d, a);
        d = vrotl32::<16, 16>(d);
        c = _mm_add_epi32(c, d);
        b = _mm_xor_si128(b, c);
        b = vrotl32::<12, 20>(b);
        a = _mm_add_epi32(a, b);
        d = _mm_xor_si128(d, a);
        d = vrotl32::<8, 24>(d);
        c = _mm_add_epi32(c, d);
        b = _mm_xor_si128(b, c);
        b = vrotl32::<7, 25>(b);
        _mm_xor_si128(_mm_xor_si128(a, b), _mm_xor_si128(c, d))
    }
}

#[cfg(ct_driver)]
fn main() {
    unsafe {
        let a = std::mem::transmute::<[u32; 4], __m128i>([0x1111_1111, 0x6170_7865, 0, u32::MAX]);
        let b = std::mem::transmute::<[u32; 4], __m128i>([0x0102_0304, 0x3320_646e, 1, 2]);
        let c = std::mem::transmute::<[u32; 4], __m128i>([0x9b8d_6f43, 0x7962_2d32, 2, u32::MAX >> 1]);
        let d = std::mem::transmute::<[u32; 4], __m128i>([0x0123_4567, 0x6b20_6574, 3, 0xdead_beef]);
        let out = std::mem::transmute::<__m128i, [u32; 4]>(fixture::chacha20_qr_x4(a, b, c, d));
        println!("{:#x} {:#x} {:#x} {:#x}", out[0], out[1], out[2], out[3]);
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = unsafe {
        std::mem::transmute::<[[u32; 4]; 4], [__m128i; 4]>(
            std::array::from_fn(|word| std::array::from_fn(|lane| (word * 4 + lane) as u32)),
        )
    };
    secret(&mut state);
    let [a, b, c, d] = state;
    observe(&mut unsafe { fixture::chacha20_qr_x4(a, b, c, d) });
}

// X86_64_CT-LABEL: {{.*}}chacha20_qr_x4:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: vpaddd
// X86_64_CT: vpxor
// X86_64_CT: vpslld
// X86_64_CT: vpsrld
// X86_64_CT: vpor
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x4:
// X86_64-NEXT:      vpaddd xmm0, xmm0, xmm1
// X86_64-NEXT:      vpxor xmm3, xmm3, xmm0
// X86_64-NEXT:      vmovdqa xmm4, xmmword ptr [rip + .Lcrypto_const0]
// X86_64-NEXT:      vpshufb xmm3, xmm3, xmm4
// X86_64-NEXT:      vpaddd xmm2, xmm2, xmm3
// X86_64-NEXT:      vpxor xmm4, xmm1, xmm2
// X86_64-NEXT:      vpslld xmm15, xmm4, 0xc
// X86_64-NEXT:      vpsrld xmm6, xmm4, 0x14
// X86_64-NEXT:      vpor xmm6, xmm6, xmm15
// X86_64-NEXT:      vpaddd xmm8, xmm0, xmm6
// X86_64-NEXT:      vpxor xmm10, xmm3, xmm8
// X86_64-NEXT:      vmovdqa xmm12, xmmword ptr [rip + .Lcrypto_const1]
// X86_64-NEXT:      vpshufb xmm14, xmm10, xmm12
// X86_64-NEXT:      vpaddd xmm0, xmm2, xmm14
// X86_64-NEXT:      vpxor xmm1, xmm6, xmm0
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm14
// X86_64-NEXT:      vpslld xmm15, xmm1, 7
// X86_64-NEXT:      vpsrld xmm1, xmm1, 0x19
// X86_64-NEXT:      vpor xmm1, xmm1, xmm15
// X86_64-NEXT:      vpxor xmm1, xmm8, xmm1
// X86_64-NEXT:      vpxor xmm0, xmm1, xmm0
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      vpxor xmm3, xmm3, xmm3
// X86_64-NEXT:      vpxor xmm4, xmm4, xmm4
// X86_64-NEXT:      vpxor xmm6, xmm6, xmm6
// X86_64-NEXT:      vpxor xmm8, xmm8, xmm8
// X86_64-NEXT:      vpxor xmm10, xmm10, xmm10
// X86_64-NEXT:      vpxor xmm12, xmm12, xmm12
// X86_64-NEXT:      vpxor xmm14, xmm14, xmm14
// X86_64-NEXT:      vpxor xmm15, xmm15, xmm15
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x4:
// RUSTC-ASM-NEXT:      vpaddd xmm0, xmm1, xmm0
// RUSTC-ASM-NEXT:      vpxor xmm3, xmm0, xmm3
// RUSTC-ASM-NEXT:      vpshufb xmm3, xmm3, xmmword ptr [rip + .LCPI0_0]
// RUSTC-ASM-NEXT:      vpaddd xmm2, xmm3, xmm2
// RUSTC-ASM-NEXT:      vpxor xmm1, xmm2, xmm1
// RUSTC-ASM-NEXT:      vpsrld xmm4, xmm1, 20
// RUSTC-ASM-NEXT:      vpslld xmm1, xmm1, 12
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm4
// RUSTC-ASM-NEXT:      vpaddd xmm0, xmm1, xmm0
// RUSTC-ASM-NEXT:      vmovdqa xmm4, xmmword ptr [rip + .LCPI0_1]
// RUSTC-ASM-NEXT:      vpshufb xmm5, xmm0, xmm4
// RUSTC-ASM-NEXT:      vpshufb xmm3, xmm3, xmm4
// RUSTC-ASM-NEXT:      vpxor xmm3, xmm5, xmm3
// RUSTC-ASM-NEXT:      vpaddd xmm2, xmm3, xmm2
// RUSTC-ASM-NEXT:      vpxor xmm1, xmm2, xmm1
// RUSTC-ASM-NEXT:      vpsrld xmm4, xmm1, 25
// RUSTC-ASM-NEXT:      vpslld xmm1, xmm1, 7
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm4
// RUSTC-ASM-NEXT:      vpxor xmm0, xmm0, xmm3
// RUSTC-ASM-NEXT:      vpxor xmm0, xmm0, xmm2
// RUSTC-ASM-NEXT:      vpxor xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x4:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2100
// MCA-NEXT:      Total Cycles: 1607
// MCA-NEXT:      Total uOps: 2100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.31
// MCA-NEXT:      IPC: 1.31
// MCA-NEXT:      Block RThroughput: 4.3
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x4:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 2100
// RUSTC-MCA-NEXT:      Total Cycles: 2053
// RUSTC-MCA-NEXT:      Total uOps: 2200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.07
// RUSTC-MCA-NEXT:      IPC: 1.02
// RUSTC-MCA-NEXT:      Block RThroughput: 4.3
// FILECHECK-END RUSTC-MCA
