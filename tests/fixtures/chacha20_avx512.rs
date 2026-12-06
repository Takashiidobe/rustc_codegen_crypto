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
    }
}

// CT-LABEL: {{.*}}chacha20_qr_x16_and_ch_maj:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: vpaddd zmm
// CT: vpxord zmm
// CT: vprold zmm
// CT: vpternlogd zmm
// CT: vzeroupper
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn chacha20_qr_x16_and_ch_maj(_1: &mut [std::arch::x86_64::__m512i; 4]) -> () {
// MIR-NEXT:      debug s => _1;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _2: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _3: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _4: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _5: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _6: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _7: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _8: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _9: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _10: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _11: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _12: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _13: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _14: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _15: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _16: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _17: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _18: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _19: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _20: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _21: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _22: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _23: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _24: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _26: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _27: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _28: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _29: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _30: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _31: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _33: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _34: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _35: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _36: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _37: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _38: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _39: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _40: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _41: std::arch::x86_64::__m512i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug a => _12;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug b => _21;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug c => _19;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug d => _15;
// MIR-NEXT:                      let _25: std::arch::x86_64::__m512i;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug ch => _25;
// MIR-NEXT:                          let _32: std::arch::x86_64::__m512i;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug maj => _32;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 45 (inlined std::arch::x86_64::_mm512_and_si512) {
// MIR-NEXT:                              let mut _108: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _109: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _110: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 46 (inlined std::arch::x86_64::_mm512_and_si512) {
// MIR-NEXT:                              let mut _111: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _112: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _113: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 47 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                              let mut _114: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _115: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _116: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 48 (inlined std::arch::x86_64::_mm512_and_si512) {
// MIR-NEXT:                              let mut _117: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _118: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _119: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 49 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                              let mut _120: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _121: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                              let mut _122: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 7 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                          let mut _42: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _43: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _44: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 8 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                          let mut _45: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _46: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _47: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 9 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                          let mut _48: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _49: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _50: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 10 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 11 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 12 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                          let mut _51: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _52: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _53: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 13 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 14 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 15 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                          let mut _54: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _55: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _56: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 16 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                          let mut _57: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _58: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _59: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 17 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                          let mut _60: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _61: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _62: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 18 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                          let mut _63: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _64: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _65: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 19 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 20 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 21 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                          let mut _66: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _67: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _68: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 22 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 23 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 24 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                          let mut _69: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _70: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _71: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 25 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                          let mut _72: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _73: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _74: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 26 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                          let mut _75: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _76: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _77: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 27 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                          let mut _78: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _79: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _80: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 28 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 29 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 30 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                          let mut _81: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _82: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _83: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 31 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 32 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 33 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                          let mut _84: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _85: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _86: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 34 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                          let mut _87: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _88: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _89: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 35 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                          let mut _90: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _91: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _92: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 36 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                          let mut _93: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _94: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _95: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 37 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 38 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 39 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                          let mut _96: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _97: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          let mut _98: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                          scope 40 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 41 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 42 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                          let mut _99: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _100: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _101: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 43 (inlined std::arch::x86_64::_mm512_and_si512) {
// MIR-NEXT:                          let mut _102: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _103: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _104: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 44 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                          let mut _105: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _106: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                          let mut _107: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _12 = copy (*_1)[0 of 1];
// MIR-NEXT:          _21 = copy (*_1)[1 of 2];
// MIR-NEXT:          _19 = copy (*_1)[2 of 3];
// MIR-NEXT:          _15 = copy (*_1)[3 of 4];
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = copy _21;
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          _43 = std::arch::x86_64::__m512i::as_i32x16(move _12) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageLive(_105);
// MIR-NEXT:          StorageLive(_106);
// MIR-NEXT:          _106 = std::arch::x86_64::__m512i::as_i32x16(move _26) -> [return: bb65, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = std::arch::x86_64::__m512i::as_i32x16(move _2) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          _42 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _43, move _44) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          _12 = move _42 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy _12;
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          _46 = std::arch::x86_64::__m512i::as_i32x16(move _15) -> [return: bb5, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          _47 = std::arch::x86_64::__m512i::as_i32x16(move _3) -> [return: bb6, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          _45 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _46, move _47) -> [return: bb7, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          _15 = move _45 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _15;
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          _49 = std::arch::x86_64::__m512i::as_u32x16(move _5) -> [return: bb8, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          _50 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb9, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          _48 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _49, move _50) -> [return: bb10, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          _4 = move _48 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          _52 = std::arch::x86_64::__m512i::as_u32x16(move _15) -> [return: bb11, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb11: {
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          _53 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb12, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb12: {
// MIR-NEXT:          _51 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _52, move _53) -> [return: bb13, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb13: {
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          _6 = move _51 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          StorageLive(_55);
// MIR-NEXT:          _55 = std::arch::x86_64::__m512i::as_i32x16(move _4) -> [return: bb14, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb14: {
// MIR-NEXT:          StorageLive(_56);
// MIR-NEXT:          _56 = std::arch::x86_64::__m512i::as_i32x16(move _6) -> [return: bb15, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb15: {
// MIR-NEXT:          _54 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _55, move _56) -> [return: bb16, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb16: {
// MIR-NEXT:          StorageDead(_56);
// MIR-NEXT:          StorageDead(_55);
// MIR-NEXT:          _15 = move _54 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _15;
// MIR-NEXT:          StorageLive(_57);
// MIR-NEXT:          StorageLive(_58);
// MIR-NEXT:          _58 = std::arch::x86_64::__m512i::as_i32x16(move _19) -> [return: bb17, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb17: {
// MIR-NEXT:          StorageLive(_59);
// MIR-NEXT:          _59 = std::arch::x86_64::__m512i::as_i32x16(move _7) -> [return: bb18, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb18: {
// MIR-NEXT:          _57 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _58, move _59) -> [return: bb19, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb19: {
// MIR-NEXT:          StorageDead(_59);
// MIR-NEXT:          StorageDead(_58);
// MIR-NEXT:          _19 = move _57 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_57);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _19;
// MIR-NEXT:          StorageLive(_60);
// MIR-NEXT:          StorageLive(_61);
// MIR-NEXT:          _61 = std::arch::x86_64::__m512i::as_i32x16(move _21) -> [return: bb20, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb20: {
// MIR-NEXT:          StorageLive(_62);
// MIR-NEXT:          _62 = std::arch::x86_64::__m512i::as_i32x16(move _8) -> [return: bb21, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb21: {
// MIR-NEXT:          _60 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _61, move _62) -> [return: bb22, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb22: {
// MIR-NEXT:          StorageDead(_62);
// MIR-NEXT:          StorageDead(_61);
// MIR-NEXT:          _21 = move _60 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_60);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _21;
// MIR-NEXT:          StorageLive(_63);
// MIR-NEXT:          StorageLive(_64);
// MIR-NEXT:          _64 = std::arch::x86_64::__m512i::as_u32x16(move _10) -> [return: bb23, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb23: {
// MIR-NEXT:          StorageLive(_65);
// MIR-NEXT:          _65 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb24, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb24: {
// MIR-NEXT:          _63 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _64, move _65) -> [return: bb25, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb25: {
// MIR-NEXT:          StorageDead(_65);
// MIR-NEXT:          StorageDead(_64);
// MIR-NEXT:          _9 = move _63 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_63);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_66);
// MIR-NEXT:          StorageLive(_67);
// MIR-NEXT:          _67 = std::arch::x86_64::__m512i::as_u32x16(move _21) -> [return: bb26, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb26: {
// MIR-NEXT:          StorageLive(_68);
// MIR-NEXT:          _68 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb27, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb27: {
// MIR-NEXT:          _66 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _67, move _68) -> [return: bb28, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb28: {
// MIR-NEXT:          StorageDead(_68);
// MIR-NEXT:          StorageDead(_67);
// MIR-NEXT:          _11 = move _66 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_66);
// MIR-NEXT:          StorageLive(_69);
// MIR-NEXT:          StorageLive(_70);
// MIR-NEXT:          _70 = std::arch::x86_64::__m512i::as_i32x16(move _9) -> [return: bb29, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb29: {
// MIR-NEXT:          StorageLive(_71);
// MIR-NEXT:          _71 = std::arch::x86_64::__m512i::as_i32x16(move _11) -> [return: bb30, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb30: {
// MIR-NEXT:          _69 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _70, move _71) -> [return: bb31, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb31: {
// MIR-NEXT:          StorageDead(_71);
// MIR-NEXT:          StorageDead(_70);
// MIR-NEXT:          _21 = move _69 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_69);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _21;
// MIR-NEXT:          StorageLive(_72);
// MIR-NEXT:          StorageLive(_73);
// MIR-NEXT:          _73 = std::arch::x86_64::__m512i::as_i32x16(move _12) -> [return: bb32, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb32: {
// MIR-NEXT:          StorageLive(_74);
// MIR-NEXT:          _74 = std::arch::x86_64::__m512i::as_i32x16(move _13) -> [return: bb33, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb33: {
// MIR-NEXT:          _72 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _73, move _74) -> [return: bb34, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb34: {
// MIR-NEXT:          StorageDead(_74);
// MIR-NEXT:          StorageDead(_73);
// MIR-NEXT:          _12 = move _72 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_72);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _12;
// MIR-NEXT:          StorageLive(_75);
// MIR-NEXT:          StorageLive(_76);
// MIR-NEXT:          _76 = std::arch::x86_64::__m512i::as_i32x16(move _15) -> [return: bb35, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb35: {
// MIR-NEXT:          StorageLive(_77);
// MIR-NEXT:          _77 = std::arch::x86_64::__m512i::as_i32x16(move _14) -> [return: bb36, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb36: {
// MIR-NEXT:          _75 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _76, move _77) -> [return: bb37, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb37: {
// MIR-NEXT:          StorageDead(_77);
// MIR-NEXT:          StorageDead(_76);
// MIR-NEXT:          _15 = move _75 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_75);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy _15;
// MIR-NEXT:          StorageLive(_78);
// MIR-NEXT:          StorageLive(_79);
// MIR-NEXT:          _79 = std::arch::x86_64::__m512i::as_u32x16(move _17) -> [return: bb38, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb38: {
// MIR-NEXT:          StorageLive(_80);
// MIR-NEXT:          _80 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb39, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb39: {
// MIR-NEXT:          _78 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _79, move _80) -> [return: bb40, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb40: {
// MIR-NEXT:          StorageDead(_80);
// MIR-NEXT:          StorageDead(_79);
// MIR-NEXT:          _16 = move _78 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_78);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          StorageLive(_81);
// MIR-NEXT:          StorageLive(_82);
// MIR-NEXT:          _82 = std::arch::x86_64::__m512i::as_u32x16(move _15) -> [return: bb41, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb41: {
// MIR-NEXT:          StorageLive(_83);
// MIR-NEXT:          _83 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb42, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb42: {
// MIR-NEXT:          _81 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _82, move _83) -> [return: bb43, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb43: {
// MIR-NEXT:          StorageDead(_83);
// MIR-NEXT:          StorageDead(_82);
// MIR-NEXT:          _18 = move _81 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_81);
// MIR-NEXT:          StorageLive(_84);
// MIR-NEXT:          StorageLive(_85);
// MIR-NEXT:          _85 = std::arch::x86_64::__m512i::as_i32x16(move _16) -> [return: bb44, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb44: {
// MIR-NEXT:          StorageLive(_86);
// MIR-NEXT:          _86 = std::arch::x86_64::__m512i::as_i32x16(move _18) -> [return: bb45, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb45: {
// MIR-NEXT:          _84 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _85, move _86) -> [return: bb46, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb46: {
// MIR-NEXT:          StorageDead(_86);
// MIR-NEXT:          StorageDead(_85);
// MIR-NEXT:          _15 = move _84 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_84);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_87);
// MIR-NEXT:          StorageLive(_88);
// MIR-NEXT:          _88 = std::arch::x86_64::__m512i::as_i32x16(move _19) -> [return: bb47, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb47: {
// MIR-NEXT:          StorageLive(_89);
// MIR-NEXT:          _89 = std::arch::x86_64::__m512i::as_i32x16(move _15) -> [return: bb48, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb48: {
// MIR-NEXT:          _87 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _88, move _89) -> [return: bb49, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb49: {
// MIR-NEXT:          StorageDead(_89);
// MIR-NEXT:          StorageDead(_88);
// MIR-NEXT:          _19 = move _87 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_87);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _19;
// MIR-NEXT:          StorageLive(_90);
// MIR-NEXT:          StorageLive(_91);
// MIR-NEXT:          _91 = std::arch::x86_64::__m512i::as_i32x16(move _21) -> [return: bb50, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb50: {
// MIR-NEXT:          StorageLive(_92);
// MIR-NEXT:          _92 = std::arch::x86_64::__m512i::as_i32x16(move _20) -> [return: bb51, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb51: {
// MIR-NEXT:          _90 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _91, move _92) -> [return: bb52, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb52: {
// MIR-NEXT:          StorageDead(_92);
// MIR-NEXT:          StorageDead(_91);
// MIR-NEXT:          _21 = move _90 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_90);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = copy _21;
// MIR-NEXT:          StorageLive(_93);
// MIR-NEXT:          StorageLive(_94);
// MIR-NEXT:          _94 = std::arch::x86_64::__m512i::as_u32x16(move _23) -> [return: bb53, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb53: {
// MIR-NEXT:          StorageLive(_95);
// MIR-NEXT:          _95 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb54, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb54: {
// MIR-NEXT:          _93 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _94, move _95) -> [return: bb55, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb55: {
// MIR-NEXT:          StorageDead(_95);
// MIR-NEXT:          StorageDead(_94);
// MIR-NEXT:          _22 = move _93 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_93);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          StorageLive(_96);
// MIR-NEXT:          StorageLive(_97);
// MIR-NEXT:          _97 = std::arch::x86_64::__m512i::as_u32x16(move _21) -> [return: bb56, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb56: {
// MIR-NEXT:          StorageLive(_98);
// MIR-NEXT:          _98 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb57, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb57: {
// MIR-NEXT:          _96 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _97, move _98) -> [return: bb58, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb58: {
// MIR-NEXT:          StorageDead(_98);
// MIR-NEXT:          StorageDead(_97);
// MIR-NEXT:          _24 = move _96 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_96);
// MIR-NEXT:          StorageLive(_99);
// MIR-NEXT:          StorageLive(_100);
// MIR-NEXT:          _100 = std::arch::x86_64::__m512i::as_i32x16(move _22) -> [return: bb59, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb59: {
// MIR-NEXT:          StorageLive(_101);
// MIR-NEXT:          _101 = std::arch::x86_64::__m512i::as_i32x16(move _24) -> [return: bb60, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb60: {
// MIR-NEXT:          _99 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _100, move _101) -> [return: bb61, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb61: {
// MIR-NEXT:          StorageDead(_101);
// MIR-NEXT:          StorageDead(_100);
// MIR-NEXT:          _21 = move _99 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_99);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = copy _12;
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy _21;
// MIR-NEXT:          StorageLive(_102);
// MIR-NEXT:          StorageLive(_103);
// MIR-NEXT:          _103 = std::arch::x86_64::__m512i::as_i32x16(move _27) -> [return: bb62, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb62: {
// MIR-NEXT:          StorageLive(_104);
// MIR-NEXT:          _104 = std::arch::x86_64::__m512i::as_i32x16(move _28) -> [return: bb63, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb63: {
// MIR-NEXT:          _102 = std::intrinsics::simd::simd_and::<core::core_arch::simd::Simd<i32, 16>>(move _103, move _104) -> [return: bb64, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb64: {
// MIR-NEXT:          StorageDead(_104);
// MIR-NEXT:          StorageDead(_103);
// MIR-NEXT:          _26 = move _102 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_102);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _12;
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          _31 = copy _19;
// MIR-NEXT:          _29 = std::arch::x86_64::_mm512_andnot_si512(move _30, move _31) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb65: {
// MIR-NEXT:          StorageLive(_107);
// MIR-NEXT:          _107 = std::arch::x86_64::__m512i::as_i32x16(move _29) -> [return: bb66, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb66: {
// MIR-NEXT:          _105 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _106, move _107) -> [return: bb67, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb67: {
// MIR-NEXT:          StorageDead(_107);
// MIR-NEXT:          StorageDead(_106);
// MIR-NEXT:          _25 = move _105 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_105);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          _35 = copy _12;
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = copy _21;
// MIR-NEXT:          StorageLive(_108);
// MIR-NEXT:          StorageLive(_109);
// MIR-NEXT:          _109 = std::arch::x86_64::__m512i::as_i32x16(move _35) -> [return: bb68, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb68: {
// MIR-NEXT:          StorageLive(_110);
// MIR-NEXT:          _110 = std::arch::x86_64::__m512i::as_i32x16(move _36) -> [return: bb69, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb69: {
// MIR-NEXT:          _108 = std::intrinsics::simd::simd_and::<core::core_arch::simd::Simd<i32, 16>>(move _109, move _110) -> [return: bb70, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb70: {
// MIR-NEXT:          StorageDead(_110);
// MIR-NEXT:          StorageDead(_109);
// MIR-NEXT:          _34 = move _108 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_108);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _12;
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          _39 = copy _19;
// MIR-NEXT:          StorageLive(_111);
// MIR-NEXT:          StorageLive(_112);
// MIR-NEXT:          _112 = std::arch::x86_64::__m512i::as_i32x16(move _38) -> [return: bb71, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb71: {
// MIR-NEXT:          StorageLive(_113);
// MIR-NEXT:          _113 = std::arch::x86_64::__m512i::as_i32x16(move _39) -> [return: bb72, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb72: {
// MIR-NEXT:          _111 = std::intrinsics::simd::simd_and::<core::core_arch::simd::Simd<i32, 16>>(move _112, move _113) -> [return: bb73, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb73: {
// MIR-NEXT:          StorageDead(_113);
// MIR-NEXT:          StorageDead(_112);
// MIR-NEXT:          _37 = move _111 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_111);
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          StorageLive(_114);
// MIR-NEXT:          StorageLive(_115);
// MIR-NEXT:          _115 = std::arch::x86_64::__m512i::as_i32x16(move _34) -> [return: bb74, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb74: {
// MIR-NEXT:          StorageLive(_116);
// MIR-NEXT:          _116 = std::arch::x86_64::__m512i::as_i32x16(move _37) -> [return: bb75, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb75: {
// MIR-NEXT:          _114 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _115, move _116) -> [return: bb76, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb76: {
// MIR-NEXT:          StorageDead(_116);
// MIR-NEXT:          StorageDead(_115);
// MIR-NEXT:          _33 = move _114 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_114);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          _41 = copy _21;
// MIR-NEXT:          StorageLive(_117);
// MIR-NEXT:          StorageLive(_118);
// MIR-NEXT:          _118 = std::arch::x86_64::__m512i::as_i32x16(move _41) -> [return: bb77, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb77: {
// MIR-NEXT:          StorageLive(_119);
// MIR-NEXT:          _119 = std::arch::x86_64::__m512i::as_i32x16(move _19) -> [return: bb78, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb78: {
// MIR-NEXT:          _117 = std::intrinsics::simd::simd_and::<core::core_arch::simd::Simd<i32, 16>>(move _118, move _119) -> [return: bb79, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb79: {
// MIR-NEXT:          StorageDead(_119);
// MIR-NEXT:          StorageDead(_118);
// MIR-NEXT:          _40 = move _117 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_117);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageLive(_120);
// MIR-NEXT:          StorageLive(_121);
// MIR-NEXT:          _121 = std::arch::x86_64::__m512i::as_i32x16(move _33) -> [return: bb80, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb80: {
// MIR-NEXT:          StorageLive(_122);
// MIR-NEXT:          _122 = std::arch::x86_64::__m512i::as_i32x16(move _40) -> [return: bb81, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb81: {
// MIR-NEXT:          _120 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _121, move _122) -> [return: bb82, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb82: {
// MIR-NEXT:          StorageDead(_122);
// MIR-NEXT:          StorageDead(_121);
// MIR-NEXT:          _32 = move _120 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_120);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          (*_1)[0 of 1] = move _12;
// MIR-NEXT:          (*_1)[1 of 2] = move _21;
// MIR-NEXT:          (*_1)[2 of 3] = copy _25;
// MIR-NEXT:          (*_1)[3 of 4] = copy _32;
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// ASM-NEXT:      vmovdqu32 zmm0, zmmword ptr [rdi+0x40]
// ASM-NEXT:      vmovdqu32 zmm1, zmmword ptr [rdi]
// ASM-NEXT:      vmovdqu32 zmm3, zmmword ptr [rdi+0xc0]
// ASM-NEXT:      vmovdqu32 zmm2, zmmword ptr [rdi+0x80]
// ASM-NEXT:      vpaddd zmm1, zmm1, zmm0
// ASM-NEXT:      vpxord zmm3, zmm3, zmm1
// ASM-NEXT:      vprold zmm3, zmm3, 0x10
// ASM-NEXT:      vpaddd zmm2, zmm2, zmm3
// ASM-NEXT:      vpxord zmm4, zmm0, zmm2
// ASM-NEXT:      vprold zmm6, zmm4, 0xc
// ASM-NEXT:      vpaddd zmm14, zmm1, zmm6
// ASM-NEXT:      vpxord zmm10, zmm3, zmm14
// ASM-NEXT:      vprold zmm12, zmm10, 8
// ASM-NEXT:      vpaddd zmm0, zmm2, zmm12
// ASM-NEXT:      vpxord zmm1, zmm6, zmm0
// ASM-NEXT:      vprold zmm1, zmm1, 7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm14
// ASM-NEXT:      vmovdqa32 zmm2, zmm14
// ASM-NEXT:      vpternlogd zmm2, zmm1, zmm0, 0xca
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x40], zmm1
// ASM-NEXT:      vpternlogd zmm14, zmm0, zmm1, 0xe8
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x80], zmm2
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0xc0], zmm14
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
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
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2400
// MCA-NEXT:      Total Cycles: 715
// MCA-NEXT:      Total uOps: 3500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.90
// MCA-NEXT:      IPC: 3.36
// MCA-NEXT:      Block RThroughput: 5.8
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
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
