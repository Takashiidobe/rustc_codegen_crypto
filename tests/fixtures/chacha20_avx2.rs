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

// CT-LABEL: {{.*}}chacha20_qr_x8:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: vpaddd ymm
// CT: vpxor ymm
// CT: vpslld ymm
// CT: vpsrld ymm
// CT: vpor ymm
// CT: vzeroupper
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn chacha20_qr_x8(_1: &mut [std::arch::x86_64::__m256i; 4]) -> () {
// MIR-NEXT:      debug s => _1;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _2: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _3: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _4: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _5: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _6: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _7: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _8: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _9: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _10: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _11: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _12: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _13: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _14: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _15: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _16: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _17: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _18: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _19: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _20: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _21: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _22: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _23: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _24: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _25: std::arch::x86_64::__m256i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug a => _12;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug b => _22;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug c => _19;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug d => _15;
// MIR-NEXT:                      scope 5 (inlined std::arch::x86_64::_mm256_add_epi32) {
// MIR-NEXT:                          let mut _26: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _27: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _28: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 6 (inlined std::arch::x86_64::_mm256_xor_si256) {
// MIR-NEXT:                          let mut _29: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _30: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _31: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 7 (inlined std::arch::x86_64::_mm256_slli_epi32::<16>) {
// MIR-NEXT:                          let mut _32: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _33: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _34: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 8 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 9 (inlined std::arch::x86_64::_mm256_srli_epi32::<16>) {
// MIR-NEXT:                          let mut _35: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _36: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _37: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 10 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 11 (inlined std::arch::x86_64::_mm256_or_si256) {
// MIR-NEXT:                          let mut _38: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _39: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _40: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 12 (inlined std::arch::x86_64::_mm256_add_epi32) {
// MIR-NEXT:                          let mut _41: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _42: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _43: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 13 (inlined std::arch::x86_64::_mm256_xor_si256) {
// MIR-NEXT:                          let mut _44: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _45: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _46: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 14 (inlined std::arch::x86_64::_mm256_slli_epi32::<12>) {
// MIR-NEXT:                          let mut _47: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _48: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _49: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 15 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 16 (inlined std::arch::x86_64::_mm256_srli_epi32::<20>) {
// MIR-NEXT:                          let mut _50: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _51: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _52: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 17 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 18 (inlined std::arch::x86_64::_mm256_or_si256) {
// MIR-NEXT:                          let mut _53: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _54: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _55: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 19 (inlined std::arch::x86_64::_mm256_add_epi32) {
// MIR-NEXT:                          let mut _56: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _57: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _58: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 20 (inlined std::arch::x86_64::_mm256_xor_si256) {
// MIR-NEXT:                          let mut _59: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _60: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _61: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 21 (inlined std::arch::x86_64::_mm256_slli_epi32::<8>) {
// MIR-NEXT:                          let mut _62: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _63: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _64: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 22 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 23 (inlined std::arch::x86_64::_mm256_srli_epi32::<24>) {
// MIR-NEXT:                          let mut _65: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _66: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _67: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 24 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 25 (inlined std::arch::x86_64::_mm256_or_si256) {
// MIR-NEXT:                          let mut _68: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _69: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _70: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 26 (inlined std::arch::x86_64::_mm256_add_epi32) {
// MIR-NEXT:                          let mut _71: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _72: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _73: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 27 (inlined std::arch::x86_64::_mm256_xor_si256) {
// MIR-NEXT:                          let mut _74: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _75: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                          let mut _76: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 28 (inlined std::arch::x86_64::_mm256_slli_epi32::<7>) {
// MIR-NEXT:                          let mut _77: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _78: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _79: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 29 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 30 (inlined std::arch::x86_64::_mm256_srli_epi32::<25>) {
// MIR-NEXT:                          let mut _80: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _81: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          let mut _82: core::core_arch::simd::Simd<u32, 8>;
// MIR-NEXT:                          scope 31 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 32 (inlined std::arch::x86_64::_mm256_or_si256) {
// MIR-NEXT:                          let mut _83: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _84: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                          let mut _85: core::core_arch::simd::Simd<i32, 8>;
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _12 = copy (*_1)[0 of 1];
// MIR-NEXT:          _22 = copy (*_1)[1 of 2];
// MIR-NEXT:          _19 = copy (*_1)[2 of 3];
// MIR-NEXT:          _15 = copy (*_1)[3 of 4];
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = copy _22;
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = std::arch::x86_64::__m256i::as_i32x8(move _12) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = std::arch::x86_64::__m256i::as_i32x8(move _2) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _26 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 8>>(move _27, move _28) -> [return: bb3, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          _12 = move _26 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy _12;
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = std::arch::x86_64::__m256i::as_i64x4(move _15) -> [return: bb4, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          _31 = std::arch::x86_64::__m256i::as_i64x4(move _3) -> [return: bb5, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          _29 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i64, 4>>(move _30, move _31) -> [return: bb6, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          _15 = move _29 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _15;
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          _33 = std::arch::x86_64::__m256i::as_u32x8(move _5) -> [return: bb7, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = core::core_arch::simd::Simd::<u32, 8>::splat(const 16_u32) -> [return: bb8, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          _32 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 8>>(move _33, move _34) -> [return: bb9, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          _4 = move _32 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = std::arch::x86_64::__m256i::as_u32x8(move _15) -> [return: bb10, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          _37 = core::core_arch::simd::Simd::<u32, 8>::splat(const 16_u32) -> [return: bb11, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb11: {
// MIR-NEXT:          _35 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 8>>(move _36, move _37) -> [return: bb12, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb12: {
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          _6 = move _35 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          _39 = std::arch::x86_64::__m256i::as_i32x8(move _4) -> [return: bb13, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb13: {
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          _40 = std::arch::x86_64::__m256i::as_i32x8(move _6) -> [return: bb14, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb14: {
// MIR-NEXT:          _38 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 8>>(move _39, move _40) -> [return: bb15, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb15: {
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          _15 = move _38 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _15;
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = std::arch::x86_64::__m256i::as_i32x8(move _19) -> [return: bb16, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb16: {
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          _43 = std::arch::x86_64::__m256i::as_i32x8(move _7) -> [return: bb17, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb17: {
// MIR-NEXT:          _41 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 8>>(move _42, move _43) -> [return: bb18, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb18: {
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          _19 = move _41 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _19;
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          _45 = std::arch::x86_64::__m256i::as_i64x4(move _22) -> [return: bb19, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb19: {
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          _46 = std::arch::x86_64::__m256i::as_i64x4(move _8) -> [return: bb20, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb20: {
// MIR-NEXT:          _44 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i64, 4>>(move _45, move _46) -> [return: bb21, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb21: {
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          _22 = move _44 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _22;
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          _48 = std::arch::x86_64::__m256i::as_u32x8(move _10) -> [return: bb22, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb22: {
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          _49 = core::core_arch::simd::Simd::<u32, 8>::splat(const 12_u32) -> [return: bb23, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb23: {
// MIR-NEXT:          _47 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 8>>(move _48, move _49) -> [return: bb24, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb24: {
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          _9 = move _47 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          _51 = std::arch::x86_64::__m256i::as_u32x8(move _22) -> [return: bb25, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb25: {
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          _52 = core::core_arch::simd::Simd::<u32, 8>::splat(const 20_u32) -> [return: bb26, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb26: {
// MIR-NEXT:          _50 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 8>>(move _51, move _52) -> [return: bb27, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb27: {
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          _11 = move _50 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          _54 = std::arch::x86_64::__m256i::as_i32x8(move _9) -> [return: bb28, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb28: {
// MIR-NEXT:          StorageLive(_55);
// MIR-NEXT:          _55 = std::arch::x86_64::__m256i::as_i32x8(move _11) -> [return: bb29, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb29: {
// MIR-NEXT:          _53 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 8>>(move _54, move _55) -> [return: bb30, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb30: {
// MIR-NEXT:          StorageDead(_55);
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          _22 = move _53 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _22;
// MIR-NEXT:          StorageLive(_56);
// MIR-NEXT:          StorageLive(_57);
// MIR-NEXT:          _57 = std::arch::x86_64::__m256i::as_i32x8(move _12) -> [return: bb31, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb31: {
// MIR-NEXT:          StorageLive(_58);
// MIR-NEXT:          _58 = std::arch::x86_64::__m256i::as_i32x8(move _13) -> [return: bb32, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb32: {
// MIR-NEXT:          _56 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 8>>(move _57, move _58) -> [return: bb33, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb33: {
// MIR-NEXT:          StorageDead(_58);
// MIR-NEXT:          StorageDead(_57);
// MIR-NEXT:          _12 = move _56 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_56);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _12;
// MIR-NEXT:          StorageLive(_59);
// MIR-NEXT:          StorageLive(_60);
// MIR-NEXT:          _60 = std::arch::x86_64::__m256i::as_i64x4(move _15) -> [return: bb34, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb34: {
// MIR-NEXT:          StorageLive(_61);
// MIR-NEXT:          _61 = std::arch::x86_64::__m256i::as_i64x4(move _14) -> [return: bb35, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb35: {
// MIR-NEXT:          _59 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i64, 4>>(move _60, move _61) -> [return: bb36, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb36: {
// MIR-NEXT:          StorageDead(_61);
// MIR-NEXT:          StorageDead(_60);
// MIR-NEXT:          _15 = move _59 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_59);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy _15;
// MIR-NEXT:          StorageLive(_62);
// MIR-NEXT:          StorageLive(_63);
// MIR-NEXT:          _63 = std::arch::x86_64::__m256i::as_u32x8(move _17) -> [return: bb37, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb37: {
// MIR-NEXT:          StorageLive(_64);
// MIR-NEXT:          _64 = core::core_arch::simd::Simd::<u32, 8>::splat(const 8_u32) -> [return: bb38, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb38: {
// MIR-NEXT:          _62 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 8>>(move _63, move _64) -> [return: bb39, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb39: {
// MIR-NEXT:          StorageDead(_64);
// MIR-NEXT:          StorageDead(_63);
// MIR-NEXT:          _16 = move _62 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_62);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          StorageLive(_65);
// MIR-NEXT:          StorageLive(_66);
// MIR-NEXT:          _66 = std::arch::x86_64::__m256i::as_u32x8(move _15) -> [return: bb40, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb40: {
// MIR-NEXT:          StorageLive(_67);
// MIR-NEXT:          _67 = core::core_arch::simd::Simd::<u32, 8>::splat(const 24_u32) -> [return: bb41, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb41: {
// MIR-NEXT:          _65 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 8>>(move _66, move _67) -> [return: bb42, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb42: {
// MIR-NEXT:          StorageDead(_67);
// MIR-NEXT:          StorageDead(_66);
// MIR-NEXT:          _18 = move _65 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_65);
// MIR-NEXT:          StorageLive(_68);
// MIR-NEXT:          StorageLive(_69);
// MIR-NEXT:          _69 = std::arch::x86_64::__m256i::as_i32x8(move _16) -> [return: bb43, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb43: {
// MIR-NEXT:          StorageLive(_70);
// MIR-NEXT:          _70 = std::arch::x86_64::__m256i::as_i32x8(move _18) -> [return: bb44, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb44: {
// MIR-NEXT:          _68 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 8>>(move _69, move _70) -> [return: bb45, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb45: {
// MIR-NEXT:          StorageDead(_70);
// MIR-NEXT:          StorageDead(_69);
// MIR-NEXT:          _15 = move _68 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_68);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _15;
// MIR-NEXT:          StorageLive(_71);
// MIR-NEXT:          StorageLive(_72);
// MIR-NEXT:          _72 = std::arch::x86_64::__m256i::as_i32x8(move _19) -> [return: bb46, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb46: {
// MIR-NEXT:          StorageLive(_73);
// MIR-NEXT:          _73 = std::arch::x86_64::__m256i::as_i32x8(move _20) -> [return: bb47, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb47: {
// MIR-NEXT:          _71 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 8>>(move _72, move _73) -> [return: bb48, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb48: {
// MIR-NEXT:          StorageDead(_73);
// MIR-NEXT:          StorageDead(_72);
// MIR-NEXT:          _19 = move _71 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_71);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          _21 = copy _19;
// MIR-NEXT:          StorageLive(_74);
// MIR-NEXT:          StorageLive(_75);
// MIR-NEXT:          _75 = std::arch::x86_64::__m256i::as_i64x4(move _22) -> [return: bb49, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb49: {
// MIR-NEXT:          StorageLive(_76);
// MIR-NEXT:          _76 = std::arch::x86_64::__m256i::as_i64x4(move _21) -> [return: bb50, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb50: {
// MIR-NEXT:          _74 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i64, 4>>(move _75, move _76) -> [return: bb51, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb51: {
// MIR-NEXT:          StorageDead(_76);
// MIR-NEXT:          StorageDead(_75);
// MIR-NEXT:          _22 = move _74 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_74);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy _22;
// MIR-NEXT:          StorageLive(_77);
// MIR-NEXT:          StorageLive(_78);
// MIR-NEXT:          _78 = std::arch::x86_64::__m256i::as_u32x8(move _24) -> [return: bb52, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb52: {
// MIR-NEXT:          StorageLive(_79);
// MIR-NEXT:          _79 = core::core_arch::simd::Simd::<u32, 8>::splat(const 7_u32) -> [return: bb53, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb53: {
// MIR-NEXT:          _77 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 8>>(move _78, move _79) -> [return: bb54, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb54: {
// MIR-NEXT:          StorageDead(_79);
// MIR-NEXT:          StorageDead(_78);
// MIR-NEXT:          _23 = move _77 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_77);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          StorageLive(_80);
// MIR-NEXT:          StorageLive(_81);
// MIR-NEXT:          _81 = std::arch::x86_64::__m256i::as_u32x8(move _22) -> [return: bb55, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb55: {
// MIR-NEXT:          StorageLive(_82);
// MIR-NEXT:          _82 = core::core_arch::simd::Simd::<u32, 8>::splat(const 25_u32) -> [return: bb56, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb56: {
// MIR-NEXT:          _80 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 8>>(move _81, move _82) -> [return: bb57, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb57: {
// MIR-NEXT:          StorageDead(_82);
// MIR-NEXT:          StorageDead(_81);
// MIR-NEXT:          _25 = move _80 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_80);
// MIR-NEXT:          StorageLive(_83);
// MIR-NEXT:          StorageLive(_84);
// MIR-NEXT:          _84 = std::arch::x86_64::__m256i::as_i32x8(move _23) -> [return: bb58, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb58: {
// MIR-NEXT:          StorageLive(_85);
// MIR-NEXT:          _85 = std::arch::x86_64::__m256i::as_i32x8(move _25) -> [return: bb59, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb59: {
// MIR-NEXT:          _83 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 8>>(move _84, move _85) -> [return: bb60, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb60: {
// MIR-NEXT:          StorageDead(_85);
// MIR-NEXT:          StorageDead(_84);
// MIR-NEXT:          _22 = move _83 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_83);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          (*_1)[0 of 1] = move _12;
// MIR-NEXT:          (*_1)[1 of 2] = move _22;
// MIR-NEXT:          (*_1)[2 of 3] = move _19;
// MIR-NEXT:          (*_1)[3 of 4] = move _15;
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture14chacha20_qr_x8:
// ASM-NEXT:      vmovdqu ymm2, ymmword ptr [rdi+0x20]
// ASM-NEXT:      vpaddd ymm1, ymm2, ymmword ptr [rdi]
// ASM-NEXT:      vpxor ymm0, ymm1, ymmword ptr [rdi+0x60]
// ASM-NEXT:      vmovdqa ymm3, ymmword ptr [rip + .Lcrypto_const0]
// ASM-NEXT:      vpshufb ymm3, ymm0, ymm3
// ASM-NEXT:      vpaddd ymm0, ymm3, ymmword ptr [rdi+0x40]
// ASM-NEXT:      vpxor ymm2, ymm2, ymm0
// ASM-NEXT:      vpslld ymm15, ymm2, 0xc
// ASM-NEXT:      vpsrld ymm2, ymm2, 0x14
// ASM-NEXT:      vpor ymm2, ymm2, ymm15
// ASM-NEXT:      vpaddd ymm4, ymm1, ymm2
// ASM-NEXT:      vpxor ymm6, ymm3, ymm4
// ASM-NEXT:      vmovdqu ymmword ptr [rdi], ymm4
// ASM-NEXT:      vmovdqa ymm9, ymmword ptr [rip + .Lcrypto_const1]
// ASM-NEXT:      vpshufb ymm11, ymm6, ymm9
// ASM-NEXT:      vpaddd ymm13, ymm0, ymm11
// ASM-NEXT:      vpxor ymm0, ymm2, ymm13
// ASM-NEXT:      vpslld ymm15, ymm0, 7
// ASM-NEXT:      vpsrld ymm0, ymm0, 0x19
// ASM-NEXT:      vpor ymm0, ymm0, ymm15
// ASM-NEXT:      vmovdqu ymmword ptr [rdi+0x20], ymm0
// ASM-NEXT:      vmovdqu ymmword ptr [rdi+0x40], ymm13
// ASM-NEXT:      vmovdqu ymmword ptr [rdi+0x60], ymm11
// ASM-NEXT:      vpxor xmm0, xmm0, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm4, xmm4, xmm4
// ASM-NEXT:      vpxor xmm6, xmm6, xmm6
// ASM-NEXT:      vpxor xmm9, xmm9, xmm9
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      vpxor xmm13, xmm13, xmm13
// ASM-NEXT:      vpxor xmm15, xmm15, xmm15
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
