macro_rules! quarter_round {
    ($a:ident, $b:ident, $c:ident, $d:ident) => {
        $a = $a.wrapping_add($b);
        $d = ($d ^ $a).rotate_left(16);
        $c = $c.wrapping_add($d);
        $b = ($b ^ $c).rotate_left(12);
        $a = $a.wrapping_add($b);
        $d = ($d ^ $a).rotate_left(8);
        $c = $c.wrapping_add($d);
        $b = ($b ^ $c).rotate_left(7);
    };
}

macro_rules! xor_word {
    ($block:ident, $state:ident, $word:literal, $value:ident) => {
        (*$block)[$word] ^= $value.wrapping_add($state[$word]);
    };
}

/// # Safety
/// `data` must hold 16 writable blocks disjoint from `state`, with no counter wrap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chacha20_xor_16(state: &mut [u32; 16], data: *mut [u32; 16]) {
    let mut block_index = 0;
    while block_index < 16 {
        let mut x0 = state[0];
        let mut x1 = state[1];
        let mut x2 = state[2];
        let mut x3 = state[3];
        let mut x4 = state[4];
        let mut x5 = state[5];
        let mut x6 = state[6];
        let mut x7 = state[7];
        let mut x8 = state[8];
        let mut x9 = state[9];
        let mut x10 = state[10];
        let mut x11 = state[11];
        let mut x12 = state[12];
        let mut x13 = state[13];
        let mut x14 = state[14];
        let mut x15 = state[15];

        let mut round = 0;
        while round < 10 {
            quarter_round!(x0, x4, x8, x12);
            quarter_round!(x1, x5, x9, x13);
            quarter_round!(x2, x6, x10, x14);
            quarter_round!(x3, x7, x11, x15);
            quarter_round!(x0, x5, x10, x15);
            quarter_round!(x1, x6, x11, x12);
            quarter_round!(x2, x7, x8, x13);
            quarter_round!(x3, x4, x9, x14);
            round += 1;
        }

        unsafe {
            let block = data.add(block_index);
            xor_word!(block, state, 0, x0);
            xor_word!(block, state, 1, x1);
            xor_word!(block, state, 2, x2);
            xor_word!(block, state, 3, x3);
            xor_word!(block, state, 4, x4);
            xor_word!(block, state, 5, x5);
            xor_word!(block, state, 6, x6);
            xor_word!(block, state, 7, x7);
            xor_word!(block, state, 8, x8);
            xor_word!(block, state, 9, x9);
            xor_word!(block, state, 10, x10);
            xor_word!(block, state, 11, x11);
            xor_word!(block, state, 12, x12);
            xor_word!(block, state, 13, x13);
            xor_word!(block, state, 14, x14);
            xor_word!(block, state, 15, x15);
        }
        state[12] = state[12].wrapping_add(1);
        block_index += 1;
    }
}

#[cfg(any(ct_driver, ct_timecop))]
fn inputs() -> ([u32; 16], [[u32; 16]; 16]) {
    let state = [
        0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574,
        0x0302_0100, 0x0706_0504, 0x0b0a_0908, 0x0f0e_0d0c,
        0x1312_1110, 0x1716_1514, 0x1b1a_1918, 0x1f1e_1d1c,
        1, 0x0900_0000, 0x4a00_0000, 0,
    ];
    let data = std::array::from_fn(|block| {
        std::array::from_fn(|word| (block as u32).wrapping_mul(0x9e37_79b9 ^ word as u32))
    });
    (state, data)
}

#[cfg(ct_driver)]
fn main() {
    let (mut state, mut data) = inputs();
    let mut expected_state = state;
    expected_state[12] += 16;
    unsafe { fixture::chacha20_xor_16(&mut state, data.as_mut_ptr()) };
    assert_eq!(data[0], [
        0xe4e7_f110, 0x1559_3bd1, 0x1fdd_0f50, 0xc471_20a3,
        0xc7f4_d1c7, 0x0368_c033, 0x9aaa_2204, 0x4e6c_d4c3,
        0x4664_82d2, 0x09aa_9f07, 0x05d7_c214, 0xa202_8bd9,
        0xd19c_12b5, 0xb94e_16de, 0xe883_d0cb, 0x4e3c_50a2,
    ]);
    assert_eq!(state, expected_state);
    println!("{data:08x?}");
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    let (mut state, mut data) = inputs();
    timecop::secret(&mut state);
    timecop::secret(&mut data);
    unsafe { fixture::chacha20_xor_16(&mut state, data.as_mut_ptr()) };
    timecop::observe(&mut state);
    timecop::observe(&mut data);
}

