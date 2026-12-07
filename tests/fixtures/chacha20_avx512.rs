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

// CT-LABEL: {{.*}}chacha20_double_round_x16:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT-NOT: rbp
// CT: vpaddd zmm
// CT: vpxord zmm
// CT: vprold zmm
// CT: vzeroupper
// CT: ret
//
// CT-LABEL: {{.*}}chacha20_qr_x16_and_ch_maj:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: vpaddd zmm
// CT: vpxord zmm
// CT: vprold zmm
// CT: vpternlogd zmm
// CT: vzeroupper
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn add_chacha_constant(_1: &mut std::arch::x86_64::__m512i) -> () {
// MIR-NEXT:      debug s => _1;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _2: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _3: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _4: std::arch::x86_64::__m512i;
// MIR-NEXT:      scope 1 (inlined std::arch::x86_64::_mm512_set1_epi32) {
// MIR-NEXT:          let mut _5: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:          let mut _6: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:          let mut _7: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:          let mut _8: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy (*_1);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = core::core_arch::simd::Simd::<i32, 16>::splat(const 1634760805_i32) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          _4 = move _5 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = std::arch::x86_64::__m512i::as_i32x16(move _3) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = std::arch::x86_64::__m512i::as_i32x16(move _4) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          _6 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _7, move _8) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          _2 = move _6 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          (*_1) = move _2;
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn chacha20_double_round_x16(_1: &mut [std::arch::x86_64::__m512i; 16]) -> () {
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
// MIR-NEXT:      let mut _25: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _26: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _27: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _28: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _29: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _30: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _31: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _32: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _33: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _34: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _35: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _36: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _37: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _38: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _39: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _40: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _41: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _42: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _43: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _44: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _45: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _46: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _47: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _48: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _49: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _50: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _51: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _52: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _53: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _54: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _55: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _56: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _57: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _58: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _59: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _60: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _61: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _62: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _63: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _64: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _65: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _66: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _67: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _68: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _69: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _70: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _71: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _72: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _73: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _74: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _75: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _76: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _77: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _78: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _79: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _80: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _81: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _82: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _83: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _84: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _85: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _86: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _87: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _88: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _89: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _90: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _91: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _92: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _93: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _94: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _95: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _96: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _97: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _98: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _99: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _100: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _101: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _102: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _103: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _104: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _105: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _106: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _107: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _108: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _109: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _110: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _111: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _112: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _113: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _114: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _115: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _116: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _117: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _118: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _119: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _120: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _121: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _122: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _123: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _124: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _125: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _126: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _127: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _128: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _129: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _130: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _131: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _132: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _133: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _134: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _135: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _136: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _137: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _138: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _139: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _140: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _141: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _142: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _143: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _144: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _145: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _146: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _147: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _148: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _149: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _150: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _151: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _152: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _153: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _154: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _155: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _156: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _157: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _158: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _159: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _160: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _161: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _162: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _163: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _164: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _165: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _166: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _167: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _168: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _169: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _170: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _171: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _172: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _173: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _174: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _175: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _176: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _177: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _178: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _179: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _180: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _181: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _182: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _183: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _184: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _185: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _186: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _187: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _188: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _189: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _190: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _191: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _192: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _193: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _194: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _195: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _196: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _197: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _198: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _199: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _200: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _201: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _202: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _203: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _204: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _205: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _206: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _207: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _208: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _209: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _210: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _211: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _212: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _213: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _214: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _215: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _216: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _217: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _218: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _219: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _220: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _221: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _222: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _223: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _224: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _225: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _226: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _227: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _228: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _229: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _230: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _231: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _232: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _233: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _234: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _235: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _236: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _237: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _238: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _239: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _240: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _241: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _242: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _243: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _244: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _245: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _246: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _247: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _248: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _249: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _250: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _251: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _252: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _253: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _254: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _255: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _256: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _257: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _258: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _259: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _260: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _261: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _262: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _263: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _264: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _265: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _266: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _267: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _268: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _269: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _270: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _271: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _272: std::arch::x86_64::__m512i;
// MIR-NEXT:      let mut _273: std::arch::x86_64::__m512i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug x0 => _146;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug x1 => _182;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug x2 => _218;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug x3 => _254;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug x4 => _266;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug x5 => _158;
// MIR-NEXT:                              scope 7 {
// MIR-NEXT:                                  debug x6 => _194;
// MIR-NEXT:                                  scope 8 {
// MIR-NEXT:                                      debug x7 => _230;
// MIR-NEXT:                                      scope 9 {
// MIR-NEXT:                                          debug x8 => _228;
// MIR-NEXT:                                          scope 10 {
// MIR-NEXT:                                              debug x9 => _264;
// MIR-NEXT:                                              scope 11 {
// MIR-NEXT:                                                  debug x10 => _156;
// MIR-NEXT:                                                  scope 12 {
// MIR-NEXT:                                                      debug x11 => _192;
// MIR-NEXT:                                                      scope 13 {
// MIR-NEXT:                                                          debug x12 => _184;
// MIR-NEXT:                                                          scope 14 {
// MIR-NEXT:                                                              debug x13 => _220;
// MIR-NEXT:                                                              scope 15 {
// MIR-NEXT:                                                                  debug x14 => _256;
// MIR-NEXT:                                                                  scope 16 {
// MIR-NEXT:                                                                      debug x15 => _148;
// MIR-NEXT:                                                                      scope 17 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _274: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _275: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _276: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 18 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _277: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _278: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _279: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 19 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _280: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _281: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _282: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 20 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 21 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 22 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _283: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _284: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _285: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 23 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _286: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _287: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _288: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 24 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 25 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 26 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _289: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _290: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _291: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 27 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _292: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _293: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _294: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 28 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _295: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _296: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _297: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 29 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _298: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _299: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _300: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 30 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 31 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 32 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _301: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _302: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _303: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 33 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _304: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _305: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _306: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 34 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 35 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 36 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _307: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _308: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _309: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 37 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _310: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _311: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _312: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 38 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _313: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _314: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _315: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 39 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _316: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _317: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _318: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 40 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 41 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 42 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _319: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _320: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _321: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 43 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _322: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _323: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _324: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 44 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 45 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 46 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _325: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _326: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _327: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 47 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _328: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _329: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _330: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 48 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _331: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _332: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _333: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 49 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _334: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _335: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _336: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 50 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 51 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 52 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _337: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _338: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _339: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 53 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _340: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _341: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _342: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 54 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 55 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 56 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _343: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _344: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _345: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 57 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _346: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _347: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _348: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 58 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _349: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _350: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _351: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 59 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _352: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _353: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _354: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 60 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 61 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 62 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _355: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _356: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _357: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 63 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _358: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _359: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _360: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 64 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 65 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 66 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _361: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _362: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _363: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 67 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _364: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _365: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _366: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 68 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _367: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _368: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _369: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 69 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _370: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _371: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _372: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 70 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 71 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 72 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _373: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _374: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _375: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 73 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _376: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _377: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _378: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 74 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 75 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 76 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _379: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _380: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _381: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 77 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _382: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _383: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _384: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 78 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _385: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _386: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _387: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 79 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _388: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _389: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _390: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 80 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 81 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 82 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _391: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _392: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _393: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 83 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _394: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _395: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _396: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 84 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 85 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 86 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _397: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _398: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _399: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 87 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _400: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _401: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _402: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 88 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _403: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _404: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _405: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 89 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _406: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _407: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _408: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 90 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 91 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 92 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _409: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _410: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _411: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 93 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _412: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _413: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _414: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 94 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 95 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 96 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _415: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _416: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _417: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 97 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _418: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _419: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _420: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 98 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _421: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _422: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _423: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 99 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _424: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _425: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _426: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 100 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 101 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 102 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _427: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _428: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _429: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 103 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _430: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _431: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _432: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 104 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 105 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 106 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _433: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _434: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _435: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 107 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _436: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _437: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _438: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 108 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _439: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _440: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _441: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 109 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _442: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _443: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _444: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 110 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 111 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 112 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _445: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _446: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _447: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 113 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _448: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _449: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _450: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 114 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 115 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 116 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _451: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _452: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _453: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 117 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _454: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _455: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _456: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 118 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _457: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _458: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _459: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 119 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _460: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _461: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _462: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 120 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 121 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 122 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _463: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _464: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _465: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 123 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _466: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _467: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _468: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 124 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 125 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 126 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _469: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _470: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _471: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 127 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _472: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _473: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _474: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 128 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _475: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _476: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _477: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 129 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _478: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _479: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _480: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 130 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 131 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 132 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _481: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _482: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _483: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 133 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _484: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _485: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _486: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 134 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 135 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 136 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _487: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _488: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _489: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 137 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _490: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _491: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _492: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 138 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _493: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _494: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _495: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 139 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _496: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _497: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _498: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 140 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 141 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 142 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _499: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _500: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _501: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 143 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _502: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _503: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _504: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 144 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 145 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 146 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _505: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _506: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _507: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 147 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _508: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _509: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _510: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 148 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _511: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _512: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _513: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 149 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _514: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _515: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _516: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 150 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 151 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 152 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _517: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _518: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _519: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 153 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _520: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _521: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _522: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 154 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 155 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 156 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _523: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _524: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _525: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 157 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _526: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _527: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _528: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 158 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _529: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _530: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _531: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 159 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _532: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _533: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _534: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 160 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 161 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 162 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _535: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _536: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _537: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 163 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _538: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _539: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _540: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 164 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 165 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 166 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _541: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _542: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _543: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 167 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _544: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _545: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _546: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 168 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _547: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _548: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _549: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 169 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _550: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _551: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _552: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 170 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 171 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 172 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _553: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _554: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _555: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 173 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _556: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _557: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _558: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 174 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 175 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 176 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _559: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _560: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _561: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 177 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _562: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _563: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _564: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 178 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _565: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _566: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _567: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 179 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _568: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _569: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _570: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 180 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 181 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 182 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _571: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _572: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _573: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 183 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _574: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _575: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _576: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 184 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 185 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 186 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _577: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _578: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _579: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 187 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _580: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _581: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _582: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 188 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _583: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _584: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _585: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 189 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _586: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _587: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _588: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 190 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 191 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 192 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _589: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _590: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _591: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 193 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _592: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _593: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _594: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 194 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 195 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 196 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _595: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _596: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _597: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 197 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _598: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _599: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _600: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 198 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _601: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _602: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _603: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 199 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _604: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _605: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _606: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 200 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 201 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 202 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _607: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _608: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _609: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 203 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _610: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _611: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _612: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 204 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 205 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 206 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _613: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _614: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _615: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 207 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _616: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _617: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _618: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 208 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _619: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _620: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _621: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 209 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _622: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _623: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _624: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 210 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 211 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 212 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _625: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _626: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _627: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 213 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _628: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _629: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _630: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 214 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 215 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 216 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _631: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _632: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _633: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 217 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _634: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _635: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _636: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 218 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _637: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _638: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _639: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 219 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _640: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _641: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _642: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 220 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 221 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 222 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _643: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _644: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _645: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 223 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _646: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _647: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _648: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 224 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 225 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 226 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _649: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _650: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _651: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 227 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _652: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _653: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _654: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 228 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _655: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _656: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _657: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 229 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _658: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _659: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _660: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 230 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 231 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 232 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _661: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _662: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _663: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 233 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _664: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _665: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _666: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 234 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 235 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 236 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _667: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _668: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _669: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 237 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _670: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _671: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _672: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 238 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _673: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _674: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _675: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 239 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _676: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _677: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _678: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 240 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 241 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 242 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _679: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _680: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _681: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 243 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _682: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _683: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _684: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 244 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 245 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 246 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _685: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _686: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _687: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 247 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _688: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _689: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _690: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 248 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _691: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _692: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _693: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 249 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _694: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _695: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _696: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 250 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 251 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 252 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _697: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _698: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _699: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 253 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _700: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _701: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _702: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 254 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 255 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 256 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _703: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _704: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _705: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 257 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _706: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _707: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _708: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 258 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _709: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _710: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _711: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 259 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _712: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _713: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _714: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 260 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 261 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 262 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _715: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _716: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _717: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 263 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _718: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _719: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _720: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 264 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 265 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 266 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _721: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _722: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _723: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 267 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _724: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _725: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _726: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 268 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _727: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _728: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _729: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 269 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _730: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _731: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _732: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 270 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 271 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 272 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _733: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _734: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _735: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 273 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _736: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _737: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _738: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 274 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 275 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 276 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _739: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _740: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _741: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 277 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _742: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _743: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _744: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 278 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _745: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _746: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _747: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 279 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _748: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _749: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _750: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 280 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 281 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 282 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _751: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _752: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _753: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 283 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _754: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _755: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _756: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 284 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 285 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 286 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _757: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _758: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _759: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 287 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _760: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _761: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _762: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 288 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _763: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _764: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _765: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 289 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _766: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _767: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _768: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 290 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 291 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 292 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _769: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _770: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _771: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 293 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _772: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _773: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _774: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 294 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 295 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 296 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _775: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _776: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _777: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 297 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _778: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _779: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _780: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 298 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _781: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _782: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _783: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 299 (inlined std::arch::x86_64::_mm512_slli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _784: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _785: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _786: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 300 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 301 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 302 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _787: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _788: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _789: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 303 (inlined std::arch::x86_64::_mm512_srli_epi32::<16>) {
// MIR-NEXT:                                                                          let mut _790: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _791: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _792: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 304 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 305 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 306 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _793: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _794: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _795: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 307 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _796: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _797: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _798: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 308 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _799: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _800: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _801: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 309 (inlined std::arch::x86_64::_mm512_slli_epi32::<12>) {
// MIR-NEXT:                                                                          let mut _802: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _803: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _804: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 310 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 311 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 312 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _805: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _806: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _807: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 313 (inlined std::arch::x86_64::_mm512_srli_epi32::<20>) {
// MIR-NEXT:                                                                          let mut _808: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _809: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _810: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 314 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 315 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 316 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _811: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _812: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _813: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 317 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _814: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _815: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _816: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 318 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _817: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _818: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _819: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 319 (inlined std::arch::x86_64::_mm512_slli_epi32::<8>) {
// MIR-NEXT:                                                                          let mut _820: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _821: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _822: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 320 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 321 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 322 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _823: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _824: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _825: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 323 (inlined std::arch::x86_64::_mm512_srli_epi32::<24>) {
// MIR-NEXT:                                                                          let mut _826: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _827: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _828: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 324 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 325 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 326 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _829: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _830: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _831: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 327 (inlined std::arch::x86_64::_mm512_add_epi32) {
// MIR-NEXT:                                                                          let mut _832: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _833: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _834: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 328 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _835: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _836: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _837: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 329 (inlined std::arch::x86_64::_mm512_slli_epi32::<7>) {
// MIR-NEXT:                                                                          let mut _838: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _839: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _840: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 330 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 331 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 332 (inlined std::arch::x86_64::_mm512_xor_si512) {
// MIR-NEXT:                                                                          let mut _841: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _842: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _843: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 333 (inlined std::arch::x86_64::_mm512_srli_epi32::<25>) {
// MIR-NEXT:                                                                          let mut _844: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _845: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          let mut _846: core::core_arch::simd::Simd<u32, 16>;
// MIR-NEXT:                                                                          scope 334 {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 335 (inlined std::arch::x86_64::_mm512_setzero_si512) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                      scope 336 (inlined std::arch::x86_64::_mm512_or_si512) {
// MIR-NEXT:                                                                          let mut _847: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _848: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                          let mut _849: core::core_arch::simd::Simd<i32, 16>;
// MIR-NEXT:                                                                      }
// MIR-NEXT:                                                                  }
// MIR-NEXT:                                                              }
// MIR-NEXT:                                                          }
// MIR-NEXT:                                                      }
// MIR-NEXT:                                                  }
// MIR-NEXT:                                              }
// MIR-NEXT:                                          }
// MIR-NEXT:                                      }
// MIR-NEXT:                                  }
// MIR-NEXT:                              }
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _146 = copy (*_1)[0 of 1];
// MIR-NEXT:          _182 = copy (*_1)[1 of 2];
// MIR-NEXT:          _218 = copy (*_1)[2 of 3];
// MIR-NEXT:          _254 = copy (*_1)[3 of 4];
// MIR-NEXT:          _266 = copy (*_1)[4 of 5];
// MIR-NEXT:          _158 = copy (*_1)[5 of 6];
// MIR-NEXT:          _194 = copy (*_1)[6 of 7];
// MIR-NEXT:          _230 = copy (*_1)[7 of 8];
// MIR-NEXT:          _228 = copy (*_1)[8 of 9];
// MIR-NEXT:          _264 = copy (*_1)[9 of 10];
// MIR-NEXT:          _156 = copy (*_1)[10 of 11];
// MIR-NEXT:          _192 = copy (*_1)[11 of 12];
// MIR-NEXT:          _184 = copy (*_1)[12 of 13];
// MIR-NEXT:          _220 = copy (*_1)[13 of 14];
// MIR-NEXT:          _256 = copy (*_1)[14 of 15];
// MIR-NEXT:          _148 = copy (*_1)[15 of 16];
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = copy _266;
// MIR-NEXT:          StorageLive(_274);
// MIR-NEXT:          StorageLive(_275);
// MIR-NEXT:          _275 = std::arch::x86_64::__m512i::as_i32x16(move _146) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_276);
// MIR-NEXT:          _276 = std::arch::x86_64::__m512i::as_i32x16(move _2) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _274 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _275, move _276) -> [return: bb3, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_276);
// MIR-NEXT:          StorageDead(_275);
// MIR-NEXT:          _146 = move _274 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_274);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _184;
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _146;
// MIR-NEXT:          StorageLive(_277);
// MIR-NEXT:          StorageLive(_278);
// MIR-NEXT:          _278 = std::arch::x86_64::__m512i::as_i32x16(move _5) -> [return: bb4, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageLive(_279);
// MIR-NEXT:          _279 = std::arch::x86_64::__m512i::as_i32x16(move _6) -> [return: bb5, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          _277 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _278, move _279) -> [return: bb6, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_279);
// MIR-NEXT:          StorageDead(_278);
// MIR-NEXT:          _4 = move _277 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_277);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_280);
// MIR-NEXT:          StorageLive(_281);
// MIR-NEXT:          _281 = std::arch::x86_64::__m512i::as_u32x16(move _4) -> [return: bb7, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageLive(_282);
// MIR-NEXT:          _282 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb8, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          _280 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _281, move _282) -> [return: bb9, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageDead(_282);
// MIR-NEXT:          StorageDead(_281);
// MIR-NEXT:          _3 = move _280 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_280);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy _146;
// MIR-NEXT:          StorageLive(_283);
// MIR-NEXT:          StorageLive(_284);
// MIR-NEXT:          _284 = std::arch::x86_64::__m512i::as_i32x16(move _184) -> [return: bb10, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          StorageLive(_285);
// MIR-NEXT:          _285 = std::arch::x86_64::__m512i::as_i32x16(move _9) -> [return: bb11, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb11: {
// MIR-NEXT:          _283 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _284, move _285) -> [return: bb12, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb12: {
// MIR-NEXT:          StorageDead(_285);
// MIR-NEXT:          StorageDead(_284);
// MIR-NEXT:          _8 = move _283 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_283);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_286);
// MIR-NEXT:          StorageLive(_287);
// MIR-NEXT:          _287 = std::arch::x86_64::__m512i::as_u32x16(move _8) -> [return: bb13, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb13: {
// MIR-NEXT:          StorageLive(_288);
// MIR-NEXT:          _288 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb14, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb14: {
// MIR-NEXT:          _286 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _287, move _288) -> [return: bb15, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb15: {
// MIR-NEXT:          StorageDead(_288);
// MIR-NEXT:          StorageDead(_287);
// MIR-NEXT:          _7 = move _286 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_286);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_289);
// MIR-NEXT:          StorageLive(_290);
// MIR-NEXT:          _290 = std::arch::x86_64::__m512i::as_i32x16(move _3) -> [return: bb16, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb16: {
// MIR-NEXT:          StorageLive(_291);
// MIR-NEXT:          _291 = std::arch::x86_64::__m512i::as_i32x16(move _7) -> [return: bb17, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb17: {
// MIR-NEXT:          _289 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _290, move _291) -> [return: bb18, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb18: {
// MIR-NEXT:          StorageDead(_291);
// MIR-NEXT:          StorageDead(_290);
// MIR-NEXT:          _184 = move _289 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_289);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _184;
// MIR-NEXT:          StorageLive(_292);
// MIR-NEXT:          StorageLive(_293);
// MIR-NEXT:          _293 = std::arch::x86_64::__m512i::as_i32x16(move _228) -> [return: bb19, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb19: {
// MIR-NEXT:          StorageLive(_294);
// MIR-NEXT:          _294 = std::arch::x86_64::__m512i::as_i32x16(move _10) -> [return: bb20, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb20: {
// MIR-NEXT:          _292 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _293, move _294) -> [return: bb21, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb21: {
// MIR-NEXT:          StorageDead(_294);
// MIR-NEXT:          StorageDead(_293);
// MIR-NEXT:          _228 = move _292 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_292);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _266;
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _228;
// MIR-NEXT:          StorageLive(_295);
// MIR-NEXT:          StorageLive(_296);
// MIR-NEXT:          _296 = std::arch::x86_64::__m512i::as_i32x16(move _13) -> [return: bb22, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb22: {
// MIR-NEXT:          StorageLive(_297);
// MIR-NEXT:          _297 = std::arch::x86_64::__m512i::as_i32x16(move _14) -> [return: bb23, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb23: {
// MIR-NEXT:          _295 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _296, move _297) -> [return: bb24, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb24: {
// MIR-NEXT:          StorageDead(_297);
// MIR-NEXT:          StorageDead(_296);
// MIR-NEXT:          _12 = move _295 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_295);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_298);
// MIR-NEXT:          StorageLive(_299);
// MIR-NEXT:          _299 = std::arch::x86_64::__m512i::as_u32x16(move _12) -> [return: bb25, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb25: {
// MIR-NEXT:          StorageLive(_300);
// MIR-NEXT:          _300 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb26, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb26: {
// MIR-NEXT:          _298 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _299, move _300) -> [return: bb27, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb27: {
// MIR-NEXT:          StorageDead(_300);
// MIR-NEXT:          StorageDead(_299);
// MIR-NEXT:          _11 = move _298 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_298);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy _228;
// MIR-NEXT:          StorageLive(_301);
// MIR-NEXT:          StorageLive(_302);
// MIR-NEXT:          _302 = std::arch::x86_64::__m512i::as_i32x16(move _266) -> [return: bb28, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb28: {
// MIR-NEXT:          StorageLive(_303);
// MIR-NEXT:          _303 = std::arch::x86_64::__m512i::as_i32x16(move _17) -> [return: bb29, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb29: {
// MIR-NEXT:          _301 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _302, move _303) -> [return: bb30, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb30: {
// MIR-NEXT:          StorageDead(_303);
// MIR-NEXT:          StorageDead(_302);
// MIR-NEXT:          _16 = move _301 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_301);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_304);
// MIR-NEXT:          StorageLive(_305);
// MIR-NEXT:          _305 = std::arch::x86_64::__m512i::as_u32x16(move _16) -> [return: bb31, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb31: {
// MIR-NEXT:          StorageLive(_306);
// MIR-NEXT:          _306 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb32, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb32: {
// MIR-NEXT:          _304 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _305, move _306) -> [return: bb33, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb33: {
// MIR-NEXT:          StorageDead(_306);
// MIR-NEXT:          StorageDead(_305);
// MIR-NEXT:          _15 = move _304 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_304);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_307);
// MIR-NEXT:          StorageLive(_308);
// MIR-NEXT:          _308 = std::arch::x86_64::__m512i::as_i32x16(move _11) -> [return: bb34, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb34: {
// MIR-NEXT:          StorageLive(_309);
// MIR-NEXT:          _309 = std::arch::x86_64::__m512i::as_i32x16(move _15) -> [return: bb35, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb35: {
// MIR-NEXT:          _307 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _308, move _309) -> [return: bb36, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb36: {
// MIR-NEXT:          StorageDead(_309);
// MIR-NEXT:          StorageDead(_308);
// MIR-NEXT:          _266 = move _307 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_307);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = copy _266;
// MIR-NEXT:          StorageLive(_310);
// MIR-NEXT:          StorageLive(_311);
// MIR-NEXT:          _311 = std::arch::x86_64::__m512i::as_i32x16(move _146) -> [return: bb37, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb37: {
// MIR-NEXT:          StorageLive(_312);
// MIR-NEXT:          _312 = std::arch::x86_64::__m512i::as_i32x16(move _18) -> [return: bb38, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb38: {
// MIR-NEXT:          _310 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _311, move _312) -> [return: bb39, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb39: {
// MIR-NEXT:          StorageDead(_312);
// MIR-NEXT:          StorageDead(_311);
// MIR-NEXT:          _146 = move _310 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_310);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          _21 = copy _184;
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _146;
// MIR-NEXT:          StorageLive(_313);
// MIR-NEXT:          StorageLive(_314);
// MIR-NEXT:          _314 = std::arch::x86_64::__m512i::as_i32x16(move _21) -> [return: bb40, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb40: {
// MIR-NEXT:          StorageLive(_315);
// MIR-NEXT:          _315 = std::arch::x86_64::__m512i::as_i32x16(move _22) -> [return: bb41, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb41: {
// MIR-NEXT:          _313 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _314, move _315) -> [return: bb42, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb42: {
// MIR-NEXT:          StorageDead(_315);
// MIR-NEXT:          StorageDead(_314);
// MIR-NEXT:          _20 = move _313 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_313);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_316);
// MIR-NEXT:          StorageLive(_317);
// MIR-NEXT:          _317 = std::arch::x86_64::__m512i::as_u32x16(move _20) -> [return: bb43, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb43: {
// MIR-NEXT:          StorageLive(_318);
// MIR-NEXT:          _318 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb44, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb44: {
// MIR-NEXT:          _316 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _317, move _318) -> [return: bb45, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb45: {
// MIR-NEXT:          StorageDead(_318);
// MIR-NEXT:          StorageDead(_317);
// MIR-NEXT:          _19 = move _316 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_316);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = copy _146;
// MIR-NEXT:          StorageLive(_319);
// MIR-NEXT:          StorageLive(_320);
// MIR-NEXT:          _320 = std::arch::x86_64::__m512i::as_i32x16(move _184) -> [return: bb46, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb46: {
// MIR-NEXT:          StorageLive(_321);
// MIR-NEXT:          _321 = std::arch::x86_64::__m512i::as_i32x16(move _25) -> [return: bb47, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb47: {
// MIR-NEXT:          _319 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _320, move _321) -> [return: bb48, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb48: {
// MIR-NEXT:          StorageDead(_321);
// MIR-NEXT:          StorageDead(_320);
// MIR-NEXT:          _24 = move _319 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_319);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageLive(_322);
// MIR-NEXT:          StorageLive(_323);
// MIR-NEXT:          _323 = std::arch::x86_64::__m512i::as_u32x16(move _24) -> [return: bb49, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb49: {
// MIR-NEXT:          StorageLive(_324);
// MIR-NEXT:          _324 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb50, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb50: {
// MIR-NEXT:          _322 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _323, move _324) -> [return: bb51, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb51: {
// MIR-NEXT:          StorageDead(_324);
// MIR-NEXT:          StorageDead(_323);
// MIR-NEXT:          _23 = move _322 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_322);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageLive(_325);
// MIR-NEXT:          StorageLive(_326);
// MIR-NEXT:          _326 = std::arch::x86_64::__m512i::as_i32x16(move _19) -> [return: bb52, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb52: {
// MIR-NEXT:          StorageLive(_327);
// MIR-NEXT:          _327 = std::arch::x86_64::__m512i::as_i32x16(move _23) -> [return: bb53, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb53: {
// MIR-NEXT:          _325 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _326, move _327) -> [return: bb54, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb54: {
// MIR-NEXT:          StorageDead(_327);
// MIR-NEXT:          StorageDead(_326);
// MIR-NEXT:          _184 = move _325 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_325);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = copy _184;
// MIR-NEXT:          StorageLive(_328);
// MIR-NEXT:          StorageLive(_329);
// MIR-NEXT:          _329 = std::arch::x86_64::__m512i::as_i32x16(move _228) -> [return: bb55, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb55: {
// MIR-NEXT:          StorageLive(_330);
// MIR-NEXT:          _330 = std::arch::x86_64::__m512i::as_i32x16(move _26) -> [return: bb56, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb56: {
// MIR-NEXT:          _328 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _329, move _330) -> [return: bb57, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb57: {
// MIR-NEXT:          StorageDead(_330);
// MIR-NEXT:          StorageDead(_329);
// MIR-NEXT:          _228 = move _328 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_328);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = copy _266;
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _228;
// MIR-NEXT:          StorageLive(_331);
// MIR-NEXT:          StorageLive(_332);
// MIR-NEXT:          _332 = std::arch::x86_64::__m512i::as_i32x16(move _29) -> [return: bb58, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb58: {
// MIR-NEXT:          StorageLive(_333);
// MIR-NEXT:          _333 = std::arch::x86_64::__m512i::as_i32x16(move _30) -> [return: bb59, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb59: {
// MIR-NEXT:          _331 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _332, move _333) -> [return: bb60, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb60: {
// MIR-NEXT:          StorageDead(_333);
// MIR-NEXT:          StorageDead(_332);
// MIR-NEXT:          _28 = move _331 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_331);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_334);
// MIR-NEXT:          StorageLive(_335);
// MIR-NEXT:          _335 = std::arch::x86_64::__m512i::as_u32x16(move _28) -> [return: bb61, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb61: {
// MIR-NEXT:          StorageLive(_336);
// MIR-NEXT:          _336 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb62, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb62: {
// MIR-NEXT:          _334 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _335, move _336) -> [return: bb63, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb63: {
// MIR-NEXT:          StorageDead(_336);
// MIR-NEXT:          StorageDead(_335);
// MIR-NEXT:          _27 = move _334 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_334);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          _33 = copy _228;
// MIR-NEXT:          StorageLive(_337);
// MIR-NEXT:          StorageLive(_338);
// MIR-NEXT:          _338 = std::arch::x86_64::__m512i::as_i32x16(move _266) -> [return: bb64, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb64: {
// MIR-NEXT:          StorageLive(_339);
// MIR-NEXT:          _339 = std::arch::x86_64::__m512i::as_i32x16(move _33) -> [return: bb65, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb65: {
// MIR-NEXT:          _337 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _338, move _339) -> [return: bb66, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb66: {
// MIR-NEXT:          StorageDead(_339);
// MIR-NEXT:          StorageDead(_338);
// MIR-NEXT:          _32 = move _337 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_337);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageLive(_340);
// MIR-NEXT:          StorageLive(_341);
// MIR-NEXT:          _341 = std::arch::x86_64::__m512i::as_u32x16(move _32) -> [return: bb67, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb67: {
// MIR-NEXT:          StorageLive(_342);
// MIR-NEXT:          _342 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb68, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb68: {
// MIR-NEXT:          _340 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _341, move _342) -> [return: bb69, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb69: {
// MIR-NEXT:          StorageDead(_342);
// MIR-NEXT:          StorageDead(_341);
// MIR-NEXT:          _31 = move _340 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_340);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageLive(_343);
// MIR-NEXT:          StorageLive(_344);
// MIR-NEXT:          _344 = std::arch::x86_64::__m512i::as_i32x16(move _27) -> [return: bb70, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb70: {
// MIR-NEXT:          StorageLive(_345);
// MIR-NEXT:          _345 = std::arch::x86_64::__m512i::as_i32x16(move _31) -> [return: bb71, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb71: {
// MIR-NEXT:          _343 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _344, move _345) -> [return: bb72, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb72: {
// MIR-NEXT:          StorageDead(_345);
// MIR-NEXT:          StorageDead(_344);
// MIR-NEXT:          _266 = move _343 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_343);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = copy _158;
// MIR-NEXT:          StorageLive(_346);
// MIR-NEXT:          StorageLive(_347);
// MIR-NEXT:          _347 = std::arch::x86_64::__m512i::as_i32x16(move _182) -> [return: bb73, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb73: {
// MIR-NEXT:          StorageLive(_348);
// MIR-NEXT:          _348 = std::arch::x86_64::__m512i::as_i32x16(move _34) -> [return: bb74, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb74: {
// MIR-NEXT:          _346 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _347, move _348) -> [return: bb75, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb75: {
// MIR-NEXT:          StorageDead(_348);
// MIR-NEXT:          StorageDead(_347);
// MIR-NEXT:          _182 = move _346 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_346);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          _37 = copy _220;
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _182;
// MIR-NEXT:          StorageLive(_349);
// MIR-NEXT:          StorageLive(_350);
// MIR-NEXT:          _350 = std::arch::x86_64::__m512i::as_i32x16(move _37) -> [return: bb76, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb76: {
// MIR-NEXT:          StorageLive(_351);
// MIR-NEXT:          _351 = std::arch::x86_64::__m512i::as_i32x16(move _38) -> [return: bb77, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb77: {
// MIR-NEXT:          _349 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _350, move _351) -> [return: bb78, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb78: {
// MIR-NEXT:          StorageDead(_351);
// MIR-NEXT:          StorageDead(_350);
// MIR-NEXT:          _36 = move _349 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_349);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageLive(_352);
// MIR-NEXT:          StorageLive(_353);
// MIR-NEXT:          _353 = std::arch::x86_64::__m512i::as_u32x16(move _36) -> [return: bb79, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb79: {
// MIR-NEXT:          StorageLive(_354);
// MIR-NEXT:          _354 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb80, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb80: {
// MIR-NEXT:          _352 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _353, move _354) -> [return: bb81, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb81: {
// MIR-NEXT:          StorageDead(_354);
// MIR-NEXT:          StorageDead(_353);
// MIR-NEXT:          _35 = move _352 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_352);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          _41 = copy _182;
// MIR-NEXT:          StorageLive(_355);
// MIR-NEXT:          StorageLive(_356);
// MIR-NEXT:          _356 = std::arch::x86_64::__m512i::as_i32x16(move _220) -> [return: bb82, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb82: {
// MIR-NEXT:          StorageLive(_357);
// MIR-NEXT:          _357 = std::arch::x86_64::__m512i::as_i32x16(move _41) -> [return: bb83, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb83: {
// MIR-NEXT:          _355 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _356, move _357) -> [return: bb84, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb84: {
// MIR-NEXT:          StorageDead(_357);
// MIR-NEXT:          StorageDead(_356);
// MIR-NEXT:          _40 = move _355 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_355);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageLive(_358);
// MIR-NEXT:          StorageLive(_359);
// MIR-NEXT:          _359 = std::arch::x86_64::__m512i::as_u32x16(move _40) -> [return: bb85, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb85: {
// MIR-NEXT:          StorageLive(_360);
// MIR-NEXT:          _360 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb86, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb86: {
// MIR-NEXT:          _358 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _359, move _360) -> [return: bb87, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb87: {
// MIR-NEXT:          StorageDead(_360);
// MIR-NEXT:          StorageDead(_359);
// MIR-NEXT:          _39 = move _358 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_358);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          StorageLive(_361);
// MIR-NEXT:          StorageLive(_362);
// MIR-NEXT:          _362 = std::arch::x86_64::__m512i::as_i32x16(move _35) -> [return: bb88, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb88: {
// MIR-NEXT:          StorageLive(_363);
// MIR-NEXT:          _363 = std::arch::x86_64::__m512i::as_i32x16(move _39) -> [return: bb89, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb89: {
// MIR-NEXT:          _361 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _362, move _363) -> [return: bb90, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb90: {
// MIR-NEXT:          StorageDead(_363);
// MIR-NEXT:          StorageDead(_362);
// MIR-NEXT:          _220 = move _361 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_361);
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = copy _220;
// MIR-NEXT:          StorageLive(_364);
// MIR-NEXT:          StorageLive(_365);
// MIR-NEXT:          _365 = std::arch::x86_64::__m512i::as_i32x16(move _264) -> [return: bb91, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb91: {
// MIR-NEXT:          StorageLive(_366);
// MIR-NEXT:          _366 = std::arch::x86_64::__m512i::as_i32x16(move _42) -> [return: bb92, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb92: {
// MIR-NEXT:          _364 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _365, move _366) -> [return: bb93, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb93: {
// MIR-NEXT:          StorageDead(_366);
// MIR-NEXT:          StorageDead(_365);
// MIR-NEXT:          _264 = move _364 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_364);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          _45 = copy _158;
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          _46 = copy _264;
// MIR-NEXT:          StorageLive(_367);
// MIR-NEXT:          StorageLive(_368);
// MIR-NEXT:          _368 = std::arch::x86_64::__m512i::as_i32x16(move _45) -> [return: bb94, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb94: {
// MIR-NEXT:          StorageLive(_369);
// MIR-NEXT:          _369 = std::arch::x86_64::__m512i::as_i32x16(move _46) -> [return: bb95, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb95: {
// MIR-NEXT:          _367 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _368, move _369) -> [return: bb96, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb96: {
// MIR-NEXT:          StorageDead(_369);
// MIR-NEXT:          StorageDead(_368);
// MIR-NEXT:          _44 = move _367 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_367);
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageLive(_370);
// MIR-NEXT:          StorageLive(_371);
// MIR-NEXT:          _371 = std::arch::x86_64::__m512i::as_u32x16(move _44) -> [return: bb97, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb97: {
// MIR-NEXT:          StorageLive(_372);
// MIR-NEXT:          _372 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb98, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb98: {
// MIR-NEXT:          _370 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _371, move _372) -> [return: bb99, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb99: {
// MIR-NEXT:          StorageDead(_372);
// MIR-NEXT:          StorageDead(_371);
// MIR-NEXT:          _43 = move _370 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_370);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          _49 = copy _264;
// MIR-NEXT:          StorageLive(_373);
// MIR-NEXT:          StorageLive(_374);
// MIR-NEXT:          _374 = std::arch::x86_64::__m512i::as_i32x16(move _158) -> [return: bb100, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb100: {
// MIR-NEXT:          StorageLive(_375);
// MIR-NEXT:          _375 = std::arch::x86_64::__m512i::as_i32x16(move _49) -> [return: bb101, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb101: {
// MIR-NEXT:          _373 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _374, move _375) -> [return: bb102, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb102: {
// MIR-NEXT:          StorageDead(_375);
// MIR-NEXT:          StorageDead(_374);
// MIR-NEXT:          _48 = move _373 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_373);
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          StorageLive(_376);
// MIR-NEXT:          StorageLive(_377);
// MIR-NEXT:          _377 = std::arch::x86_64::__m512i::as_u32x16(move _48) -> [return: bb103, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb103: {
// MIR-NEXT:          StorageLive(_378);
// MIR-NEXT:          _378 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb104, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb104: {
// MIR-NEXT:          _376 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _377, move _378) -> [return: bb105, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb105: {
// MIR-NEXT:          StorageDead(_378);
// MIR-NEXT:          StorageDead(_377);
// MIR-NEXT:          _47 = move _376 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_376);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          StorageLive(_379);
// MIR-NEXT:          StorageLive(_380);
// MIR-NEXT:          _380 = std::arch::x86_64::__m512i::as_i32x16(move _43) -> [return: bb106, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb106: {
// MIR-NEXT:          StorageLive(_381);
// MIR-NEXT:          _381 = std::arch::x86_64::__m512i::as_i32x16(move _47) -> [return: bb107, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb107: {
// MIR-NEXT:          _379 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _380, move _381) -> [return: bb108, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb108: {
// MIR-NEXT:          StorageDead(_381);
// MIR-NEXT:          StorageDead(_380);
// MIR-NEXT:          _158 = move _379 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_379);
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          _50 = copy _158;
// MIR-NEXT:          StorageLive(_382);
// MIR-NEXT:          StorageLive(_383);
// MIR-NEXT:          _383 = std::arch::x86_64::__m512i::as_i32x16(move _182) -> [return: bb109, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb109: {
// MIR-NEXT:          StorageLive(_384);
// MIR-NEXT:          _384 = std::arch::x86_64::__m512i::as_i32x16(move _50) -> [return: bb110, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb110: {
// MIR-NEXT:          _382 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _383, move _384) -> [return: bb111, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb111: {
// MIR-NEXT:          StorageDead(_384);
// MIR-NEXT:          StorageDead(_383);
// MIR-NEXT:          _182 = move _382 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_382);
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          _53 = copy _220;
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          _54 = copy _182;
// MIR-NEXT:          StorageLive(_385);
// MIR-NEXT:          StorageLive(_386);
// MIR-NEXT:          _386 = std::arch::x86_64::__m512i::as_i32x16(move _53) -> [return: bb112, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb112: {
// MIR-NEXT:          StorageLive(_387);
// MIR-NEXT:          _387 = std::arch::x86_64::__m512i::as_i32x16(move _54) -> [return: bb113, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb113: {
// MIR-NEXT:          _385 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _386, move _387) -> [return: bb114, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb114: {
// MIR-NEXT:          StorageDead(_387);
// MIR-NEXT:          StorageDead(_386);
// MIR-NEXT:          _52 = move _385 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_385);
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageLive(_388);
// MIR-NEXT:          StorageLive(_389);
// MIR-NEXT:          _389 = std::arch::x86_64::__m512i::as_u32x16(move _52) -> [return: bb115, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb115: {
// MIR-NEXT:          StorageLive(_390);
// MIR-NEXT:          _390 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb116, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb116: {
// MIR-NEXT:          _388 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _389, move _390) -> [return: bb117, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb117: {
// MIR-NEXT:          StorageDead(_390);
// MIR-NEXT:          StorageDead(_389);
// MIR-NEXT:          _51 = move _388 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_388);
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          StorageLive(_55);
// MIR-NEXT:          StorageLive(_56);
// MIR-NEXT:          StorageLive(_57);
// MIR-NEXT:          _57 = copy _182;
// MIR-NEXT:          StorageLive(_391);
// MIR-NEXT:          StorageLive(_392);
// MIR-NEXT:          _392 = std::arch::x86_64::__m512i::as_i32x16(move _220) -> [return: bb118, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb118: {
// MIR-NEXT:          StorageLive(_393);
// MIR-NEXT:          _393 = std::arch::x86_64::__m512i::as_i32x16(move _57) -> [return: bb119, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb119: {
// MIR-NEXT:          _391 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _392, move _393) -> [return: bb120, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb120: {
// MIR-NEXT:          StorageDead(_393);
// MIR-NEXT:          StorageDead(_392);
// MIR-NEXT:          _56 = move _391 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_391);
// MIR-NEXT:          StorageDead(_57);
// MIR-NEXT:          StorageLive(_394);
// MIR-NEXT:          StorageLive(_395);
// MIR-NEXT:          _395 = std::arch::x86_64::__m512i::as_u32x16(move _56) -> [return: bb121, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb121: {
// MIR-NEXT:          StorageLive(_396);
// MIR-NEXT:          _396 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb122, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb122: {
// MIR-NEXT:          _394 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _395, move _396) -> [return: bb123, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb123: {
// MIR-NEXT:          StorageDead(_396);
// MIR-NEXT:          StorageDead(_395);
// MIR-NEXT:          _55 = move _394 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_394);
// MIR-NEXT:          StorageDead(_56);
// MIR-NEXT:          StorageLive(_397);
// MIR-NEXT:          StorageLive(_398);
// MIR-NEXT:          _398 = std::arch::x86_64::__m512i::as_i32x16(move _51) -> [return: bb124, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb124: {
// MIR-NEXT:          StorageLive(_399);
// MIR-NEXT:          _399 = std::arch::x86_64::__m512i::as_i32x16(move _55) -> [return: bb125, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb125: {
// MIR-NEXT:          _397 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _398, move _399) -> [return: bb126, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb126: {
// MIR-NEXT:          StorageDead(_399);
// MIR-NEXT:          StorageDead(_398);
// MIR-NEXT:          _220 = move _397 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_397);
// MIR-NEXT:          StorageDead(_55);
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          StorageLive(_58);
// MIR-NEXT:          _58 = copy _220;
// MIR-NEXT:          StorageLive(_400);
// MIR-NEXT:          StorageLive(_401);
// MIR-NEXT:          _401 = std::arch::x86_64::__m512i::as_i32x16(move _264) -> [return: bb127, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb127: {
// MIR-NEXT:          StorageLive(_402);
// MIR-NEXT:          _402 = std::arch::x86_64::__m512i::as_i32x16(move _58) -> [return: bb128, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb128: {
// MIR-NEXT:          _400 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _401, move _402) -> [return: bb129, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb129: {
// MIR-NEXT:          StorageDead(_402);
// MIR-NEXT:          StorageDead(_401);
// MIR-NEXT:          _264 = move _400 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_400);
// MIR-NEXT:          StorageDead(_58);
// MIR-NEXT:          StorageLive(_59);
// MIR-NEXT:          StorageLive(_60);
// MIR-NEXT:          StorageLive(_61);
// MIR-NEXT:          _61 = copy _158;
// MIR-NEXT:          StorageLive(_62);
// MIR-NEXT:          _62 = copy _264;
// MIR-NEXT:          StorageLive(_403);
// MIR-NEXT:          StorageLive(_404);
// MIR-NEXT:          _404 = std::arch::x86_64::__m512i::as_i32x16(move _61) -> [return: bb130, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb130: {
// MIR-NEXT:          StorageLive(_405);
// MIR-NEXT:          _405 = std::arch::x86_64::__m512i::as_i32x16(move _62) -> [return: bb131, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb131: {
// MIR-NEXT:          _403 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _404, move _405) -> [return: bb132, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb132: {
// MIR-NEXT:          StorageDead(_405);
// MIR-NEXT:          StorageDead(_404);
// MIR-NEXT:          _60 = move _403 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_403);
// MIR-NEXT:          StorageDead(_62);
// MIR-NEXT:          StorageDead(_61);
// MIR-NEXT:          StorageLive(_406);
// MIR-NEXT:          StorageLive(_407);
// MIR-NEXT:          _407 = std::arch::x86_64::__m512i::as_u32x16(move _60) -> [return: bb133, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb133: {
// MIR-NEXT:          StorageLive(_408);
// MIR-NEXT:          _408 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb134, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb134: {
// MIR-NEXT:          _406 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _407, move _408) -> [return: bb135, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb135: {
// MIR-NEXT:          StorageDead(_408);
// MIR-NEXT:          StorageDead(_407);
// MIR-NEXT:          _59 = move _406 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_406);
// MIR-NEXT:          StorageDead(_60);
// MIR-NEXT:          StorageLive(_63);
// MIR-NEXT:          StorageLive(_64);
// MIR-NEXT:          StorageLive(_65);
// MIR-NEXT:          _65 = copy _264;
// MIR-NEXT:          StorageLive(_409);
// MIR-NEXT:          StorageLive(_410);
// MIR-NEXT:          _410 = std::arch::x86_64::__m512i::as_i32x16(move _158) -> [return: bb136, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb136: {
// MIR-NEXT:          StorageLive(_411);
// MIR-NEXT:          _411 = std::arch::x86_64::__m512i::as_i32x16(move _65) -> [return: bb137, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb137: {
// MIR-NEXT:          _409 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _410, move _411) -> [return: bb138, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb138: {
// MIR-NEXT:          StorageDead(_411);
// MIR-NEXT:          StorageDead(_410);
// MIR-NEXT:          _64 = move _409 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_409);
// MIR-NEXT:          StorageDead(_65);
// MIR-NEXT:          StorageLive(_412);
// MIR-NEXT:          StorageLive(_413);
// MIR-NEXT:          _413 = std::arch::x86_64::__m512i::as_u32x16(move _64) -> [return: bb139, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb139: {
// MIR-NEXT:          StorageLive(_414);
// MIR-NEXT:          _414 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb140, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb140: {
// MIR-NEXT:          _412 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _413, move _414) -> [return: bb141, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb141: {
// MIR-NEXT:          StorageDead(_414);
// MIR-NEXT:          StorageDead(_413);
// MIR-NEXT:          _63 = move _412 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_412);
// MIR-NEXT:          StorageDead(_64);
// MIR-NEXT:          StorageLive(_415);
// MIR-NEXT:          StorageLive(_416);
// MIR-NEXT:          _416 = std::arch::x86_64::__m512i::as_i32x16(move _59) -> [return: bb142, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb142: {
// MIR-NEXT:          StorageLive(_417);
// MIR-NEXT:          _417 = std::arch::x86_64::__m512i::as_i32x16(move _63) -> [return: bb143, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb143: {
// MIR-NEXT:          _415 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _416, move _417) -> [return: bb144, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb144: {
// MIR-NEXT:          StorageDead(_417);
// MIR-NEXT:          StorageDead(_416);
// MIR-NEXT:          _158 = move _415 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_415);
// MIR-NEXT:          StorageDead(_63);
// MIR-NEXT:          StorageDead(_59);
// MIR-NEXT:          StorageLive(_66);
// MIR-NEXT:          _66 = copy _194;
// MIR-NEXT:          StorageLive(_418);
// MIR-NEXT:          StorageLive(_419);
// MIR-NEXT:          _419 = std::arch::x86_64::__m512i::as_i32x16(move _218) -> [return: bb145, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb145: {
// MIR-NEXT:          StorageLive(_420);
// MIR-NEXT:          _420 = std::arch::x86_64::__m512i::as_i32x16(move _66) -> [return: bb146, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb146: {
// MIR-NEXT:          _418 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _419, move _420) -> [return: bb147, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb147: {
// MIR-NEXT:          StorageDead(_420);
// MIR-NEXT:          StorageDead(_419);
// MIR-NEXT:          _218 = move _418 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_418);
// MIR-NEXT:          StorageDead(_66);
// MIR-NEXT:          StorageLive(_67);
// MIR-NEXT:          StorageLive(_68);
// MIR-NEXT:          StorageLive(_69);
// MIR-NEXT:          _69 = copy _256;
// MIR-NEXT:          StorageLive(_70);
// MIR-NEXT:          _70 = copy _218;
// MIR-NEXT:          StorageLive(_421);
// MIR-NEXT:          StorageLive(_422);
// MIR-NEXT:          _422 = std::arch::x86_64::__m512i::as_i32x16(move _69) -> [return: bb148, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb148: {
// MIR-NEXT:          StorageLive(_423);
// MIR-NEXT:          _423 = std::arch::x86_64::__m512i::as_i32x16(move _70) -> [return: bb149, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb149: {
// MIR-NEXT:          _421 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _422, move _423) -> [return: bb150, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb150: {
// MIR-NEXT:          StorageDead(_423);
// MIR-NEXT:          StorageDead(_422);
// MIR-NEXT:          _68 = move _421 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_421);
// MIR-NEXT:          StorageDead(_70);
// MIR-NEXT:          StorageDead(_69);
// MIR-NEXT:          StorageLive(_424);
// MIR-NEXT:          StorageLive(_425);
// MIR-NEXT:          _425 = std::arch::x86_64::__m512i::as_u32x16(move _68) -> [return: bb151, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb151: {
// MIR-NEXT:          StorageLive(_426);
// MIR-NEXT:          _426 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb152, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb152: {
// MIR-NEXT:          _424 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _425, move _426) -> [return: bb153, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb153: {
// MIR-NEXT:          StorageDead(_426);
// MIR-NEXT:          StorageDead(_425);
// MIR-NEXT:          _67 = move _424 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_424);
// MIR-NEXT:          StorageDead(_68);
// MIR-NEXT:          StorageLive(_71);
// MIR-NEXT:          StorageLive(_72);
// MIR-NEXT:          StorageLive(_73);
// MIR-NEXT:          _73 = copy _218;
// MIR-NEXT:          StorageLive(_427);
// MIR-NEXT:          StorageLive(_428);
// MIR-NEXT:          _428 = std::arch::x86_64::__m512i::as_i32x16(move _256) -> [return: bb154, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb154: {
// MIR-NEXT:          StorageLive(_429);
// MIR-NEXT:          _429 = std::arch::x86_64::__m512i::as_i32x16(move _73) -> [return: bb155, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb155: {
// MIR-NEXT:          _427 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _428, move _429) -> [return: bb156, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb156: {
// MIR-NEXT:          StorageDead(_429);
// MIR-NEXT:          StorageDead(_428);
// MIR-NEXT:          _72 = move _427 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_427);
// MIR-NEXT:          StorageDead(_73);
// MIR-NEXT:          StorageLive(_430);
// MIR-NEXT:          StorageLive(_431);
// MIR-NEXT:          _431 = std::arch::x86_64::__m512i::as_u32x16(move _72) -> [return: bb157, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb157: {
// MIR-NEXT:          StorageLive(_432);
// MIR-NEXT:          _432 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb158, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb158: {
// MIR-NEXT:          _430 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _431, move _432) -> [return: bb159, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb159: {
// MIR-NEXT:          StorageDead(_432);
// MIR-NEXT:          StorageDead(_431);
// MIR-NEXT:          _71 = move _430 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_430);
// MIR-NEXT:          StorageDead(_72);
// MIR-NEXT:          StorageLive(_433);
// MIR-NEXT:          StorageLive(_434);
// MIR-NEXT:          _434 = std::arch::x86_64::__m512i::as_i32x16(move _67) -> [return: bb160, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb160: {
// MIR-NEXT:          StorageLive(_435);
// MIR-NEXT:          _435 = std::arch::x86_64::__m512i::as_i32x16(move _71) -> [return: bb161, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb161: {
// MIR-NEXT:          _433 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _434, move _435) -> [return: bb162, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb162: {
// MIR-NEXT:          StorageDead(_435);
// MIR-NEXT:          StorageDead(_434);
// MIR-NEXT:          _256 = move _433 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_433);
// MIR-NEXT:          StorageDead(_71);
// MIR-NEXT:          StorageDead(_67);
// MIR-NEXT:          StorageLive(_74);
// MIR-NEXT:          _74 = copy _256;
// MIR-NEXT:          StorageLive(_436);
// MIR-NEXT:          StorageLive(_437);
// MIR-NEXT:          _437 = std::arch::x86_64::__m512i::as_i32x16(move _156) -> [return: bb163, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb163: {
// MIR-NEXT:          StorageLive(_438);
// MIR-NEXT:          _438 = std::arch::x86_64::__m512i::as_i32x16(move _74) -> [return: bb164, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb164: {
// MIR-NEXT:          _436 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _437, move _438) -> [return: bb165, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb165: {
// MIR-NEXT:          StorageDead(_438);
// MIR-NEXT:          StorageDead(_437);
// MIR-NEXT:          _156 = move _436 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_436);
// MIR-NEXT:          StorageDead(_74);
// MIR-NEXT:          StorageLive(_75);
// MIR-NEXT:          StorageLive(_76);
// MIR-NEXT:          StorageLive(_77);
// MIR-NEXT:          _77 = copy _194;
// MIR-NEXT:          StorageLive(_78);
// MIR-NEXT:          _78 = copy _156;
// MIR-NEXT:          StorageLive(_439);
// MIR-NEXT:          StorageLive(_440);
// MIR-NEXT:          _440 = std::arch::x86_64::__m512i::as_i32x16(move _77) -> [return: bb166, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb166: {
// MIR-NEXT:          StorageLive(_441);
// MIR-NEXT:          _441 = std::arch::x86_64::__m512i::as_i32x16(move _78) -> [return: bb167, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb167: {
// MIR-NEXT:          _439 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _440, move _441) -> [return: bb168, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb168: {
// MIR-NEXT:          StorageDead(_441);
// MIR-NEXT:          StorageDead(_440);
// MIR-NEXT:          _76 = move _439 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_439);
// MIR-NEXT:          StorageDead(_78);
// MIR-NEXT:          StorageDead(_77);
// MIR-NEXT:          StorageLive(_442);
// MIR-NEXT:          StorageLive(_443);
// MIR-NEXT:          _443 = std::arch::x86_64::__m512i::as_u32x16(move _76) -> [return: bb169, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb169: {
// MIR-NEXT:          StorageLive(_444);
// MIR-NEXT:          _444 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb170, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb170: {
// MIR-NEXT:          _442 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _443, move _444) -> [return: bb171, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb171: {
// MIR-NEXT:          StorageDead(_444);
// MIR-NEXT:          StorageDead(_443);
// MIR-NEXT:          _75 = move _442 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_442);
// MIR-NEXT:          StorageDead(_76);
// MIR-NEXT:          StorageLive(_79);
// MIR-NEXT:          StorageLive(_80);
// MIR-NEXT:          StorageLive(_81);
// MIR-NEXT:          _81 = copy _156;
// MIR-NEXT:          StorageLive(_445);
// MIR-NEXT:          StorageLive(_446);
// MIR-NEXT:          _446 = std::arch::x86_64::__m512i::as_i32x16(move _194) -> [return: bb172, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb172: {
// MIR-NEXT:          StorageLive(_447);
// MIR-NEXT:          _447 = std::arch::x86_64::__m512i::as_i32x16(move _81) -> [return: bb173, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb173: {
// MIR-NEXT:          _445 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _446, move _447) -> [return: bb174, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb174: {
// MIR-NEXT:          StorageDead(_447);
// MIR-NEXT:          StorageDead(_446);
// MIR-NEXT:          _80 = move _445 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_445);
// MIR-NEXT:          StorageDead(_81);
// MIR-NEXT:          StorageLive(_448);
// MIR-NEXT:          StorageLive(_449);
// MIR-NEXT:          _449 = std::arch::x86_64::__m512i::as_u32x16(move _80) -> [return: bb175, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb175: {
// MIR-NEXT:          StorageLive(_450);
// MIR-NEXT:          _450 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb176, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb176: {
// MIR-NEXT:          _448 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _449, move _450) -> [return: bb177, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb177: {
// MIR-NEXT:          StorageDead(_450);
// MIR-NEXT:          StorageDead(_449);
// MIR-NEXT:          _79 = move _448 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_448);
// MIR-NEXT:          StorageDead(_80);
// MIR-NEXT:          StorageLive(_451);
// MIR-NEXT:          StorageLive(_452);
// MIR-NEXT:          _452 = std::arch::x86_64::__m512i::as_i32x16(move _75) -> [return: bb178, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb178: {
// MIR-NEXT:          StorageLive(_453);
// MIR-NEXT:          _453 = std::arch::x86_64::__m512i::as_i32x16(move _79) -> [return: bb179, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb179: {
// MIR-NEXT:          _451 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _452, move _453) -> [return: bb180, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb180: {
// MIR-NEXT:          StorageDead(_453);
// MIR-NEXT:          StorageDead(_452);
// MIR-NEXT:          _194 = move _451 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_451);
// MIR-NEXT:          StorageDead(_79);
// MIR-NEXT:          StorageDead(_75);
// MIR-NEXT:          StorageLive(_82);
// MIR-NEXT:          _82 = copy _194;
// MIR-NEXT:          StorageLive(_454);
// MIR-NEXT:          StorageLive(_455);
// MIR-NEXT:          _455 = std::arch::x86_64::__m512i::as_i32x16(move _218) -> [return: bb181, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb181: {
// MIR-NEXT:          StorageLive(_456);
// MIR-NEXT:          _456 = std::arch::x86_64::__m512i::as_i32x16(move _82) -> [return: bb182, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb182: {
// MIR-NEXT:          _454 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _455, move _456) -> [return: bb183, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb183: {
// MIR-NEXT:          StorageDead(_456);
// MIR-NEXT:          StorageDead(_455);
// MIR-NEXT:          _218 = move _454 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_454);
// MIR-NEXT:          StorageDead(_82);
// MIR-NEXT:          StorageLive(_83);
// MIR-NEXT:          StorageLive(_84);
// MIR-NEXT:          StorageLive(_85);
// MIR-NEXT:          _85 = copy _256;
// MIR-NEXT:          StorageLive(_86);
// MIR-NEXT:          _86 = copy _218;
// MIR-NEXT:          StorageLive(_457);
// MIR-NEXT:          StorageLive(_458);
// MIR-NEXT:          _458 = std::arch::x86_64::__m512i::as_i32x16(move _85) -> [return: bb184, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb184: {
// MIR-NEXT:          StorageLive(_459);
// MIR-NEXT:          _459 = std::arch::x86_64::__m512i::as_i32x16(move _86) -> [return: bb185, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb185: {
// MIR-NEXT:          _457 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _458, move _459) -> [return: bb186, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb186: {
// MIR-NEXT:          StorageDead(_459);
// MIR-NEXT:          StorageDead(_458);
// MIR-NEXT:          _84 = move _457 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_457);
// MIR-NEXT:          StorageDead(_86);
// MIR-NEXT:          StorageDead(_85);
// MIR-NEXT:          StorageLive(_460);
// MIR-NEXT:          StorageLive(_461);
// MIR-NEXT:          _461 = std::arch::x86_64::__m512i::as_u32x16(move _84) -> [return: bb187, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb187: {
// MIR-NEXT:          StorageLive(_462);
// MIR-NEXT:          _462 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb188, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb188: {
// MIR-NEXT:          _460 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _461, move _462) -> [return: bb189, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb189: {
// MIR-NEXT:          StorageDead(_462);
// MIR-NEXT:          StorageDead(_461);
// MIR-NEXT:          _83 = move _460 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_460);
// MIR-NEXT:          StorageDead(_84);
// MIR-NEXT:          StorageLive(_87);
// MIR-NEXT:          StorageLive(_88);
// MIR-NEXT:          StorageLive(_89);
// MIR-NEXT:          _89 = copy _218;
// MIR-NEXT:          StorageLive(_463);
// MIR-NEXT:          StorageLive(_464);
// MIR-NEXT:          _464 = std::arch::x86_64::__m512i::as_i32x16(move _256) -> [return: bb190, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb190: {
// MIR-NEXT:          StorageLive(_465);
// MIR-NEXT:          _465 = std::arch::x86_64::__m512i::as_i32x16(move _89) -> [return: bb191, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb191: {
// MIR-NEXT:          _463 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _464, move _465) -> [return: bb192, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb192: {
// MIR-NEXT:          StorageDead(_465);
// MIR-NEXT:          StorageDead(_464);
// MIR-NEXT:          _88 = move _463 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_463);
// MIR-NEXT:          StorageDead(_89);
// MIR-NEXT:          StorageLive(_466);
// MIR-NEXT:          StorageLive(_467);
// MIR-NEXT:          _467 = std::arch::x86_64::__m512i::as_u32x16(move _88) -> [return: bb193, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb193: {
// MIR-NEXT:          StorageLive(_468);
// MIR-NEXT:          _468 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb194, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb194: {
// MIR-NEXT:          _466 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _467, move _468) -> [return: bb195, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb195: {
// MIR-NEXT:          StorageDead(_468);
// MIR-NEXT:          StorageDead(_467);
// MIR-NEXT:          _87 = move _466 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_466);
// MIR-NEXT:          StorageDead(_88);
// MIR-NEXT:          StorageLive(_469);
// MIR-NEXT:          StorageLive(_470);
// MIR-NEXT:          _470 = std::arch::x86_64::__m512i::as_i32x16(move _83) -> [return: bb196, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb196: {
// MIR-NEXT:          StorageLive(_471);
// MIR-NEXT:          _471 = std::arch::x86_64::__m512i::as_i32x16(move _87) -> [return: bb197, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb197: {
// MIR-NEXT:          _469 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _470, move _471) -> [return: bb198, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb198: {
// MIR-NEXT:          StorageDead(_471);
// MIR-NEXT:          StorageDead(_470);
// MIR-NEXT:          _256 = move _469 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_469);
// MIR-NEXT:          StorageDead(_87);
// MIR-NEXT:          StorageDead(_83);
// MIR-NEXT:          StorageLive(_90);
// MIR-NEXT:          _90 = copy _256;
// MIR-NEXT:          StorageLive(_472);
// MIR-NEXT:          StorageLive(_473);
// MIR-NEXT:          _473 = std::arch::x86_64::__m512i::as_i32x16(move _156) -> [return: bb199, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb199: {
// MIR-NEXT:          StorageLive(_474);
// MIR-NEXT:          _474 = std::arch::x86_64::__m512i::as_i32x16(move _90) -> [return: bb200, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb200: {
// MIR-NEXT:          _472 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _473, move _474) -> [return: bb201, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb201: {
// MIR-NEXT:          StorageDead(_474);
// MIR-NEXT:          StorageDead(_473);
// MIR-NEXT:          _156 = move _472 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_472);
// MIR-NEXT:          StorageDead(_90);
// MIR-NEXT:          StorageLive(_91);
// MIR-NEXT:          StorageLive(_92);
// MIR-NEXT:          StorageLive(_93);
// MIR-NEXT:          _93 = copy _194;
// MIR-NEXT:          StorageLive(_94);
// MIR-NEXT:          _94 = copy _156;
// MIR-NEXT:          StorageLive(_475);
// MIR-NEXT:          StorageLive(_476);
// MIR-NEXT:          _476 = std::arch::x86_64::__m512i::as_i32x16(move _93) -> [return: bb202, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb202: {
// MIR-NEXT:          StorageLive(_477);
// MIR-NEXT:          _477 = std::arch::x86_64::__m512i::as_i32x16(move _94) -> [return: bb203, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb203: {
// MIR-NEXT:          _475 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _476, move _477) -> [return: bb204, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb204: {
// MIR-NEXT:          StorageDead(_477);
// MIR-NEXT:          StorageDead(_476);
// MIR-NEXT:          _92 = move _475 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_475);
// MIR-NEXT:          StorageDead(_94);
// MIR-NEXT:          StorageDead(_93);
// MIR-NEXT:          StorageLive(_478);
// MIR-NEXT:          StorageLive(_479);
// MIR-NEXT:          _479 = std::arch::x86_64::__m512i::as_u32x16(move _92) -> [return: bb205, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb205: {
// MIR-NEXT:          StorageLive(_480);
// MIR-NEXT:          _480 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb206, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb206: {
// MIR-NEXT:          _478 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _479, move _480) -> [return: bb207, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb207: {
// MIR-NEXT:          StorageDead(_480);
// MIR-NEXT:          StorageDead(_479);
// MIR-NEXT:          _91 = move _478 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_478);
// MIR-NEXT:          StorageDead(_92);
// MIR-NEXT:          StorageLive(_95);
// MIR-NEXT:          StorageLive(_96);
// MIR-NEXT:          StorageLive(_97);
// MIR-NEXT:          _97 = copy _156;
// MIR-NEXT:          StorageLive(_481);
// MIR-NEXT:          StorageLive(_482);
// MIR-NEXT:          _482 = std::arch::x86_64::__m512i::as_i32x16(move _194) -> [return: bb208, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb208: {
// MIR-NEXT:          StorageLive(_483);
// MIR-NEXT:          _483 = std::arch::x86_64::__m512i::as_i32x16(move _97) -> [return: bb209, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb209: {
// MIR-NEXT:          _481 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _482, move _483) -> [return: bb210, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb210: {
// MIR-NEXT:          StorageDead(_483);
// MIR-NEXT:          StorageDead(_482);
// MIR-NEXT:          _96 = move _481 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_481);
// MIR-NEXT:          StorageDead(_97);
// MIR-NEXT:          StorageLive(_484);
// MIR-NEXT:          StorageLive(_485);
// MIR-NEXT:          _485 = std::arch::x86_64::__m512i::as_u32x16(move _96) -> [return: bb211, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb211: {
// MIR-NEXT:          StorageLive(_486);
// MIR-NEXT:          _486 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb212, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb212: {
// MIR-NEXT:          _484 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _485, move _486) -> [return: bb213, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb213: {
// MIR-NEXT:          StorageDead(_486);
// MIR-NEXT:          StorageDead(_485);
// MIR-NEXT:          _95 = move _484 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_484);
// MIR-NEXT:          StorageDead(_96);
// MIR-NEXT:          StorageLive(_487);
// MIR-NEXT:          StorageLive(_488);
// MIR-NEXT:          _488 = std::arch::x86_64::__m512i::as_i32x16(move _91) -> [return: bb214, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb214: {
// MIR-NEXT:          StorageLive(_489);
// MIR-NEXT:          _489 = std::arch::x86_64::__m512i::as_i32x16(move _95) -> [return: bb215, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb215: {
// MIR-NEXT:          _487 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _488, move _489) -> [return: bb216, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb216: {
// MIR-NEXT:          StorageDead(_489);
// MIR-NEXT:          StorageDead(_488);
// MIR-NEXT:          _194 = move _487 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_487);
// MIR-NEXT:          StorageDead(_95);
// MIR-NEXT:          StorageDead(_91);
// MIR-NEXT:          StorageLive(_98);
// MIR-NEXT:          _98 = copy _230;
// MIR-NEXT:          StorageLive(_490);
// MIR-NEXT:          StorageLive(_491);
// MIR-NEXT:          _491 = std::arch::x86_64::__m512i::as_i32x16(move _254) -> [return: bb217, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb217: {
// MIR-NEXT:          StorageLive(_492);
// MIR-NEXT:          _492 = std::arch::x86_64::__m512i::as_i32x16(move _98) -> [return: bb218, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb218: {
// MIR-NEXT:          _490 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _491, move _492) -> [return: bb219, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb219: {
// MIR-NEXT:          StorageDead(_492);
// MIR-NEXT:          StorageDead(_491);
// MIR-NEXT:          _254 = move _490 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_490);
// MIR-NEXT:          StorageDead(_98);
// MIR-NEXT:          StorageLive(_99);
// MIR-NEXT:          StorageLive(_100);
// MIR-NEXT:          StorageLive(_101);
// MIR-NEXT:          _101 = copy _148;
// MIR-NEXT:          StorageLive(_102);
// MIR-NEXT:          _102 = copy _254;
// MIR-NEXT:          StorageLive(_493);
// MIR-NEXT:          StorageLive(_494);
// MIR-NEXT:          _494 = std::arch::x86_64::__m512i::as_i32x16(move _101) -> [return: bb220, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb220: {
// MIR-NEXT:          StorageLive(_495);
// MIR-NEXT:          _495 = std::arch::x86_64::__m512i::as_i32x16(move _102) -> [return: bb221, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb221: {
// MIR-NEXT:          _493 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _494, move _495) -> [return: bb222, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb222: {
// MIR-NEXT:          StorageDead(_495);
// MIR-NEXT:          StorageDead(_494);
// MIR-NEXT:          _100 = move _493 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_493);
// MIR-NEXT:          StorageDead(_102);
// MIR-NEXT:          StorageDead(_101);
// MIR-NEXT:          StorageLive(_496);
// MIR-NEXT:          StorageLive(_497);
// MIR-NEXT:          _497 = std::arch::x86_64::__m512i::as_u32x16(move _100) -> [return: bb223, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb223: {
// MIR-NEXT:          StorageLive(_498);
// MIR-NEXT:          _498 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb224, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb224: {
// MIR-NEXT:          _496 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _497, move _498) -> [return: bb225, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb225: {
// MIR-NEXT:          StorageDead(_498);
// MIR-NEXT:          StorageDead(_497);
// MIR-NEXT:          _99 = move _496 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_496);
// MIR-NEXT:          StorageDead(_100);
// MIR-NEXT:          StorageLive(_103);
// MIR-NEXT:          StorageLive(_104);
// MIR-NEXT:          StorageLive(_105);
// MIR-NEXT:          _105 = copy _254;
// MIR-NEXT:          StorageLive(_499);
// MIR-NEXT:          StorageLive(_500);
// MIR-NEXT:          _500 = std::arch::x86_64::__m512i::as_i32x16(move _148) -> [return: bb226, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb226: {
// MIR-NEXT:          StorageLive(_501);
// MIR-NEXT:          _501 = std::arch::x86_64::__m512i::as_i32x16(move _105) -> [return: bb227, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb227: {
// MIR-NEXT:          _499 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _500, move _501) -> [return: bb228, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb228: {
// MIR-NEXT:          StorageDead(_501);
// MIR-NEXT:          StorageDead(_500);
// MIR-NEXT:          _104 = move _499 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_499);
// MIR-NEXT:          StorageDead(_105);
// MIR-NEXT:          StorageLive(_502);
// MIR-NEXT:          StorageLive(_503);
// MIR-NEXT:          _503 = std::arch::x86_64::__m512i::as_u32x16(move _104) -> [return: bb229, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb229: {
// MIR-NEXT:          StorageLive(_504);
// MIR-NEXT:          _504 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb230, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb230: {
// MIR-NEXT:          _502 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _503, move _504) -> [return: bb231, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb231: {
// MIR-NEXT:          StorageDead(_504);
// MIR-NEXT:          StorageDead(_503);
// MIR-NEXT:          _103 = move _502 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_502);
// MIR-NEXT:          StorageDead(_104);
// MIR-NEXT:          StorageLive(_505);
// MIR-NEXT:          StorageLive(_506);
// MIR-NEXT:          _506 = std::arch::x86_64::__m512i::as_i32x16(move _99) -> [return: bb232, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb232: {
// MIR-NEXT:          StorageLive(_507);
// MIR-NEXT:          _507 = std::arch::x86_64::__m512i::as_i32x16(move _103) -> [return: bb233, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb233: {
// MIR-NEXT:          _505 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _506, move _507) -> [return: bb234, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb234: {
// MIR-NEXT:          StorageDead(_507);
// MIR-NEXT:          StorageDead(_506);
// MIR-NEXT:          _148 = move _505 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_505);
// MIR-NEXT:          StorageDead(_103);
// MIR-NEXT:          StorageDead(_99);
// MIR-NEXT:          StorageLive(_106);
// MIR-NEXT:          _106 = copy _148;
// MIR-NEXT:          StorageLive(_508);
// MIR-NEXT:          StorageLive(_509);
// MIR-NEXT:          _509 = std::arch::x86_64::__m512i::as_i32x16(move _192) -> [return: bb235, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb235: {
// MIR-NEXT:          StorageLive(_510);
// MIR-NEXT:          _510 = std::arch::x86_64::__m512i::as_i32x16(move _106) -> [return: bb236, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb236: {
// MIR-NEXT:          _508 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _509, move _510) -> [return: bb237, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb237: {
// MIR-NEXT:          StorageDead(_510);
// MIR-NEXT:          StorageDead(_509);
// MIR-NEXT:          _192 = move _508 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_508);
// MIR-NEXT:          StorageDead(_106);
// MIR-NEXT:          StorageLive(_107);
// MIR-NEXT:          StorageLive(_108);
// MIR-NEXT:          StorageLive(_109);
// MIR-NEXT:          _109 = copy _230;
// MIR-NEXT:          StorageLive(_110);
// MIR-NEXT:          _110 = copy _192;
// MIR-NEXT:          StorageLive(_511);
// MIR-NEXT:          StorageLive(_512);
// MIR-NEXT:          _512 = std::arch::x86_64::__m512i::as_i32x16(move _109) -> [return: bb238, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb238: {
// MIR-NEXT:          StorageLive(_513);
// MIR-NEXT:          _513 = std::arch::x86_64::__m512i::as_i32x16(move _110) -> [return: bb239, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb239: {
// MIR-NEXT:          _511 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _512, move _513) -> [return: bb240, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb240: {
// MIR-NEXT:          StorageDead(_513);
// MIR-NEXT:          StorageDead(_512);
// MIR-NEXT:          _108 = move _511 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_511);
// MIR-NEXT:          StorageDead(_110);
// MIR-NEXT:          StorageDead(_109);
// MIR-NEXT:          StorageLive(_514);
// MIR-NEXT:          StorageLive(_515);
// MIR-NEXT:          _515 = std::arch::x86_64::__m512i::as_u32x16(move _108) -> [return: bb241, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb241: {
// MIR-NEXT:          StorageLive(_516);
// MIR-NEXT:          _516 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb242, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb242: {
// MIR-NEXT:          _514 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _515, move _516) -> [return: bb243, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb243: {
// MIR-NEXT:          StorageDead(_516);
// MIR-NEXT:          StorageDead(_515);
// MIR-NEXT:          _107 = move _514 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_514);
// MIR-NEXT:          StorageDead(_108);
// MIR-NEXT:          StorageLive(_111);
// MIR-NEXT:          StorageLive(_112);
// MIR-NEXT:          StorageLive(_113);
// MIR-NEXT:          _113 = copy _192;
// MIR-NEXT:          StorageLive(_517);
// MIR-NEXT:          StorageLive(_518);
// MIR-NEXT:          _518 = std::arch::x86_64::__m512i::as_i32x16(move _230) -> [return: bb244, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb244: {
// MIR-NEXT:          StorageLive(_519);
// MIR-NEXT:          _519 = std::arch::x86_64::__m512i::as_i32x16(move _113) -> [return: bb245, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb245: {
// MIR-NEXT:          _517 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _518, move _519) -> [return: bb246, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb246: {
// MIR-NEXT:          StorageDead(_519);
// MIR-NEXT:          StorageDead(_518);
// MIR-NEXT:          _112 = move _517 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_517);
// MIR-NEXT:          StorageDead(_113);
// MIR-NEXT:          StorageLive(_520);
// MIR-NEXT:          StorageLive(_521);
// MIR-NEXT:          _521 = std::arch::x86_64::__m512i::as_u32x16(move _112) -> [return: bb247, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb247: {
// MIR-NEXT:          StorageLive(_522);
// MIR-NEXT:          _522 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb248, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb248: {
// MIR-NEXT:          _520 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _521, move _522) -> [return: bb249, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb249: {
// MIR-NEXT:          StorageDead(_522);
// MIR-NEXT:          StorageDead(_521);
// MIR-NEXT:          _111 = move _520 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_520);
// MIR-NEXT:          StorageDead(_112);
// MIR-NEXT:          StorageLive(_523);
// MIR-NEXT:          StorageLive(_524);
// MIR-NEXT:          _524 = std::arch::x86_64::__m512i::as_i32x16(move _107) -> [return: bb250, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb250: {
// MIR-NEXT:          StorageLive(_525);
// MIR-NEXT:          _525 = std::arch::x86_64::__m512i::as_i32x16(move _111) -> [return: bb251, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb251: {
// MIR-NEXT:          _523 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _524, move _525) -> [return: bb252, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb252: {
// MIR-NEXT:          StorageDead(_525);
// MIR-NEXT:          StorageDead(_524);
// MIR-NEXT:          _230 = move _523 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_523);
// MIR-NEXT:          StorageDead(_111);
// MIR-NEXT:          StorageDead(_107);
// MIR-NEXT:          StorageLive(_114);
// MIR-NEXT:          _114 = copy _230;
// MIR-NEXT:          StorageLive(_526);
// MIR-NEXT:          StorageLive(_527);
// MIR-NEXT:          _527 = std::arch::x86_64::__m512i::as_i32x16(move _254) -> [return: bb253, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb253: {
// MIR-NEXT:          StorageLive(_528);
// MIR-NEXT:          _528 = std::arch::x86_64::__m512i::as_i32x16(move _114) -> [return: bb254, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb254: {
// MIR-NEXT:          _526 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _527, move _528) -> [return: bb255, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb255: {
// MIR-NEXT:          StorageDead(_528);
// MIR-NEXT:          StorageDead(_527);
// MIR-NEXT:          _254 = move _526 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_526);
// MIR-NEXT:          StorageDead(_114);
// MIR-NEXT:          StorageLive(_115);
// MIR-NEXT:          StorageLive(_116);
// MIR-NEXT:          StorageLive(_117);
// MIR-NEXT:          _117 = copy _148;
// MIR-NEXT:          StorageLive(_118);
// MIR-NEXT:          _118 = copy _254;
// MIR-NEXT:          StorageLive(_529);
// MIR-NEXT:          StorageLive(_530);
// MIR-NEXT:          _530 = std::arch::x86_64::__m512i::as_i32x16(move _117) -> [return: bb256, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb256: {
// MIR-NEXT:          StorageLive(_531);
// MIR-NEXT:          _531 = std::arch::x86_64::__m512i::as_i32x16(move _118) -> [return: bb257, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb257: {
// MIR-NEXT:          _529 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _530, move _531) -> [return: bb258, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb258: {
// MIR-NEXT:          StorageDead(_531);
// MIR-NEXT:          StorageDead(_530);
// MIR-NEXT:          _116 = move _529 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_529);
// MIR-NEXT:          StorageDead(_118);
// MIR-NEXT:          StorageDead(_117);
// MIR-NEXT:          StorageLive(_532);
// MIR-NEXT:          StorageLive(_533);
// MIR-NEXT:          _533 = std::arch::x86_64::__m512i::as_u32x16(move _116) -> [return: bb259, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb259: {
// MIR-NEXT:          StorageLive(_534);
// MIR-NEXT:          _534 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb260, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb260: {
// MIR-NEXT:          _532 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _533, move _534) -> [return: bb261, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb261: {
// MIR-NEXT:          StorageDead(_534);
// MIR-NEXT:          StorageDead(_533);
// MIR-NEXT:          _115 = move _532 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_532);
// MIR-NEXT:          StorageDead(_116);
// MIR-NEXT:          StorageLive(_119);
// MIR-NEXT:          StorageLive(_120);
// MIR-NEXT:          StorageLive(_121);
// MIR-NEXT:          _121 = copy _254;
// MIR-NEXT:          StorageLive(_535);
// MIR-NEXT:          StorageLive(_536);
// MIR-NEXT:          _536 = std::arch::x86_64::__m512i::as_i32x16(move _148) -> [return: bb262, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb262: {
// MIR-NEXT:          StorageLive(_537);
// MIR-NEXT:          _537 = std::arch::x86_64::__m512i::as_i32x16(move _121) -> [return: bb263, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb263: {
// MIR-NEXT:          _535 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _536, move _537) -> [return: bb264, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb264: {
// MIR-NEXT:          StorageDead(_537);
// MIR-NEXT:          StorageDead(_536);
// MIR-NEXT:          _120 = move _535 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_535);
// MIR-NEXT:          StorageDead(_121);
// MIR-NEXT:          StorageLive(_538);
// MIR-NEXT:          StorageLive(_539);
// MIR-NEXT:          _539 = std::arch::x86_64::__m512i::as_u32x16(move _120) -> [return: bb265, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb265: {
// MIR-NEXT:          StorageLive(_540);
// MIR-NEXT:          _540 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb266, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb266: {
// MIR-NEXT:          _538 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _539, move _540) -> [return: bb267, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb267: {
// MIR-NEXT:          StorageDead(_540);
// MIR-NEXT:          StorageDead(_539);
// MIR-NEXT:          _119 = move _538 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_538);
// MIR-NEXT:          StorageDead(_120);
// MIR-NEXT:          StorageLive(_541);
// MIR-NEXT:          StorageLive(_542);
// MIR-NEXT:          _542 = std::arch::x86_64::__m512i::as_i32x16(move _115) -> [return: bb268, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb268: {
// MIR-NEXT:          StorageLive(_543);
// MIR-NEXT:          _543 = std::arch::x86_64::__m512i::as_i32x16(move _119) -> [return: bb269, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb269: {
// MIR-NEXT:          _541 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _542, move _543) -> [return: bb270, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb270: {
// MIR-NEXT:          StorageDead(_543);
// MIR-NEXT:          StorageDead(_542);
// MIR-NEXT:          _148 = move _541 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_541);
// MIR-NEXT:          StorageDead(_119);
// MIR-NEXT:          StorageDead(_115);
// MIR-NEXT:          StorageLive(_122);
// MIR-NEXT:          _122 = copy _148;
// MIR-NEXT:          StorageLive(_544);
// MIR-NEXT:          StorageLive(_545);
// MIR-NEXT:          _545 = std::arch::x86_64::__m512i::as_i32x16(move _192) -> [return: bb271, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb271: {
// MIR-NEXT:          StorageLive(_546);
// MIR-NEXT:          _546 = std::arch::x86_64::__m512i::as_i32x16(move _122) -> [return: bb272, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb272: {
// MIR-NEXT:          _544 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _545, move _546) -> [return: bb273, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb273: {
// MIR-NEXT:          StorageDead(_546);
// MIR-NEXT:          StorageDead(_545);
// MIR-NEXT:          _192 = move _544 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_544);
// MIR-NEXT:          StorageDead(_122);
// MIR-NEXT:          StorageLive(_123);
// MIR-NEXT:          StorageLive(_124);
// MIR-NEXT:          StorageLive(_125);
// MIR-NEXT:          _125 = copy _230;
// MIR-NEXT:          StorageLive(_126);
// MIR-NEXT:          _126 = copy _192;
// MIR-NEXT:          StorageLive(_547);
// MIR-NEXT:          StorageLive(_548);
// MIR-NEXT:          _548 = std::arch::x86_64::__m512i::as_i32x16(move _125) -> [return: bb274, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb274: {
// MIR-NEXT:          StorageLive(_549);
// MIR-NEXT:          _549 = std::arch::x86_64::__m512i::as_i32x16(move _126) -> [return: bb275, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb275: {
// MIR-NEXT:          _547 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _548, move _549) -> [return: bb276, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb276: {
// MIR-NEXT:          StorageDead(_549);
// MIR-NEXT:          StorageDead(_548);
// MIR-NEXT:          _124 = move _547 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_547);
// MIR-NEXT:          StorageDead(_126);
// MIR-NEXT:          StorageDead(_125);
// MIR-NEXT:          StorageLive(_550);
// MIR-NEXT:          StorageLive(_551);
// MIR-NEXT:          _551 = std::arch::x86_64::__m512i::as_u32x16(move _124) -> [return: bb277, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb277: {
// MIR-NEXT:          StorageLive(_552);
// MIR-NEXT:          _552 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb278, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb278: {
// MIR-NEXT:          _550 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _551, move _552) -> [return: bb279, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb279: {
// MIR-NEXT:          StorageDead(_552);
// MIR-NEXT:          StorageDead(_551);
// MIR-NEXT:          _123 = move _550 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_550);
// MIR-NEXT:          StorageDead(_124);
// MIR-NEXT:          StorageLive(_127);
// MIR-NEXT:          StorageLive(_128);
// MIR-NEXT:          StorageLive(_129);
// MIR-NEXT:          _129 = copy _192;
// MIR-NEXT:          StorageLive(_553);
// MIR-NEXT:          StorageLive(_554);
// MIR-NEXT:          _554 = std::arch::x86_64::__m512i::as_i32x16(move _230) -> [return: bb280, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb280: {
// MIR-NEXT:          StorageLive(_555);
// MIR-NEXT:          _555 = std::arch::x86_64::__m512i::as_i32x16(move _129) -> [return: bb281, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb281: {
// MIR-NEXT:          _553 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _554, move _555) -> [return: bb282, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb282: {
// MIR-NEXT:          StorageDead(_555);
// MIR-NEXT:          StorageDead(_554);
// MIR-NEXT:          _128 = move _553 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_553);
// MIR-NEXT:          StorageDead(_129);
// MIR-NEXT:          StorageLive(_556);
// MIR-NEXT:          StorageLive(_557);
// MIR-NEXT:          _557 = std::arch::x86_64::__m512i::as_u32x16(move _128) -> [return: bb283, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb283: {
// MIR-NEXT:          StorageLive(_558);
// MIR-NEXT:          _558 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb284, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb284: {
// MIR-NEXT:          _556 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _557, move _558) -> [return: bb285, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb285: {
// MIR-NEXT:          StorageDead(_558);
// MIR-NEXT:          StorageDead(_557);
// MIR-NEXT:          _127 = move _556 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_556);
// MIR-NEXT:          StorageDead(_128);
// MIR-NEXT:          StorageLive(_559);
// MIR-NEXT:          StorageLive(_560);
// MIR-NEXT:          _560 = std::arch::x86_64::__m512i::as_i32x16(move _123) -> [return: bb286, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb286: {
// MIR-NEXT:          StorageLive(_561);
// MIR-NEXT:          _561 = std::arch::x86_64::__m512i::as_i32x16(move _127) -> [return: bb287, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb287: {
// MIR-NEXT:          _559 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _560, move _561) -> [return: bb288, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb288: {
// MIR-NEXT:          StorageDead(_561);
// MIR-NEXT:          StorageDead(_560);
// MIR-NEXT:          _230 = move _559 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_559);
// MIR-NEXT:          StorageDead(_127);
// MIR-NEXT:          StorageDead(_123);
// MIR-NEXT:          StorageLive(_130);
// MIR-NEXT:          _130 = copy _158;
// MIR-NEXT:          StorageLive(_562);
// MIR-NEXT:          StorageLive(_563);
// MIR-NEXT:          _563 = std::arch::x86_64::__m512i::as_i32x16(move _146) -> [return: bb289, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb289: {
// MIR-NEXT:          StorageLive(_564);
// MIR-NEXT:          _564 = std::arch::x86_64::__m512i::as_i32x16(move _130) -> [return: bb290, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb290: {
// MIR-NEXT:          _562 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _563, move _564) -> [return: bb291, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb291: {
// MIR-NEXT:          StorageDead(_564);
// MIR-NEXT:          StorageDead(_563);
// MIR-NEXT:          _146 = move _562 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_562);
// MIR-NEXT:          StorageDead(_130);
// MIR-NEXT:          StorageLive(_131);
// MIR-NEXT:          StorageLive(_132);
// MIR-NEXT:          StorageLive(_133);
// MIR-NEXT:          _133 = copy _148;
// MIR-NEXT:          StorageLive(_134);
// MIR-NEXT:          _134 = copy _146;
// MIR-NEXT:          StorageLive(_565);
// MIR-NEXT:          StorageLive(_566);
// MIR-NEXT:          _566 = std::arch::x86_64::__m512i::as_i32x16(move _133) -> [return: bb292, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb292: {
// MIR-NEXT:          StorageLive(_567);
// MIR-NEXT:          _567 = std::arch::x86_64::__m512i::as_i32x16(move _134) -> [return: bb293, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb293: {
// MIR-NEXT:          _565 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _566, move _567) -> [return: bb294, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb294: {
// MIR-NEXT:          StorageDead(_567);
// MIR-NEXT:          StorageDead(_566);
// MIR-NEXT:          _132 = move _565 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_565);
// MIR-NEXT:          StorageDead(_134);
// MIR-NEXT:          StorageDead(_133);
// MIR-NEXT:          StorageLive(_568);
// MIR-NEXT:          StorageLive(_569);
// MIR-NEXT:          _569 = std::arch::x86_64::__m512i::as_u32x16(move _132) -> [return: bb295, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb295: {
// MIR-NEXT:          StorageLive(_570);
// MIR-NEXT:          _570 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb296, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb296: {
// MIR-NEXT:          _568 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _569, move _570) -> [return: bb297, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb297: {
// MIR-NEXT:          StorageDead(_570);
// MIR-NEXT:          StorageDead(_569);
// MIR-NEXT:          _131 = move _568 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_568);
// MIR-NEXT:          StorageDead(_132);
// MIR-NEXT:          StorageLive(_135);
// MIR-NEXT:          StorageLive(_136);
// MIR-NEXT:          StorageLive(_137);
// MIR-NEXT:          _137 = copy _146;
// MIR-NEXT:          StorageLive(_571);
// MIR-NEXT:          StorageLive(_572);
// MIR-NEXT:          _572 = std::arch::x86_64::__m512i::as_i32x16(move _148) -> [return: bb298, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb298: {
// MIR-NEXT:          StorageLive(_573);
// MIR-NEXT:          _573 = std::arch::x86_64::__m512i::as_i32x16(move _137) -> [return: bb299, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb299: {
// MIR-NEXT:          _571 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _572, move _573) -> [return: bb300, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb300: {
// MIR-NEXT:          StorageDead(_573);
// MIR-NEXT:          StorageDead(_572);
// MIR-NEXT:          _136 = move _571 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_571);
// MIR-NEXT:          StorageDead(_137);
// MIR-NEXT:          StorageLive(_574);
// MIR-NEXT:          StorageLive(_575);
// MIR-NEXT:          _575 = std::arch::x86_64::__m512i::as_u32x16(move _136) -> [return: bb301, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb301: {
// MIR-NEXT:          StorageLive(_576);
// MIR-NEXT:          _576 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb302, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb302: {
// MIR-NEXT:          _574 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _575, move _576) -> [return: bb303, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb303: {
// MIR-NEXT:          StorageDead(_576);
// MIR-NEXT:          StorageDead(_575);
// MIR-NEXT:          _135 = move _574 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_574);
// MIR-NEXT:          StorageDead(_136);
// MIR-NEXT:          StorageLive(_577);
// MIR-NEXT:          StorageLive(_578);
// MIR-NEXT:          _578 = std::arch::x86_64::__m512i::as_i32x16(move _131) -> [return: bb304, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb304: {
// MIR-NEXT:          StorageLive(_579);
// MIR-NEXT:          _579 = std::arch::x86_64::__m512i::as_i32x16(move _135) -> [return: bb305, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb305: {
// MIR-NEXT:          _577 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _578, move _579) -> [return: bb306, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb306: {
// MIR-NEXT:          StorageDead(_579);
// MIR-NEXT:          StorageDead(_578);
// MIR-NEXT:          _148 = move _577 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_577);
// MIR-NEXT:          StorageDead(_135);
// MIR-NEXT:          StorageDead(_131);
// MIR-NEXT:          StorageLive(_138);
// MIR-NEXT:          _138 = copy _148;
// MIR-NEXT:          StorageLive(_580);
// MIR-NEXT:          StorageLive(_581);
// MIR-NEXT:          _581 = std::arch::x86_64::__m512i::as_i32x16(move _156) -> [return: bb307, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb307: {
// MIR-NEXT:          StorageLive(_582);
// MIR-NEXT:          _582 = std::arch::x86_64::__m512i::as_i32x16(move _138) -> [return: bb308, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb308: {
// MIR-NEXT:          _580 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _581, move _582) -> [return: bb309, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb309: {
// MIR-NEXT:          StorageDead(_582);
// MIR-NEXT:          StorageDead(_581);
// MIR-NEXT:          _156 = move _580 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_580);
// MIR-NEXT:          StorageDead(_138);
// MIR-NEXT:          StorageLive(_139);
// MIR-NEXT:          StorageLive(_140);
// MIR-NEXT:          StorageLive(_141);
// MIR-NEXT:          _141 = copy _158;
// MIR-NEXT:          StorageLive(_142);
// MIR-NEXT:          _142 = copy _156;
// MIR-NEXT:          StorageLive(_583);
// MIR-NEXT:          StorageLive(_584);
// MIR-NEXT:          _584 = std::arch::x86_64::__m512i::as_i32x16(move _141) -> [return: bb310, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb310: {
// MIR-NEXT:          StorageLive(_585);
// MIR-NEXT:          _585 = std::arch::x86_64::__m512i::as_i32x16(move _142) -> [return: bb311, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb311: {
// MIR-NEXT:          _583 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _584, move _585) -> [return: bb312, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb312: {
// MIR-NEXT:          StorageDead(_585);
// MIR-NEXT:          StorageDead(_584);
// MIR-NEXT:          _140 = move _583 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_583);
// MIR-NEXT:          StorageDead(_142);
// MIR-NEXT:          StorageDead(_141);
// MIR-NEXT:          StorageLive(_586);
// MIR-NEXT:          StorageLive(_587);
// MIR-NEXT:          _587 = std::arch::x86_64::__m512i::as_u32x16(move _140) -> [return: bb313, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb313: {
// MIR-NEXT:          StorageLive(_588);
// MIR-NEXT:          _588 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb314, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb314: {
// MIR-NEXT:          _586 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _587, move _588) -> [return: bb315, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb315: {
// MIR-NEXT:          StorageDead(_588);
// MIR-NEXT:          StorageDead(_587);
// MIR-NEXT:          _139 = move _586 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_586);
// MIR-NEXT:          StorageDead(_140);
// MIR-NEXT:          StorageLive(_143);
// MIR-NEXT:          StorageLive(_144);
// MIR-NEXT:          StorageLive(_145);
// MIR-NEXT:          _145 = copy _156;
// MIR-NEXT:          StorageLive(_589);
// MIR-NEXT:          StorageLive(_590);
// MIR-NEXT:          _590 = std::arch::x86_64::__m512i::as_i32x16(move _158) -> [return: bb316, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb316: {
// MIR-NEXT:          StorageLive(_591);
// MIR-NEXT:          _591 = std::arch::x86_64::__m512i::as_i32x16(move _145) -> [return: bb317, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb317: {
// MIR-NEXT:          _589 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _590, move _591) -> [return: bb318, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb318: {
// MIR-NEXT:          StorageDead(_591);
// MIR-NEXT:          StorageDead(_590);
// MIR-NEXT:          _144 = move _589 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_589);
// MIR-NEXT:          StorageDead(_145);
// MIR-NEXT:          StorageLive(_592);
// MIR-NEXT:          StorageLive(_593);
// MIR-NEXT:          _593 = std::arch::x86_64::__m512i::as_u32x16(move _144) -> [return: bb319, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb319: {
// MIR-NEXT:          StorageLive(_594);
// MIR-NEXT:          _594 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb320, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb320: {
// MIR-NEXT:          _592 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _593, move _594) -> [return: bb321, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb321: {
// MIR-NEXT:          StorageDead(_594);
// MIR-NEXT:          StorageDead(_593);
// MIR-NEXT:          _143 = move _592 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_592);
// MIR-NEXT:          StorageDead(_144);
// MIR-NEXT:          StorageLive(_595);
// MIR-NEXT:          StorageLive(_596);
// MIR-NEXT:          _596 = std::arch::x86_64::__m512i::as_i32x16(move _139) -> [return: bb322, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb322: {
// MIR-NEXT:          StorageLive(_597);
// MIR-NEXT:          _597 = std::arch::x86_64::__m512i::as_i32x16(move _143) -> [return: bb323, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb323: {
// MIR-NEXT:          _595 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _596, move _597) -> [return: bb324, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb324: {
// MIR-NEXT:          StorageDead(_597);
// MIR-NEXT:          StorageDead(_596);
// MIR-NEXT:          _158 = move _595 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_595);
// MIR-NEXT:          StorageDead(_143);
// MIR-NEXT:          StorageDead(_139);
// MIR-NEXT:          StorageLive(_147);
// MIR-NEXT:          _147 = copy _158;
// MIR-NEXT:          StorageLive(_598);
// MIR-NEXT:          StorageLive(_599);
// MIR-NEXT:          _599 = std::arch::x86_64::__m512i::as_i32x16(move _146) -> [return: bb325, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb325: {
// MIR-NEXT:          StorageLive(_600);
// MIR-NEXT:          _600 = std::arch::x86_64::__m512i::as_i32x16(move _147) -> [return: bb326, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb326: {
// MIR-NEXT:          _598 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _599, move _600) -> [return: bb327, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb327: {
// MIR-NEXT:          StorageDead(_600);
// MIR-NEXT:          StorageDead(_599);
// MIR-NEXT:          _146 = move _598 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_598);
// MIR-NEXT:          StorageDead(_147);
// MIR-NEXT:          StorageLive(_149);
// MIR-NEXT:          StorageLive(_150);
// MIR-NEXT:          StorageLive(_151);
// MIR-NEXT:          _151 = copy _148;
// MIR-NEXT:          StorageLive(_152);
// MIR-NEXT:          _152 = copy _146;
// MIR-NEXT:          StorageLive(_601);
// MIR-NEXT:          StorageLive(_602);
// MIR-NEXT:          _602 = std::arch::x86_64::__m512i::as_i32x16(move _151) -> [return: bb328, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb328: {
// MIR-NEXT:          StorageLive(_603);
// MIR-NEXT:          _603 = std::arch::x86_64::__m512i::as_i32x16(move _152) -> [return: bb329, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb329: {
// MIR-NEXT:          _601 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _602, move _603) -> [return: bb330, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb330: {
// MIR-NEXT:          StorageDead(_603);
// MIR-NEXT:          StorageDead(_602);
// MIR-NEXT:          _150 = move _601 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_601);
// MIR-NEXT:          StorageDead(_152);
// MIR-NEXT:          StorageDead(_151);
// MIR-NEXT:          StorageLive(_604);
// MIR-NEXT:          StorageLive(_605);
// MIR-NEXT:          _605 = std::arch::x86_64::__m512i::as_u32x16(move _150) -> [return: bb331, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb331: {
// MIR-NEXT:          StorageLive(_606);
// MIR-NEXT:          _606 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb332, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb332: {
// MIR-NEXT:          _604 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _605, move _606) -> [return: bb333, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb333: {
// MIR-NEXT:          StorageDead(_606);
// MIR-NEXT:          StorageDead(_605);
// MIR-NEXT:          _149 = move _604 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_604);
// MIR-NEXT:          StorageDead(_150);
// MIR-NEXT:          StorageLive(_153);
// MIR-NEXT:          StorageLive(_154);
// MIR-NEXT:          StorageLive(_155);
// MIR-NEXT:          _155 = copy _146;
// MIR-NEXT:          StorageLive(_607);
// MIR-NEXT:          StorageLive(_608);
// MIR-NEXT:          _608 = std::arch::x86_64::__m512i::as_i32x16(move _148) -> [return: bb334, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb334: {
// MIR-NEXT:          StorageLive(_609);
// MIR-NEXT:          _609 = std::arch::x86_64::__m512i::as_i32x16(move _155) -> [return: bb335, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb335: {
// MIR-NEXT:          _607 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _608, move _609) -> [return: bb336, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb336: {
// MIR-NEXT:          StorageDead(_609);
// MIR-NEXT:          StorageDead(_608);
// MIR-NEXT:          _154 = move _607 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_607);
// MIR-NEXT:          StorageDead(_155);
// MIR-NEXT:          StorageLive(_610);
// MIR-NEXT:          StorageLive(_611);
// MIR-NEXT:          _611 = std::arch::x86_64::__m512i::as_u32x16(move _154) -> [return: bb337, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb337: {
// MIR-NEXT:          StorageLive(_612);
// MIR-NEXT:          _612 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb338, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb338: {
// MIR-NEXT:          _610 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _611, move _612) -> [return: bb339, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb339: {
// MIR-NEXT:          StorageDead(_612);
// MIR-NEXT:          StorageDead(_611);
// MIR-NEXT:          _153 = move _610 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_610);
// MIR-NEXT:          StorageDead(_154);
// MIR-NEXT:          StorageLive(_613);
// MIR-NEXT:          StorageLive(_614);
// MIR-NEXT:          _614 = std::arch::x86_64::__m512i::as_i32x16(move _149) -> [return: bb340, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb340: {
// MIR-NEXT:          StorageLive(_615);
// MIR-NEXT:          _615 = std::arch::x86_64::__m512i::as_i32x16(move _153) -> [return: bb341, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb341: {
// MIR-NEXT:          _613 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _614, move _615) -> [return: bb342, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb342: {
// MIR-NEXT:          StorageDead(_615);
// MIR-NEXT:          StorageDead(_614);
// MIR-NEXT:          _148 = move _613 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_613);
// MIR-NEXT:          StorageDead(_153);
// MIR-NEXT:          StorageDead(_149);
// MIR-NEXT:          StorageLive(_157);
// MIR-NEXT:          _157 = copy _148;
// MIR-NEXT:          StorageLive(_616);
// MIR-NEXT:          StorageLive(_617);
// MIR-NEXT:          _617 = std::arch::x86_64::__m512i::as_i32x16(move _156) -> [return: bb343, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb343: {
// MIR-NEXT:          StorageLive(_618);
// MIR-NEXT:          _618 = std::arch::x86_64::__m512i::as_i32x16(move _157) -> [return: bb344, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb344: {
// MIR-NEXT:          _616 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _617, move _618) -> [return: bb345, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb345: {
// MIR-NEXT:          StorageDead(_618);
// MIR-NEXT:          StorageDead(_617);
// MIR-NEXT:          _156 = move _616 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_616);
// MIR-NEXT:          StorageDead(_157);
// MIR-NEXT:          StorageLive(_159);
// MIR-NEXT:          StorageLive(_160);
// MIR-NEXT:          StorageLive(_161);
// MIR-NEXT:          _161 = copy _158;
// MIR-NEXT:          StorageLive(_162);
// MIR-NEXT:          _162 = copy _156;
// MIR-NEXT:          StorageLive(_619);
// MIR-NEXT:          StorageLive(_620);
// MIR-NEXT:          _620 = std::arch::x86_64::__m512i::as_i32x16(move _161) -> [return: bb346, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb346: {
// MIR-NEXT:          StorageLive(_621);
// MIR-NEXT:          _621 = std::arch::x86_64::__m512i::as_i32x16(move _162) -> [return: bb347, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb347: {
// MIR-NEXT:          _619 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _620, move _621) -> [return: bb348, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb348: {
// MIR-NEXT:          StorageDead(_621);
// MIR-NEXT:          StorageDead(_620);
// MIR-NEXT:          _160 = move _619 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_619);
// MIR-NEXT:          StorageDead(_162);
// MIR-NEXT:          StorageDead(_161);
// MIR-NEXT:          StorageLive(_622);
// MIR-NEXT:          StorageLive(_623);
// MIR-NEXT:          _623 = std::arch::x86_64::__m512i::as_u32x16(move _160) -> [return: bb349, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb349: {
// MIR-NEXT:          StorageLive(_624);
// MIR-NEXT:          _624 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb350, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb350: {
// MIR-NEXT:          _622 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _623, move _624) -> [return: bb351, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb351: {
// MIR-NEXT:          StorageDead(_624);
// MIR-NEXT:          StorageDead(_623);
// MIR-NEXT:          _159 = move _622 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_622);
// MIR-NEXT:          StorageDead(_160);
// MIR-NEXT:          StorageLive(_163);
// MIR-NEXT:          StorageLive(_164);
// MIR-NEXT:          StorageLive(_165);
// MIR-NEXT:          _165 = copy _156;
// MIR-NEXT:          StorageLive(_625);
// MIR-NEXT:          StorageLive(_626);
// MIR-NEXT:          _626 = std::arch::x86_64::__m512i::as_i32x16(move _158) -> [return: bb352, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb352: {
// MIR-NEXT:          StorageLive(_627);
// MIR-NEXT:          _627 = std::arch::x86_64::__m512i::as_i32x16(move _165) -> [return: bb353, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb353: {
// MIR-NEXT:          _625 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _626, move _627) -> [return: bb354, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb354: {
// MIR-NEXT:          StorageDead(_627);
// MIR-NEXT:          StorageDead(_626);
// MIR-NEXT:          _164 = move _625 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_625);
// MIR-NEXT:          StorageDead(_165);
// MIR-NEXT:          StorageLive(_628);
// MIR-NEXT:          StorageLive(_629);
// MIR-NEXT:          _629 = std::arch::x86_64::__m512i::as_u32x16(move _164) -> [return: bb355, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb355: {
// MIR-NEXT:          StorageLive(_630);
// MIR-NEXT:          _630 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb356, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb356: {
// MIR-NEXT:          _628 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _629, move _630) -> [return: bb357, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb357: {
// MIR-NEXT:          StorageDead(_630);
// MIR-NEXT:          StorageDead(_629);
// MIR-NEXT:          _163 = move _628 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_628);
// MIR-NEXT:          StorageDead(_164);
// MIR-NEXT:          StorageLive(_631);
// MIR-NEXT:          StorageLive(_632);
// MIR-NEXT:          _632 = std::arch::x86_64::__m512i::as_i32x16(move _159) -> [return: bb358, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb358: {
// MIR-NEXT:          StorageLive(_633);
// MIR-NEXT:          _633 = std::arch::x86_64::__m512i::as_i32x16(move _163) -> [return: bb359, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb359: {
// MIR-NEXT:          _631 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _632, move _633) -> [return: bb360, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb360: {
// MIR-NEXT:          StorageDead(_633);
// MIR-NEXT:          StorageDead(_632);
// MIR-NEXT:          _158 = move _631 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_631);
// MIR-NEXT:          StorageDead(_163);
// MIR-NEXT:          StorageDead(_159);
// MIR-NEXT:          StorageLive(_166);
// MIR-NEXT:          _166 = copy _194;
// MIR-NEXT:          StorageLive(_634);
// MIR-NEXT:          StorageLive(_635);
// MIR-NEXT:          _635 = std::arch::x86_64::__m512i::as_i32x16(move _182) -> [return: bb361, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb361: {
// MIR-NEXT:          StorageLive(_636);
// MIR-NEXT:          _636 = std::arch::x86_64::__m512i::as_i32x16(move _166) -> [return: bb362, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb362: {
// MIR-NEXT:          _634 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _635, move _636) -> [return: bb363, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb363: {
// MIR-NEXT:          StorageDead(_636);
// MIR-NEXT:          StorageDead(_635);
// MIR-NEXT:          _182 = move _634 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_634);
// MIR-NEXT:          StorageDead(_166);
// MIR-NEXT:          StorageLive(_167);
// MIR-NEXT:          StorageLive(_168);
// MIR-NEXT:          StorageLive(_169);
// MIR-NEXT:          _169 = copy _184;
// MIR-NEXT:          StorageLive(_170);
// MIR-NEXT:          _170 = copy _182;
// MIR-NEXT:          StorageLive(_637);
// MIR-NEXT:          StorageLive(_638);
// MIR-NEXT:          _638 = std::arch::x86_64::__m512i::as_i32x16(move _169) -> [return: bb364, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb364: {
// MIR-NEXT:          StorageLive(_639);
// MIR-NEXT:          _639 = std::arch::x86_64::__m512i::as_i32x16(move _170) -> [return: bb365, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb365: {
// MIR-NEXT:          _637 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _638, move _639) -> [return: bb366, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb366: {
// MIR-NEXT:          StorageDead(_639);
// MIR-NEXT:          StorageDead(_638);
// MIR-NEXT:          _168 = move _637 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_637);
// MIR-NEXT:          StorageDead(_170);
// MIR-NEXT:          StorageDead(_169);
// MIR-NEXT:          StorageLive(_640);
// MIR-NEXT:          StorageLive(_641);
// MIR-NEXT:          _641 = std::arch::x86_64::__m512i::as_u32x16(move _168) -> [return: bb367, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb367: {
// MIR-NEXT:          StorageLive(_642);
// MIR-NEXT:          _642 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb368, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb368: {
// MIR-NEXT:          _640 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _641, move _642) -> [return: bb369, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb369: {
// MIR-NEXT:          StorageDead(_642);
// MIR-NEXT:          StorageDead(_641);
// MIR-NEXT:          _167 = move _640 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_640);
// MIR-NEXT:          StorageDead(_168);
// MIR-NEXT:          StorageLive(_171);
// MIR-NEXT:          StorageLive(_172);
// MIR-NEXT:          StorageLive(_173);
// MIR-NEXT:          _173 = copy _182;
// MIR-NEXT:          StorageLive(_643);
// MIR-NEXT:          StorageLive(_644);
// MIR-NEXT:          _644 = std::arch::x86_64::__m512i::as_i32x16(move _184) -> [return: bb370, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb370: {
// MIR-NEXT:          StorageLive(_645);
// MIR-NEXT:          _645 = std::arch::x86_64::__m512i::as_i32x16(move _173) -> [return: bb371, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb371: {
// MIR-NEXT:          _643 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _644, move _645) -> [return: bb372, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb372: {
// MIR-NEXT:          StorageDead(_645);
// MIR-NEXT:          StorageDead(_644);
// MIR-NEXT:          _172 = move _643 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_643);
// MIR-NEXT:          StorageDead(_173);
// MIR-NEXT:          StorageLive(_646);
// MIR-NEXT:          StorageLive(_647);
// MIR-NEXT:          _647 = std::arch::x86_64::__m512i::as_u32x16(move _172) -> [return: bb373, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb373: {
// MIR-NEXT:          StorageLive(_648);
// MIR-NEXT:          _648 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb374, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb374: {
// MIR-NEXT:          _646 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _647, move _648) -> [return: bb375, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb375: {
// MIR-NEXT:          StorageDead(_648);
// MIR-NEXT:          StorageDead(_647);
// MIR-NEXT:          _171 = move _646 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_646);
// MIR-NEXT:          StorageDead(_172);
// MIR-NEXT:          StorageLive(_649);
// MIR-NEXT:          StorageLive(_650);
// MIR-NEXT:          _650 = std::arch::x86_64::__m512i::as_i32x16(move _167) -> [return: bb376, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb376: {
// MIR-NEXT:          StorageLive(_651);
// MIR-NEXT:          _651 = std::arch::x86_64::__m512i::as_i32x16(move _171) -> [return: bb377, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb377: {
// MIR-NEXT:          _649 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _650, move _651) -> [return: bb378, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb378: {
// MIR-NEXT:          StorageDead(_651);
// MIR-NEXT:          StorageDead(_650);
// MIR-NEXT:          _184 = move _649 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_649);
// MIR-NEXT:          StorageDead(_171);
// MIR-NEXT:          StorageDead(_167);
// MIR-NEXT:          StorageLive(_174);
// MIR-NEXT:          _174 = copy _184;
// MIR-NEXT:          StorageLive(_652);
// MIR-NEXT:          StorageLive(_653);
// MIR-NEXT:          _653 = std::arch::x86_64::__m512i::as_i32x16(move _192) -> [return: bb379, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb379: {
// MIR-NEXT:          StorageLive(_654);
// MIR-NEXT:          _654 = std::arch::x86_64::__m512i::as_i32x16(move _174) -> [return: bb380, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb380: {
// MIR-NEXT:          _652 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _653, move _654) -> [return: bb381, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb381: {
// MIR-NEXT:          StorageDead(_654);
// MIR-NEXT:          StorageDead(_653);
// MIR-NEXT:          _192 = move _652 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_652);
// MIR-NEXT:          StorageDead(_174);
// MIR-NEXT:          StorageLive(_175);
// MIR-NEXT:          StorageLive(_176);
// MIR-NEXT:          StorageLive(_177);
// MIR-NEXT:          _177 = copy _194;
// MIR-NEXT:          StorageLive(_178);
// MIR-NEXT:          _178 = copy _192;
// MIR-NEXT:          StorageLive(_655);
// MIR-NEXT:          StorageLive(_656);
// MIR-NEXT:          _656 = std::arch::x86_64::__m512i::as_i32x16(move _177) -> [return: bb382, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb382: {
// MIR-NEXT:          StorageLive(_657);
// MIR-NEXT:          _657 = std::arch::x86_64::__m512i::as_i32x16(move _178) -> [return: bb383, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb383: {
// MIR-NEXT:          _655 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _656, move _657) -> [return: bb384, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb384: {
// MIR-NEXT:          StorageDead(_657);
// MIR-NEXT:          StorageDead(_656);
// MIR-NEXT:          _176 = move _655 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_655);
// MIR-NEXT:          StorageDead(_178);
// MIR-NEXT:          StorageDead(_177);
// MIR-NEXT:          StorageLive(_658);
// MIR-NEXT:          StorageLive(_659);
// MIR-NEXT:          _659 = std::arch::x86_64::__m512i::as_u32x16(move _176) -> [return: bb385, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb385: {
// MIR-NEXT:          StorageLive(_660);
// MIR-NEXT:          _660 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb386, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb386: {
// MIR-NEXT:          _658 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _659, move _660) -> [return: bb387, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb387: {
// MIR-NEXT:          StorageDead(_660);
// MIR-NEXT:          StorageDead(_659);
// MIR-NEXT:          _175 = move _658 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_658);
// MIR-NEXT:          StorageDead(_176);
// MIR-NEXT:          StorageLive(_179);
// MIR-NEXT:          StorageLive(_180);
// MIR-NEXT:          StorageLive(_181);
// MIR-NEXT:          _181 = copy _192;
// MIR-NEXT:          StorageLive(_661);
// MIR-NEXT:          StorageLive(_662);
// MIR-NEXT:          _662 = std::arch::x86_64::__m512i::as_i32x16(move _194) -> [return: bb388, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb388: {
// MIR-NEXT:          StorageLive(_663);
// MIR-NEXT:          _663 = std::arch::x86_64::__m512i::as_i32x16(move _181) -> [return: bb389, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb389: {
// MIR-NEXT:          _661 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _662, move _663) -> [return: bb390, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb390: {
// MIR-NEXT:          StorageDead(_663);
// MIR-NEXT:          StorageDead(_662);
// MIR-NEXT:          _180 = move _661 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_661);
// MIR-NEXT:          StorageDead(_181);
// MIR-NEXT:          StorageLive(_664);
// MIR-NEXT:          StorageLive(_665);
// MIR-NEXT:          _665 = std::arch::x86_64::__m512i::as_u32x16(move _180) -> [return: bb391, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb391: {
// MIR-NEXT:          StorageLive(_666);
// MIR-NEXT:          _666 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb392, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb392: {
// MIR-NEXT:          _664 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _665, move _666) -> [return: bb393, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb393: {
// MIR-NEXT:          StorageDead(_666);
// MIR-NEXT:          StorageDead(_665);
// MIR-NEXT:          _179 = move _664 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_664);
// MIR-NEXT:          StorageDead(_180);
// MIR-NEXT:          StorageLive(_667);
// MIR-NEXT:          StorageLive(_668);
// MIR-NEXT:          _668 = std::arch::x86_64::__m512i::as_i32x16(move _175) -> [return: bb394, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb394: {
// MIR-NEXT:          StorageLive(_669);
// MIR-NEXT:          _669 = std::arch::x86_64::__m512i::as_i32x16(move _179) -> [return: bb395, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb395: {
// MIR-NEXT:          _667 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _668, move _669) -> [return: bb396, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb396: {
// MIR-NEXT:          StorageDead(_669);
// MIR-NEXT:          StorageDead(_668);
// MIR-NEXT:          _194 = move _667 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_667);
// MIR-NEXT:          StorageDead(_179);
// MIR-NEXT:          StorageDead(_175);
// MIR-NEXT:          StorageLive(_183);
// MIR-NEXT:          _183 = copy _194;
// MIR-NEXT:          StorageLive(_670);
// MIR-NEXT:          StorageLive(_671);
// MIR-NEXT:          _671 = std::arch::x86_64::__m512i::as_i32x16(move _182) -> [return: bb397, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb397: {
// MIR-NEXT:          StorageLive(_672);
// MIR-NEXT:          _672 = std::arch::x86_64::__m512i::as_i32x16(move _183) -> [return: bb398, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb398: {
// MIR-NEXT:          _670 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _671, move _672) -> [return: bb399, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb399: {
// MIR-NEXT:          StorageDead(_672);
// MIR-NEXT:          StorageDead(_671);
// MIR-NEXT:          _182 = move _670 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_670);
// MIR-NEXT:          StorageDead(_183);
// MIR-NEXT:          StorageLive(_185);
// MIR-NEXT:          StorageLive(_186);
// MIR-NEXT:          StorageLive(_187);
// MIR-NEXT:          _187 = copy _184;
// MIR-NEXT:          StorageLive(_188);
// MIR-NEXT:          _188 = copy _182;
// MIR-NEXT:          StorageLive(_673);
// MIR-NEXT:          StorageLive(_674);
// MIR-NEXT:          _674 = std::arch::x86_64::__m512i::as_i32x16(move _187) -> [return: bb400, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb400: {
// MIR-NEXT:          StorageLive(_675);
// MIR-NEXT:          _675 = std::arch::x86_64::__m512i::as_i32x16(move _188) -> [return: bb401, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb401: {
// MIR-NEXT:          _673 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _674, move _675) -> [return: bb402, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb402: {
// MIR-NEXT:          StorageDead(_675);
// MIR-NEXT:          StorageDead(_674);
// MIR-NEXT:          _186 = move _673 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_673);
// MIR-NEXT:          StorageDead(_188);
// MIR-NEXT:          StorageDead(_187);
// MIR-NEXT:          StorageLive(_676);
// MIR-NEXT:          StorageLive(_677);
// MIR-NEXT:          _677 = std::arch::x86_64::__m512i::as_u32x16(move _186) -> [return: bb403, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb403: {
// MIR-NEXT:          StorageLive(_678);
// MIR-NEXT:          _678 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb404, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb404: {
// MIR-NEXT:          _676 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _677, move _678) -> [return: bb405, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb405: {
// MIR-NEXT:          StorageDead(_678);
// MIR-NEXT:          StorageDead(_677);
// MIR-NEXT:          _185 = move _676 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_676);
// MIR-NEXT:          StorageDead(_186);
// MIR-NEXT:          StorageLive(_189);
// MIR-NEXT:          StorageLive(_190);
// MIR-NEXT:          StorageLive(_191);
// MIR-NEXT:          _191 = copy _182;
// MIR-NEXT:          StorageLive(_679);
// MIR-NEXT:          StorageLive(_680);
// MIR-NEXT:          _680 = std::arch::x86_64::__m512i::as_i32x16(move _184) -> [return: bb406, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb406: {
// MIR-NEXT:          StorageLive(_681);
// MIR-NEXT:          _681 = std::arch::x86_64::__m512i::as_i32x16(move _191) -> [return: bb407, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb407: {
// MIR-NEXT:          _679 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _680, move _681) -> [return: bb408, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb408: {
// MIR-NEXT:          StorageDead(_681);
// MIR-NEXT:          StorageDead(_680);
// MIR-NEXT:          _190 = move _679 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_679);
// MIR-NEXT:          StorageDead(_191);
// MIR-NEXT:          StorageLive(_682);
// MIR-NEXT:          StorageLive(_683);
// MIR-NEXT:          _683 = std::arch::x86_64::__m512i::as_u32x16(move _190) -> [return: bb409, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb409: {
// MIR-NEXT:          StorageLive(_684);
// MIR-NEXT:          _684 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb410, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb410: {
// MIR-NEXT:          _682 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _683, move _684) -> [return: bb411, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb411: {
// MIR-NEXT:          StorageDead(_684);
// MIR-NEXT:          StorageDead(_683);
// MIR-NEXT:          _189 = move _682 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_682);
// MIR-NEXT:          StorageDead(_190);
// MIR-NEXT:          StorageLive(_685);
// MIR-NEXT:          StorageLive(_686);
// MIR-NEXT:          _686 = std::arch::x86_64::__m512i::as_i32x16(move _185) -> [return: bb412, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb412: {
// MIR-NEXT:          StorageLive(_687);
// MIR-NEXT:          _687 = std::arch::x86_64::__m512i::as_i32x16(move _189) -> [return: bb413, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb413: {
// MIR-NEXT:          _685 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _686, move _687) -> [return: bb414, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb414: {
// MIR-NEXT:          StorageDead(_687);
// MIR-NEXT:          StorageDead(_686);
// MIR-NEXT:          _184 = move _685 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_685);
// MIR-NEXT:          StorageDead(_189);
// MIR-NEXT:          StorageDead(_185);
// MIR-NEXT:          StorageLive(_193);
// MIR-NEXT:          _193 = copy _184;
// MIR-NEXT:          StorageLive(_688);
// MIR-NEXT:          StorageLive(_689);
// MIR-NEXT:          _689 = std::arch::x86_64::__m512i::as_i32x16(move _192) -> [return: bb415, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb415: {
// MIR-NEXT:          StorageLive(_690);
// MIR-NEXT:          _690 = std::arch::x86_64::__m512i::as_i32x16(move _193) -> [return: bb416, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb416: {
// MIR-NEXT:          _688 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _689, move _690) -> [return: bb417, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb417: {
// MIR-NEXT:          StorageDead(_690);
// MIR-NEXT:          StorageDead(_689);
// MIR-NEXT:          _192 = move _688 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_688);
// MIR-NEXT:          StorageDead(_193);
// MIR-NEXT:          StorageLive(_195);
// MIR-NEXT:          StorageLive(_196);
// MIR-NEXT:          StorageLive(_197);
// MIR-NEXT:          _197 = copy _194;
// MIR-NEXT:          StorageLive(_198);
// MIR-NEXT:          _198 = copy _192;
// MIR-NEXT:          StorageLive(_691);
// MIR-NEXT:          StorageLive(_692);
// MIR-NEXT:          _692 = std::arch::x86_64::__m512i::as_i32x16(move _197) -> [return: bb418, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb418: {
// MIR-NEXT:          StorageLive(_693);
// MIR-NEXT:          _693 = std::arch::x86_64::__m512i::as_i32x16(move _198) -> [return: bb419, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb419: {
// MIR-NEXT:          _691 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _692, move _693) -> [return: bb420, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb420: {
// MIR-NEXT:          StorageDead(_693);
// MIR-NEXT:          StorageDead(_692);
// MIR-NEXT:          _196 = move _691 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_691);
// MIR-NEXT:          StorageDead(_198);
// MIR-NEXT:          StorageDead(_197);
// MIR-NEXT:          StorageLive(_694);
// MIR-NEXT:          StorageLive(_695);
// MIR-NEXT:          _695 = std::arch::x86_64::__m512i::as_u32x16(move _196) -> [return: bb421, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb421: {
// MIR-NEXT:          StorageLive(_696);
// MIR-NEXT:          _696 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb422, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb422: {
// MIR-NEXT:          _694 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _695, move _696) -> [return: bb423, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb423: {
// MIR-NEXT:          StorageDead(_696);
// MIR-NEXT:          StorageDead(_695);
// MIR-NEXT:          _195 = move _694 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_694);
// MIR-NEXT:          StorageDead(_196);
// MIR-NEXT:          StorageLive(_199);
// MIR-NEXT:          StorageLive(_200);
// MIR-NEXT:          StorageLive(_201);
// MIR-NEXT:          _201 = copy _192;
// MIR-NEXT:          StorageLive(_697);
// MIR-NEXT:          StorageLive(_698);
// MIR-NEXT:          _698 = std::arch::x86_64::__m512i::as_i32x16(move _194) -> [return: bb424, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb424: {
// MIR-NEXT:          StorageLive(_699);
// MIR-NEXT:          _699 = std::arch::x86_64::__m512i::as_i32x16(move _201) -> [return: bb425, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb425: {
// MIR-NEXT:          _697 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _698, move _699) -> [return: bb426, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb426: {
// MIR-NEXT:          StorageDead(_699);
// MIR-NEXT:          StorageDead(_698);
// MIR-NEXT:          _200 = move _697 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_697);
// MIR-NEXT:          StorageDead(_201);
// MIR-NEXT:          StorageLive(_700);
// MIR-NEXT:          StorageLive(_701);
// MIR-NEXT:          _701 = std::arch::x86_64::__m512i::as_u32x16(move _200) -> [return: bb427, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb427: {
// MIR-NEXT:          StorageLive(_702);
// MIR-NEXT:          _702 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb428, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb428: {
// MIR-NEXT:          _700 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _701, move _702) -> [return: bb429, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb429: {
// MIR-NEXT:          StorageDead(_702);
// MIR-NEXT:          StorageDead(_701);
// MIR-NEXT:          _199 = move _700 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_700);
// MIR-NEXT:          StorageDead(_200);
// MIR-NEXT:          StorageLive(_703);
// MIR-NEXT:          StorageLive(_704);
// MIR-NEXT:          _704 = std::arch::x86_64::__m512i::as_i32x16(move _195) -> [return: bb430, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb430: {
// MIR-NEXT:          StorageLive(_705);
// MIR-NEXT:          _705 = std::arch::x86_64::__m512i::as_i32x16(move _199) -> [return: bb431, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb431: {
// MIR-NEXT:          _703 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _704, move _705) -> [return: bb432, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb432: {
// MIR-NEXT:          StorageDead(_705);
// MIR-NEXT:          StorageDead(_704);
// MIR-NEXT:          _194 = move _703 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_703);
// MIR-NEXT:          StorageDead(_199);
// MIR-NEXT:          StorageDead(_195);
// MIR-NEXT:          StorageLive(_202);
// MIR-NEXT:          _202 = copy _230;
// MIR-NEXT:          StorageLive(_706);
// MIR-NEXT:          StorageLive(_707);
// MIR-NEXT:          _707 = std::arch::x86_64::__m512i::as_i32x16(move _218) -> [return: bb433, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb433: {
// MIR-NEXT:          StorageLive(_708);
// MIR-NEXT:          _708 = std::arch::x86_64::__m512i::as_i32x16(move _202) -> [return: bb434, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb434: {
// MIR-NEXT:          _706 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _707, move _708) -> [return: bb435, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb435: {
// MIR-NEXT:          StorageDead(_708);
// MIR-NEXT:          StorageDead(_707);
// MIR-NEXT:          _218 = move _706 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_706);
// MIR-NEXT:          StorageDead(_202);
// MIR-NEXT:          StorageLive(_203);
// MIR-NEXT:          StorageLive(_204);
// MIR-NEXT:          StorageLive(_205);
// MIR-NEXT:          _205 = copy _220;
// MIR-NEXT:          StorageLive(_206);
// MIR-NEXT:          _206 = copy _218;
// MIR-NEXT:          StorageLive(_709);
// MIR-NEXT:          StorageLive(_710);
// MIR-NEXT:          _710 = std::arch::x86_64::__m512i::as_i32x16(move _205) -> [return: bb436, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb436: {
// MIR-NEXT:          StorageLive(_711);
// MIR-NEXT:          _711 = std::arch::x86_64::__m512i::as_i32x16(move _206) -> [return: bb437, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb437: {
// MIR-NEXT:          _709 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _710, move _711) -> [return: bb438, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb438: {
// MIR-NEXT:          StorageDead(_711);
// MIR-NEXT:          StorageDead(_710);
// MIR-NEXT:          _204 = move _709 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_709);
// MIR-NEXT:          StorageDead(_206);
// MIR-NEXT:          StorageDead(_205);
// MIR-NEXT:          StorageLive(_712);
// MIR-NEXT:          StorageLive(_713);
// MIR-NEXT:          _713 = std::arch::x86_64::__m512i::as_u32x16(move _204) -> [return: bb439, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb439: {
// MIR-NEXT:          StorageLive(_714);
// MIR-NEXT:          _714 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb440, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb440: {
// MIR-NEXT:          _712 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _713, move _714) -> [return: bb441, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb441: {
// MIR-NEXT:          StorageDead(_714);
// MIR-NEXT:          StorageDead(_713);
// MIR-NEXT:          _203 = move _712 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_712);
// MIR-NEXT:          StorageDead(_204);
// MIR-NEXT:          StorageLive(_207);
// MIR-NEXT:          StorageLive(_208);
// MIR-NEXT:          StorageLive(_209);
// MIR-NEXT:          _209 = copy _218;
// MIR-NEXT:          StorageLive(_715);
// MIR-NEXT:          StorageLive(_716);
// MIR-NEXT:          _716 = std::arch::x86_64::__m512i::as_i32x16(move _220) -> [return: bb442, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb442: {
// MIR-NEXT:          StorageLive(_717);
// MIR-NEXT:          _717 = std::arch::x86_64::__m512i::as_i32x16(move _209) -> [return: bb443, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb443: {
// MIR-NEXT:          _715 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _716, move _717) -> [return: bb444, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb444: {
// MIR-NEXT:          StorageDead(_717);
// MIR-NEXT:          StorageDead(_716);
// MIR-NEXT:          _208 = move _715 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_715);
// MIR-NEXT:          StorageDead(_209);
// MIR-NEXT:          StorageLive(_718);
// MIR-NEXT:          StorageLive(_719);
// MIR-NEXT:          _719 = std::arch::x86_64::__m512i::as_u32x16(move _208) -> [return: bb445, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb445: {
// MIR-NEXT:          StorageLive(_720);
// MIR-NEXT:          _720 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb446, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb446: {
// MIR-NEXT:          _718 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _719, move _720) -> [return: bb447, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb447: {
// MIR-NEXT:          StorageDead(_720);
// MIR-NEXT:          StorageDead(_719);
// MIR-NEXT:          _207 = move _718 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_718);
// MIR-NEXT:          StorageDead(_208);
// MIR-NEXT:          StorageLive(_721);
// MIR-NEXT:          StorageLive(_722);
// MIR-NEXT:          _722 = std::arch::x86_64::__m512i::as_i32x16(move _203) -> [return: bb448, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb448: {
// MIR-NEXT:          StorageLive(_723);
// MIR-NEXT:          _723 = std::arch::x86_64::__m512i::as_i32x16(move _207) -> [return: bb449, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb449: {
// MIR-NEXT:          _721 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _722, move _723) -> [return: bb450, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb450: {
// MIR-NEXT:          StorageDead(_723);
// MIR-NEXT:          StorageDead(_722);
// MIR-NEXT:          _220 = move _721 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_721);
// MIR-NEXT:          StorageDead(_207);
// MIR-NEXT:          StorageDead(_203);
// MIR-NEXT:          StorageLive(_210);
// MIR-NEXT:          _210 = copy _220;
// MIR-NEXT:          StorageLive(_724);
// MIR-NEXT:          StorageLive(_725);
// MIR-NEXT:          _725 = std::arch::x86_64::__m512i::as_i32x16(move _228) -> [return: bb451, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb451: {
// MIR-NEXT:          StorageLive(_726);
// MIR-NEXT:          _726 = std::arch::x86_64::__m512i::as_i32x16(move _210) -> [return: bb452, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb452: {
// MIR-NEXT:          _724 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _725, move _726) -> [return: bb453, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb453: {
// MIR-NEXT:          StorageDead(_726);
// MIR-NEXT:          StorageDead(_725);
// MIR-NEXT:          _228 = move _724 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_724);
// MIR-NEXT:          StorageDead(_210);
// MIR-NEXT:          StorageLive(_211);
// MIR-NEXT:          StorageLive(_212);
// MIR-NEXT:          StorageLive(_213);
// MIR-NEXT:          _213 = copy _230;
// MIR-NEXT:          StorageLive(_214);
// MIR-NEXT:          _214 = copy _228;
// MIR-NEXT:          StorageLive(_727);
// MIR-NEXT:          StorageLive(_728);
// MIR-NEXT:          _728 = std::arch::x86_64::__m512i::as_i32x16(move _213) -> [return: bb454, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb454: {
// MIR-NEXT:          StorageLive(_729);
// MIR-NEXT:          _729 = std::arch::x86_64::__m512i::as_i32x16(move _214) -> [return: bb455, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb455: {
// MIR-NEXT:          _727 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _728, move _729) -> [return: bb456, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb456: {
// MIR-NEXT:          StorageDead(_729);
// MIR-NEXT:          StorageDead(_728);
// MIR-NEXT:          _212 = move _727 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_727);
// MIR-NEXT:          StorageDead(_214);
// MIR-NEXT:          StorageDead(_213);
// MIR-NEXT:          StorageLive(_730);
// MIR-NEXT:          StorageLive(_731);
// MIR-NEXT:          _731 = std::arch::x86_64::__m512i::as_u32x16(move _212) -> [return: bb457, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb457: {
// MIR-NEXT:          StorageLive(_732);
// MIR-NEXT:          _732 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb458, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb458: {
// MIR-NEXT:          _730 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _731, move _732) -> [return: bb459, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb459: {
// MIR-NEXT:          StorageDead(_732);
// MIR-NEXT:          StorageDead(_731);
// MIR-NEXT:          _211 = move _730 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_730);
// MIR-NEXT:          StorageDead(_212);
// MIR-NEXT:          StorageLive(_215);
// MIR-NEXT:          StorageLive(_216);
// MIR-NEXT:          StorageLive(_217);
// MIR-NEXT:          _217 = copy _228;
// MIR-NEXT:          StorageLive(_733);
// MIR-NEXT:          StorageLive(_734);
// MIR-NEXT:          _734 = std::arch::x86_64::__m512i::as_i32x16(move _230) -> [return: bb460, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb460: {
// MIR-NEXT:          StorageLive(_735);
// MIR-NEXT:          _735 = std::arch::x86_64::__m512i::as_i32x16(move _217) -> [return: bb461, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb461: {
// MIR-NEXT:          _733 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _734, move _735) -> [return: bb462, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb462: {
// MIR-NEXT:          StorageDead(_735);
// MIR-NEXT:          StorageDead(_734);
// MIR-NEXT:          _216 = move _733 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_733);
// MIR-NEXT:          StorageDead(_217);
// MIR-NEXT:          StorageLive(_736);
// MIR-NEXT:          StorageLive(_737);
// MIR-NEXT:          _737 = std::arch::x86_64::__m512i::as_u32x16(move _216) -> [return: bb463, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb463: {
// MIR-NEXT:          StorageLive(_738);
// MIR-NEXT:          _738 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb464, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb464: {
// MIR-NEXT:          _736 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _737, move _738) -> [return: bb465, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb465: {
// MIR-NEXT:          StorageDead(_738);
// MIR-NEXT:          StorageDead(_737);
// MIR-NEXT:          _215 = move _736 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_736);
// MIR-NEXT:          StorageDead(_216);
// MIR-NEXT:          StorageLive(_739);
// MIR-NEXT:          StorageLive(_740);
// MIR-NEXT:          _740 = std::arch::x86_64::__m512i::as_i32x16(move _211) -> [return: bb466, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb466: {
// MIR-NEXT:          StorageLive(_741);
// MIR-NEXT:          _741 = std::arch::x86_64::__m512i::as_i32x16(move _215) -> [return: bb467, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb467: {
// MIR-NEXT:          _739 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _740, move _741) -> [return: bb468, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb468: {
// MIR-NEXT:          StorageDead(_741);
// MIR-NEXT:          StorageDead(_740);
// MIR-NEXT:          _230 = move _739 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_739);
// MIR-NEXT:          StorageDead(_215);
// MIR-NEXT:          StorageDead(_211);
// MIR-NEXT:          StorageLive(_219);
// MIR-NEXT:          _219 = copy _230;
// MIR-NEXT:          StorageLive(_742);
// MIR-NEXT:          StorageLive(_743);
// MIR-NEXT:          _743 = std::arch::x86_64::__m512i::as_i32x16(move _218) -> [return: bb469, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb469: {
// MIR-NEXT:          StorageLive(_744);
// MIR-NEXT:          _744 = std::arch::x86_64::__m512i::as_i32x16(move _219) -> [return: bb470, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb470: {
// MIR-NEXT:          _742 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _743, move _744) -> [return: bb471, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb471: {
// MIR-NEXT:          StorageDead(_744);
// MIR-NEXT:          StorageDead(_743);
// MIR-NEXT:          _218 = move _742 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_742);
// MIR-NEXT:          StorageDead(_219);
// MIR-NEXT:          StorageLive(_221);
// MIR-NEXT:          StorageLive(_222);
// MIR-NEXT:          StorageLive(_223);
// MIR-NEXT:          _223 = copy _220;
// MIR-NEXT:          StorageLive(_224);
// MIR-NEXT:          _224 = copy _218;
// MIR-NEXT:          StorageLive(_745);
// MIR-NEXT:          StorageLive(_746);
// MIR-NEXT:          _746 = std::arch::x86_64::__m512i::as_i32x16(move _223) -> [return: bb472, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb472: {
// MIR-NEXT:          StorageLive(_747);
// MIR-NEXT:          _747 = std::arch::x86_64::__m512i::as_i32x16(move _224) -> [return: bb473, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb473: {
// MIR-NEXT:          _745 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _746, move _747) -> [return: bb474, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb474: {
// MIR-NEXT:          StorageDead(_747);
// MIR-NEXT:          StorageDead(_746);
// MIR-NEXT:          _222 = move _745 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_745);
// MIR-NEXT:          StorageDead(_224);
// MIR-NEXT:          StorageDead(_223);
// MIR-NEXT:          StorageLive(_748);
// MIR-NEXT:          StorageLive(_749);
// MIR-NEXT:          _749 = std::arch::x86_64::__m512i::as_u32x16(move _222) -> [return: bb475, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb475: {
// MIR-NEXT:          StorageLive(_750);
// MIR-NEXT:          _750 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb476, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb476: {
// MIR-NEXT:          _748 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _749, move _750) -> [return: bb477, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb477: {
// MIR-NEXT:          StorageDead(_750);
// MIR-NEXT:          StorageDead(_749);
// MIR-NEXT:          _221 = move _748 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_748);
// MIR-NEXT:          StorageDead(_222);
// MIR-NEXT:          StorageLive(_225);
// MIR-NEXT:          StorageLive(_226);
// MIR-NEXT:          StorageLive(_227);
// MIR-NEXT:          _227 = copy _218;
// MIR-NEXT:          StorageLive(_751);
// MIR-NEXT:          StorageLive(_752);
// MIR-NEXT:          _752 = std::arch::x86_64::__m512i::as_i32x16(move _220) -> [return: bb478, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb478: {
// MIR-NEXT:          StorageLive(_753);
// MIR-NEXT:          _753 = std::arch::x86_64::__m512i::as_i32x16(move _227) -> [return: bb479, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb479: {
// MIR-NEXT:          _751 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _752, move _753) -> [return: bb480, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb480: {
// MIR-NEXT:          StorageDead(_753);
// MIR-NEXT:          StorageDead(_752);
// MIR-NEXT:          _226 = move _751 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_751);
// MIR-NEXT:          StorageDead(_227);
// MIR-NEXT:          StorageLive(_754);
// MIR-NEXT:          StorageLive(_755);
// MIR-NEXT:          _755 = std::arch::x86_64::__m512i::as_u32x16(move _226) -> [return: bb481, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb481: {
// MIR-NEXT:          StorageLive(_756);
// MIR-NEXT:          _756 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb482, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb482: {
// MIR-NEXT:          _754 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _755, move _756) -> [return: bb483, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb483: {
// MIR-NEXT:          StorageDead(_756);
// MIR-NEXT:          StorageDead(_755);
// MIR-NEXT:          _225 = move _754 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_754);
// MIR-NEXT:          StorageDead(_226);
// MIR-NEXT:          StorageLive(_757);
// MIR-NEXT:          StorageLive(_758);
// MIR-NEXT:          _758 = std::arch::x86_64::__m512i::as_i32x16(move _221) -> [return: bb484, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb484: {
// MIR-NEXT:          StorageLive(_759);
// MIR-NEXT:          _759 = std::arch::x86_64::__m512i::as_i32x16(move _225) -> [return: bb485, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb485: {
// MIR-NEXT:          _757 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _758, move _759) -> [return: bb486, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb486: {
// MIR-NEXT:          StorageDead(_759);
// MIR-NEXT:          StorageDead(_758);
// MIR-NEXT:          _220 = move _757 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_757);
// MIR-NEXT:          StorageDead(_225);
// MIR-NEXT:          StorageDead(_221);
// MIR-NEXT:          StorageLive(_229);
// MIR-NEXT:          _229 = copy _220;
// MIR-NEXT:          StorageLive(_760);
// MIR-NEXT:          StorageLive(_761);
// MIR-NEXT:          _761 = std::arch::x86_64::__m512i::as_i32x16(move _228) -> [return: bb487, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb487: {
// MIR-NEXT:          StorageLive(_762);
// MIR-NEXT:          _762 = std::arch::x86_64::__m512i::as_i32x16(move _229) -> [return: bb488, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb488: {
// MIR-NEXT:          _760 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _761, move _762) -> [return: bb489, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb489: {
// MIR-NEXT:          StorageDead(_762);
// MIR-NEXT:          StorageDead(_761);
// MIR-NEXT:          _228 = move _760 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_760);
// MIR-NEXT:          StorageDead(_229);
// MIR-NEXT:          StorageLive(_231);
// MIR-NEXT:          StorageLive(_232);
// MIR-NEXT:          StorageLive(_233);
// MIR-NEXT:          _233 = copy _230;
// MIR-NEXT:          StorageLive(_234);
// MIR-NEXT:          _234 = copy _228;
// MIR-NEXT:          StorageLive(_763);
// MIR-NEXT:          StorageLive(_764);
// MIR-NEXT:          _764 = std::arch::x86_64::__m512i::as_i32x16(move _233) -> [return: bb490, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb490: {
// MIR-NEXT:          StorageLive(_765);
// MIR-NEXT:          _765 = std::arch::x86_64::__m512i::as_i32x16(move _234) -> [return: bb491, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb491: {
// MIR-NEXT:          _763 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _764, move _765) -> [return: bb492, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb492: {
// MIR-NEXT:          StorageDead(_765);
// MIR-NEXT:          StorageDead(_764);
// MIR-NEXT:          _232 = move _763 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_763);
// MIR-NEXT:          StorageDead(_234);
// MIR-NEXT:          StorageDead(_233);
// MIR-NEXT:          StorageLive(_766);
// MIR-NEXT:          StorageLive(_767);
// MIR-NEXT:          _767 = std::arch::x86_64::__m512i::as_u32x16(move _232) -> [return: bb493, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb493: {
// MIR-NEXT:          StorageLive(_768);
// MIR-NEXT:          _768 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb494, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb494: {
// MIR-NEXT:          _766 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _767, move _768) -> [return: bb495, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb495: {
// MIR-NEXT:          StorageDead(_768);
// MIR-NEXT:          StorageDead(_767);
// MIR-NEXT:          _231 = move _766 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_766);
// MIR-NEXT:          StorageDead(_232);
// MIR-NEXT:          StorageLive(_235);
// MIR-NEXT:          StorageLive(_236);
// MIR-NEXT:          StorageLive(_237);
// MIR-NEXT:          _237 = copy _228;
// MIR-NEXT:          StorageLive(_769);
// MIR-NEXT:          StorageLive(_770);
// MIR-NEXT:          _770 = std::arch::x86_64::__m512i::as_i32x16(move _230) -> [return: bb496, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb496: {
// MIR-NEXT:          StorageLive(_771);
// MIR-NEXT:          _771 = std::arch::x86_64::__m512i::as_i32x16(move _237) -> [return: bb497, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb497: {
// MIR-NEXT:          _769 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _770, move _771) -> [return: bb498, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb498: {
// MIR-NEXT:          StorageDead(_771);
// MIR-NEXT:          StorageDead(_770);
// MIR-NEXT:          _236 = move _769 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_769);
// MIR-NEXT:          StorageDead(_237);
// MIR-NEXT:          StorageLive(_772);
// MIR-NEXT:          StorageLive(_773);
// MIR-NEXT:          _773 = std::arch::x86_64::__m512i::as_u32x16(move _236) -> [return: bb499, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb499: {
// MIR-NEXT:          StorageLive(_774);
// MIR-NEXT:          _774 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb500, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb500: {
// MIR-NEXT:          _772 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _773, move _774) -> [return: bb501, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb501: {
// MIR-NEXT:          StorageDead(_774);
// MIR-NEXT:          StorageDead(_773);
// MIR-NEXT:          _235 = move _772 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_772);
// MIR-NEXT:          StorageDead(_236);
// MIR-NEXT:          StorageLive(_775);
// MIR-NEXT:          StorageLive(_776);
// MIR-NEXT:          _776 = std::arch::x86_64::__m512i::as_i32x16(move _231) -> [return: bb502, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb502: {
// MIR-NEXT:          StorageLive(_777);
// MIR-NEXT:          _777 = std::arch::x86_64::__m512i::as_i32x16(move _235) -> [return: bb503, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb503: {
// MIR-NEXT:          _775 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _776, move _777) -> [return: bb504, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb504: {
// MIR-NEXT:          StorageDead(_777);
// MIR-NEXT:          StorageDead(_776);
// MIR-NEXT:          _230 = move _775 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_775);
// MIR-NEXT:          StorageDead(_235);
// MIR-NEXT:          StorageDead(_231);
// MIR-NEXT:          StorageLive(_238);
// MIR-NEXT:          _238 = copy _266;
// MIR-NEXT:          StorageLive(_778);
// MIR-NEXT:          StorageLive(_779);
// MIR-NEXT:          _779 = std::arch::x86_64::__m512i::as_i32x16(move _254) -> [return: bb505, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb505: {
// MIR-NEXT:          StorageLive(_780);
// MIR-NEXT:          _780 = std::arch::x86_64::__m512i::as_i32x16(move _238) -> [return: bb506, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb506: {
// MIR-NEXT:          _778 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _779, move _780) -> [return: bb507, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb507: {
// MIR-NEXT:          StorageDead(_780);
// MIR-NEXT:          StorageDead(_779);
// MIR-NEXT:          _254 = move _778 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_778);
// MIR-NEXT:          StorageDead(_238);
// MIR-NEXT:          StorageLive(_239);
// MIR-NEXT:          StorageLive(_240);
// MIR-NEXT:          StorageLive(_241);
// MIR-NEXT:          _241 = copy _256;
// MIR-NEXT:          StorageLive(_242);
// MIR-NEXT:          _242 = copy _254;
// MIR-NEXT:          StorageLive(_781);
// MIR-NEXT:          StorageLive(_782);
// MIR-NEXT:          _782 = std::arch::x86_64::__m512i::as_i32x16(move _241) -> [return: bb508, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb508: {
// MIR-NEXT:          StorageLive(_783);
// MIR-NEXT:          _783 = std::arch::x86_64::__m512i::as_i32x16(move _242) -> [return: bb509, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb509: {
// MIR-NEXT:          _781 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _782, move _783) -> [return: bb510, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb510: {
// MIR-NEXT:          StorageDead(_783);
// MIR-NEXT:          StorageDead(_782);
// MIR-NEXT:          _240 = move _781 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_781);
// MIR-NEXT:          StorageDead(_242);
// MIR-NEXT:          StorageDead(_241);
// MIR-NEXT:          StorageLive(_784);
// MIR-NEXT:          StorageLive(_785);
// MIR-NEXT:          _785 = std::arch::x86_64::__m512i::as_u32x16(move _240) -> [return: bb511, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb511: {
// MIR-NEXT:          StorageLive(_786);
// MIR-NEXT:          _786 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb512, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb512: {
// MIR-NEXT:          _784 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _785, move _786) -> [return: bb513, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb513: {
// MIR-NEXT:          StorageDead(_786);
// MIR-NEXT:          StorageDead(_785);
// MIR-NEXT:          _239 = move _784 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_784);
// MIR-NEXT:          StorageDead(_240);
// MIR-NEXT:          StorageLive(_243);
// MIR-NEXT:          StorageLive(_244);
// MIR-NEXT:          StorageLive(_245);
// MIR-NEXT:          _245 = copy _254;
// MIR-NEXT:          StorageLive(_787);
// MIR-NEXT:          StorageLive(_788);
// MIR-NEXT:          _788 = std::arch::x86_64::__m512i::as_i32x16(move _256) -> [return: bb514, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb514: {
// MIR-NEXT:          StorageLive(_789);
// MIR-NEXT:          _789 = std::arch::x86_64::__m512i::as_i32x16(move _245) -> [return: bb515, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb515: {
// MIR-NEXT:          _787 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _788, move _789) -> [return: bb516, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb516: {
// MIR-NEXT:          StorageDead(_789);
// MIR-NEXT:          StorageDead(_788);
// MIR-NEXT:          _244 = move _787 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_787);
// MIR-NEXT:          StorageDead(_245);
// MIR-NEXT:          StorageLive(_790);
// MIR-NEXT:          StorageLive(_791);
// MIR-NEXT:          _791 = std::arch::x86_64::__m512i::as_u32x16(move _244) -> [return: bb517, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb517: {
// MIR-NEXT:          StorageLive(_792);
// MIR-NEXT:          _792 = core::core_arch::simd::Simd::<u32, 16>::splat(const 16_u32) -> [return: bb518, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb518: {
// MIR-NEXT:          _790 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _791, move _792) -> [return: bb519, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb519: {
// MIR-NEXT:          StorageDead(_792);
// MIR-NEXT:          StorageDead(_791);
// MIR-NEXT:          _243 = move _790 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_790);
// MIR-NEXT:          StorageDead(_244);
// MIR-NEXT:          StorageLive(_793);
// MIR-NEXT:          StorageLive(_794);
// MIR-NEXT:          _794 = std::arch::x86_64::__m512i::as_i32x16(move _239) -> [return: bb520, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb520: {
// MIR-NEXT:          StorageLive(_795);
// MIR-NEXT:          _795 = std::arch::x86_64::__m512i::as_i32x16(move _243) -> [return: bb521, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb521: {
// MIR-NEXT:          _793 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _794, move _795) -> [return: bb522, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb522: {
// MIR-NEXT:          StorageDead(_795);
// MIR-NEXT:          StorageDead(_794);
// MIR-NEXT:          _256 = move _793 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_793);
// MIR-NEXT:          StorageDead(_243);
// MIR-NEXT:          StorageDead(_239);
// MIR-NEXT:          StorageLive(_246);
// MIR-NEXT:          _246 = copy _256;
// MIR-NEXT:          StorageLive(_796);
// MIR-NEXT:          StorageLive(_797);
// MIR-NEXT:          _797 = std::arch::x86_64::__m512i::as_i32x16(move _264) -> [return: bb523, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb523: {
// MIR-NEXT:          StorageLive(_798);
// MIR-NEXT:          _798 = std::arch::x86_64::__m512i::as_i32x16(move _246) -> [return: bb524, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb524: {
// MIR-NEXT:          _796 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _797, move _798) -> [return: bb525, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb525: {
// MIR-NEXT:          StorageDead(_798);
// MIR-NEXT:          StorageDead(_797);
// MIR-NEXT:          _264 = move _796 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_796);
// MIR-NEXT:          StorageDead(_246);
// MIR-NEXT:          StorageLive(_247);
// MIR-NEXT:          StorageLive(_248);
// MIR-NEXT:          StorageLive(_249);
// MIR-NEXT:          _249 = copy _266;
// MIR-NEXT:          StorageLive(_250);
// MIR-NEXT:          _250 = copy _264;
// MIR-NEXT:          StorageLive(_799);
// MIR-NEXT:          StorageLive(_800);
// MIR-NEXT:          _800 = std::arch::x86_64::__m512i::as_i32x16(move _249) -> [return: bb526, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb526: {
// MIR-NEXT:          StorageLive(_801);
// MIR-NEXT:          _801 = std::arch::x86_64::__m512i::as_i32x16(move _250) -> [return: bb527, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb527: {
// MIR-NEXT:          _799 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _800, move _801) -> [return: bb528, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb528: {
// MIR-NEXT:          StorageDead(_801);
// MIR-NEXT:          StorageDead(_800);
// MIR-NEXT:          _248 = move _799 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_799);
// MIR-NEXT:          StorageDead(_250);
// MIR-NEXT:          StorageDead(_249);
// MIR-NEXT:          StorageLive(_802);
// MIR-NEXT:          StorageLive(_803);
// MIR-NEXT:          _803 = std::arch::x86_64::__m512i::as_u32x16(move _248) -> [return: bb529, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb529: {
// MIR-NEXT:          StorageLive(_804);
// MIR-NEXT:          _804 = core::core_arch::simd::Simd::<u32, 16>::splat(const 12_u32) -> [return: bb530, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb530: {
// MIR-NEXT:          _802 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _803, move _804) -> [return: bb531, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb531: {
// MIR-NEXT:          StorageDead(_804);
// MIR-NEXT:          StorageDead(_803);
// MIR-NEXT:          _247 = move _802 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_802);
// MIR-NEXT:          StorageDead(_248);
// MIR-NEXT:          StorageLive(_251);
// MIR-NEXT:          StorageLive(_252);
// MIR-NEXT:          StorageLive(_253);
// MIR-NEXT:          _253 = copy _264;
// MIR-NEXT:          StorageLive(_805);
// MIR-NEXT:          StorageLive(_806);
// MIR-NEXT:          _806 = std::arch::x86_64::__m512i::as_i32x16(move _266) -> [return: bb532, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb532: {
// MIR-NEXT:          StorageLive(_807);
// MIR-NEXT:          _807 = std::arch::x86_64::__m512i::as_i32x16(move _253) -> [return: bb533, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb533: {
// MIR-NEXT:          _805 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _806, move _807) -> [return: bb534, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb534: {
// MIR-NEXT:          StorageDead(_807);
// MIR-NEXT:          StorageDead(_806);
// MIR-NEXT:          _252 = move _805 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_805);
// MIR-NEXT:          StorageDead(_253);
// MIR-NEXT:          StorageLive(_808);
// MIR-NEXT:          StorageLive(_809);
// MIR-NEXT:          _809 = std::arch::x86_64::__m512i::as_u32x16(move _252) -> [return: bb535, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb535: {
// MIR-NEXT:          StorageLive(_810);
// MIR-NEXT:          _810 = core::core_arch::simd::Simd::<u32, 16>::splat(const 20_u32) -> [return: bb536, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb536: {
// MIR-NEXT:          _808 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _809, move _810) -> [return: bb537, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb537: {
// MIR-NEXT:          StorageDead(_810);
// MIR-NEXT:          StorageDead(_809);
// MIR-NEXT:          _251 = move _808 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_808);
// MIR-NEXT:          StorageDead(_252);
// MIR-NEXT:          StorageLive(_811);
// MIR-NEXT:          StorageLive(_812);
// MIR-NEXT:          _812 = std::arch::x86_64::__m512i::as_i32x16(move _247) -> [return: bb538, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb538: {
// MIR-NEXT:          StorageLive(_813);
// MIR-NEXT:          _813 = std::arch::x86_64::__m512i::as_i32x16(move _251) -> [return: bb539, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb539: {
// MIR-NEXT:          _811 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _812, move _813) -> [return: bb540, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb540: {
// MIR-NEXT:          StorageDead(_813);
// MIR-NEXT:          StorageDead(_812);
// MIR-NEXT:          _266 = move _811 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_811);
// MIR-NEXT:          StorageDead(_251);
// MIR-NEXT:          StorageDead(_247);
// MIR-NEXT:          StorageLive(_255);
// MIR-NEXT:          _255 = copy _266;
// MIR-NEXT:          StorageLive(_814);
// MIR-NEXT:          StorageLive(_815);
// MIR-NEXT:          _815 = std::arch::x86_64::__m512i::as_i32x16(move _254) -> [return: bb541, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb541: {
// MIR-NEXT:          StorageLive(_816);
// MIR-NEXT:          _816 = std::arch::x86_64::__m512i::as_i32x16(move _255) -> [return: bb542, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb542: {
// MIR-NEXT:          _814 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _815, move _816) -> [return: bb543, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb543: {
// MIR-NEXT:          StorageDead(_816);
// MIR-NEXT:          StorageDead(_815);
// MIR-NEXT:          _254 = move _814 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_814);
// MIR-NEXT:          StorageDead(_255);
// MIR-NEXT:          StorageLive(_257);
// MIR-NEXT:          StorageLive(_258);
// MIR-NEXT:          StorageLive(_259);
// MIR-NEXT:          _259 = copy _256;
// MIR-NEXT:          StorageLive(_260);
// MIR-NEXT:          _260 = copy _254;
// MIR-NEXT:          StorageLive(_817);
// MIR-NEXT:          StorageLive(_818);
// MIR-NEXT:          _818 = std::arch::x86_64::__m512i::as_i32x16(move _259) -> [return: bb544, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb544: {
// MIR-NEXT:          StorageLive(_819);
// MIR-NEXT:          _819 = std::arch::x86_64::__m512i::as_i32x16(move _260) -> [return: bb545, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb545: {
// MIR-NEXT:          _817 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _818, move _819) -> [return: bb546, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb546: {
// MIR-NEXT:          StorageDead(_819);
// MIR-NEXT:          StorageDead(_818);
// MIR-NEXT:          _258 = move _817 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_817);
// MIR-NEXT:          StorageDead(_260);
// MIR-NEXT:          StorageDead(_259);
// MIR-NEXT:          StorageLive(_820);
// MIR-NEXT:          StorageLive(_821);
// MIR-NEXT:          _821 = std::arch::x86_64::__m512i::as_u32x16(move _258) -> [return: bb547, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb547: {
// MIR-NEXT:          StorageLive(_822);
// MIR-NEXT:          _822 = core::core_arch::simd::Simd::<u32, 16>::splat(const 8_u32) -> [return: bb548, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb548: {
// MIR-NEXT:          _820 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _821, move _822) -> [return: bb549, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb549: {
// MIR-NEXT:          StorageDead(_822);
// MIR-NEXT:          StorageDead(_821);
// MIR-NEXT:          _257 = move _820 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_820);
// MIR-NEXT:          StorageDead(_258);
// MIR-NEXT:          StorageLive(_261);
// MIR-NEXT:          StorageLive(_262);
// MIR-NEXT:          StorageLive(_263);
// MIR-NEXT:          _263 = copy _254;
// MIR-NEXT:          StorageLive(_823);
// MIR-NEXT:          StorageLive(_824);
// MIR-NEXT:          _824 = std::arch::x86_64::__m512i::as_i32x16(move _256) -> [return: bb550, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb550: {
// MIR-NEXT:          StorageLive(_825);
// MIR-NEXT:          _825 = std::arch::x86_64::__m512i::as_i32x16(move _263) -> [return: bb551, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb551: {
// MIR-NEXT:          _823 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _824, move _825) -> [return: bb552, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb552: {
// MIR-NEXT:          StorageDead(_825);
// MIR-NEXT:          StorageDead(_824);
// MIR-NEXT:          _262 = move _823 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_823);
// MIR-NEXT:          StorageDead(_263);
// MIR-NEXT:          StorageLive(_826);
// MIR-NEXT:          StorageLive(_827);
// MIR-NEXT:          _827 = std::arch::x86_64::__m512i::as_u32x16(move _262) -> [return: bb553, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb553: {
// MIR-NEXT:          StorageLive(_828);
// MIR-NEXT:          _828 = core::core_arch::simd::Simd::<u32, 16>::splat(const 24_u32) -> [return: bb554, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb554: {
// MIR-NEXT:          _826 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _827, move _828) -> [return: bb555, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb555: {
// MIR-NEXT:          StorageDead(_828);
// MIR-NEXT:          StorageDead(_827);
// MIR-NEXT:          _261 = move _826 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_826);
// MIR-NEXT:          StorageDead(_262);
// MIR-NEXT:          StorageLive(_829);
// MIR-NEXT:          StorageLive(_830);
// MIR-NEXT:          _830 = std::arch::x86_64::__m512i::as_i32x16(move _257) -> [return: bb556, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb556: {
// MIR-NEXT:          StorageLive(_831);
// MIR-NEXT:          _831 = std::arch::x86_64::__m512i::as_i32x16(move _261) -> [return: bb557, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb557: {
// MIR-NEXT:          _829 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _830, move _831) -> [return: bb558, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb558: {
// MIR-NEXT:          StorageDead(_831);
// MIR-NEXT:          StorageDead(_830);
// MIR-NEXT:          _256 = move _829 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_829);
// MIR-NEXT:          StorageDead(_261);
// MIR-NEXT:          StorageDead(_257);
// MIR-NEXT:          StorageLive(_265);
// MIR-NEXT:          _265 = copy _256;
// MIR-NEXT:          StorageLive(_832);
// MIR-NEXT:          StorageLive(_833);
// MIR-NEXT:          _833 = std::arch::x86_64::__m512i::as_i32x16(move _264) -> [return: bb559, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb559: {
// MIR-NEXT:          StorageLive(_834);
// MIR-NEXT:          _834 = std::arch::x86_64::__m512i::as_i32x16(move _265) -> [return: bb560, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb560: {
// MIR-NEXT:          _832 = std::intrinsics::simd::simd_add::<core::core_arch::simd::Simd<i32, 16>>(move _833, move _834) -> [return: bb561, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb561: {
// MIR-NEXT:          StorageDead(_834);
// MIR-NEXT:          StorageDead(_833);
// MIR-NEXT:          _264 = move _832 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_832);
// MIR-NEXT:          StorageDead(_265);
// MIR-NEXT:          StorageLive(_267);
// MIR-NEXT:          StorageLive(_268);
// MIR-NEXT:          StorageLive(_269);
// MIR-NEXT:          _269 = copy _266;
// MIR-NEXT:          StorageLive(_270);
// MIR-NEXT:          _270 = copy _264;
// MIR-NEXT:          StorageLive(_835);
// MIR-NEXT:          StorageLive(_836);
// MIR-NEXT:          _836 = std::arch::x86_64::__m512i::as_i32x16(move _269) -> [return: bb562, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb562: {
// MIR-NEXT:          StorageLive(_837);
// MIR-NEXT:          _837 = std::arch::x86_64::__m512i::as_i32x16(move _270) -> [return: bb563, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb563: {
// MIR-NEXT:          _835 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _836, move _837) -> [return: bb564, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb564: {
// MIR-NEXT:          StorageDead(_837);
// MIR-NEXT:          StorageDead(_836);
// MIR-NEXT:          _268 = move _835 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_835);
// MIR-NEXT:          StorageDead(_270);
// MIR-NEXT:          StorageDead(_269);
// MIR-NEXT:          StorageLive(_838);
// MIR-NEXT:          StorageLive(_839);
// MIR-NEXT:          _839 = std::arch::x86_64::__m512i::as_u32x16(move _268) -> [return: bb565, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb565: {
// MIR-NEXT:          StorageLive(_840);
// MIR-NEXT:          _840 = core::core_arch::simd::Simd::<u32, 16>::splat(const 7_u32) -> [return: bb566, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb566: {
// MIR-NEXT:          _838 = std::intrinsics::simd::simd_shl::<core::core_arch::simd::Simd<u32, 16>>(move _839, move _840) -> [return: bb567, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb567: {
// MIR-NEXT:          StorageDead(_840);
// MIR-NEXT:          StorageDead(_839);
// MIR-NEXT:          _267 = move _838 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_838);
// MIR-NEXT:          StorageDead(_268);
// MIR-NEXT:          StorageLive(_271);
// MIR-NEXT:          StorageLive(_272);
// MIR-NEXT:          StorageLive(_273);
// MIR-NEXT:          _273 = copy _264;
// MIR-NEXT:          StorageLive(_841);
// MIR-NEXT:          StorageLive(_842);
// MIR-NEXT:          _842 = std::arch::x86_64::__m512i::as_i32x16(move _266) -> [return: bb568, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb568: {
// MIR-NEXT:          StorageLive(_843);
// MIR-NEXT:          _843 = std::arch::x86_64::__m512i::as_i32x16(move _273) -> [return: bb569, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb569: {
// MIR-NEXT:          _841 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i32, 16>>(move _842, move _843) -> [return: bb570, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb570: {
// MIR-NEXT:          StorageDead(_843);
// MIR-NEXT:          StorageDead(_842);
// MIR-NEXT:          _272 = move _841 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_841);
// MIR-NEXT:          StorageDead(_273);
// MIR-NEXT:          StorageLive(_844);
// MIR-NEXT:          StorageLive(_845);
// MIR-NEXT:          _845 = std::arch::x86_64::__m512i::as_u32x16(move _272) -> [return: bb571, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb571: {
// MIR-NEXT:          StorageLive(_846);
// MIR-NEXT:          _846 = core::core_arch::simd::Simd::<u32, 16>::splat(const 25_u32) -> [return: bb572, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb572: {
// MIR-NEXT:          _844 = std::intrinsics::simd::simd_shr::<core::core_arch::simd::Simd<u32, 16>>(move _845, move _846) -> [return: bb573, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb573: {
// MIR-NEXT:          StorageDead(_846);
// MIR-NEXT:          StorageDead(_845);
// MIR-NEXT:          _271 = move _844 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_844);
// MIR-NEXT:          StorageDead(_272);
// MIR-NEXT:          StorageLive(_847);
// MIR-NEXT:          StorageLive(_848);
// MIR-NEXT:          _848 = std::arch::x86_64::__m512i::as_i32x16(move _267) -> [return: bb574, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb574: {
// MIR-NEXT:          StorageLive(_849);
// MIR-NEXT:          _849 = std::arch::x86_64::__m512i::as_i32x16(move _271) -> [return: bb575, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb575: {
// MIR-NEXT:          _847 = std::intrinsics::simd::simd_or::<core::core_arch::simd::Simd<i32, 16>>(move _848, move _849) -> [return: bb576, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb576: {
// MIR-NEXT:          StorageDead(_849);
// MIR-NEXT:          StorageDead(_848);
// MIR-NEXT:          _266 = move _847 as std::arch::x86_64::__m512i (Transmute);
// MIR-NEXT:          StorageDead(_847);
// MIR-NEXT:          StorageDead(_271);
// MIR-NEXT:          StorageDead(_267);
// MIR-NEXT:          (*_1)[0 of 1] = move _146;
// MIR-NEXT:          (*_1)[1 of 2] = move _182;
// MIR-NEXT:          (*_1)[2 of 3] = move _218;
// MIR-NEXT:          (*_1)[3 of 4] = move _254;
// MIR-NEXT:          (*_1)[4 of 5] = move _266;
// MIR-NEXT:          (*_1)[5 of 6] = move _158;
// MIR-NEXT:          (*_1)[6 of 7] = move _194;
// MIR-NEXT:          (*_1)[7 of 8] = move _230;
// MIR-NEXT:          (*_1)[8 of 9] = move _228;
// MIR-NEXT:          (*_1)[9 of 10] = move _264;
// MIR-NEXT:          (*_1)[10 of 11] = move _156;
// MIR-NEXT:          (*_1)[11 of 12] = move _192;
// MIR-NEXT:          (*_1)[12 of 13] = move _184;
// MIR-NEXT:          (*_1)[13 of 14] = move _220;
// MIR-NEXT:          (*_1)[14 of 15] = move _256;
// MIR-NEXT:          (*_1)[15 of 16] = move _148;
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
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
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture19add_chacha_constant:
// ASM-NEXT:      vpbroadcastd zmm0, dword ptr [rip + .Lcrypto_const0]
// ASM-NEXT:      vpaddd zmm0, zmm0, zmmword ptr [rdi]
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm0
// ASM-NEXT:      vpxord xmm0, xmm0, xmm0
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture25chacha20_double_round_x16:
// ASM-NEXT:      vmovdqu32 zmm1, zmmword ptr [rdi+0x100]
// ASM-NEXT:      vpaddd zmm3, zmm1, zmmword ptr [rdi]
// ASM-NEXT:      vmovdqu32 zmm5, zmmword ptr [rdi+0x140]
// ASM-NEXT:      vpaddd zmm2, zmm5, zmmword ptr [rdi+0x40]
// ASM-NEXT:      vpxord zmm7, zmm3, zmmword ptr [rdi+0x300]
// ASM-NEXT:      vprold zmm9, zmm7, 0x10
// ASM-NEXT:      vpxord zmm0, zmm2, zmmword ptr [rdi+0x340]
// ASM-NEXT:      vprold zmm7, zmm0, 0x10
// ASM-NEXT:      vmovdqu32 zmm30, zmmword ptr [rdi+0x180]
// ASM-NEXT:      vpaddd zmm4, zmm30, zmmword ptr [rdi+0x80]
// ASM-NEXT:      vpaddd zmm16, zmm9, zmmword ptr [rdi+0x200]
// ASM-NEXT:      vpxord zmm17, zmm1, zmm16
// ASM-NEXT:      vprold zmm19, zmm17, 0xc
// ASM-NEXT:      vpaddd zmm21, zmm3, zmm19
// ASM-NEXT:      vpxord zmm0, zmm9, zmm21
// ASM-NEXT:      vprold zmm3, zmm0, 8
// ASM-NEXT:      vpaddd zmm0, zmm16, zmm3
// ASM-NEXT:      vpxord zmm1, zmm19, zmm0
// ASM-NEXT:      vprold zmm1, zmm1, 7
// ASM-NEXT:      vmovdqu32 zmm29, zmmword ptr [rdi+0x1c0]
// ASM-NEXT:      vpaddd zmm6, zmm29, zmmword ptr [rdi+0xc0]
// ASM-NEXT:      vpxord zmm8, zmm4, zmmword ptr [rdi+0x380]
// ASM-NEXT:      vprold zmm8, zmm8, 0x10
// ASM-NEXT:      vpaddd zmm16, zmm7, zmmword ptr [rdi+0x240]
// ASM-NEXT:      vpxord zmm17, zmm5, zmm16
// ASM-NEXT:      vprold zmm19, zmm17, 0xc
// ASM-NEXT:      vpaddd zmm22, zmm2, zmm19
// ASM-NEXT:      vpxord zmm23, zmm7, zmm22
// ASM-NEXT:      vprold zmm25, zmm23, 8
// ASM-NEXT:      vpaddd zmm27, zmm16, zmm25
// ASM-NEXT:      vpxord zmm31, zmm19, zmm27
// ASM-NEXT:      vprold zmm31, zmm31, 7
// ASM-NEXT:      vpaddd zmm2, zmm21, zmm31
// ASM-NEXT:      vpxord zmm5, zmm6, zmmword ptr [rdi+0x3c0]
// ASM-NEXT:      vprold zmm9, zmm5, 0x10
// ASM-NEXT:      vpaddd zmm5, zmm8, zmmword ptr [rdi+0x280]
// ASM-NEXT:      vpxord zmm7, zmm30, zmm5
// ASM-NEXT:      vprold zmm11, zmm7, 0xc
// ASM-NEXT:      vpaddd zmm7, zmm4, zmm11
// ASM-NEXT:      vpxord zmm8, zmm8, zmm7
// ASM-NEXT:      vprold zmm8, zmm8, 8
// ASM-NEXT:      vpaddd zmm10, zmm5, zmm8
// ASM-NEXT:      vpxord zmm4, zmm11, zmm10
// ASM-NEXT:      vprold zmm5, zmm4, 7
// ASM-NEXT:      vpaddd zmm4, zmm22, zmm5
// ASM-NEXT:      vpxord zmm3, zmm3, zmm4
// ASM-NEXT:      vprold zmm3, zmm3, 0x10
// ASM-NEXT:      vpaddd zmm12, zmm9, zmmword ptr [rdi+0x2c0]
// ASM-NEXT:      vpxord zmm11, zmm29, zmm12
// ASM-NEXT:      vprold zmm11, zmm11, 0xc
// ASM-NEXT:      vpaddd zmm6, zmm6, zmm11
// ASM-NEXT:      vpxord zmm9, zmm9, zmm6
// ASM-NEXT:      vprold zmm13, zmm9, 8
// ASM-NEXT:      vpaddd zmm14, zmm6, zmm1
// ASM-NEXT:      vpaddd zmm9, zmm12, zmm13
// ASM-NEXT:      vpxord zmm8, zmm8, zmm14
// ASM-NEXT:      vpxord zmm6, zmm11, zmm9
// ASM-NEXT:      vpxord zmm18, zmm13, zmm2
// ASM-NEXT:      vprold zmm17, zmm8, 0x10
// ASM-NEXT:      vprold zmm16, zmm6, 7
// ASM-NEXT:      vprold zmm18, zmm18, 0x10
// ASM-NEXT:      vpaddd zmm8, zmm27, zmm17
// ASM-NEXT:      vpaddd zmm11, zmm7, zmm16
// ASM-NEXT:      vpaddd zmm6, zmm10, zmm18
// ASM-NEXT:      vpxord zmm10, zmm1, zmm8
// ASM-NEXT:      vpxord zmm7, zmm25, zmm11
// ASM-NEXT:      vpxord zmm1, zmm31, zmm6
// ASM-NEXT:      vprold zmm10, zmm10, 0xc
// ASM-NEXT:      vprold zmm12, zmm7, 0x10
// ASM-NEXT:      vpaddd zmm13, zmm9, zmm3
// ASM-NEXT:      vprold zmm9, zmm1, 0xc
// ASM-NEXT:      vpaddd zmm1, zmm14, zmm10
// ASM-NEXT:      vpaddd zmm7, zmm0, zmm12
// ASM-NEXT:      vpxord zmm19, zmm5, zmm13
// ASM-NEXT:      vpaddd zmm0, zmm2, zmm9
// ASM-NEXT:      vpxord zmm5, zmm17, zmm1
// ASM-NEXT:      vpxord zmm14, zmm16, zmm7
// ASM-NEXT:      vprold zmm23, zmm19, 0xc
// ASM-NEXT:      vpxord zmm2, zmm18, zmm0
// ASM-NEXT:      vprold zmm5, zmm5, 8
// ASM-NEXT:      vprold zmm16, zmm14, 0xc
// ASM-NEXT:      vpaddd zmm28, zmm4, zmm23
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm0
// ASM-NEXT:      vprold zmm0, zmm2, 8
// ASM-NEXT:      vpaddd zmm20, zmm11, zmm16
// ASM-NEXT:      vpxord zmm3, zmm3, zmm28
// ASM-NEXT:      vpaddd zmm2, zmm8, zmm5
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x40], zmm28
// ASM-NEXT:      vpxord zmm25, zmm12, zmm20
// ASM-NEXT:      vprold zmm3, zmm3, 8
// ASM-NEXT:      vpaddd zmm4, zmm6, zmm0
// ASM-NEXT:      vpxord zmm8, zmm10, zmm2
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x80], zmm20
// ASM-NEXT:      vprold zmm31, zmm25, 8
// ASM-NEXT:      vpaddd zmm6, zmm13, zmm3
// ASM-NEXT:      vpxord zmm9, zmm9, zmm4
// ASM-NEXT:      vprold zmm8, zmm8, 7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0xc0], zmm1
// ASM-NEXT:      vpaddd zmm1, zmm7, zmm31
// ASM-NEXT:      vpxord zmm10, zmm23, zmm6
// ASM-NEXT:      vprold zmm7, zmm9, 7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x100], zmm8
// ASM-NEXT:      vpxord zmm9, zmm16, zmm1
// ASM-NEXT:      vprold zmm8, zmm10, 7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x140], zmm7
// ASM-NEXT:      vprold zmm7, zmm9, 7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x180], zmm8
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x1c0], zmm7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x200], zmm1
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x240], zmm2
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x280], zmm4
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x2c0], zmm6
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x300], zmm3
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x340], zmm31
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x380], zmm5
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x3c0], zmm0
// ASM-NEXT:      vpxord xmm0, xmm0, xmm0
// ASM-NEXT:      vpxord xmm1, xmm1, xmm1
// ASM-NEXT:      vpxord xmm2, xmm2, xmm2
// ASM-NEXT:      vpxord xmm3, xmm3, xmm3
// ASM-NEXT:      vpxord xmm4, xmm4, xmm4
// ASM-NEXT:      vpxord xmm5, xmm5, xmm5
// ASM-NEXT:      vpxord xmm6, xmm6, xmm6
// ASM-NEXT:      vpxord xmm7, xmm7, xmm7
// ASM-NEXT:      vpxord xmm8, xmm8, xmm8
// ASM-NEXT:      vpxord xmm9, xmm9, xmm9
// ASM-NEXT:      vpxord xmm10, xmm10, xmm10
// ASM-NEXT:      vpxord xmm11, xmm11, xmm11
// ASM-NEXT:      vpxord xmm12, xmm12, xmm12
// ASM-NEXT:      vpxord xmm13, xmm13, xmm13
// ASM-NEXT:      vpxord xmm14, xmm14, xmm14
// ASM-NEXT:      vpxord xmm16, xmm16, xmm16
// ASM-NEXT:      vpxord xmm17, xmm17, xmm17
// ASM-NEXT:      vpxord xmm18, xmm18, xmm18
// ASM-NEXT:      vpxord xmm19, xmm19, xmm19
// ASM-NEXT:      vpxord xmm20, xmm20, xmm20
// ASM-NEXT:      vpxord xmm21, xmm21, xmm21
// ASM-NEXT:      vpxord xmm22, xmm22, xmm22
// ASM-NEXT:      vpxord xmm23, xmm23, xmm23
// ASM-NEXT:      vpxord xmm25, xmm25, xmm25
// ASM-NEXT:      vpxord xmm27, xmm27, xmm27
// ASM-NEXT:      vpxord xmm28, xmm28, xmm28
// ASM-NEXT:      vpxord xmm29, xmm29, xmm29
// ASM-NEXT:      vpxord xmm30, xmm30, xmm30
// ASM-NEXT:      vpxord xmm31, xmm31, xmm31
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture26chacha20_qr_x16_and_ch_maj:
// ASM-NEXT:      vmovdqu32 zmm2, zmmword ptr [rdi+0x40]
// ASM-NEXT:      vpaddd zmm1, zmm2, zmmword ptr [rdi]
// ASM-NEXT:      vpxord zmm0, zmm1, zmmword ptr [rdi+0xc0]
// ASM-NEXT:      vprold zmm3, zmm0, 0x10
// ASM-NEXT:      vpaddd zmm0, zmm3, zmmword ptr [rdi+0x80]
// ASM-NEXT:      vpxord zmm2, zmm2, zmm0
// ASM-NEXT:      vprold zmm2, zmm2, 0xc
// ASM-NEXT:      vpaddd zmm8, zmm1, zmm2
// ASM-NEXT:      vpxord zmm4, zmm3, zmm8
// ASM-NEXT:      vprold zmm6, zmm4, 8
// ASM-NEXT:      vpaddd zmm9, zmm0, zmm6
// ASM-NEXT:      vpxord zmm10, zmm2, zmm9
// ASM-NEXT:      vprold zmm12, zmm10, 7
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi], zmm8
// ASM-NEXT:      vmovdqa32 zmm16, zmm8
// ASM-NEXT:      vpternlogd zmm16, zmm12, zmm9, 0xca
// ASM-NEXT:      vpternlogd zmm8, zmm9, zmm12, 0xe8
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x40], zmm12
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0x80], zmm16
// ASM-NEXT:      vmovdqu32 zmmword ptr [rdi+0xc0], zmm8
// ASM-NEXT:      vpxord xmm0, xmm0, xmm0
// ASM-NEXT:      vpxord xmm1, xmm1, xmm1
// ASM-NEXT:      vpxord xmm2, xmm2, xmm2
// ASM-NEXT:      vpxord xmm3, xmm3, xmm3
// ASM-NEXT:      vpxord xmm4, xmm4, xmm4
// ASM-NEXT:      vpxord xmm6, xmm6, xmm6
// ASM-NEXT:      vpxord xmm8, xmm8, xmm8
// ASM-NEXT:      vpxord xmm9, xmm9, xmm9
// ASM-NEXT:      vpxord xmm10, xmm10, xmm10
// ASM-NEXT:      vpxord xmm12, xmm12, xmm12
// ASM-NEXT:      vpxord xmm16, xmm16, xmm16
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
// MCA-NEXT:      Total Cycles: 4814
// MCA-NEXT:      Total uOps: 15200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.16
// MCA-NEXT:      IPC: 2.43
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
