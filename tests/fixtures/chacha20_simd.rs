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

// CT-LABEL: {{.*}}chacha20_qr_x4:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: vpaddd
// CT: vpxor
// CT: vpslld
// CT: vpsrld
// CT: vpor
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn chacha20_qr_x4(_1: std::arch::x86_64::__m128i, _2: std::arch::x86_64::__m128i, _3: std::arch::x86_64::__m128i, _4: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      let mut _0: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _5: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _6: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _7: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _8: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _9: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _10: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _11: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _12: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _13: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _14: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _15: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _16: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _17: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _18: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _19: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _20: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _21: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _22: std::arch::x86_64::__m128i;
// MIR-NEXT:      scope 1 (inlined vrotl32::<16, 16>) {
// MIR-NEXT:          let mut _23: std::arch::x86_64::__m128i;
// MIR-NEXT:          let mut _24: std::arch::x86_64::__m128i;
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined vrotl32::<12, 20>) {
// MIR-NEXT:          let mut _25: std::arch::x86_64::__m128i;
// MIR-NEXT:          let mut _26: std::arch::x86_64::__m128i;
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined vrotl32::<8, 24>) {
// MIR-NEXT:          let mut _27: std::arch::x86_64::__m128i;
// MIR-NEXT:          let mut _28: std::arch::x86_64::__m128i;
// MIR-NEXT:      }
// MIR-NEXT:      scope 4 (inlined vrotl32::<7, 25>) {
// MIR-NEXT:          let mut _29: std::arch::x86_64::__m128i;
// MIR-NEXT:          let mut _30: std::arch::x86_64::__m128i;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _2;
// MIR-NEXT:          _5 = std::arch::x86_64::_mm_add_epi32(move _1, move _6) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _1 = move _5;
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _1;
// MIR-NEXT:          _7 = std::arch::x86_64::_mm_xor_si128(move _4, move _8) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _4 = move _7;
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = std::arch::x86_64::_mm_slli_epi32::<16>(copy _4) -> [return: bb12, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = copy _3;
// MIR-NEXT:          _11 = std::arch::x86_64::_mm_xor_si128(move _2, move _12) -> [return: bb4, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          _2 = move _11;
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = std::arch::x86_64::_mm_slli_epi32::<12>(copy _2) -> [return: bb15, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _1;
// MIR-NEXT:          _15 = std::arch::x86_64::_mm_xor_si128(move _4, move _16) -> [return: bb6, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          _4 = move _15;
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = std::arch::x86_64::_mm_slli_epi32::<8>(copy _4) -> [return: bb18, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _3;
// MIR-NEXT:          _19 = std::arch::x86_64::_mm_xor_si128(move _2, move _20) -> [return: bb8, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          _2 = move _19;
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = std::arch::x86_64::_mm_slli_epi32::<7>(copy _2) -> [return: bb21, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = std::arch::x86_64::_mm_xor_si128(move _3, move _4) -> [return: bb10, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          _0 = std::arch::x86_64::_mm_xor_si128(move _21, move _22) -> [return: bb11, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb11: {
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb12: {
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = std::arch::x86_64::_mm_srli_epi32::<16>(move _4) -> [return: bb13, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb13: {
// MIR-NEXT:          _4 = std::arch::x86_64::_mm_or_si128(move _23, move _24) -> [return: bb14, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb14: {
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy _3;
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _4;
// MIR-NEXT:          _3 = std::arch::x86_64::_mm_add_epi32(move _9, move _10) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb15: {
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = std::arch::x86_64::_mm_srli_epi32::<20>(move _2) -> [return: bb16, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb16: {
// MIR-NEXT:          _2 = std::arch::x86_64::_mm_or_si128(move _25, move _26) -> [return: bb17, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb17: {
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _1;
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _2;
// MIR-NEXT:          _1 = std::arch::x86_64::_mm_add_epi32(move _13, move _14) -> [return: bb5, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb18: {
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = std::arch::x86_64::_mm_srli_epi32::<24>(move _4) -> [return: bb19, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb19: {
// MIR-NEXT:          _4 = std::arch::x86_64::_mm_or_si128(move _27, move _28) -> [return: bb20, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb20: {
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy _3;
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = copy _4;
// MIR-NEXT:          _3 = std::arch::x86_64::_mm_add_epi32(move _17, move _18) -> [return: bb7, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb21: {
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = std::arch::x86_64::_mm_srli_epi32::<25>(move _2) -> [return: bb22, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb22: {
// MIR-NEXT:          _2 = std::arch::x86_64::_mm_or_si128(move _29, move _30) -> [return: bb23, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb23: {
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          _21 = std::arch::x86_64::_mm_xor_si128(move _1, move _2) -> [return: bb9, unwind continue];
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x4:
// ASM-NEXT:      vpaddd xmm0, xmm0, xmm1
// ASM-NEXT:      vpxor xmm4, xmm3, xmm0
// ASM-NEXT:      vmovdqa xmm8, xmm2
// ASM-NEXT:      vmovdqa xmm3, xmmword ptr [rip + .Lcrypto_const0]
// ASM-NEXT:      vpshufb xmm2, xmm4, xmm3
// ASM-NEXT:      vmovdqa xmm3, xmm8
// ASM-NEXT:      vpaddd xmm3, xmm3, xmm2
// ASM-NEXT:      vpxor xmm5, xmm1, xmm3
// ASM-NEXT:      vpslld xmm15, xmm5, 0xc
// ASM-NEXT:      vpsrld xmm7, xmm5, 0x14
// ASM-NEXT:      vpor xmm7, xmm7, xmm15
// ASM-NEXT:      vpaddd xmm9, xmm0, xmm7
// ASM-NEXT:      vpxor xmm11, xmm2, xmm9
// ASM-NEXT:      vmovdqa xmm4, xmmword ptr [rip + .Lcrypto_const1]
// ASM-NEXT:      vpshufb xmm14, xmm11, xmm4
// ASM-NEXT:      vpaddd xmm0, xmm3, xmm14
// ASM-NEXT:      vpxor xmm1, xmm7, xmm0
// ASM-NEXT:      vpxor xmm0, xmm14, xmm0
// ASM-NEXT:      vpslld xmm15, xmm1, 7
// ASM-NEXT:      vpsrld xmm1, xmm1, 0x19
// ASM-NEXT:      vpor xmm1, xmm1, xmm15
// ASM-NEXT:      vpxor xmm1, xmm9, xmm1
// ASM-NEXT:      vpxor xmm0, xmm1, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm4, xmm4, xmm4
// ASM-NEXT:      vpxor xmm5, xmm5, xmm5
// ASM-NEXT:      vpxor xmm7, xmm7, xmm7
// ASM-NEXT:      vpxor xmm8, xmm8, xmm8
// ASM-NEXT:      vpxor xmm9, xmm9, xmm9
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      vpxor xmm14, xmm14, xmm14
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
// MCA-NEXT:      Instructions: 2300
// MCA-NEXT:      Total Cycles: 1607
// MCA-NEXT:      Total uOps: 2300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.43
// MCA-NEXT:      IPC: 1.43
// MCA-NEXT:      Block RThroughput: 5.0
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
