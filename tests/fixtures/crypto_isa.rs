use std::arch::x86_64::*;

#[target_feature(enable = "avx,aes")]
pub unsafe fn aes_enc_round(state: __m128i, key: __m128i) -> __m128i {
    let e = _mm_aesenc_si128(state, key);
    let last = _mm_aesenclast_si128(e, key);
    let k = _mm_aeskeygenassist_si128::<0x01>(last);
    _mm_xor_si128(last, k)
}

#[target_feature(enable = "avx,pclmulqdq")]
pub unsafe fn pclmul_step(a: __m128i, b: __m128i) -> __m128i {
    let lo = _mm_clmulepi64_si128::<0x00>(a, b);
    let hi = _mm_clmulepi64_si128::<0x11>(a, b);
    _mm_xor_si128(lo, hi)
}

#[target_feature(enable = "avx,sha")]
pub unsafe fn sha256_ni_step(a: __m128i, b: __m128i, k: __m128i, msg: __m128i) -> __m128i {
    let r = _mm_sha256rnds2_epu32(a, b, k);
    let m1 = _mm_sha256msg1_epu32(r, msg);
    _mm_sha256msg2_epu32(m1, msg)
}

// X86_64_CT-LABEL: {{.*}}pclmul_step:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT-DAG: vpclmulhqhqdq
// X86_64_CT-DAG: vpclmullqlqdq
// X86_64_CT: ret
// X86_64_CT-LABEL: {{.*}}aes_enc_round:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: vaesenc
// X86_64_CT: vaesenclast
// X86_64_CT: vaeskeygenassist
// X86_64_CT: ret
// X86_64_CT-LABEL: {{.*}}sha256_ni_step:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: sha256rnds2
// X86_64_CT: sha256msg1
// X86_64_CT: sha256msg2
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11pclmul_step:
// X86_64-NEXT:      vpclmullqlqdq xmm2, xmm0, xmm1
// X86_64-NEXT:      vpclmulhqhqdq xmm0, xmm0, xmm1
// X86_64-NEXT:      vpxor xmm0, xmm2, xmm0
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13aes_enc_round:
// X86_64-NEXT:      vaesenc xmm0, xmm0, xmm1
// X86_64-NEXT:      vaesenclast xmm0, xmm0, xmm1
// X86_64-NEXT:      vaeskeygenassist xmm1, xmm0, 1
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm1
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14sha256_ni_step:
// X86_64-NEXT:      vmovdqa xmm15, xmm0
// X86_64-NEXT:      vmovdqa xmm0, xmm2
// X86_64-NEXT:      vmovdqa xmm2, xmm15
// X86_64-NEXT:      sha256rnds2 xmm2, xmm1
// X86_64-NEXT:      vmovdqa xmm0, xmm2
// X86_64-NEXT:      sha256msg1 xmm0, xmm3
// X86_64-NEXT:      sha256msg2 xmm0, xmm3
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      vpxor xmm3, xmm3, xmm3
// X86_64-NEXT:      vpxor xmm15, xmm15, xmm15
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11pclmul_step:
// RUSTC-ASM-NEXT:      vpclmulqdq xmm2, xmm0, xmm1, 0
// RUSTC-ASM-NEXT:      vpclmulqdq xmm0, xmm0, xmm1, 17
// RUSTC-ASM-NEXT:      vpxor xmm0, xmm0, xmm2
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13aes_enc_round:
// RUSTC-ASM-NEXT:      vaesenc xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vaesenclast xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vaeskeygenassist xmm1, xmm0, 1
// RUSTC-ASM-NEXT:      vpxor xmm0, xmm1, xmm0
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14sha256_ni_step:
// RUSTC-ASM-NEXT:      vmovaps xmm4, xmm0
// RUSTC-ASM-NEXT:      vmovaps xmm0, xmm2
// RUSTC-ASM-NEXT:      sha256rnds2 xmm4, xmm1, xmm0
// RUSTC-ASM-NEXT:      sha256msg1 xmm4, xmm3
// RUSTC-ASM-NEXT:      sha256msg2 xmm4, xmm3
// RUSTC-ASM-NEXT:      vmovaps xmm0, xmm4
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11pclmul_step:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 803
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 0.37
// MCA-NEXT:      IPC: 0.37
// MCA-NEXT:      Block RThroughput: 2.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13aes_enc_round:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 400
// MCA-NEXT:      Total Cycles: 2903
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 0.48
// MCA-NEXT:      IPC: 0.14
// MCA-NEXT:      Block RThroughput: 6.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14sha256_ni_step:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 700
// MCA-NEXT:      Total Cycles: 1803
// MCA-NEXT:      Total uOps: 700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 0.39
// MCA-NEXT:      IPC: 0.39
// MCA-NEXT:      Block RThroughput: 1.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11pclmul_step:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 300
// RUSTC-MCA-NEXT:      Total Cycles: 803
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 0.37
// RUSTC-MCA-NEXT:      IPC: 0.37
// RUSTC-MCA-NEXT:      Block RThroughput: 2.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13aes_enc_round:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 2903
// RUSTC-MCA-NEXT:      Total uOps: 1400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 0.48
// RUSTC-MCA-NEXT:      IPC: 0.14
// RUSTC-MCA-NEXT:      Block RThroughput: 6.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14sha256_ni_step:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 600
// RUSTC-MCA-NEXT:      Total Cycles: 1703
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 0.35
// RUSTC-MCA-NEXT:      IPC: 0.35
// RUSTC-MCA-NEXT:      Block RThroughput: 1.5
// FILECHECK-END RUSTC-MCA
