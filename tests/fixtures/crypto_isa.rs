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

// CT-LABEL: {{.*}}pclmul_step:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// CT-DAG: vpclmulhqhqdq
// CT-DAG: vpclmullqlqdq
// CT: ret
// CT-LABEL: {{.*}}aes_enc_round:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// CT: vaesenc
// CT: vaesenclast
// CT: vaeskeygenassist
// CT: ret
// CT-LABEL: {{.*}}sha256_ni_step:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// CT: sha256rnds2
// CT: sha256msg1
// CT: sha256msg2
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn pclmul_step(_1: std::arch::x86_64::__m128i, _2: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: std::arch::x86_64::__m128i;
// MIR-NEXT:      let _3: std::arch::x86_64::__m128i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug lo => _3;
// MIR-NEXT:          let _4: std::arch::x86_64::__m128i;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug hi => _4;
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = std::arch::x86_64::_mm_clmulepi64_si128::<0>(copy _1, copy _2) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = std::arch::x86_64::_mm_clmulepi64_si128::<17>(move _1, move _2) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _0 = std::arch::x86_64::_mm_xor_si128(move _3, move _4) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn aes_enc_round(_1: std::arch::x86_64::__m128i, _2: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
// MIR-NEXT:      debug state => _1;
// MIR-NEXT:      debug key => _2;
// MIR-NEXT:      let mut _0: std::arch::x86_64::__m128i;
// MIR-NEXT:      let _3: std::arch::x86_64::__m128i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug e => _3;
// MIR-NEXT:          let _4: std::arch::x86_64::__m128i;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug last => _4;
// MIR-NEXT:              let _5: std::arch::x86_64::__m128i;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug k => _5;
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = std::arch::x86_64::_mm_aesenc_si128(move _1, copy _2) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = std::arch::x86_64::_mm_aesenclast_si128(move _3, move _2) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = std::arch::x86_64::_mm_aeskeygenassist_si128::<1>(copy _4) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          _0 = std::arch::x86_64::_mm_xor_si128(move _4, move _5) -> [return: bb4, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sha256_ni_step(_1: std::arch::x86_64::__m128i, _2: std::arch::x86_64::__m128i, _3: std::arch::x86_64::__m128i, _4: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug k => _3;
// MIR-NEXT:      debug msg => _4;
// MIR-NEXT:      let mut _0: std::arch::x86_64::__m128i;
// MIR-NEXT:      let _5: std::arch::x86_64::__m128i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug r => _5;
// MIR-NEXT:          let _6: std::arch::x86_64::__m128i;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug m1 => _6;
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = std::arch::x86_64::_mm_sha256rnds2_epu32(move _1, move _2, move _3) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = std::arch::x86_64::_mm_sha256msg1_epu32(move _5, copy _4) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _0 = std::arch::x86_64::_mm_sha256msg2_epu32(move _6, move _4) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11pclmul_step:
// ASM-NEXT:      vpclmullqlqdq xmm2, xmm0, xmm1
// ASM-NEXT:      vpclmulhqhqdq xmm0, xmm0, xmm1
// ASM-NEXT:      vpxor xmm0, xmm2, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13aes_enc_round:
// ASM-NEXT:      vaesenc xmm0, xmm0, xmm1
// ASM-NEXT:      vaesenclast xmm0, xmm0, xmm1
// ASM-NEXT:      vaeskeygenassist xmm1, xmm0, 1
// ASM-NEXT:      vpxor xmm0, xmm0, xmm1
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14sha256_ni_step:
// ASM-NEXT:      vmovdqa xmm15, xmm0
// ASM-NEXT:      vmovdqa xmm0, xmm2
// ASM-NEXT:      vmovdqa xmm2, xmm15
// ASM-NEXT:      sha256rnds2 xmm2, xmm1
// ASM-NEXT:      vmovdqa xmm0, xmm2
// ASM-NEXT:      sha256msg1 xmm0, xmm3
// ASM-NEXT:      sha256msg2 xmm0, xmm3
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm15, xmm15, xmm15
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
