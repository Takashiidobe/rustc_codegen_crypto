use std::arch::x86_64::*;

macro_rules! vrotl32_256 {
    ($x:expr, $k:literal, $inv:literal) => {
        _mm256_or_si256(_mm256_slli_epi32::<$k>($x), _mm256_srli_epi32::<$inv>($x))
    };
}

// 8-way parallel ChaCha20 quarter-round mutating `&mut [__m256i; 4]` in place (AVX2).
#[target_feature(enable = "avx2")]
pub unsafe fn chacha20_qr_x8(s: &mut [__m256i; 4]) {
    unsafe {
        let mut a = s[0];
        let mut b = s[1];
        let mut c = s[2];
        let mut d = s[3];
        a = _mm256_add_epi32(a, b);
        d = _mm256_xor_si256(d, a);
        d = vrotl32_256!(d, 16, 16);
        c = _mm256_add_epi32(c, d);
        b = _mm256_xor_si256(b, c);
        b = vrotl32_256!(b, 12, 20);
        a = _mm256_add_epi32(a, b);
        d = _mm256_xor_si256(d, a);
        d = vrotl32_256!(d, 8, 24);
        c = _mm256_add_epi32(c, d);
        b = _mm256_xor_si256(b, c);
        b = vrotl32_256!(b, 7, 25);
        s[0] = a;
        s[1] = b;
        s[2] = c;
        s[3] = d;
    }
}

