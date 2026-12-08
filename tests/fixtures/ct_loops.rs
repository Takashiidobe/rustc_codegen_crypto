pub fn sum_while(mut x: u64) -> u64 {
    let mut i = 0u64;
    while i < 10 {
        x = x.wrapping_add(i).rotate_left(7);
        i += 1;
    }
    x
}

pub fn sum_for(mut x: u32) -> u32 {
    for i in 0..10u32 {
        x = x.wrapping_add(i) ^ x.rotate_right(5);
    }
    x
}

macro_rules! qr {
    ($a:expr, $b:expr, $c:expr, $d:expr) => {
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

// Real 20-round ChaCha20 permutation (10 double rounds) using a counted loop.
pub fn chacha20_20_rounds(s: &mut [u32; 16]) {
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

    let mut round = 0u32;
    while round < 10 {
        qr!(x0, x4, x8, x12);
        qr!(x1, x5, x9, x13);
        qr!(x2, x6, x10, x14);
        qr!(x3, x7, x11, x15);
        qr!(x0, x5, x10, x15);
        qr!(x1, x6, x11, x12);
        qr!(x2, x7, x8, x13);
        qr!(x3, x4, x9, x14);
        round += 1;
    }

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

#[cfg(ct_driver)]
fn main() {
    println!("while={:#x}", fixture::sum_while(0x1234_5678_9abc_def0));
    println!("for={:#x}", fixture::sum_for(0xdead_beef));
    let mut st: [u32; 16] = [
        0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574,
        0x0302_0100, 0x0706_0504, 0x0b0a_0908, 0x0f0e_0d0c,
        0x1312_1110, 0x1716_1514, 0x1b1a_1918, 0x1f1e_1d1c,
        0x0000_0001, 0x0900_0000, 0x4a00_0000, 0x0000_0000,
    ];
    fixture::chacha20_20_rounds(&mut st);
    println!("{:#x} {:#x} {:#x} {:#x}", st[0], st[5], st[10], st[15]);
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = std::array::from_fn(|word| word as u32);
    let mut input = 0x1234_5678_9abc_def0;
    secret(&mut state);
    secret(&mut input);
    observe(&mut fixture::sum_while(input));
    observe(&mut fixture::sum_for(input as u32));
    fixture::chacha20_20_rounds(&mut state);
    observe(&mut state);
}

// CT-LABEL: {{.*}}chacha20_20_rounds:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: {{j[a-z]+}}
// CT: ret
//
// CT-LABEL: {{.*}}sum_for:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: {{j[a-z]+}}
// CT: ret
//
// CT-LABEL: {{.*}}sum_while:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: {{j[a-z]+}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn chacha20_20_rounds(_1: &mut [u32; 16]) -> () {
// MIR-NEXT:      debug s => _1;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _2: u32;
// MIR-NEXT:      let mut _11: bool;
// MIR-NEXT:      let mut _12: u32;
// MIR-NEXT:      let mut _13: u32;
// MIR-NEXT:      let mut _14: u32;
// MIR-NEXT:      let mut _15: u32;
// MIR-NEXT:      let mut _16: u32;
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
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug x0 => _2;
// MIR-NEXT:          let mut _3: u32;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug x1 => _3;
// MIR-NEXT:              let mut _4: u32;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug x2 => _4;
// MIR-NEXT:                  let mut _5: u32;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug x3 => _5;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug x4 => _146;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug x5 => _92;
// MIR-NEXT:                              scope 7 {
// MIR-NEXT:                                  debug x6 => _110;
// MIR-NEXT:                                  scope 8 {
// MIR-NEXT:                                      debug x7 => _128;
// MIR-NEXT:                                      let mut _6: u32;
// MIR-NEXT:                                      scope 9 {
// MIR-NEXT:                                          debug x8 => _6;
// MIR-NEXT:                                          let mut _7: u32;
// MIR-NEXT:                                          scope 10 {
// MIR-NEXT:                                              debug x9 => _7;
// MIR-NEXT:                                              let mut _8: u32;
// MIR-NEXT:                                              scope 11 {
// MIR-NEXT:                                                  debug x10 => _8;
// MIR-NEXT:                                                  let mut _9: u32;
// MIR-NEXT:                                                  scope 12 {
// MIR-NEXT:                                                      debug x11 => _9;
// MIR-NEXT:                                                      scope 13 {
// MIR-NEXT:                                                          debug x12 => _105;
// MIR-NEXT:                                                          scope 14 {
// MIR-NEXT:                                                              debug x13 => _123;
// MIR-NEXT:                                                              scope 15 {
// MIR-NEXT:                                                                  debug x14 => _141;
// MIR-NEXT:                                                                  scope 16 {
// MIR-NEXT:                                                                      debug x15 => _87;
// MIR-NEXT:                                                                      let mut _10: u32;
// MIR-NEXT:                                                                      scope 17 {
// MIR-NEXT:                                                                          debug round => _10;
// MIR-NEXT:                                                                          scope 18 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 19 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 20 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 21 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 22 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 23 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 24 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 25 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 26 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 27 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 28 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 29 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 30 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 31 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 32 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 33 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 34 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 35 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 36 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 37 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 38 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 39 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 40 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 41 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 42 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 43 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 44 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 45 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 46 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 47 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 48 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 49 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 50 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 51 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 52 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 53 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 54 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 55 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 56 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 57 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 58 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 59 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 60 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 61 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 62 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 63 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 64 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 65 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 66 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 67 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 68 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 69 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 70 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 71 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 72 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 73 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 74 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 75 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 76 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 77 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 78 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 79 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 80 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                                                          }
// MIR-NEXT:                                                                          scope 81 (inlined core::num::<impl u32>::rotate_left) {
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
// MIR-NEXT:          _2 = copy (*_1)[0 of 1];
// MIR-NEXT:          _3 = copy (*_1)[1 of 2];
// MIR-NEXT:          _4 = copy (*_1)[2 of 3];
// MIR-NEXT:          _5 = copy (*_1)[3 of 4];
// MIR-NEXT:          _146 = copy (*_1)[4 of 5];
// MIR-NEXT:          _92 = copy (*_1)[5 of 6];
// MIR-NEXT:          _110 = copy (*_1)[6 of 7];
// MIR-NEXT:          _128 = copy (*_1)[7 of 8];
// MIR-NEXT:          _6 = copy (*_1)[8 of 9];
// MIR-NEXT:          _7 = copy (*_1)[9 of 10];
// MIR-NEXT:          _8 = copy (*_1)[10 of 11];
// MIR-NEXT:          _9 = copy (*_1)[11 of 12];
// MIR-NEXT:          _105 = copy (*_1)[12 of 13];
// MIR-NEXT:          _123 = copy (*_1)[13 of 14];
// MIR-NEXT:          _141 = copy (*_1)[14 of 15];
// MIR-NEXT:          _87 = copy (*_1)[15 of 16];
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = const 0_u32;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = copy _10;
// MIR-NEXT:          _11 = Lt(move _12, const 10_u32);
// MIR-NEXT:          switchInt(move _11) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _146;
// MIR-NEXT:          _13 = Add(copy _2, copy _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _2 = move _13;
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _2;
// MIR-NEXT:          _15 = BitXor(move _105, move _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          _105 = std::intrinsics::rotate_left::<u32>(move _15, const 16_u32) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          (*_1)[0 of 1] = move _2;
// MIR-NEXT:          (*_1)[1 of 2] = move _3;
// MIR-NEXT:          (*_1)[2 of 3] = move _4;
// MIR-NEXT:          (*_1)[3 of 4] = move _5;
// MIR-NEXT:          (*_1)[4 of 5] = move _146;
// MIR-NEXT:          (*_1)[5 of 6] = move _92;
// MIR-NEXT:          (*_1)[6 of 7] = move _110;
// MIR-NEXT:          (*_1)[7 of 8] = move _128;
// MIR-NEXT:          (*_1)[8 of 9] = move _6;
// MIR-NEXT:          (*_1)[9 of 10] = move _7;
// MIR-NEXT:          (*_1)[10 of 11] = move _8;
// MIR-NEXT:          (*_1)[11 of 12] = move _9;
// MIR-NEXT:          (*_1)[12 of 13] = move _105;
// MIR-NEXT:          (*_1)[13 of 14] = move _123;
// MIR-NEXT:          (*_1)[14 of 15] = move _141;
// MIR-NEXT:          (*_1)[15 of 16] = move _87;
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = copy _105;
// MIR-NEXT:          _17 = Add(copy _6, copy _18);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          _6 = move _17;
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _6;
// MIR-NEXT:          _19 = BitXor(move _146, move _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          _146 = std::intrinsics::rotate_left::<u32>(move _19, const 12_u32) -> [return: bb5, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _146;
// MIR-NEXT:          _21 = Add(copy _2, copy _22);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          _2 = move _21;
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy _2;
// MIR-NEXT:          _23 = BitXor(move _105, move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          _105 = std::intrinsics::rotate_left::<u32>(move _23, const 8_u32) -> [return: bb6, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = copy _105;
// MIR-NEXT:          _25 = Add(copy _6, copy _26);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          _6 = move _25;
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy _6;
// MIR-NEXT:          _27 = BitXor(move _146, move _28);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          _146 = std::intrinsics::rotate_left::<u32>(move _27, const 7_u32) -> [return: bb7, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _92;
// MIR-NEXT:          _29 = Add(copy _3, copy _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          _3 = move _29;
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy _3;
// MIR-NEXT:          _31 = BitXor(move _123, move _32);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          _123 = std::intrinsics::rotate_left::<u32>(move _31, const 16_u32) -> [return: bb8, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = copy _123;
// MIR-NEXT:          _33 = Add(copy _7, copy _34);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          _7 = move _33;
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = copy _7;
// MIR-NEXT:          _35 = BitXor(move _92, move _36);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          _92 = std::intrinsics::rotate_left::<u32>(move _35, const 12_u32) -> [return: bb9, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _92;
// MIR-NEXT:          _37 = Add(copy _3, copy _38);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          _3 = move _37;
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          _40 = copy _3;
// MIR-NEXT:          _39 = BitXor(move _123, move _40);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          _123 = std::intrinsics::rotate_left::<u32>(move _39, const 8_u32) -> [return: bb10, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = copy _123;
// MIR-NEXT:          _41 = Add(copy _7, copy _42);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          _7 = move _41;
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = copy _7;
// MIR-NEXT:          _43 = BitXor(move _92, move _44);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          _92 = std::intrinsics::rotate_left::<u32>(move _43, const 7_u32) -> [return: bb11, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb11: {
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          _46 = copy _110;
// MIR-NEXT:          _45 = Add(copy _4, copy _46);
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          _4 = move _45;
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          _48 = copy _4;
// MIR-NEXT:          _47 = BitXor(move _141, move _48);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          _141 = std::intrinsics::rotate_left::<u32>(move _47, const 16_u32) -> [return: bb12, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb12: {
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          _50 = copy _141;
// MIR-NEXT:          _49 = Add(copy _8, copy _50);
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          _8 = move _49;
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          _52 = copy _8;
// MIR-NEXT:          _51 = BitXor(move _110, move _52);
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          _110 = std::intrinsics::rotate_left::<u32>(move _51, const 12_u32) -> [return: bb13, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb13: {
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          _54 = copy _110;
// MIR-NEXT:          _53 = Add(copy _4, copy _54);
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          _4 = move _53;
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageLive(_55);
// MIR-NEXT:          StorageLive(_56);
// MIR-NEXT:          _56 = copy _4;
// MIR-NEXT:          _55 = BitXor(move _141, move _56);
// MIR-NEXT:          StorageDead(_56);
// MIR-NEXT:          _141 = std::intrinsics::rotate_left::<u32>(move _55, const 8_u32) -> [return: bb14, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb14: {
// MIR-NEXT:          StorageDead(_55);
// MIR-NEXT:          StorageLive(_57);
// MIR-NEXT:          StorageLive(_58);
// MIR-NEXT:          _58 = copy _141;
// MIR-NEXT:          _57 = Add(copy _8, copy _58);
// MIR-NEXT:          StorageDead(_58);
// MIR-NEXT:          _8 = move _57;
// MIR-NEXT:          StorageDead(_57);
// MIR-NEXT:          StorageLive(_59);
// MIR-NEXT:          StorageLive(_60);
// MIR-NEXT:          _60 = copy _8;
// MIR-NEXT:          _59 = BitXor(move _110, move _60);
// MIR-NEXT:          StorageDead(_60);
// MIR-NEXT:          _110 = std::intrinsics::rotate_left::<u32>(move _59, const 7_u32) -> [return: bb15, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb15: {
// MIR-NEXT:          StorageDead(_59);
// MIR-NEXT:          StorageLive(_61);
// MIR-NEXT:          StorageLive(_62);
// MIR-NEXT:          _62 = copy _128;
// MIR-NEXT:          _61 = Add(copy _5, copy _62);
// MIR-NEXT:          StorageDead(_62);
// MIR-NEXT:          _5 = move _61;
// MIR-NEXT:          StorageDead(_61);
// MIR-NEXT:          StorageLive(_63);
// MIR-NEXT:          StorageLive(_64);
// MIR-NEXT:          _64 = copy _5;
// MIR-NEXT:          _63 = BitXor(move _87, move _64);
// MIR-NEXT:          StorageDead(_64);
// MIR-NEXT:          _87 = std::intrinsics::rotate_left::<u32>(move _63, const 16_u32) -> [return: bb16, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb16: {
// MIR-NEXT:          StorageDead(_63);
// MIR-NEXT:          StorageLive(_65);
// MIR-NEXT:          StorageLive(_66);
// MIR-NEXT:          _66 = copy _87;
// MIR-NEXT:          _65 = Add(copy _9, copy _66);
// MIR-NEXT:          StorageDead(_66);
// MIR-NEXT:          _9 = move _65;
// MIR-NEXT:          StorageDead(_65);
// MIR-NEXT:          StorageLive(_67);
// MIR-NEXT:          StorageLive(_68);
// MIR-NEXT:          _68 = copy _9;
// MIR-NEXT:          _67 = BitXor(move _128, move _68);
// MIR-NEXT:          StorageDead(_68);
// MIR-NEXT:          _128 = std::intrinsics::rotate_left::<u32>(move _67, const 12_u32) -> [return: bb17, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb17: {
// MIR-NEXT:          StorageDead(_67);
// MIR-NEXT:          StorageLive(_69);
// MIR-NEXT:          StorageLive(_70);
// MIR-NEXT:          _70 = copy _128;
// MIR-NEXT:          _69 = Add(copy _5, copy _70);
// MIR-NEXT:          StorageDead(_70);
// MIR-NEXT:          _5 = move _69;
// MIR-NEXT:          StorageDead(_69);
// MIR-NEXT:          StorageLive(_71);
// MIR-NEXT:          StorageLive(_72);
// MIR-NEXT:          _72 = copy _5;
// MIR-NEXT:          _71 = BitXor(move _87, move _72);
// MIR-NEXT:          StorageDead(_72);
// MIR-NEXT:          _87 = std::intrinsics::rotate_left::<u32>(move _71, const 8_u32) -> [return: bb18, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb18: {
// MIR-NEXT:          StorageDead(_71);
// MIR-NEXT:          StorageLive(_73);
// MIR-NEXT:          StorageLive(_74);
// MIR-NEXT:          _74 = copy _87;
// MIR-NEXT:          _73 = Add(copy _9, copy _74);
// MIR-NEXT:          StorageDead(_74);
// MIR-NEXT:          _9 = move _73;
// MIR-NEXT:          StorageDead(_73);
// MIR-NEXT:          StorageLive(_75);
// MIR-NEXT:          StorageLive(_76);
// MIR-NEXT:          _76 = copy _9;
// MIR-NEXT:          _75 = BitXor(move _128, move _76);
// MIR-NEXT:          StorageDead(_76);
// MIR-NEXT:          _128 = std::intrinsics::rotate_left::<u32>(move _75, const 7_u32) -> [return: bb19, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb19: {
// MIR-NEXT:          StorageDead(_75);
// MIR-NEXT:          StorageLive(_77);
// MIR-NEXT:          StorageLive(_78);
// MIR-NEXT:          _78 = copy _92;
// MIR-NEXT:          _77 = Add(copy _2, copy _78);
// MIR-NEXT:          StorageDead(_78);
// MIR-NEXT:          _2 = move _77;
// MIR-NEXT:          StorageDead(_77);
// MIR-NEXT:          StorageLive(_79);
// MIR-NEXT:          StorageLive(_80);
// MIR-NEXT:          _80 = copy _2;
// MIR-NEXT:          _79 = BitXor(move _87, move _80);
// MIR-NEXT:          StorageDead(_80);
// MIR-NEXT:          _87 = std::intrinsics::rotate_left::<u32>(move _79, const 16_u32) -> [return: bb20, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb20: {
// MIR-NEXT:          StorageDead(_79);
// MIR-NEXT:          StorageLive(_81);
// MIR-NEXT:          StorageLive(_82);
// MIR-NEXT:          _82 = copy _87;
// MIR-NEXT:          _81 = Add(copy _8, copy _82);
// MIR-NEXT:          StorageDead(_82);
// MIR-NEXT:          _8 = move _81;
// MIR-NEXT:          StorageDead(_81);
// MIR-NEXT:          StorageLive(_83);
// MIR-NEXT:          StorageLive(_84);
// MIR-NEXT:          _84 = copy _8;
// MIR-NEXT:          _83 = BitXor(move _92, move _84);
// MIR-NEXT:          StorageDead(_84);
// MIR-NEXT:          _92 = std::intrinsics::rotate_left::<u32>(move _83, const 12_u32) -> [return: bb21, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb21: {
// MIR-NEXT:          StorageDead(_83);
// MIR-NEXT:          StorageLive(_85);
// MIR-NEXT:          StorageLive(_86);
// MIR-NEXT:          _86 = copy _92;
// MIR-NEXT:          _85 = Add(copy _2, copy _86);
// MIR-NEXT:          StorageDead(_86);
// MIR-NEXT:          _2 = move _85;
// MIR-NEXT:          StorageDead(_85);
// MIR-NEXT:          StorageLive(_88);
// MIR-NEXT:          StorageLive(_89);
// MIR-NEXT:          _89 = copy _2;
// MIR-NEXT:          _88 = BitXor(move _87, move _89);
// MIR-NEXT:          StorageDead(_89);
// MIR-NEXT:          _87 = std::intrinsics::rotate_left::<u32>(move _88, const 8_u32) -> [return: bb22, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb22: {
// MIR-NEXT:          StorageDead(_88);
// MIR-NEXT:          StorageLive(_90);
// MIR-NEXT:          StorageLive(_91);
// MIR-NEXT:          _91 = copy _87;
// MIR-NEXT:          _90 = Add(copy _8, copy _91);
// MIR-NEXT:          StorageDead(_91);
// MIR-NEXT:          _8 = move _90;
// MIR-NEXT:          StorageDead(_90);
// MIR-NEXT:          StorageLive(_93);
// MIR-NEXT:          StorageLive(_94);
// MIR-NEXT:          _94 = copy _8;
// MIR-NEXT:          _93 = BitXor(move _92, move _94);
// MIR-NEXT:          StorageDead(_94);
// MIR-NEXT:          _92 = std::intrinsics::rotate_left::<u32>(move _93, const 7_u32) -> [return: bb23, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb23: {
// MIR-NEXT:          StorageDead(_93);
// MIR-NEXT:          StorageLive(_95);
// MIR-NEXT:          StorageLive(_96);
// MIR-NEXT:          _96 = copy _110;
// MIR-NEXT:          _95 = Add(copy _3, copy _96);
// MIR-NEXT:          StorageDead(_96);
// MIR-NEXT:          _3 = move _95;
// MIR-NEXT:          StorageDead(_95);
// MIR-NEXT:          StorageLive(_97);
// MIR-NEXT:          StorageLive(_98);
// MIR-NEXT:          _98 = copy _3;
// MIR-NEXT:          _97 = BitXor(move _105, move _98);
// MIR-NEXT:          StorageDead(_98);
// MIR-NEXT:          _105 = std::intrinsics::rotate_left::<u32>(move _97, const 16_u32) -> [return: bb24, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb24: {
// MIR-NEXT:          StorageDead(_97);
// MIR-NEXT:          StorageLive(_99);
// MIR-NEXT:          StorageLive(_100);
// MIR-NEXT:          _100 = copy _105;
// MIR-NEXT:          _99 = Add(copy _9, copy _100);
// MIR-NEXT:          StorageDead(_100);
// MIR-NEXT:          _9 = move _99;
// MIR-NEXT:          StorageDead(_99);
// MIR-NEXT:          StorageLive(_101);
// MIR-NEXT:          StorageLive(_102);
// MIR-NEXT:          _102 = copy _9;
// MIR-NEXT:          _101 = BitXor(move _110, move _102);
// MIR-NEXT:          StorageDead(_102);
// MIR-NEXT:          _110 = std::intrinsics::rotate_left::<u32>(move _101, const 12_u32) -> [return: bb25, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb25: {
// MIR-NEXT:          StorageDead(_101);
// MIR-NEXT:          StorageLive(_103);
// MIR-NEXT:          StorageLive(_104);
// MIR-NEXT:          _104 = copy _110;
// MIR-NEXT:          _103 = Add(copy _3, copy _104);
// MIR-NEXT:          StorageDead(_104);
// MIR-NEXT:          _3 = move _103;
// MIR-NEXT:          StorageDead(_103);
// MIR-NEXT:          StorageLive(_106);
// MIR-NEXT:          StorageLive(_107);
// MIR-NEXT:          _107 = copy _3;
// MIR-NEXT:          _106 = BitXor(move _105, move _107);
// MIR-NEXT:          StorageDead(_107);
// MIR-NEXT:          _105 = std::intrinsics::rotate_left::<u32>(move _106, const 8_u32) -> [return: bb26, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb26: {
// MIR-NEXT:          StorageDead(_106);
// MIR-NEXT:          StorageLive(_108);
// MIR-NEXT:          StorageLive(_109);
// MIR-NEXT:          _109 = copy _105;
// MIR-NEXT:          _108 = Add(copy _9, copy _109);
// MIR-NEXT:          StorageDead(_109);
// MIR-NEXT:          _9 = move _108;
// MIR-NEXT:          StorageDead(_108);
// MIR-NEXT:          StorageLive(_111);
// MIR-NEXT:          StorageLive(_112);
// MIR-NEXT:          _112 = copy _9;
// MIR-NEXT:          _111 = BitXor(move _110, move _112);
// MIR-NEXT:          StorageDead(_112);
// MIR-NEXT:          _110 = std::intrinsics::rotate_left::<u32>(move _111, const 7_u32) -> [return: bb27, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb27: {
// MIR-NEXT:          StorageDead(_111);
// MIR-NEXT:          StorageLive(_113);
// MIR-NEXT:          StorageLive(_114);
// MIR-NEXT:          _114 = copy _128;
// MIR-NEXT:          _113 = Add(copy _4, copy _114);
// MIR-NEXT:          StorageDead(_114);
// MIR-NEXT:          _4 = move _113;
// MIR-NEXT:          StorageDead(_113);
// MIR-NEXT:          StorageLive(_115);
// MIR-NEXT:          StorageLive(_116);
// MIR-NEXT:          _116 = copy _4;
// MIR-NEXT:          _115 = BitXor(move _123, move _116);
// MIR-NEXT:          StorageDead(_116);
// MIR-NEXT:          _123 = std::intrinsics::rotate_left::<u32>(move _115, const 16_u32) -> [return: bb28, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb28: {
// MIR-NEXT:          StorageDead(_115);
// MIR-NEXT:          StorageLive(_117);
// MIR-NEXT:          StorageLive(_118);
// MIR-NEXT:          _118 = copy _123;
// MIR-NEXT:          _117 = Add(copy _6, copy _118);
// MIR-NEXT:          StorageDead(_118);
// MIR-NEXT:          _6 = move _117;
// MIR-NEXT:          StorageDead(_117);
// MIR-NEXT:          StorageLive(_119);
// MIR-NEXT:          StorageLive(_120);
// MIR-NEXT:          _120 = copy _6;
// MIR-NEXT:          _119 = BitXor(move _128, move _120);
// MIR-NEXT:          StorageDead(_120);
// MIR-NEXT:          _128 = std::intrinsics::rotate_left::<u32>(move _119, const 12_u32) -> [return: bb29, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb29: {
// MIR-NEXT:          StorageDead(_119);
// MIR-NEXT:          StorageLive(_121);
// MIR-NEXT:          StorageLive(_122);
// MIR-NEXT:          _122 = copy _128;
// MIR-NEXT:          _121 = Add(copy _4, copy _122);
// MIR-NEXT:          StorageDead(_122);
// MIR-NEXT:          _4 = move _121;
// MIR-NEXT:          StorageDead(_121);
// MIR-NEXT:          StorageLive(_124);
// MIR-NEXT:          StorageLive(_125);
// MIR-NEXT:          _125 = copy _4;
// MIR-NEXT:          _124 = BitXor(move _123, move _125);
// MIR-NEXT:          StorageDead(_125);
// MIR-NEXT:          _123 = std::intrinsics::rotate_left::<u32>(move _124, const 8_u32) -> [return: bb30, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb30: {
// MIR-NEXT:          StorageDead(_124);
// MIR-NEXT:          StorageLive(_126);
// MIR-NEXT:          StorageLive(_127);
// MIR-NEXT:          _127 = copy _123;
// MIR-NEXT:          _126 = Add(copy _6, copy _127);
// MIR-NEXT:          StorageDead(_127);
// MIR-NEXT:          _6 = move _126;
// MIR-NEXT:          StorageDead(_126);
// MIR-NEXT:          StorageLive(_129);
// MIR-NEXT:          StorageLive(_130);
// MIR-NEXT:          _130 = copy _6;
// MIR-NEXT:          _129 = BitXor(move _128, move _130);
// MIR-NEXT:          StorageDead(_130);
// MIR-NEXT:          _128 = std::intrinsics::rotate_left::<u32>(move _129, const 7_u32) -> [return: bb31, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb31: {
// MIR-NEXT:          StorageDead(_129);
// MIR-NEXT:          StorageLive(_131);
// MIR-NEXT:          StorageLive(_132);
// MIR-NEXT:          _132 = copy _146;
// MIR-NEXT:          _131 = Add(copy _5, copy _132);
// MIR-NEXT:          StorageDead(_132);
// MIR-NEXT:          _5 = move _131;
// MIR-NEXT:          StorageDead(_131);
// MIR-NEXT:          StorageLive(_133);
// MIR-NEXT:          StorageLive(_134);
// MIR-NEXT:          _134 = copy _5;
// MIR-NEXT:          _133 = BitXor(move _141, move _134);
// MIR-NEXT:          StorageDead(_134);
// MIR-NEXT:          _141 = std::intrinsics::rotate_left::<u32>(move _133, const 16_u32) -> [return: bb32, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb32: {
// MIR-NEXT:          StorageDead(_133);
// MIR-NEXT:          StorageLive(_135);
// MIR-NEXT:          StorageLive(_136);
// MIR-NEXT:          _136 = copy _141;
// MIR-NEXT:          _135 = Add(copy _7, copy _136);
// MIR-NEXT:          StorageDead(_136);
// MIR-NEXT:          _7 = move _135;
// MIR-NEXT:          StorageDead(_135);
// MIR-NEXT:          StorageLive(_137);
// MIR-NEXT:          StorageLive(_138);
// MIR-NEXT:          _138 = copy _7;
// MIR-NEXT:          _137 = BitXor(move _146, move _138);
// MIR-NEXT:          StorageDead(_138);
// MIR-NEXT:          _146 = std::intrinsics::rotate_left::<u32>(move _137, const 12_u32) -> [return: bb33, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb33: {
// MIR-NEXT:          StorageDead(_137);
// MIR-NEXT:          StorageLive(_139);
// MIR-NEXT:          StorageLive(_140);
// MIR-NEXT:          _140 = copy _146;
// MIR-NEXT:          _139 = Add(copy _5, copy _140);
// MIR-NEXT:          StorageDead(_140);
// MIR-NEXT:          _5 = move _139;
// MIR-NEXT:          StorageDead(_139);
// MIR-NEXT:          StorageLive(_142);
// MIR-NEXT:          StorageLive(_143);
// MIR-NEXT:          _143 = copy _5;
// MIR-NEXT:          _142 = BitXor(move _141, move _143);
// MIR-NEXT:          StorageDead(_143);
// MIR-NEXT:          _141 = std::intrinsics::rotate_left::<u32>(move _142, const 8_u32) -> [return: bb34, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb34: {
// MIR-NEXT:          StorageDead(_142);
// MIR-NEXT:          StorageLive(_144);
// MIR-NEXT:          StorageLive(_145);
// MIR-NEXT:          _145 = copy _141;
// MIR-NEXT:          _144 = Add(copy _7, copy _145);
// MIR-NEXT:          StorageDead(_145);
// MIR-NEXT:          _7 = move _144;
// MIR-NEXT:          StorageDead(_144);
// MIR-NEXT:          StorageLive(_147);
// MIR-NEXT:          StorageLive(_148);
// MIR-NEXT:          _148 = copy _7;
// MIR-NEXT:          _147 = BitXor(move _146, move _148);
// MIR-NEXT:          StorageDead(_148);
// MIR-NEXT:          _146 = std::intrinsics::rotate_left::<u32>(move _147, const 7_u32) -> [return: bb35, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb35: {
// MIR-NEXT:          StorageDead(_147);
// MIR-NEXT:          _10 = Add(copy _10, const 1_u32);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sum_for(_1: u32) -> u32 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u32;
// MIR-NEXT:      let mut _2: std::option::Option<u32>;
// MIR-NEXT:      let mut _4: u32;
// MIR-NEXT:      let mut _5: u32;
// MIR-NEXT:      let mut _6: u32;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug ((iter: std::ops::Range<u32>).0: u32) => _9;
// MIR-NEXT:          debug ((iter: std::ops::Range<u32>).1: u32) => const 10_u32;
// MIR-NEXT:          let _3: u32;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug i => _3;
// MIR-NEXT:              scope 12 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:              }
// MIR-NEXT:              scope 13 (inlined core::num::<impl u32>::rotate_right) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 4 (inlined std::iter::range::<impl std::iter::Iterator for std::ops::Range<u32>>::next) {
// MIR-NEXT:              scope 5 (inlined <std::ops::Range<u32> as std::iter::range::RangeIteratorImpl>::spec_next) {
// MIR-NEXT:                  let mut _7: bool;
// MIR-NEXT:                  let _8: u32;
// MIR-NEXT:                  let mut _9: u32;
// MIR-NEXT:                  scope 6 {
// MIR-NEXT:                      scope 8 (inlined <u32 as std::iter::Step>::forward_unchecked) {
// MIR-NEXT:                          scope 9 (inlined #[track_caller] core::num::<impl u32>::unchecked_add) {
// MIR-NEXT:                              scope 10 (inlined core::ub_checks::check_language_ub) {
// MIR-NEXT:                                  scope 11 (inlined core::ub_checks::check_language_ub::runtime) {
// MIR-NEXT:                                  }
// MIR-NEXT:                              }
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 7 (inlined std::cmp::impls::<impl std::cmp::PartialOrd for u32>::lt) {
// MIR-NEXT:                      let mut _10: u32;
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined <std::ops::Range<u32> as std::iter::IntoIterator>::into_iter) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _9 = const 0_u32;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _9;
// MIR-NEXT:          _7 = Lt(move _10, const 10_u32);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          switchInt(move _7) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _9;
// MIR-NEXT:          _9 = AddUnchecked(copy _8, const 1_u32);
// MIR-NEXT:          _2 = std::option::Option::<u32>::Some(copy _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy ((_2 as Some).0: u32);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _1;
// MIR-NEXT:          _4 = Add(copy _3, copy _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = std::intrinsics::rotate_right::<u32>(move _1, const 5_u32) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          _0 = copy _1;
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          _1 = BitXor(move _4, move _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sum_while(_1: u64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _2: u64;
// MIR-NEXT:      let mut _3: bool;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug i => _2;
// MIR-NEXT:          scope 2 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:          }
// MIR-NEXT:          scope 3 (inlined core::num::<impl u64>::rotate_left) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = const 0_u64;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy _2;
// MIR-NEXT:          _3 = Lt(move _4, const 10_u64);
// MIR-NEXT:          switchInt(move _3) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _2;
// MIR-NEXT:          _5 = Add(copy _1, copy _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _1 = std::intrinsics::rotate_left::<u64>(move _5, const 7_u32) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          _0 = copy _1;
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _2 = Add(copy _2, const 1_u64);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18chacha20_20_rounds:
// ASM-NEXT:      push rbx
// ASM-NEXT:      push rbp
// ASM-NEXT:      push r12
// ASM-NEXT:      push r13
// ASM-NEXT:      push r14
// ASM-NEXT:      push r15
// ASM-NEXT:      mov eax, dword ptr [rdi]
// ASM-NEXT:      mov qword ptr [rsp-0x40], rax
// ASM-NEXT:      mov r14d, dword ptr [rdi+4]
// ASM-NEXT:      mov qword ptr [rsp-0x38], r14
// ASM-NEXT:      mov ebp, dword ptr [rdi+8]
// ASM-NEXT:      mov qword ptr [rsp-0x30], rbp
// ASM-NEXT:      mov r13d, dword ptr [rdi+0xc]
// ASM-NEXT:      mov qword ptr [rsp-0x28], r13
// ASM-NEXT:      mov esi, dword ptr [rdi+0x20]
// ASM-NEXT:      mov qword ptr [rsp-0x20], rsi
// ASM-NEXT:      mov r12d, dword ptr [rdi+0x24]
// ASM-NEXT:      mov esi, dword ptr [rdi+0x28]
// ASM-NEXT:      mov qword ptr [rsp-0x18], rsi
// ASM-NEXT:      mov edx, dword ptr [rdi+0x2c]
// ASM-NEXT:      mov qword ptr [rsp-0x10], rdx
// ASM-NEXT:      mov eax, dword ptr [rdi+0x3c]
// ASM-NEXT:      mov r15d, dword ptr [rdi+0x14]
// ASM-NEXT:      mov r9d, dword ptr [rdi+0x30]
// ASM-NEXT:      mov ecx, dword ptr [rdi+0x18]
// ASM-NEXT:      mov r10d, dword ptr [rdi+0x34]
// ASM-NEXT:      mov edx, dword ptr [rdi+0x1c]
// ASM-NEXT:      mov ebx, dword ptr [rdi+0x38]
// ASM-NEXT:      mov r8d, dword ptr [rdi+0x10]
// ASM-NEXT:      mov qword ptr [rsp-0x48], rdi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      mov qword ptr [rsp-8], rsi
// ASM-NEXT:      cmp rsi, 0xa
// ASM-NEXT:      jae short 4
// ASM-NEXT:      mov rbp, qword ptr [rsp-0x40]
// ASM-NEXT:      mov qword ptr [rsp-8], rsi
// ASM-NEXT:      add ebp, r8d
// ASM-NEXT:      mov rsi, qword ptr [rsp-0x38]
// ASM-NEXT:      mov qword ptr [rsp-0x40], rbp
// ASM-NEXT:      add esi, r15d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      add r14d, ecx
// ASM-NEXT:      mov r13, qword ptr [rsp-0x28]
// ASM-NEXT:      mov qword ptr [rsp-0x30], r14
// ASM-NEXT:      add r13d, edx
// ASM-NEXT:      xor r9d, ebp
// ASM-NEXT:      xor r10d, esi
// ASM-NEXT:      mov qword ptr [rsp-0x38], rsi
// ASM-NEXT:      xor ebx, r14d
// ASM-NEXT:      xor eax, r13d
// ASM-NEXT:      rol r9d, 0x10
// ASM-NEXT:      rol r10d, 0x10
// ASM-NEXT:      rol ebx, 0x10
// ASM-NEXT:      rol eax, 0x10
// ASM-NEXT:      mov rsi, qword ptr [rsp-0x20]
// ASM-NEXT:      add esi, r9d
// ASM-NEXT:      add r12d, r10d
// ASM-NEXT:      mov rdi, qword ptr [rsp-0x18]
// ASM-NEXT:      add edi, ebx
// ASM-NEXT:      mov rbp, qword ptr [rsp-0x10]
// ASM-NEXT:      add ebp, eax
// ASM-NEXT:      xor r8d, esi
// ASM-NEXT:      xor r15d, r12d
// ASM-NEXT:      xor ecx, edi
// ASM-NEXT:      xor edx, ebp
// ASM-NEXT:      rol r8d, 0xc
// ASM-NEXT:      rol r15d, 0xc
// ASM-NEXT:      rol ecx, 0xc
// ASM-NEXT:      rol edx, 0xc
// ASM-NEXT:      mov r14, qword ptr [rsp-0x40]
// ASM-NEXT:      add r14d, r8d
// ASM-NEXT:      mov qword ptr [rsp-0x40], r14
// ASM-NEXT:      mov r14, qword ptr [rsp-0x38]
// ASM-NEXT:      add r14d, r15d
// ASM-NEXT:      mov qword ptr [rsp-0x38], r14
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      add r14d, ecx
// ASM-NEXT:      mov qword ptr [rsp-0x30], r14
// ASM-NEXT:      add r13d, edx
// ASM-NEXT:      mov r14, qword ptr [rsp-0x38]
// ASM-NEXT:      xor r10d, r14d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      xor ebx, r14d
// ASM-NEXT:      xor eax, r13d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x40]
// ASM-NEXT:      xor r9d, r14d
// ASM-NEXT:      rol r10d, 8
// ASM-NEXT:      rol ebx, 8
// ASM-NEXT:      rol eax, 8
// ASM-NEXT:      rol r9d, 8
// ASM-NEXT:      add r12d, r10d
// ASM-NEXT:      add edi, ebx
// ASM-NEXT:      add ebp, eax
// ASM-NEXT:      add esi, r9d
// ASM-NEXT:      xor r15d, r12d
// ASM-NEXT:      xor ecx, edi
// ASM-NEXT:      xor edx, ebp
// ASM-NEXT:      xor r8d, esi
// ASM-NEXT:      rol r15d, 7
// ASM-NEXT:      rol ecx, 7
// ASM-NEXT:      rol edx, 7
// ASM-NEXT:      rol r8d, 7
// ASM-NEXT:      add r14d, r15d
// ASM-NEXT:      mov qword ptr [rsp-0x40], r14
// ASM-NEXT:      mov r14, qword ptr [rsp-0x38]
// ASM-NEXT:      add r14d, ecx
// ASM-NEXT:      mov qword ptr [rsp-0x38], r14
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      add r14d, edx
// ASM-NEXT:      mov qword ptr [rsp-0x30], r14
// ASM-NEXT:      add r13d, r8d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x40]
// ASM-NEXT:      xor eax, r14d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x38]
// ASM-NEXT:      xor r9d, r14d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      xor r10d, r14d
// ASM-NEXT:      xor ebx, r13d
// ASM-NEXT:      rol eax, 0x10
// ASM-NEXT:      rol r9d, 0x10
// ASM-NEXT:      rol r10d, 0x10
// ASM-NEXT:      rol ebx, 0x10
// ASM-NEXT:      add edi, eax
// ASM-NEXT:      add ebp, r9d
// ASM-NEXT:      add esi, r10d
// ASM-NEXT:      add r12d, ebx
// ASM-NEXT:      xor r15d, edi
// ASM-NEXT:      xor ecx, ebp
// ASM-NEXT:      xor edx, esi
// ASM-NEXT:      xor r8d, r12d
// ASM-NEXT:      rol r15d, 0xc
// ASM-NEXT:      rol ecx, 0xc
// ASM-NEXT:      rol edx, 0xc
// ASM-NEXT:      rol r8d, 0xc
// ASM-NEXT:      mov r14, qword ptr [rsp-0x40]
// ASM-NEXT:      add r14d, r15d
// ASM-NEXT:      mov qword ptr [rsp-0x40], r14
// ASM-NEXT:      mov r14, qword ptr [rsp-0x38]
// ASM-NEXT:      add r14d, ecx
// ASM-NEXT:      mov qword ptr [rsp-0x38], r14
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      add r14d, edx
// ASM-NEXT:      mov qword ptr [rsp-0x30], r14
// ASM-NEXT:      add r13d, r8d
// ASM-NEXT:      xor r10d, r14d
// ASM-NEXT:      xor ebx, r13d
// ASM-NEXT:      mov qword ptr [rsp-0x28], r13
// ASM-NEXT:      mov r13, qword ptr [rsp-0x40]
// ASM-NEXT:      xor eax, r13d
// ASM-NEXT:      mov r13, qword ptr [rsp-0x38]
// ASM-NEXT:      xor r9d, r13d
// ASM-NEXT:      rol r10d, 8
// ASM-NEXT:      rol ebx, 8
// ASM-NEXT:      rol eax, 8
// ASM-NEXT:      rol r9d, 8
// ASM-NEXT:      add esi, r10d
// ASM-NEXT:      add r12d, ebx
// ASM-NEXT:      add edi, eax
// ASM-NEXT:      add ebp, r9d
// ASM-NEXT:      xor r15d, edi
// ASM-NEXT:      xor ecx, ebp
// ASM-NEXT:      xor edx, esi
// ASM-NEXT:      xor r8d, r12d
// ASM-NEXT:      rol r15d, 7
// ASM-NEXT:      rol ecx, 7
// ASM-NEXT:      rol edx, 7
// ASM-NEXT:      rol r8d, 7
// ASM-NEXT:      mov r13, qword ptr [rsp-8]
// ASM-NEXT:      add r13d, 1
// ASM-NEXT:      mov qword ptr [rsp-0x10], rbp
// ASM-NEXT:      mov qword ptr [rsp-0x18], rdi
// ASM-NEXT:      mov qword ptr [rsp-0x20], rsi
// ASM-NEXT:      mov rsi, r13
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      mov rsi, qword ptr [rsp-0x20]
// ASM-NEXT:      mov rdi, qword ptr [rsp-0x18]
// ASM-NEXT:      mov r13, qword ptr [rsp-0x48]
// ASM-NEXT:      mov r14, qword ptr [rsp-0x40]
// ASM-NEXT:      mov rbp, qword ptr [rsp-0x10]
// ASM-NEXT:      mov dword ptr [r13], r14d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x38]
// ASM-NEXT:      mov dword ptr [r13+4], r14d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x30]
// ASM-NEXT:      mov dword ptr [r13+8], r14d
// ASM-NEXT:      mov r14, qword ptr [rsp-0x28]
// ASM-NEXT:      mov dword ptr [r13+0xc], r14d
// ASM-NEXT:      mov dword ptr [r13+0x10], r8d
// ASM-NEXT:      mov dword ptr [r13+0x14], r15d
// ASM-NEXT:      mov dword ptr [r13+0x18], ecx
// ASM-NEXT:      mov dword ptr [r13+0x1c], edx
// ASM-NEXT:      mov dword ptr [r13+0x20], esi
// ASM-NEXT:      mov dword ptr [r13+0x24], r12d
// ASM-NEXT:      mov dword ptr [r13+0x28], edi
// ASM-NEXT:      mov dword ptr [r13+0x2c], ebp
// ASM-NEXT:      mov dword ptr [r13+0x30], r9d
// ASM-NEXT:      mov dword ptr [r13+0x34], r10d
// ASM-NEXT:      mov dword ptr [r13+0x38], ebx
// ASM-NEXT:      mov dword ptr [r13+0x3c], eax
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      mov qword ptr [rsp-0x48], r11
// ASM-NEXT:      mov qword ptr [rsp-0x40], r11
// ASM-NEXT:      mov qword ptr [rsp-0x38], r11
// ASM-NEXT:      mov qword ptr [rsp-0x30], r11
// ASM-NEXT:      mov qword ptr [rsp-0x28], r11
// ASM-NEXT:      mov qword ptr [rsp-0x20], r11
// ASM-NEXT:      mov qword ptr [rsp-0x18], r11
// ASM-NEXT:      mov qword ptr [rsp-0x10], r11
// ASM-NEXT:      mov qword ptr [rsp-8], r11
// ASM-NEXT:      pop r15
// ASM-NEXT:      pop r14
// ASM-NEXT:      pop r13
// ASM-NEXT:      pop r12
// ASM-NEXT:      pop rbp
// ASM-NEXT:      pop rbx
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sum_for:
// ASM-NEXT:      mov eax, edi
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      cmp rcx, 0xa
// ASM-NEXT:      jae short 4
// ASM-NEXT:      lea edx, [rcx+rax]
// ASM-NEXT:      ror eax, 5
// ASM-NEXT:      xor edx, eax
// ASM-NEXT:      add ecx, 1
// ASM-NEXT:      mov rax, rdx
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9sum_while:
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      cmp rcx, 0xa
// ASM-NEXT:      jae short 4
// ASM-NEXT:      add rax, rcx
// ASM-NEXT:      rol rax, 7
// ASM-NEXT:      add rcx, 1
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18chacha20_20_rounds:
// RUSTC-ASM-NEXT:      push rbp
// RUSTC-ASM-NEXT:      push r15
// RUSTC-ASM-NEXT:      push r14
// RUSTC-ASM-NEXT:      push r13
// RUSTC-ASM-NEXT:      push r12
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rdi]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 4]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 20], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 24], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 12]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 28], eax
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov ebp, dword ptr [rdi + 20]
// RUSTC-ASM-NEXT:      mov r15d, dword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      mov r13d, dword ptr [rdi + 28]
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rdi + 36]
// RUSTC-ASM-NEXT:      mov r10d, dword ptr [rdi + 40]
// RUSTC-ASM-NEXT:      mov r11d, dword ptr [rdi + 44]
// RUSTC-ASM-NEXT:      mov r14d, dword ptr [rdi + 48]
// RUSTC-ASM-NEXT:      mov r12d, dword ptr [rdi + 52]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 56]
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 8], rdi
// RUSTC-ASM-NEXT:      mov ebx, dword ptr [rdi + 60]
// RUSTC-ASM-NEXT:      mov edi, edx
// RUSTC-ASM-NEXT:      mov edx, 10
// RUSTC-ASM-NEXT:  .LBB0_1:
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 12], edx
// RUSTC-ASM-NEXT:      add edi, ecx
// RUSTC-ASM-NEXT:      xor r14d, edi
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      add esi, r14d
// RUSTC-ASM-NEXT:      xor ecx, esi
// RUSTC-ASM-NEXT:      rol ecx, 12
// RUSTC-ASM-NEXT:      add edi, ecx
// RUSTC-ASM-NEXT:      xor r14d, edi
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add esi, r14d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 16], esi
// RUSTC-ASM-NEXT:      xor ecx, esi
// RUSTC-ASM-NEXT:      rol ecx, 7
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 20]
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 16
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 12
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 8
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 7
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 24]
// RUSTC-ASM-NEXT:      add esi, r15d
// RUSTC-ASM-NEXT:      xor eax, esi
// RUSTC-ASM-NEXT:      rol eax, 16
// RUSTC-ASM-NEXT:      add r10d, eax
// RUSTC-ASM-NEXT:      xor r15d, r10d
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add esi, r15d
// RUSTC-ASM-NEXT:      xor eax, esi
// RUSTC-ASM-NEXT:      rol eax, 8
// RUSTC-ASM-NEXT:      add r10d, eax
// RUSTC-ASM-NEXT:      xor r15d, r10d
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      mov r8d, dword ptr [rsp - 28]
// RUSTC-ASM-NEXT:      add r8d, r13d
// RUSTC-ASM-NEXT:      xor ebx, r8d
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      add r11d, ebx
// RUSTC-ASM-NEXT:      xor r13d, r11d
// RUSTC-ASM-NEXT:      rol r13d, 12
// RUSTC-ASM-NEXT:      add r8d, r13d
// RUSTC-ASM-NEXT:      xor ebx, r8d
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add r11d, ebx
// RUSTC-ASM-NEXT:      xor r13d, r11d
// RUSTC-ASM-NEXT:      rol r13d, 7
// RUSTC-ASM-NEXT:      add edi, ebp
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor ebp, r10d
// RUSTC-ASM-NEXT:      rol ebp, 12
// RUSTC-ASM-NEXT:      add edi, ebp
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor ebp, r10d
// RUSTC-ASM-NEXT:      rol ebp, 7
// RUSTC-ASM-NEXT:      add edx, r15d
// RUSTC-ASM-NEXT:      xor r14d, edx
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      add r11d, r14d
// RUSTC-ASM-NEXT:      xor r15d, r11d
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add edx, r15d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 20], edx
// RUSTC-ASM-NEXT:      xor r14d, edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 12]
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add r11d, r14d
// RUSTC-ASM-NEXT:      xor r15d, r11d
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      add esi, r13d
// RUSTC-ASM-NEXT:      xor r12d, esi
// RUSTC-ASM-NEXT:      rol r12d, 16
// RUSTC-ASM-NEXT:      add dword ptr [rsp - 16], r12d
// RUSTC-ASM-NEXT:      xor r13d, dword ptr [rsp - 16]
// RUSTC-ASM-NEXT:      rol r13d, 12
// RUSTC-ASM-NEXT:      add esi, r13d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 24], esi
// RUSTC-ASM-NEXT:      xor r12d, esi
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 16]
// RUSTC-ASM-NEXT:      rol r12d, 8
// RUSTC-ASM-NEXT:      add esi, r12d
// RUSTC-ASM-NEXT:      xor r13d, esi
// RUSTC-ASM-NEXT:      rol r13d, 7
// RUSTC-ASM-NEXT:      add r8d, ecx
// RUSTC-ASM-NEXT:      xor eax, r8d
// RUSTC-ASM-NEXT:      rol eax, 16
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor ecx, r9d
// RUSTC-ASM-NEXT:      rol ecx, 12
// RUSTC-ASM-NEXT:      add r8d, ecx
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 28], r8d
// RUSTC-ASM-NEXT:      xor eax, r8d
// RUSTC-ASM-NEXT:      rol eax, 8
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor ecx, r9d
// RUSTC-ASM-NEXT:      rol ecx, 7
// RUSTC-ASM-NEXT:      dec edx
// RUSTC-ASM-NEXT:      jne .LBB0_1
// RUSTC-ASM-NEXT:      mov edx, edi
// RUSTC-ASM-NEXT:      mov rdi, qword ptr [rsp - 8]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi], edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 20]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 4], edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 24]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 8], edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 28]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 12], edx
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 16], ecx
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 20], ebp
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 24], r15d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 28], r13d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 32], esi
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 36], r9d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 40], r10d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 44], r11d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 48], r14d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 52], r12d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 56], eax
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 60], ebx
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      pop r12
// RUSTC-ASM-NEXT:      pop r13
// RUSTC-ASM-NEXT:      pop r14
// RUSTC-ASM-NEXT:      pop r15
// RUSTC-ASM-NEXT:      pop rbp
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sum_for:
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, edi
// RUSTC-ASM-NEXT:      lea ecx, [rax + 1]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 2]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 3]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 4]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 5]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 6]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 7]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 8]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 9]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9sum_while:
// RUSTC-ASM-NEXT:      rol rdi, 7
// RUSTC-ASM-NEXT:      lea rax, [rdi + 1]
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 2
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 3
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 4
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 5
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 6
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 7
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 8
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 9
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sum_for:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 3000
// RUSTC-MCA-NEXT:      Total Cycles: 786
// RUSTC-MCA-NEXT:      Total uOps: 3000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.82
// RUSTC-MCA-NEXT:      IPC: 3.82
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9sum_while:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1900
// RUSTC-MCA-NEXT:      Total Cycles: 511
// RUSTC-MCA-NEXT:      Total uOps: 1900
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.72
// RUSTC-MCA-NEXT:      IPC: 3.72
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// FILECHECK-END RUSTC-MCA