// CT-LABEL: chacha20_xor_16:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: jne
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: mov dword ptr [{{[a-z0-9]+\+[a-z0-9]+}}+0x3c],
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn chacha20_xor_16(_1: &mut [u32; 16], _2: *mut [u32; 16]) -> () {
// MIR-NEXT:      debug state => _1;
// MIR-NEXT:      debug data => _2;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _3: usize;
// MIR-NEXT:      let mut _4: bool;
// MIR-NEXT:      let mut _5: usize;
// MIR-NEXT:      let mut _15: bool;
// MIR-NEXT:      let mut _16: i32;
// MIR-NEXT:      let mut _17: u32;
// MIR-NEXT:      let mut _18: u32;
// MIR-NEXT:      let mut _19: u32;
// MIR-NEXT:      let mut _20: u32;
// MIR-NEXT:      let mut _21: u32;
// MIR-NEXT:      let mut _22: u32;
// MIR-NEXT:      let mut _23: u32;
// MIR-NEXT:      let mut _24: u32;
// MIR-NEXT:      let mut _25: u32;
// MIR-NEXT:      let mut _26: u32;
// MIR-NEXT:      let mut _27: u32;
// MIR-NEXT:      let mut _28: u32;
// MIR-NEXT:      let mut _29: u32;
// MIR-NEXT:      let mut _30: u32;
// MIR-NEXT:      let mut _31: u32;
// MIR-NEXT:      let mut _32: u32;
// MIR-NEXT:      let mut _33: u32;
// MIR-NEXT:      let mut _34: u32;
// MIR-NEXT:      let mut _35: u32;
// MIR-NEXT:      let mut _36: u32;
// MIR-NEXT:      let mut _37: u32;
// MIR-NEXT:      let mut _38: u32;
// MIR-NEXT:      let mut _39: u32;
// MIR-NEXT:      let mut _40: u32;
// MIR-NEXT:      let mut _41: u32;
// MIR-NEXT:      let mut _42: u32;
// MIR-NEXT:      let mut _43: u32;
// MIR-NEXT:      let mut _44: u32;
// MIR-NEXT:      let mut _45: u32;
// MIR-NEXT:      let mut _46: u32;
// MIR-NEXT:      let mut _47: u32;
// MIR-NEXT:      let mut _48: u32;
// MIR-NEXT:      let mut _49: u32;
// MIR-NEXT:      let mut _50: u32;
// MIR-NEXT:      let mut _51: u32;
// MIR-NEXT:      let mut _52: u32;
// MIR-NEXT:      let mut _53: u32;
// MIR-NEXT:      let mut _54: u32;
// MIR-NEXT:      let mut _55: u32;
// MIR-NEXT:      let mut _56: u32;
// MIR-NEXT:      let mut _57: u32;
// MIR-NEXT:      let mut _58: u32;
// MIR-NEXT:      let mut _59: u32;
// MIR-NEXT:      let mut _60: u32;
// MIR-NEXT:      let mut _61: u32;
// MIR-NEXT:      let mut _62: u32;
// MIR-NEXT:      let mut _63: u32;
// MIR-NEXT:      let mut _64: u32;
// MIR-NEXT:      let mut _65: u32;
// MIR-NEXT:      let mut _66: u32;
// MIR-NEXT:      let mut _67: u32;
// MIR-NEXT:      let mut _68: u32;
// MIR-NEXT:      let mut _69: u32;
// MIR-NEXT:      let mut _70: u32;
// MIR-NEXT:      let mut _71: u32;
// MIR-NEXT:      let mut _72: u32;
// MIR-NEXT:      let mut _73: u32;
// MIR-NEXT:      let mut _74: u32;
// MIR-NEXT:      let mut _75: u32;
// MIR-NEXT:      let mut _76: u32;
// MIR-NEXT:      let mut _77: u32;
// MIR-NEXT:      let mut _78: u32;
// MIR-NEXT:      let mut _79: u32;
// MIR-NEXT:      let mut _80: u32;
// MIR-NEXT:      let mut _81: u32;
// MIR-NEXT:      let mut _82: u32;
// MIR-NEXT:      let mut _83: u32;
// MIR-NEXT:      let mut _84: u32;
// MIR-NEXT:      let mut _85: u32;
// MIR-NEXT:      let mut _86: u32;
// MIR-NEXT:      let mut _87: u32;
// MIR-NEXT:      let mut _88: u32;
// MIR-NEXT:      let mut _89: u32;
// MIR-NEXT:      let mut _90: u32;
// MIR-NEXT:      let mut _91: u32;
// MIR-NEXT:      let mut _92: u32;
// MIR-NEXT:      let mut _93: u32;
// MIR-NEXT:      let mut _94: u32;
// MIR-NEXT:      let mut _95: u32;
// MIR-NEXT:      let mut _96: u32;
// MIR-NEXT:      let mut _97: u32;
// MIR-NEXT:      let mut _98: u32;
// MIR-NEXT:      let mut _99: u32;
// MIR-NEXT:      let mut _100: u32;
// MIR-NEXT:      let mut _101: u32;
// MIR-NEXT:      let mut _102: u32;
// MIR-NEXT:      let mut _103: u32;
// MIR-NEXT:      let mut _104: u32;
// MIR-NEXT:      let mut _105: u32;
// MIR-NEXT:      let mut _106: u32;
// MIR-NEXT:      let mut _107: u32;
// MIR-NEXT:      let mut _108: u32;
// MIR-NEXT:      let mut _109: u32;
// MIR-NEXT:      let mut _110: u32;
// MIR-NEXT:      let mut _111: u32;
// MIR-NEXT:      let mut _112: u32;
// MIR-NEXT:      let mut _113: u32;
// MIR-NEXT:      let mut _114: u32;
// MIR-NEXT:      let mut _115: u32;
// MIR-NEXT:      let mut _116: u32;
// MIR-NEXT:      let mut _117: u32;
// MIR-NEXT:      let mut _118: u32;
// MIR-NEXT:      let mut _119: u32;
// MIR-NEXT:      let mut _120: u32;
// MIR-NEXT:      let mut _121: u32;
// MIR-NEXT:      let mut _122: u32;
// MIR-NEXT:      let mut _123: u32;
// MIR-NEXT:      let mut _124: u32;
// MIR-NEXT:      let mut _125: u32;
// MIR-NEXT:      let mut _126: u32;
// MIR-NEXT:      let mut _127: u32;
// MIR-NEXT:      let mut _128: u32;
// MIR-NEXT:      let mut _129: u32;
// MIR-NEXT:      let mut _130: u32;
// MIR-NEXT:      let mut _131: u32;
// MIR-NEXT:      let mut _132: u32;
// MIR-NEXT:      let mut _133: u32;
// MIR-NEXT:      let mut _134: u32;
// MIR-NEXT:      let mut _135: u32;
// MIR-NEXT:      let mut _136: u32;
// MIR-NEXT:      let mut _137: u32;
// MIR-NEXT:      let mut _138: u32;
// MIR-NEXT:      let mut _139: u32;
// MIR-NEXT:      let mut _140: u32;
// MIR-NEXT:      let mut _141: u32;
// MIR-NEXT:      let mut _142: u32;
// MIR-NEXT:      let mut _143: u32;
// MIR-NEXT:      let mut _144: u32;
// MIR-NEXT:      let mut _145: u32;
// MIR-NEXT:      let mut _146: u32;
// MIR-NEXT:      let mut _147: u32;
// MIR-NEXT:      let mut _148: u32;
// MIR-NEXT:      let mut _149: u32;
// MIR-NEXT:      let mut _150: u32;
// MIR-NEXT:      let mut _151: u32;
// MIR-NEXT:      let mut _152: u32;
// MIR-NEXT:      let mut _154: usize;
// MIR-NEXT:      let mut _155: u32;
// MIR-NEXT:      let mut _156: u32;
// MIR-NEXT:      let mut _157: u32;
// MIR-NEXT:      let mut _158: u32;
// MIR-NEXT:      let mut _159: u32;
// MIR-NEXT:      let mut _160: u32;
// MIR-NEXT:      let mut _161: u32;
// MIR-NEXT:      let mut _162: u32;
// MIR-NEXT:      let mut _163: u32;
// MIR-NEXT:      let mut _164: u32;
// MIR-NEXT:      let mut _165: u32;
// MIR-NEXT:      let mut _166: u32;
// MIR-NEXT:      let mut _167: u32;
// MIR-NEXT:      let mut _168: u32;
// MIR-NEXT:      let mut _169: u32;
// MIR-NEXT:      let mut _170: u32;
// MIR-NEXT:      let mut _171: u32;
// MIR-NEXT:      let mut _172: u32;
// MIR-NEXT:      let mut _173: u32;
// MIR-NEXT:      let mut _174: u32;
// MIR-NEXT:      let mut _175: u32;
// MIR-NEXT:      let mut _176: u32;
// MIR-NEXT:      let mut _177: u32;
// MIR-NEXT:      let mut _178: u32;
// MIR-NEXT:      let mut _179: u32;
// MIR-NEXT:      let mut _180: u32;
// MIR-NEXT:      let mut _181: u32;
// MIR-NEXT:      let mut _182: u32;
// MIR-NEXT:      let mut _183: u32;
// MIR-NEXT:      let mut _184: u32;
// MIR-NEXT:      let mut _185: u32;
// MIR-NEXT:      let mut _186: u32;
// MIR-NEXT:      let mut _187: u32;
// MIR-NEXT:      let mut _188: u32;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug block_index => _3;
// MIR-NEXT:          let mut _6: u32;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug x0 => _6;
// MIR-NEXT:              let mut _7: u32;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug x1 => _7;
// MIR-NEXT:                  let mut _8: u32;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug x2 => _8;
// MIR-NEXT:                      let mut _9: u32;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug x3 => _9;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug x4 => _150;
// MIR-NEXT:                              scope 7 {
// MIR-NEXT:                                  debug x5 => _96;
// MIR-NEXT:                                  scope 8 {
// MIR-NEXT:                                      debug x6 => _114;
// MIR-NEXT:                                      scope 9 {
// MIR-NEXT:                                          debug x7 => _132;
// MIR-NEXT:                                          let mut _10: u32;
// MIR-NEXT:                                          scope 10 {
// MIR-NEXT:                                              debug x8 => _10;
// MIR-NEXT:                                              let mut _11: u32;
// MIR-NEXT:                                              scope 11 {
// MIR-NEXT:                                                  debug x9 => _11;
// MIR-NEXT:                                                  let mut _12: u32;
// MIR-NEXT:                                                  scope 12 {
// MIR-NEXT:                                                      debug x10 => _12;
// MIR-NEXT:                                                      let mut _13: u32;
// MIR-NEXT:                                                      scope 13 {
// MIR-NEXT:                                                          debug x11 => _13;
// MIR-NEXT:                                                          scope 14 {
// MIR-NEXT:                                                              debug x12 => _109;
// MIR-NEXT:                                                              scope 15 {
// MIR-NEXT:                                                                  debug x13 => _127;
// MIR-NEXT:                                                                  scope 16 {
// MIR-NEXT:                                                                      debug x14 => _145;
// MIR-NEXT:                                                                      scope 17 {
// MIR-NEXT:                                                                          debug x15 => _91;
// MIR-NEXT:                                                                          let mut _14: i32;
// MIR-NEXT:                                                                          scope 18 {
// MIR-NEXT:                                                                              debug round => _14;
// MIR-NEXT:                                                                              let _153: *mut [u32; 16];
// MIR-NEXT:                                                                              scope 19 {
// MIR-NEXT:                                                                                  debug block => _153;
// MIR-NEXT:                                                                                  scope 85 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 86 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 87 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 88 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 89 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 90 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 91 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 92 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 93 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 94 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 95 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 96 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 97 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 98 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 99 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                                  scope 100 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                                  }
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 20 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 21 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 22 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 23 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 24 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 25 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 26 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 27 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 28 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 29 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 30 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 31 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 32 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 33 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 34 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 35 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 36 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 37 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 38 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 39 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 40 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 41 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 42 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 43 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 44 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 45 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 46 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 47 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 48 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 49 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 50 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 51 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 52 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 53 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 54 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 55 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 56 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 57 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 58 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 59 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 60 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 61 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 62 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 63 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 64 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 65 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 66 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 67 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 68 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 69 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 70 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 71 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 72 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 73 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 74 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 75 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 76 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 77 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 78 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 79 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 80 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 81 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 82 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 83 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 84 (inlined #[track_caller] std::ptr::mut_ptr::<impl *mut [u32; 16]>::add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                              scope 101 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                              }
// MIR-NEXT:                                                                          }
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
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = const 0_usize;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _3;
// MIR-NEXT:          _4 = Lt(move _5, const 16_usize);
// MIR-NEXT:          switchInt(move _4) -> [0: bb6, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _6 = copy (*_1)[0 of 1];
// MIR-NEXT:          _7 = copy (*_1)[1 of 2];
// MIR-NEXT:          _8 = copy (*_1)[2 of 3];
// MIR-NEXT:          _9 = copy (*_1)[3 of 4];
// MIR-NEXT:          _150 = copy (*_1)[4 of 5];
// MIR-NEXT:          _96 = copy (*_1)[5 of 6];
// MIR-NEXT:          _114 = copy (*_1)[6 of 7];
// MIR-NEXT:          _132 = copy (*_1)[7 of 8];
// MIR-NEXT:          _10 = copy (*_1)[8 of 9];
// MIR-NEXT:          _11 = copy (*_1)[9 of 10];
// MIR-NEXT:          _12 = copy (*_1)[10 of 11];
// MIR-NEXT:          _13 = copy (*_1)[11 of 12];
// MIR-NEXT:          _109 = copy (*_1)[12 of 13];
// MIR-NEXT:          _127 = copy (*_1)[13 of 14];
// MIR-NEXT:          _145 = copy (*_1)[14 of 15];
// MIR-NEXT:          _91 = copy (*_1)[15 of 16];
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = const 0_i32;
// MIR-NEXT:          goto -> bb3;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _14;
// MIR-NEXT:          _15 = Lt(move _16, const 10_i32);
// MIR-NEXT:          switchInt(move _15) -> [0: bb5, otherwise: bb4];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = copy _150;
// MIR-NEXT:          _17 = Add(copy _6, copy _18);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          _6 = move _17;
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _6;
// MIR-NEXT:          _19 = BitXor(move _109, move _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          _109 = std::intrinsics::rotate_left::<u32>(move _19, const 16_u32) -> [return: bb7, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_153);
// MIR-NEXT:          StorageLive(_154);
// MIR-NEXT:          _154 = copy _3;
// MIR-NEXT:          _153 = Offset(copy _2, copy _154);
// MIR-NEXT:          StorageDead(_154);
// MIR-NEXT:          StorageLive(_155);
// MIR-NEXT:          StorageLive(_156);
// MIR-NEXT:          _156 = copy (*_1)[0 of 1];
// MIR-NEXT:          _155 = Add(copy _6, copy _156);
// MIR-NEXT:          StorageDead(_156);
// MIR-NEXT:          (*_153)[0 of 1] = BitXor(copy (*_153)[0 of 1], move _155);
// MIR-NEXT:          StorageDead(_155);
// MIR-NEXT:          StorageLive(_157);
// MIR-NEXT:          StorageLive(_158);
// MIR-NEXT:          _158 = copy (*_1)[1 of 2];
// MIR-NEXT:          _157 = Add(copy _7, copy _158);
// MIR-NEXT:          StorageDead(_158);
// MIR-NEXT:          (*_153)[1 of 2] = BitXor(copy (*_153)[1 of 2], move _157);
// MIR-NEXT:          StorageDead(_157);
// MIR-NEXT:          StorageLive(_159);
// MIR-NEXT:          StorageLive(_160);
// MIR-NEXT:          _160 = copy (*_1)[2 of 3];
// MIR-NEXT:          _159 = Add(copy _8, copy _160);
// MIR-NEXT:          StorageDead(_160);
// MIR-NEXT:          (*_153)[2 of 3] = BitXor(copy (*_153)[2 of 3], move _159);
// MIR-NEXT:          StorageDead(_159);
// MIR-NEXT:          StorageLive(_161);
// MIR-NEXT:          StorageLive(_162);
// MIR-NEXT:          _162 = copy (*_1)[3 of 4];
// MIR-NEXT:          _161 = Add(copy _9, copy _162);
// MIR-NEXT:          StorageDead(_162);
// MIR-NEXT:          (*_153)[3 of 4] = BitXor(copy (*_153)[3 of 4], move _161);
// MIR-NEXT:          StorageDead(_161);
// MIR-NEXT:          StorageLive(_163);
// MIR-NEXT:          StorageLive(_164);
// MIR-NEXT:          _164 = copy (*_1)[4 of 5];
// MIR-NEXT:          _163 = Add(copy _150, copy _164);
// MIR-NEXT:          StorageDead(_164);
// MIR-NEXT:          (*_153)[4 of 5] = BitXor(copy (*_153)[4 of 5], move _163);
// MIR-NEXT:          StorageDead(_163);
// MIR-NEXT:          StorageLive(_165);
// MIR-NEXT:          StorageLive(_166);
// MIR-NEXT:          _166 = copy (*_1)[5 of 6];
// MIR-NEXT:          _165 = Add(copy _96, copy _166);
// MIR-NEXT:          StorageDead(_166);
// MIR-NEXT:          (*_153)[5 of 6] = BitXor(copy (*_153)[5 of 6], move _165);
// MIR-NEXT:          StorageDead(_165);
// MIR-NEXT:          StorageLive(_167);
// MIR-NEXT:          StorageLive(_168);
// MIR-NEXT:          _168 = copy (*_1)[6 of 7];
// MIR-NEXT:          _167 = Add(copy _114, copy _168);
// MIR-NEXT:          StorageDead(_168);
// MIR-NEXT:          (*_153)[6 of 7] = BitXor(copy (*_153)[6 of 7], move _167);
// MIR-NEXT:          StorageDead(_167);
// MIR-NEXT:          StorageLive(_169);
// MIR-NEXT:          StorageLive(_170);
// MIR-NEXT:          _170 = copy (*_1)[7 of 8];
// MIR-NEXT:          _169 = Add(copy _132, copy _170);
// MIR-NEXT:          StorageDead(_170);
// MIR-NEXT:          (*_153)[7 of 8] = BitXor(copy (*_153)[7 of 8], move _169);
// MIR-NEXT:          StorageDead(_169);
// MIR-NEXT:          StorageLive(_171);
// MIR-NEXT:          StorageLive(_172);
// MIR-NEXT:          _172 = copy (*_1)[8 of 9];
// MIR-NEXT:          _171 = Add(copy _10, copy _172);
// MIR-NEXT:          StorageDead(_172);
// MIR-NEXT:          (*_153)[8 of 9] = BitXor(copy (*_153)[8 of 9], move _171);
// MIR-NEXT:          StorageDead(_171);
// MIR-NEXT:          StorageLive(_173);
// MIR-NEXT:          StorageLive(_174);
// MIR-NEXT:          _174 = copy (*_1)[9 of 10];
// MIR-NEXT:          _173 = Add(copy _11, copy _174);
// MIR-NEXT:          StorageDead(_174);
// MIR-NEXT:          (*_153)[9 of 10] = BitXor(copy (*_153)[9 of 10], move _173);
// MIR-NEXT:          StorageDead(_173);
// MIR-NEXT:          StorageLive(_175);
// MIR-NEXT:          StorageLive(_176);
// MIR-NEXT:          _176 = copy (*_1)[10 of 11];
// MIR-NEXT:          _175 = Add(copy _12, copy _176);
// MIR-NEXT:          StorageDead(_176);
// MIR-NEXT:          (*_153)[10 of 11] = BitXor(copy (*_153)[10 of 11], move _175);
// MIR-NEXT:          StorageDead(_175);
// MIR-NEXT:          StorageLive(_177);
// MIR-NEXT:          StorageLive(_178);
// MIR-NEXT:          _178 = copy (*_1)[11 of 12];
// MIR-NEXT:          _177 = Add(copy _13, copy _178);
// MIR-NEXT:          StorageDead(_178);
// MIR-NEXT:          (*_153)[11 of 12] = BitXor(copy (*_153)[11 of 12], move _177);
// MIR-NEXT:          StorageDead(_177);
// MIR-NEXT:          StorageLive(_179);
// MIR-NEXT:          StorageLive(_180);
// MIR-NEXT:          _180 = copy (*_1)[12 of 13];
// MIR-NEXT:          _179 = Add(copy _109, copy _180);
// MIR-NEXT:          StorageDead(_180);
// MIR-NEXT:          (*_153)[12 of 13] = BitXor(copy (*_153)[12 of 13], move _179);
// MIR-NEXT:          StorageDead(_179);
// MIR-NEXT:          StorageLive(_181);
// MIR-NEXT:          StorageLive(_182);
// MIR-NEXT:          _182 = copy (*_1)[13 of 14];
// MIR-NEXT:          _181 = Add(copy _127, copy _182);
// MIR-NEXT:          StorageDead(_182);
// MIR-NEXT:          (*_153)[13 of 14] = BitXor(copy (*_153)[13 of 14], move _181);
// MIR-NEXT:          StorageDead(_181);
// MIR-NEXT:          StorageLive(_183);
// MIR-NEXT:          StorageLive(_184);
// MIR-NEXT:          _184 = copy (*_1)[14 of 15];
// MIR-NEXT:          _183 = Add(copy _145, copy _184);
// MIR-NEXT:          StorageDead(_184);
// MIR-NEXT:          (*_153)[14 of 15] = BitXor(copy (*_153)[14 of 15], move _183);
// MIR-NEXT:          StorageDead(_183);
// MIR-NEXT:          StorageLive(_185);
// MIR-NEXT:          StorageLive(_186);
// MIR-NEXT:          _186 = copy (*_1)[15 of 16];
// MIR-NEXT:          _185 = Add(copy _91, copy _186);
// MIR-NEXT:          StorageDead(_186);
// MIR-NEXT:          (*_153)[15 of 16] = BitXor(copy (*_153)[15 of 16], move _185);
// MIR-NEXT:          StorageDead(_185);
// MIR-NEXT:          StorageDead(_153);
// MIR-NEXT:          StorageLive(_187);
// MIR-NEXT:          StorageLive(_188);
// MIR-NEXT:          _188 = copy (*_1)[12 of 13];
// MIR-NEXT:          _187 = Add(copy _188, const 1_u32);
// MIR-NEXT:          StorageDead(_188);
// MIR-NEXT:          (*_1)[12 of 13] = move _187;
// MIR-NEXT:          StorageDead(_187);
// MIR-NEXT:          _3 = Add(copy _3, const 1_usize);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _109;
// MIR-NEXT:          _21 = Add(copy _10, copy _22);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          _10 = move _21;
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy _10;
// MIR-NEXT:          _23 = BitXor(move _150, move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          _150 = std::intrinsics::rotate_left::<u32>(move _23, const 12_u32) -> [return: bb8, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = copy _150;
// MIR-NEXT:          _25 = Add(copy _6, copy _26);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          _6 = move _25;
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy _6;
// MIR-NEXT:          _27 = BitXor(move _109, move _28);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          _109 = std::intrinsics::rotate_left::<u32>(move _27, const 8_u32) -> [return: bb9, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _109;
// MIR-NEXT:          _29 = Add(copy _10, copy _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          _10 = move _29;
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy _10;
// MIR-NEXT:          _31 = BitXor(move _150, move _32);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          _150 = std::intrinsics::rotate_left::<u32>(move _31, const 7_u32) -> [return: bb10, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = copy _96;
// MIR-NEXT:          _33 = Add(copy _7, copy _34);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          _7 = move _33;
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = copy _7;
// MIR-NEXT:          _35 = BitXor(move _127, move _36);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          _127 = std::intrinsics::rotate_left::<u32>(move _35, const 16_u32) -> [return: bb11, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb11: {
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _127;
// MIR-NEXT:          _37 = Add(copy _11, copy _38);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          _11 = move _37;
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          _40 = copy _11;
// MIR-NEXT:          _39 = BitXor(move _96, move _40);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          _96 = std::intrinsics::rotate_left::<u32>(move _39, const 12_u32) -> [return: bb12, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb12: {
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = copy _96;
// MIR-NEXT:          _41 = Add(copy _7, copy _42);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          _7 = move _41;
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = copy _7;
// MIR-NEXT:          _43 = BitXor(move _127, move _44);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          _127 = std::intrinsics::rotate_left::<u32>(move _43, const 8_u32) -> [return: bb13, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb13: {
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          _46 = copy _127;
// MIR-NEXT:          _45 = Add(copy _11, copy _46);
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          _11 = move _45;
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          _48 = copy _11;
// MIR-NEXT:          _47 = BitXor(move _96, move _48);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          _96 = std::intrinsics::rotate_left::<u32>(move _47, const 7_u32) -> [return: bb14, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb14: {
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          _50 = copy _114;
// MIR-NEXT:          _49 = Add(copy _8, copy _50);
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          _8 = move _49;
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          _52 = copy _8;
// MIR-NEXT:          _51 = BitXor(move _145, move _52);
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          _145 = std::intrinsics::rotate_left::<u32>(move _51, const 16_u32) -> [return: bb15, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb15: {
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          _54 = copy _145;
// MIR-NEXT:          _53 = Add(copy _12, copy _54);
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          _12 = move _53;
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageLive(_55);
// MIR-NEXT:          StorageLive(_56);
// MIR-NEXT:          _56 = copy _12;
// MIR-NEXT:          _55 = BitXor(move _114, move _56);
// MIR-NEXT:          StorageDead(_56);
// MIR-NEXT:          _114 = std::intrinsics::rotate_left::<u32>(move _55, const 12_u32) -> [return: bb16, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb16: {
// MIR-NEXT:          StorageDead(_55);
// MIR-NEXT:          StorageLive(_57);
// MIR-NEXT:          StorageLive(_58);
// MIR-NEXT:          _58 = copy _114;
// MIR-NEXT:          _57 = Add(copy _8, copy _58);
// MIR-NEXT:          StorageDead(_58);
// MIR-NEXT:          _8 = move _57;
// MIR-NEXT:          StorageDead(_57);
// MIR-NEXT:          StorageLive(_59);
// MIR-NEXT:          StorageLive(_60);
// MIR-NEXT:          _60 = copy _8;
// MIR-NEXT:          _59 = BitXor(move _145, move _60);
// MIR-NEXT:          StorageDead(_60);
// MIR-NEXT:          _145 = std::intrinsics::rotate_left::<u32>(move _59, const 8_u32) -> [return: bb17, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb17: {
// MIR-NEXT:          StorageDead(_59);
// MIR-NEXT:          StorageLive(_61);
// MIR-NEXT:          StorageLive(_62);
// MIR-NEXT:          _62 = copy _145;
// MIR-NEXT:          _61 = Add(copy _12, copy _62);
// MIR-NEXT:          StorageDead(_62);
// MIR-NEXT:          _12 = move _61;
// MIR-NEXT:          StorageDead(_61);
// MIR-NEXT:          StorageLive(_63);
// MIR-NEXT:          StorageLive(_64);
// MIR-NEXT:          _64 = copy _12;
// MIR-NEXT:          _63 = BitXor(move _114, move _64);
// MIR-NEXT:          StorageDead(_64);
// MIR-NEXT:          _114 = std::intrinsics::rotate_left::<u32>(move _63, const 7_u32) -> [return: bb18, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb18: {
// MIR-NEXT:          StorageDead(_63);
// MIR-NEXT:          StorageLive(_65);
// MIR-NEXT:          StorageLive(_66);
// MIR-NEXT:          _66 = copy _132;
// MIR-NEXT:          _65 = Add(copy _9, copy _66);
// MIR-NEXT:          StorageDead(_66);
// MIR-NEXT:          _9 = move _65;
// MIR-NEXT:          StorageDead(_65);
// MIR-NEXT:          StorageLive(_67);
// MIR-NEXT:          StorageLive(_68);
// MIR-NEXT:          _68 = copy _9;
// MIR-NEXT:          _67 = BitXor(move _91, move _68);
// MIR-NEXT:          StorageDead(_68);
// MIR-NEXT:          _91 = std::intrinsics::rotate_left::<u32>(move _67, const 16_u32) -> [return: bb19, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb19: {
// MIR-NEXT:          StorageDead(_67);
// MIR-NEXT:          StorageLive(_69);
// MIR-NEXT:          StorageLive(_70);
// MIR-NEXT:          _70 = copy _91;
// MIR-NEXT:          _69 = Add(copy _13, copy _70);
// MIR-NEXT:          StorageDead(_70);
// MIR-NEXT:          _13 = move _69;
// MIR-NEXT:          StorageDead(_69);
// MIR-NEXT:          StorageLive(_71);
// MIR-NEXT:          StorageLive(_72);
// MIR-NEXT:          _72 = copy _13;
// MIR-NEXT:          _71 = BitXor(move _132, move _72);
// MIR-NEXT:          StorageDead(_72);
// MIR-NEXT:          _132 = std::intrinsics::rotate_left::<u32>(move _71, const 12_u32) -> [return: bb20, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb20: {
// MIR-NEXT:          StorageDead(_71);
// MIR-NEXT:          StorageLive(_73);
// MIR-NEXT:          StorageLive(_74);
// MIR-NEXT:          _74 = copy _132;
// MIR-NEXT:          _73 = Add(copy _9, copy _74);
// MIR-NEXT:          StorageDead(_74);
// MIR-NEXT:          _9 = move _73;
// MIR-NEXT:          StorageDead(_73);
// MIR-NEXT:          StorageLive(_75);
// MIR-NEXT:          StorageLive(_76);
// MIR-NEXT:          _76 = copy _9;
// MIR-NEXT:          _75 = BitXor(move _91, move _76);
// MIR-NEXT:          StorageDead(_76);
// MIR-NEXT:          _91 = std::intrinsics::rotate_left::<u32>(move _75, const 8_u32) -> [return: bb21, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb21: {
// MIR-NEXT:          StorageDead(_75);
// MIR-NEXT:          StorageLive(_77);
// MIR-NEXT:          StorageLive(_78);
// MIR-NEXT:          _78 = copy _91;
// MIR-NEXT:          _77 = Add(copy _13, copy _78);
// MIR-NEXT:          StorageDead(_78);
// MIR-NEXT:          _13 = move _77;
// MIR-NEXT:          StorageDead(_77);
// MIR-NEXT:          StorageLive(_79);
// MIR-NEXT:          StorageLive(_80);
// MIR-NEXT:          _80 = copy _13;
// MIR-NEXT:          _79 = BitXor(move _132, move _80);
// MIR-NEXT:          StorageDead(_80);
// MIR-NEXT:          _132 = std::intrinsics::rotate_left::<u32>(move _79, const 7_u32) -> [return: bb22, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb22: {
// MIR-NEXT:          StorageDead(_79);
// MIR-NEXT:          StorageLive(_81);
// MIR-NEXT:          StorageLive(_82);
// MIR-NEXT:          _82 = copy _96;
// MIR-NEXT:          _81 = Add(copy _6, copy _82);
// MIR-NEXT:          StorageDead(_82);
// MIR-NEXT:          _6 = move _81;
// MIR-NEXT:          StorageDead(_81);
// MIR-NEXT:          StorageLive(_83);
// MIR-NEXT:          StorageLive(_84);
// MIR-NEXT:          _84 = copy _6;
// MIR-NEXT:          _83 = BitXor(move _91, move _84);
// MIR-NEXT:          StorageDead(_84);
// MIR-NEXT:          _91 = std::intrinsics::rotate_left::<u32>(move _83, const 16_u32) -> [return: bb23, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb23: {
// MIR-NEXT:          StorageDead(_83);
// MIR-NEXT:          StorageLive(_85);
// MIR-NEXT:          StorageLive(_86);
// MIR-NEXT:          _86 = copy _91;
// MIR-NEXT:          _85 = Add(copy _12, copy _86);
// MIR-NEXT:          StorageDead(_86);
// MIR-NEXT:          _12 = move _85;
// MIR-NEXT:          StorageDead(_85);
// MIR-NEXT:          StorageLive(_87);
// MIR-NEXT:          StorageLive(_88);
// MIR-NEXT:          _88 = copy _12;
// MIR-NEXT:          _87 = BitXor(move _96, move _88);
// MIR-NEXT:          StorageDead(_88);
// MIR-NEXT:          _96 = std::intrinsics::rotate_left::<u32>(move _87, const 12_u32) -> [return: bb24, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb24: {
// MIR-NEXT:          StorageDead(_87);
// MIR-NEXT:          StorageLive(_89);
// MIR-NEXT:          StorageLive(_90);
// MIR-NEXT:          _90 = copy _96;
// MIR-NEXT:          _89 = Add(copy _6, copy _90);
// MIR-NEXT:          StorageDead(_90);
// MIR-NEXT:          _6 = move _89;
// MIR-NEXT:          StorageDead(_89);
// MIR-NEXT:          StorageLive(_92);
// MIR-NEXT:          StorageLive(_93);
// MIR-NEXT:          _93 = copy _6;
// MIR-NEXT:          _92 = BitXor(move _91, move _93);
// MIR-NEXT:          StorageDead(_93);
// MIR-NEXT:          _91 = std::intrinsics::rotate_left::<u32>(move _92, const 8_u32) -> [return: bb25, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb25: {
// MIR-NEXT:          StorageDead(_92);
// MIR-NEXT:          StorageLive(_94);
// MIR-NEXT:          StorageLive(_95);
// MIR-NEXT:          _95 = copy _91;
// MIR-NEXT:          _94 = Add(copy _12, copy _95);
// MIR-NEXT:          StorageDead(_95);
// MIR-NEXT:          _12 = move _94;
// MIR-NEXT:          StorageDead(_94);
// MIR-NEXT:          StorageLive(_97);
// MIR-NEXT:          StorageLive(_98);
// MIR-NEXT:          _98 = copy _12;
// MIR-NEXT:          _97 = BitXor(move _96, move _98);
// MIR-NEXT:          StorageDead(_98);
// MIR-NEXT:          _96 = std::intrinsics::rotate_left::<u32>(move _97, const 7_u32) -> [return: bb26, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb26: {
// MIR-NEXT:          StorageDead(_97);
// MIR-NEXT:          StorageLive(_99);
// MIR-NEXT:          StorageLive(_100);
// MIR-NEXT:          _100 = copy _114;
// MIR-NEXT:          _99 = Add(copy _7, copy _100);
// MIR-NEXT:          StorageDead(_100);
// MIR-NEXT:          _7 = move _99;
// MIR-NEXT:          StorageDead(_99);
// MIR-NEXT:          StorageLive(_101);
// MIR-NEXT:          StorageLive(_102);
// MIR-NEXT:          _102 = copy _7;
// MIR-NEXT:          _101 = BitXor(move _109, move _102);
// MIR-NEXT:          StorageDead(_102);
// MIR-NEXT:          _109 = std::intrinsics::rotate_left::<u32>(move _101, const 16_u32) -> [return: bb27, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb27: {
// MIR-NEXT:          StorageDead(_101);
// MIR-NEXT:          StorageLive(_103);
// MIR-NEXT:          StorageLive(_104);
// MIR-NEXT:          _104 = copy _109;
// MIR-NEXT:          _103 = Add(copy _13, copy _104);
// MIR-NEXT:          StorageDead(_104);
// MIR-NEXT:          _13 = move _103;
// MIR-NEXT:          StorageDead(_103);
// MIR-NEXT:          StorageLive(_105);
// MIR-NEXT:          StorageLive(_106);
// MIR-NEXT:          _106 = copy _13;
// MIR-NEXT:          _105 = BitXor(move _114, move _106);
// MIR-NEXT:          StorageDead(_106);
// MIR-NEXT:          _114 = std::intrinsics::rotate_left::<u32>(move _105, const 12_u32) -> [return: bb28, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb28: {
// MIR-NEXT:          StorageDead(_105);
// MIR-NEXT:          StorageLive(_107);
// MIR-NEXT:          StorageLive(_108);
// MIR-NEXT:          _108 = copy _114;
// MIR-NEXT:          _107 = Add(copy _7, copy _108);
// MIR-NEXT:          StorageDead(_108);
// MIR-NEXT:          _7 = move _107;
// MIR-NEXT:          StorageDead(_107);
// MIR-NEXT:          StorageLive(_110);
// MIR-NEXT:          StorageLive(_111);
// MIR-NEXT:          _111 = copy _7;
// MIR-NEXT:          _110 = BitXor(move _109, move _111);
// MIR-NEXT:          StorageDead(_111);
// MIR-NEXT:          _109 = std::intrinsics::rotate_left::<u32>(move _110, const 8_u32) -> [return: bb29, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb29: {
// MIR-NEXT:          StorageDead(_110);
// MIR-NEXT:          StorageLive(_112);
// MIR-NEXT:          StorageLive(_113);
// MIR-NEXT:          _113 = copy _109;
// MIR-NEXT:          _112 = Add(copy _13, copy _113);
// MIR-NEXT:          StorageDead(_113);
// MIR-NEXT:          _13 = move _112;
// MIR-NEXT:          StorageDead(_112);
// MIR-NEXT:          StorageLive(_115);
// MIR-NEXT:          StorageLive(_116);
// MIR-NEXT:          _116 = copy _13;
// MIR-NEXT:          _115 = BitXor(move _114, move _116);
// MIR-NEXT:          StorageDead(_116);
// MIR-NEXT:          _114 = std::intrinsics::rotate_left::<u32>(move _115, const 7_u32) -> [return: bb30, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb30: {
// MIR-NEXT:          StorageDead(_115);
// MIR-NEXT:          StorageLive(_117);
// MIR-NEXT:          StorageLive(_118);
// MIR-NEXT:          _118 = copy _132;
// MIR-NEXT:          _117 = Add(copy _8, copy _118);
// MIR-NEXT:          StorageDead(_118);
// MIR-NEXT:          _8 = move _117;
// MIR-NEXT:          StorageDead(_117);
// MIR-NEXT:          StorageLive(_119);
// MIR-NEXT:          StorageLive(_120);
// MIR-NEXT:          _120 = copy _8;
// MIR-NEXT:          _119 = BitXor(move _127, move _120);
// MIR-NEXT:          StorageDead(_120);
// MIR-NEXT:          _127 = std::intrinsics::rotate_left::<u32>(move _119, const 16_u32) -> [return: bb31, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb31: {
// MIR-NEXT:          StorageDead(_119);
// MIR-NEXT:          StorageLive(_121);
// MIR-NEXT:          StorageLive(_122);
// MIR-NEXT:          _122 = copy _127;
// MIR-NEXT:          _121 = Add(copy _10, copy _122);
// MIR-NEXT:          StorageDead(_122);
// MIR-NEXT:          _10 = move _121;
// MIR-NEXT:          StorageDead(_121);
// MIR-NEXT:          StorageLive(_123);
// MIR-NEXT:          StorageLive(_124);
// MIR-NEXT:          _124 = copy _10;
// MIR-NEXT:          _123 = BitXor(move _132, move _124);
// MIR-NEXT:          StorageDead(_124);
// MIR-NEXT:          _132 = std::intrinsics::rotate_left::<u32>(move _123, const 12_u32) -> [return: bb32, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb32: {
// MIR-NEXT:          StorageDead(_123);
// MIR-NEXT:          StorageLive(_125);
// MIR-NEXT:          StorageLive(_126);
// MIR-NEXT:          _126 = copy _132;
// MIR-NEXT:          _125 = Add(copy _8, copy _126);
// MIR-NEXT:          StorageDead(_126);
// MIR-NEXT:          _8 = move _125;
// MIR-NEXT:          StorageDead(_125);
// MIR-NEXT:          StorageLive(_128);
// MIR-NEXT:          StorageLive(_129);
// MIR-NEXT:          _129 = copy _8;
// MIR-NEXT:          _128 = BitXor(move _127, move _129);
// MIR-NEXT:          StorageDead(_129);
// MIR-NEXT:          _127 = std::intrinsics::rotate_left::<u32>(move _128, const 8_u32) -> [return: bb33, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb33: {
// MIR-NEXT:          StorageDead(_128);
// MIR-NEXT:          StorageLive(_130);
// MIR-NEXT:          StorageLive(_131);
// MIR-NEXT:          _131 = copy _127;
// MIR-NEXT:          _130 = Add(copy _10, copy _131);
// MIR-NEXT:          StorageDead(_131);
// MIR-NEXT:          _10 = move _130;
// MIR-NEXT:          StorageDead(_130);
// MIR-NEXT:          StorageLive(_133);
// MIR-NEXT:          StorageLive(_134);
// MIR-NEXT:          _134 = copy _10;
// MIR-NEXT:          _133 = BitXor(move _132, move _134);
// MIR-NEXT:          StorageDead(_134);
// MIR-NEXT:          _132 = std::intrinsics::rotate_left::<u32>(move _133, const 7_u32) -> [return: bb34, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb34: {
// MIR-NEXT:          StorageDead(_133);
// MIR-NEXT:          StorageLive(_135);
// MIR-NEXT:          StorageLive(_136);
// MIR-NEXT:          _136 = copy _150;
// MIR-NEXT:          _135 = Add(copy _9, copy _136);
// MIR-NEXT:          StorageDead(_136);
// MIR-NEXT:          _9 = move _135;
// MIR-NEXT:          StorageDead(_135);
// MIR-NEXT:          StorageLive(_137);
// MIR-NEXT:          StorageLive(_138);
// MIR-NEXT:          _138 = copy _9;
// MIR-NEXT:          _137 = BitXor(move _145, move _138);
// MIR-NEXT:          StorageDead(_138);
// MIR-NEXT:          _145 = std::intrinsics::rotate_left::<u32>(move _137, const 16_u32) -> [return: bb35, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb35: {
// MIR-NEXT:          StorageDead(_137);
// MIR-NEXT:          StorageLive(_139);
// MIR-NEXT:          StorageLive(_140);
// MIR-NEXT:          _140 = copy _145;
// MIR-NEXT:          _139 = Add(copy _11, copy _140);
// MIR-NEXT:          StorageDead(_140);
// MIR-NEXT:          _11 = move _139;
// MIR-NEXT:          StorageDead(_139);
// MIR-NEXT:          StorageLive(_141);
// MIR-NEXT:          StorageLive(_142);
// MIR-NEXT:          _142 = copy _11;
// MIR-NEXT:          _141 = BitXor(move _150, move _142);
// MIR-NEXT:          StorageDead(_142);
// MIR-NEXT:          _150 = std::intrinsics::rotate_left::<u32>(move _141, const 12_u32) -> [return: bb36, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb36: {
// MIR-NEXT:          StorageDead(_141);
// MIR-NEXT:          StorageLive(_143);
// MIR-NEXT:          StorageLive(_144);
// MIR-NEXT:          _144 = copy _150;
// MIR-NEXT:          _143 = Add(copy _9, copy _144);
// MIR-NEXT:          StorageDead(_144);
// MIR-NEXT:          _9 = move _143;
// MIR-NEXT:          StorageDead(_143);
// MIR-NEXT:          StorageLive(_146);
// MIR-NEXT:          StorageLive(_147);
// MIR-NEXT:          _147 = copy _9;
// MIR-NEXT:          _146 = BitXor(move _145, move _147);
// MIR-NEXT:          StorageDead(_147);
// MIR-NEXT:          _145 = std::intrinsics::rotate_left::<u32>(move _146, const 8_u32) -> [return: bb37, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb37: {
// MIR-NEXT:          StorageDead(_146);
// MIR-NEXT:          StorageLive(_148);
// MIR-NEXT:          StorageLive(_149);
// MIR-NEXT:          _149 = copy _145;
// MIR-NEXT:          _148 = Add(copy _11, copy _149);
// MIR-NEXT:          StorageDead(_149);
// MIR-NEXT:          _11 = move _148;
// MIR-NEXT:          StorageDead(_148);
// MIR-NEXT:          StorageLive(_151);
// MIR-NEXT:          StorageLive(_152);
// MIR-NEXT:          _152 = copy _11;
// MIR-NEXT:          _151 = BitXor(move _150, move _152);
// MIR-NEXT:          StorageDead(_152);
// MIR-NEXT:          _150 = std::intrinsics::rotate_left::<u32>(move _151, const 7_u32) -> [return: bb38, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb38: {
// MIR-NEXT:          StorageDead(_151);
// MIR-NEXT:          _14 = Add(copy _14, const 1_i32);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          goto -> bb3;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: chacha20_xor_16:
// ASM-NEXT:      push rbp
// ASM-NEXT:      mov rbp, rsp
// ASM-NEXT:      sub rsp, 0x70
// ASM-NEXT:      push rbx
// ASM-NEXT:      push r12
// ASM-NEXT:      push r13
// ASM-NEXT:      push r14
// ASM-NEXT:      push r15
// ASM-NEXT:      mov qword ptr [rbp-8], rdi
// ASM-NEXT:      mov qword ptr [rbp-0x10], rsi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      mov qword ptr [rbp-0x18], rsi
// ASM-NEXT:      cmp rsi, 0x10
// ASM-NEXT:      setb al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      mov qword ptr [rbp-0x18], rsi
// ASM-NEXT:      test rax, rax
// ASM-NEXT:      jne short 3
// ASM-NEXT:      jmp short 0x0000000000000027
// ASM-NEXT:      mov r9, qword ptr [rbp-8]
// ASM-NEXT:      mov eax, dword ptr [r9+0x10]
// ASM-NEXT:      mov ecx, dword ptr [r9+0x38]
// ASM-NEXT:      mov qword ptr [rbp-0x58], rcx
// ASM-NEXT:      mov r13d, dword ptr [r9+0x1c]
// ASM-NEXT:      mov r8d, dword ptr [r9+0x34]
// ASM-NEXT:      mov qword ptr [rbp-0x48], r8
// ASM-NEXT:      mov r15d, dword ptr [r9+0x18]
// ASM-NEXT:      mov ecx, dword ptr [r9+0x30]
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      mov esi, dword ptr [r9+0x14]
// ASM-NEXT:      mov edx, dword ptr [r9+0x3c]
// ASM-NEXT:      mov qword ptr [rbp-0x20], rdx
// ASM-NEXT:      mov ebx, dword ptr [r9+0x2c]
// ASM-NEXT:      mov qword ptr [rbp-0x40], rbx
// ASM-NEXT:      mov r12d, dword ptr [r9+0x28]
// ASM-NEXT:      mov qword ptr [rbp-0x28], r12
// ASM-NEXT:      mov r14d, dword ptr [r9+0x24]
// ASM-NEXT:      mov qword ptr [rbp-0x60], r14
// ASM-NEXT:      mov edi, dword ptr [r9+0x20]
// ASM-NEXT:      mov qword ptr [rbp-0x50], rdi
// ASM-NEXT:      mov r9d, dword ptr [r9+0xc]
// ASM-NEXT:      mov rdx, r9
// ASM-NEXT:      mov r9, qword ptr [rbp-8]
// ASM-NEXT:      mov ebx, dword ptr [r9+8]
// ASM-NEXT:      mov r12d, dword ptr [r9+4]
// ASM-NEXT:      mov qword ptr [rbp-0x30], r12
// ASM-NEXT:      mov r10d, dword ptr [r9]
// ASM-NEXT:      mov r8, r10
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      mov qword ptr [rbp-0x68], rdi
// ASM-NEXT:      cmp rdi, 0xa
// ASM-NEXT:      setl cl
// ASM-NEXT:      movzx rcx, cl
// ASM-NEXT:      mov qword ptr [rbp-0x68], rdi
// ASM-NEXT:      test rcx, rcx
// ASM-NEXT:      jne short 5
// ASM-NEXT:      jmp short 0x0000000000000026
// ASM-NEXT:      mov r12, r8
// ASM-NEXT:      add r12d, eax
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      xor ecx, r12d
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      rol ecx, 0x10
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      mov r14, qword ptr [rbp-0x50]
// ASM-NEXT:      add r14d, ecx
// ASM-NEXT:      xor eax, r14d
// ASM-NEXT:      rol eax, 0xc
// ASM-NEXT:      add r12d, eax
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      xor ecx, r12d
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      rol ecx, 8
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      add r14d, ecx
// ASM-NEXT:      xor eax, r14d
// ASM-NEXT:      mov qword ptr [rbp-0x50], r14
// ASM-NEXT:      rol eax, 7
// ASM-NEXT:      mov r14, qword ptr [rbp-0x30]
// ASM-NEXT:      add r14d, esi
// ASM-NEXT:      mov r10, qword ptr [rbp-0x48]
// ASM-NEXT:      mov qword ptr [rbp-0x30], r14
// ASM-NEXT:      xor r10d, r14d
// ASM-NEXT:      rol r10d, 0x10
// ASM-NEXT:      mov rdi, qword ptr [rbp-0x60]
// ASM-NEXT:      add edi, r10d
// ASM-NEXT:      mov qword ptr [rbp-0x60], rdi
// ASM-NEXT:      xor esi, edi
// ASM-NEXT:      rol esi, 0xc
// ASM-NEXT:      mov r14, qword ptr [rbp-0x30]
// ASM-NEXT:      add r14d, esi
// ASM-NEXT:      mov qword ptr [rbp-0x30], r14
// ASM-NEXT:      xor r10d, r14d
// ASM-NEXT:      rol r10d, 8
// ASM-NEXT:      mov rdi, qword ptr [rbp-0x60]
// ASM-NEXT:      add edi, r10d
// ASM-NEXT:      mov qword ptr [rbp-0x60], rdi
// ASM-NEXT:      xor esi, edi
// ASM-NEXT:      rol esi, 7
// ASM-NEXT:      add ebx, r15d
// ASM-NEXT:      mov rdi, qword ptr [rbp-0x58]
// ASM-NEXT:      xor edi, ebx
// ASM-NEXT:      rol edi, 0x10
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x28]
// ASM-NEXT:      add ecx, edi
// ASM-NEXT:      mov qword ptr [rbp-0x28], rcx
// ASM-NEXT:      xor r15d, ecx
// ASM-NEXT:      rol r15d, 0xc
// ASM-NEXT:      add ebx, r15d
// ASM-NEXT:      xor edi, ebx
// ASM-NEXT:      rol edi, 8
// ASM-NEXT:      mov r8, qword ptr [rbp-0x28]
// ASM-NEXT:      mov r9, r8
// ASM-NEXT:      add r9d, edi
// ASM-NEXT:      mov rcx, r9
// ASM-NEXT:      mov qword ptr [rbp-0x28], r9
// ASM-NEXT:      xor r15d, ecx
// ASM-NEXT:      rol r15d, 7
// ASM-NEXT:      mov r9, rdx
// ASM-NEXT:      add r9d, r13d
// ASM-NEXT:      mov rdx, qword ptr [rbp-0x20]
// ASM-NEXT:      xor edx, r9d
// ASM-NEXT:      rol edx, 0x10
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x40]
// ASM-NEXT:      add ecx, edx
// ASM-NEXT:      mov qword ptr [rbp-0x40], rcx
// ASM-NEXT:      xor r13d, ecx
// ASM-NEXT:      rol r13d, 0xc
// ASM-NEXT:      add r9d, r13d
// ASM-NEXT:      xor edx, r9d
// ASM-NEXT:      rol edx, 8
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x40]
// ASM-NEXT:      add ecx, edx
// ASM-NEXT:      mov qword ptr [rbp-0x40], rcx
// ASM-NEXT:      xor r13d, ecx
// ASM-NEXT:      rol r13d, 7
// ASM-NEXT:      add r12d, esi
// ASM-NEXT:      xor edx, r12d
// ASM-NEXT:      rol edx, 0x10
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x28]
// ASM-NEXT:      add ecx, edx
// ASM-NEXT:      mov qword ptr [rbp-0x28], rcx
// ASM-NEXT:      xor esi, ecx
// ASM-NEXT:      rol esi, 0xc
// ASM-NEXT:      add r12d, esi
// ASM-NEXT:      xor edx, r12d
// ASM-NEXT:      rol edx, 8
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x28]
// ASM-NEXT:      add ecx, edx
// ASM-NEXT:      mov qword ptr [rbp-0x28], rcx
// ASM-NEXT:      xor esi, ecx
// ASM-NEXT:      rol esi, 7
// ASM-NEXT:      mov r14, qword ptr [rbp-0x30]
// ASM-NEXT:      add r14d, r15d
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      mov qword ptr [rbp-0x30], r14
// ASM-NEXT:      xor ecx, r14d
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      rol ecx, 0x10
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      mov r8, qword ptr [rbp-0x40]
// ASM-NEXT:      add r8d, ecx
// ASM-NEXT:      mov rcx, r8
// ASM-NEXT:      mov qword ptr [rbp-0x40], r8
// ASM-NEXT:      xor r15d, ecx
// ASM-NEXT:      rol r15d, 0xc
// ASM-NEXT:      mov r14, qword ptr [rbp-0x30]
// ASM-NEXT:      add r14d, r15d
// ASM-NEXT:      mov r8, qword ptr [rbp-0x38]
// ASM-NEXT:      mov qword ptr [rbp-0x30], r14
// ASM-NEXT:      xor r8d, r14d
// ASM-NEXT:      mov qword ptr [rbp-0x38], r8
// ASM-NEXT:      mov rcx, r8
// ASM-NEXT:      rol ecx, 8
// ASM-NEXT:      mov qword ptr [rbp-0x38], rcx
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x38]
// ASM-NEXT:      mov r8, qword ptr [rbp-0x40]
// ASM-NEXT:      add r8d, ecx
// ASM-NEXT:      mov rcx, r8
// ASM-NEXT:      mov qword ptr [rbp-0x40], r8
// ASM-NEXT:      xor r15d, ecx
// ASM-NEXT:      rol r15d, 7
// ASM-NEXT:      add ebx, r13d
// ASM-NEXT:      xor r10d, ebx
// ASM-NEXT:      rol r10d, 0x10
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x50]
// ASM-NEXT:      add ecx, r10d
// ASM-NEXT:      mov qword ptr [rbp-0x50], rcx
// ASM-NEXT:      xor r13d, ecx
// ASM-NEXT:      rol r13d, 0xc
// ASM-NEXT:      add ebx, r13d
// ASM-NEXT:      xor r10d, ebx
// ASM-NEXT:      rol r10d, 8
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x50]
// ASM-NEXT:      add ecx, r10d
// ASM-NEXT:      mov qword ptr [rbp-0x50], rcx
// ASM-NEXT:      xor r13d, ecx
// ASM-NEXT:      rol r13d, 7
// ASM-NEXT:      add r9d, eax
// ASM-NEXT:      xor edi, r9d
// ASM-NEXT:      rol edi, 0x10
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x60]
// ASM-NEXT:      add ecx, edi
// ASM-NEXT:      mov qword ptr [rbp-0x60], rcx
// ASM-NEXT:      xor eax, ecx
// ASM-NEXT:      rol eax, 0xc
// ASM-NEXT:      add r9d, eax
// ASM-NEXT:      xor edi, r9d
// ASM-NEXT:      rol edi, 8
// ASM-NEXT:      mov r8, qword ptr [rbp-0x60]
// ASM-NEXT:      mov rcx, r8
// ASM-NEXT:      add ecx, edi
// ASM-NEXT:      mov qword ptr [rbp-0x60], rcx
// ASM-NEXT:      xor eax, ecx
// ASM-NEXT:      rol eax, 7
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x68]
// ASM-NEXT:      add ecx, 1
// ASM-NEXT:      mov qword ptr [rbp-0x58], rdi
// ASM-NEXT:      mov qword ptr [rbp-0x48], r10
// ASM-NEXT:      mov qword ptr [rbp-0x20], rdx
// ASM-NEXT:      mov r8, r12
// ASM-NEXT:      mov rdi, rcx
// ASM-NEXT:      mov rdx, r9
// ASM-NEXT:      jmp short 4
// ASM-NEXT:      mov r12, r8
// ASM-NEXT:      mov r10, qword ptr [rbp-0x48]
// ASM-NEXT:      mov r9, rdx
// ASM-NEXT:      mov rdi, qword ptr [rbp-0x58]
// ASM-NEXT:      mov rdx, qword ptr [rbp-0x20]
// ASM-NEXT:      mov rcx, qword ptr [rbp-8]
// ASM-NEXT:      add r12d, dword ptr [rcx]
// ASM-NEXT:      mov r8, r12
// ASM-NEXT:      mov r12, qword ptr [rbp-0x18]
// ASM-NEXT:      mov rcx, r12
// ASM-NEXT:      shl rcx, 6
// ASM-NEXT:      mov r12, qword ptr [rbp-0x10]
// ASM-NEXT:      mov r14d, dword ptr [r12+rcx]
// ASM-NEXT:      xor r14d, r8d
// ASM-NEXT:      mov dword ptr [r12+rcx], r14d
// ASM-NEXT:      mov r8, qword ptr [rbp-8]
// ASM-NEXT:      mov r14, qword ptr [rbp-0x30]
// ASM-NEXT:      add r14d, dword ptr [r8+4]
// ASM-NEXT:      mov qword ptr [rbp-0x30], r14
// ASM-NEXT:      mov r14d, dword ptr [r12+rcx+4]
// ASM-NEXT:      mov r8, qword ptr [rbp-0x30]
// ASM-NEXT:      xor r14d, r8d
// ASM-NEXT:      mov dword ptr [r12+rcx+4], r14d
// ASM-NEXT:      mov r8, qword ptr [rbp-8]
// ASM-NEXT:      add ebx, dword ptr [r8+8]
// ASM-NEXT:      mov r14d, dword ptr [r12+rcx+8]
// ASM-NEXT:      xor r14d, ebx
// ASM-NEXT:      mov dword ptr [r12+rcx+8], r14d
// ASM-NEXT:      add r9d, dword ptr [r8+0xc]
// ASM-NEXT:      mov ebx, dword ptr [r12+rcx+0xc]
// ASM-NEXT:      xor ebx, r9d
// ASM-NEXT:      mov dword ptr [r12+rcx+0xc], ebx
// ASM-NEXT:      mov r9, qword ptr [rbp-8]
// ASM-NEXT:      add eax, dword ptr [r9+0x10]
// ASM-NEXT:      mov r9d, dword ptr [r12+rcx+0x10]
// ASM-NEXT:      xor r9d, eax
// ASM-NEXT:      mov dword ptr [r12+rcx+0x10], r9d
// ASM-NEXT:      mov r9, qword ptr [rbp-8]
// ASM-NEXT:      add esi, dword ptr [r9+0x14]
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x14]
// ASM-NEXT:      xor eax, esi
// ASM-NEXT:      mov dword ptr [r12+rcx+0x14], eax
// ASM-NEXT:      add r15d, dword ptr [r9+0x18]
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x18]
// ASM-NEXT:      xor eax, r15d
// ASM-NEXT:      mov dword ptr [r12+rcx+0x18], eax
// ASM-NEXT:      add r13d, dword ptr [r9+0x1c]
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x1c]
// ASM-NEXT:      xor eax, r13d
// ASM-NEXT:      mov dword ptr [r12+rcx+0x1c], eax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x50]
// ASM-NEXT:      add eax, dword ptr [r9+0x20]
// ASM-NEXT:      mov qword ptr [rbp-0x50], rax
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x20]
// ASM-NEXT:      mov rsi, qword ptr [rbp-0x50]
// ASM-NEXT:      xor eax, esi
// ASM-NEXT:      mov dword ptr [r12+rcx+0x20], eax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x60]
// ASM-NEXT:      add eax, dword ptr [r9+0x24]
// ASM-NEXT:      mov qword ptr [rbp-0x60], rax
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x24]
// ASM-NEXT:      mov rsi, qword ptr [rbp-0x60]
// ASM-NEXT:      xor eax, esi
// ASM-NEXT:      mov dword ptr [r12+rcx+0x24], eax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x28]
// ASM-NEXT:      add eax, dword ptr [r9+0x28]
// ASM-NEXT:      mov qword ptr [rbp-0x28], rax
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x28]
// ASM-NEXT:      mov rsi, qword ptr [rbp-0x28]
// ASM-NEXT:      xor eax, esi
// ASM-NEXT:      mov dword ptr [r12+rcx+0x28], eax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x40]
// ASM-NEXT:      add eax, dword ptr [r9+0x2c]
// ASM-NEXT:      mov qword ptr [rbp-0x40], rax
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x2c]
// ASM-NEXT:      mov rsi, qword ptr [rbp-0x40]
// ASM-NEXT:      xor eax, esi
// ASM-NEXT:      mov dword ptr [r12+rcx+0x2c], eax
// ASM-NEXT:      mov r13, qword ptr [rbp-0x38]
// ASM-NEXT:      add r13d, dword ptr [r9+0x30]
// ASM-NEXT:      mov qword ptr [rbp-0x38], r13
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x30]
// ASM-NEXT:      xor eax, r13d
// ASM-NEXT:      mov dword ptr [r12+rcx+0x30], eax
// ASM-NEXT:      add r10d, dword ptr [r9+0x34]
// ASM-NEXT:      mov r9d, dword ptr [r12+rcx+0x34]
// ASM-NEXT:      xor r9d, r10d
// ASM-NEXT:      mov dword ptr [r12+rcx+0x34], r9d
// ASM-NEXT:      mov r9, qword ptr [rbp-8]
// ASM-NEXT:      add edi, dword ptr [r9+0x38]
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x38]
// ASM-NEXT:      xor eax, edi
// ASM-NEXT:      mov dword ptr [r12+rcx+0x38], eax
// ASM-NEXT:      add edx, dword ptr [r9+0x3c]
// ASM-NEXT:      mov eax, dword ptr [r12+rcx+0x3c]
// ASM-NEXT:      xor eax, edx
// ASM-NEXT:      mov dword ptr [r12+rcx+0x3c], eax
// ASM-NEXT:      mov eax, dword ptr [r9+0x30]
// ASM-NEXT:      add eax, 1
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x18]
// ASM-NEXT:      add rcx, 1
// ASM-NEXT:      mov qword ptr [rbp-0x18], rcx
// ASM-NEXT:      mov dword ptr [r9+0x30], eax
// ASM-NEXT:      mov rsi, qword ptr [rbp-0x18]
// ASM-NEXT:      mov qword ptr [rbp-0x10], r12
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      pop r15
// ASM-NEXT:      pop r14
// ASM-NEXT:      pop r13
// ASM-NEXT:      pop r12
// ASM-NEXT:      pop rbx
// ASM-NEXT:      mov rsp, rbp
// ASM-NEXT:      pop rbp
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: chacha20_xor_16:
// RUSTC-ASM-NEXT:      push rbp
// RUSTC-ASM-NEXT:      push r15
// RUSTC-ASM-NEXT:      push r14
// RUSTC-ASM-NEXT:      push r13
// RUSTC-ASM-NEXT:      push r12
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 8], rsi
// RUSTC-ASM-NEXT:      mov r8d, dword ptr [rdi]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 4]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 32], eax
// RUSTC-ASM-NEXT:      movdqu xmm0, xmmword ptr [rdi + 4]
// RUSTC-ASM-NEXT:      movdqu xmm1, xmmword ptr [rdi + 20]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 20]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 36], eax
// RUSTC-ASM-NEXT:      movups xmm2, xmmword ptr [rdi + 36]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 40]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 40], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 36]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 44], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 44]
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rdi + 52]
// RUSTC-ASM-NEXT:      mov ebx, dword ptr [rdi + 56]
// RUSTC-ASM-NEXT:      mov r11d, dword ptr [rdi + 60]
// RUSTC-ASM-NEXT:      mov ebp, dword ptr [rdi + 48]
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 64], ecx
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 12]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 68], ecx
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 72], ecx
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 48], eax
// RUSTC-ASM-NEXT:      movd xmm3, eax
// RUSTC-ASM-NEXT:      shufps xmm3, xmm2, 48
// RUSTC-ASM-NEXT:      shufps xmm2, xmm3, 132
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 76], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 28]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 80], eax
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 16], rdi
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 84], eax
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 96], 0
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 28], r8d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 52], esi
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 56], ebx
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 60], r11d
// RUSTC-ASM-NEXT:  .LBB0_1:
// RUSTC-ASM-NEXT:      mov ecx, 10
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rsp - 32]
// RUSTC-ASM-NEXT:      mov edi, dword ptr [rsp - 64]
// RUSTC-ASM-NEXT:      mov r13d, dword ptr [rsp - 68]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 84]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], eax
// RUSTC-ASM-NEXT:      mov r10d, dword ptr [rsp - 44]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 40]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 108], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 48]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 100], eax
// RUSTC-ASM-NEXT:      mov r14d, r11d
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 36]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 24], ebp
// RUSTC-ASM-NEXT:      mov r12d, dword ptr [rsp - 76]
// RUSTC-ASM-NEXT:      mov r11d, esi
// RUSTC-ASM-NEXT:      mov r15d, dword ptr [rsp - 80]
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 72]
// RUSTC-ASM-NEXT:  .LBB0_2:
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 104], ecx
// RUSTC-ASM-NEXT:      add r8d, esi
// RUSTC-ASM-NEXT:      xor ebp, r8d
// RUSTC-ASM-NEXT:      rol ebp, 16
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      add ecx, ebp
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      rol esi, 12
// RUSTC-ASM-NEXT:      add r8d, esi
// RUSTC-ASM-NEXT:      xor ebp, r8d
// RUSTC-ASM-NEXT:      rol ebp, 8
// RUSTC-ASM-NEXT:      add ecx, ebp
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], ecx
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      rol esi, 7
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor r11d, r9d
// RUSTC-ASM-NEXT:      rol r11d, 16
// RUSTC-ASM-NEXT:      add r10d, r11d
// RUSTC-ASM-NEXT:      xor eax, r10d
// RUSTC-ASM-NEXT:      rol eax, 12
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor r11d, r9d
// RUSTC-ASM-NEXT:      rol r11d, 8
// RUSTC-ASM-NEXT:      add r10d, r11d
// RUSTC-ASM-NEXT:      xor eax, r10d
// RUSTC-ASM-NEXT:      rol eax, 7
// RUSTC-ASM-NEXT:      add edi, r12d
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 108]
// RUSTC-ASM-NEXT:      add ecx, ebx
// RUSTC-ASM-NEXT:      xor r12d, ecx
// RUSTC-ASM-NEXT:      rol r12d, 12
// RUSTC-ASM-NEXT:      add edi, r12d
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add ecx, ebx
// RUSTC-ASM-NEXT:      xor r12d, ecx
// RUSTC-ASM-NEXT:      rol r12d, 7
// RUSTC-ASM-NEXT:      add r13d, r15d
// RUSTC-ASM-NEXT:      xor r14d, r13d
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 100]
// RUSTC-ASM-NEXT:      add edx, r14d
// RUSTC-ASM-NEXT:      xor r15d, edx
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add r13d, r15d
// RUSTC-ASM-NEXT:      xor r14d, r13d
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add edx, r14d
// RUSTC-ASM-NEXT:      xor r15d, edx
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      add r8d, eax
// RUSTC-ASM-NEXT:      xor r14d, r8d
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      add ecx, r14d
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      rol eax, 12
// RUSTC-ASM-NEXT:      add r8d, eax
// RUSTC-ASM-NEXT:      xor r14d, r8d
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 16
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 12
// RUSTC-ASM-NEXT:      add edi, r15d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 108], edi
// RUSTC-ASM-NEXT:      xor r11d, edi
// RUSTC-ASM-NEXT:      rol r11d, 16
// RUSTC-ASM-NEXT:      mov edi, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      add edi, r11d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], edi
// RUSTC-ASM-NEXT:      xor r15d, edi
// RUSTC-ASM-NEXT:      mov edi, dword ptr [rsp - 108]
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add r13d, esi
// RUSTC-ASM-NEXT:      xor ebx, r13d
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor esi, r10d
// RUSTC-ASM-NEXT:      rol esi, 12
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 20], r9d
// RUSTC-ASM-NEXT:      add edi, r15d
// RUSTC-ASM-NEXT:      xor r11d, edi
// RUSTC-ASM-NEXT:      rol r11d, 8
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      add r9d, r11d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], r9d
// RUSTC-ASM-NEXT:      xor r15d, r9d
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rsp - 20]
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      add r13d, esi
// RUSTC-ASM-NEXT:      xor ebx, r13d
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add ecx, r14d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 108], ecx
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 104]
// RUSTC-ASM-NEXT:      rol eax, 7
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 8
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 100], edx
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 7
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor esi, r10d
// RUSTC-ASM-NEXT:      rol esi, 7
// RUSTC-ASM-NEXT:      dec ecx
// RUSTC-ASM-NEXT:      jne .LBB0_2
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 104], r10d
// RUSTC-ASM-NEXT:      mov rdx, qword ptr [rsp - 96]
// RUSTC-ASM-NEXT:      shl rdx, 6
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 28]
// RUSTC-ASM-NEXT:      add r8d, ecx
// RUSTC-ASM-NEXT:      mov r10, qword ptr [rsp - 8]
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx], r8d
// RUSTC-ASM-NEXT:      mov r8d, ecx
// RUSTC-ASM-NEXT:      movd xmm4, esi
// RUSTC-ASM-NEXT:      movd xmm3, r13d
// RUSTC-ASM-NEXT:      movd xmm6, edi
// RUSTC-ASM-NEXT:      movd xmm5, r9d
// RUSTC-ASM-NEXT:      movd xmm7, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      movd xmm8, r15d
// RUSTC-ASM-NEXT:      movd xmm9, r12d
// RUSTC-ASM-NEXT:      movd xmm10, eax
// RUSTC-ASM-NEXT:      movd xmm11, ebp
// RUSTC-ASM-NEXT:      movd xmm12, dword ptr [rsp - 100]
// RUSTC-ASM-NEXT:      movd xmm13, dword ptr [rsp - 108]
// RUSTC-ASM-NEXT:      movd xmm14, dword ptr [rsp - 104]
// RUSTC-ASM-NEXT:      punpckldq xmm3, xmm4
// RUSTC-ASM-NEXT:      punpckldq xmm5, xmm6
// RUSTC-ASM-NEXT:      punpcklqdq xmm5, xmm3
// RUSTC-ASM-NEXT:      paddd xmm5, xmm0
// RUSTC-ASM-NEXT:      movdqu xmm3, xmmword ptr [r10 + rdx + 4]
// RUSTC-ASM-NEXT:      pxor xmm3, xmm5
// RUSTC-ASM-NEXT:      movdqu xmm4, xmmword ptr [r10 + rdx + 20]
// RUSTC-ASM-NEXT:      movdqu xmm5, xmmword ptr [r10 + rdx + 36]
// RUSTC-ASM-NEXT:      movdqu xmmword ptr [r10 + rdx + 4], xmm3
// RUSTC-ASM-NEXT:      punpckldq xmm8, xmm7
// RUSTC-ASM-NEXT:      punpckldq xmm10, xmm9
// RUSTC-ASM-NEXT:      punpcklqdq xmm10, xmm8
// RUSTC-ASM-NEXT:      paddd xmm10, xmm1
// RUSTC-ASM-NEXT:      pxor xmm10, xmm4
// RUSTC-ASM-NEXT:      movdqu xmmword ptr [r10 + rdx + 20], xmm10
// RUSTC-ASM-NEXT:      punpckldq xmm12, xmm11
// RUSTC-ASM-NEXT:      punpckldq xmm14, xmm13
// RUSTC-ASM-NEXT:      punpcklqdq xmm14, xmm12
// RUSTC-ASM-NEXT:      mov ebp, dword ptr [rsp - 24]
// RUSTC-ASM-NEXT:      movd xmm3, ebp
// RUSTC-ASM-NEXT:      shufps xmm3, xmm2, 228
// RUSTC-ASM-NEXT:      movaps xmm4, xmm2
// RUSTC-ASM-NEXT:      shufps xmm4, xmm3, 36
// RUSTC-ASM-NEXT:      paddd xmm4, xmm14
// RUSTC-ASM-NEXT:      pxor xmm4, xmm5
// RUSTC-ASM-NEXT:      movdqu xmmword ptr [r10 + rdx + 36], xmm4
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 52]
// RUSTC-ASM-NEXT:      add r11d, esi
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx + 52], r11d
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 56]
// RUSTC-ASM-NEXT:      add ebx, eax
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx + 56], ebx
// RUSTC-ASM-NEXT:      mov ebx, eax
// RUSTC-ASM-NEXT:      mov r11d, dword ptr [rsp - 60]
// RUSTC-ASM-NEXT:      add r14d, r11d
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx + 60], r14d
// RUSTC-ASM-NEXT:      inc ebp
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rsp - 96]
// RUSTC-ASM-NEXT:      inc rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 96], rcx
// RUSTC-ASM-NEXT:      cmp rcx, 16
// RUSTC-ASM-NEXT:      jne .LBB0_1
// RUSTC-ASM-NEXT:      mov rax, qword ptr [rsp - 16]
// RUSTC-ASM-NEXT:      mov dword ptr [rax + 48], ebp
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      pop r12
// RUSTC-ASM-NEXT:      pop r13
// RUSTC-ASM-NEXT:      pop r14
// RUSTC-ASM-NEXT:      pop r15
// RUSTC-ASM-NEXT:      pop rbp
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END RUSTC-MCA