#[cfg(ct_driver)]
fn main() {
    unsafe {
        let mut state: [__m256i; 4] = std::mem::transmute([
            [0x1111_1111u32, 0x6170_7865, 0, u32::MAX, 1, 2, 3, 4],
            [0x0102_0304, 0x3320_646e, 1, 2, 5, 6, 7, 8],
            [0x9b8d_6f43, 0x7962_2d32, 2, u32::MAX >> 1, 9, 10, 11, 12],
            [0x0123_4567, 0x6b20_6574, 3, 0xdead_beef, 13, 14, 15, 16],
        ]);
        fixture::chacha20_qr_x8(&mut state);
        let out: [[u32; 8]; 4] = std::mem::transmute(state);
        for row in out {
            println!(
                "{:#x} {:#x} {:#x} {:#x} {:#x} {:#x} {:#x} {:#x}",
                row[0], row[1], row[2], row[3], row[4], row[5], row[6], row[7]
            );
        }
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = unsafe {
        std::mem::transmute::<[[u32; 8]; 4], [std::arch::x86_64::__m256i; 4]>(
            std::array::from_fn(|word| std::array::from_fn(|lane| (word * 8 + lane) as u32)),
        )
    };
    secret(&mut state);
    unsafe { fixture::chacha20_qr_x8(&mut state) };
    observe(&mut state);
}

// X86_64_CT-LABEL: {{.*}}chacha20_qr_x8:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: vpaddd ymm
// X86_64_CT: vpxor ymm
// X86_64_CT: vpslld ymm
// X86_64_CT: vpsrld ymm
// X86_64_CT: vpor ymm
// X86_64_CT: vzeroupper
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x8:
// X86_64-NEXT:      vmovdqu ymm2, ymmword ptr [rdi+0x20]
// X86_64-NEXT:      vpaddd ymm1, ymm2, ymmword ptr [rdi]
// X86_64-NEXT:      vpxor ymm0, ymm1, ymmword ptr [rdi+0x60]
// X86_64-NEXT:      vmovdqa ymm3, ymmword ptr [rip + .Lcrypto_const0]
// X86_64-NEXT:      vpshufb ymm3, ymm0, ymm3
// X86_64-NEXT:      vpaddd ymm0, ymm3, ymmword ptr [rdi+0x40]
// X86_64-NEXT:      vpxor ymm2, ymm2, ymm0
// X86_64-NEXT:      vpslld ymm15, ymm2, 0xc
// X86_64-NEXT:      vpsrld ymm2, ymm2, 0x14
// X86_64-NEXT:      vpor ymm2, ymm2, ymm15
// X86_64-NEXT:      vpaddd ymm4, ymm1, ymm2
// X86_64-NEXT:      vpxor ymm6, ymm3, ymm4
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi], ymm4
// X86_64-NEXT:      vmovdqa ymm9, ymmword ptr [rip + .Lcrypto_const1]
// X86_64-NEXT:      vpshufb ymm11, ymm6, ymm9
// X86_64-NEXT:      vpaddd ymm13, ymm0, ymm11
// X86_64-NEXT:      vpxor ymm0, ymm2, ymm13
// X86_64-NEXT:      vpslld ymm15, ymm0, 7
// X86_64-NEXT:      vpsrld ymm0, ymm0, 0x19
// X86_64-NEXT:      vpor ymm0, ymm0, ymm15
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+0x20], ymm0
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+0x40], ymm13
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+0x60], ymm11
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm0
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      vpxor xmm3, xmm3, xmm3
// X86_64-NEXT:      vpxor xmm4, xmm4, xmm4
// X86_64-NEXT:      vpxor xmm6, xmm6, xmm6
// X86_64-NEXT:      vpxor xmm9, xmm9, xmm9
// X86_64-NEXT:      vpxor xmm11, xmm11, xmm11
// X86_64-NEXT:      vpxor xmm13, xmm13, xmm13
// X86_64-NEXT:      vpxor xmm15, xmm15, xmm15
// X86_64-NEXT:      vzeroupper
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x8:
// RUSTC-ASM-NEXT:      vmovdqa ymm0, ymmword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      vpaddd ymm1, ymm0, ymmword ptr [rdi]
// RUSTC-ASM-NEXT:      vpxor ymm2, ymm1, ymmword ptr [rdi + 96]
// RUSTC-ASM-NEXT:      vpshufb ymm2, ymm2, ymmword ptr [rip + .LCPI0_0]
// RUSTC-ASM-NEXT:      vpaddd ymm3, ymm2, ymmword ptr [rdi + 64]
// RUSTC-ASM-NEXT:      vpxor ymm0, ymm3, ymm0
// RUSTC-ASM-NEXT:      vpsrld ymm4, ymm0, 20
// RUSTC-ASM-NEXT:      vpslld ymm0, ymm0, 12
// RUSTC-ASM-NEXT:      vpor ymm0, ymm0, ymm4
// RUSTC-ASM-NEXT:      vpaddd ymm1, ymm0, ymm1
// RUSTC-ASM-NEXT:      vmovdqa ymm4, ymmword ptr [rip + .LCPI0_1]
// RUSTC-ASM-NEXT:      vpshufb ymm5, ymm1, ymm4
// RUSTC-ASM-NEXT:      vpshufb ymm2, ymm2, ymm4
// RUSTC-ASM-NEXT:      vpxor ymm2, ymm5, ymm2
// RUSTC-ASM-NEXT:      vpaddd ymm3, ymm2, ymm3
// RUSTC-ASM-NEXT:      vpxor ymm0, ymm3, ymm0
// RUSTC-ASM-NEXT:      vpsrld ymm4, ymm0, 25
// RUSTC-ASM-NEXT:      vpslld ymm0, ymm0, 7
// RUSTC-ASM-NEXT:      vpor ymm0, ymm0, ymm4
// RUSTC-ASM-NEXT:      vmovdqa ymmword ptr [rdi], ymm1
// RUSTC-ASM-NEXT:      vmovdqa ymmword ptr [rdi + 32], ymm0
// RUSTC-ASM-NEXT:      vmovdqa ymmword ptr [rdi + 64], ymm3
// RUSTC-ASM-NEXT:      vmovdqa ymmword ptr [rdi + 96], ymm2
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x8:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2400
// MCA-NEXT:      Total Cycles: 718
// MCA-NEXT:      Total uOps: 3400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.74
// MCA-NEXT:      IPC: 3.34
// MCA-NEXT:      Block RThroughput: 5.7
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x8:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 2400
// RUSTC-MCA-NEXT:      Total Cycles: 661
// RUSTC-MCA-NEXT:      Total uOps: 3500
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 5.30
// RUSTC-MCA-NEXT:      IPC: 3.63
// RUSTC-MCA-NEXT:      Block RThroughput: 5.8
// FILECHECK-END RUSTC-MCA
