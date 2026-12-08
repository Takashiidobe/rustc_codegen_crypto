pub fn add_256(a: &[u64; 4], b: &[u64; 4], out: &mut [u64; 4]) -> bool {
    let (s0, c0) = a[0].carrying_add(b[0], false);
    let (s1, c1) = a[1].carrying_add(b[1], c0);
    let (s2, c2) = a[2].carrying_add(b[2], c1);
    let (s3, c3) = a[3].carrying_add(b[3], c2);
    out[0] = s0;
    out[1] = s1;
    out[2] = s2;
    out[3] = s3;
    c3
}

pub fn sub_256(a: &[u64; 4], b: &[u64; 4], out: &mut [u64; 4]) -> bool {
    let (d0, b0) = a[0].borrowing_sub(b[0], false);
    let (d1, b1) = a[1].borrowing_sub(b[1], b0);
    let (d2, b2) = a[2].borrowing_sub(b[2], b1);
    let (d3, b3) = a[3].borrowing_sub(b[3], b2);
    out[0] = d0;
    out[1] = d1;
    out[2] = d2;
    out[3] = d3;
    b3
}

pub fn mul_acc_64(a: u64, b: u64, carry: u64) -> (u64, u64) {
    a.carrying_mul(b, carry)
}

#[cfg(ct_driver)]
fn main() {
    let a = [u64::MAX, u64::MAX, u64::MAX, 1];
    let b = [1, 0, 0, u64::MAX - 1];
    let mut out = [0u64; 4];
    let c = fixture::add_256(&a, &b, &mut out);
    println!("add: {out:?} carry={c}");

    let a2 = [0, 0, 0, 1];
    let b2 = [1, 0, 0, 2];
    let br = fixture::sub_256(&a2, &b2, &mut out);
    println!("sub: {out:?} borrow={br}");

    for (x, y, k) in [(u64::MAX, u64::MAX, u64::MAX), (0x1234_5678, 0x9abc_def0, 42)] {
        let (lo, hi) = fixture::mul_acc_64(x, y, k);
        println!("cmul: lo={lo:#x} hi={hi:#x}");
    }
}

// CT-LABEL: {{.*}}add_256:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|j[a-z]+|call|div|idiv)[[:space:]]}}
// CT: add
// CT: adc
// CT: adc
// CT: adc
// CT: ret

// CT-LABEL: {{.*}}sub_256:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|j[a-z]+|call|div|idiv)[[:space:]]}}
// CT: sub
// CT: sbb
// CT: sbb
// CT: sbb
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn mul_acc_64(_1: u64, _2: u64, _3: u64) -> (u64, u64) {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug carry => _3;
// MIR-NEXT:      let mut _0: (u64, u64);
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::carrying_mul) {
// MIR-NEXT:          scope 2 (inlined core::num::<impl u64>::carrying_mul_add) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = std::intrinsics::carrying_mul_add::<u64, u64>(move _1, move _2, move _3, const 0_u64) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn add_256(_1: &[u64; 4], _2: &[u64; 4], _3: &mut [u64; 4]) -> bool {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug out => _3;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug s0 => _12;
// MIR-NEXT:          debug c0 => _15;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug s1 => _19;
// MIR-NEXT:              debug c1 => _23;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug s2 => _27;
// MIR-NEXT:                  debug c2 => _31;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug s3 => _35;
// MIR-NEXT:                      debug c3 => _0;
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 26 (inlined core::num::<impl u64>::carrying_add) {
// MIR-NEXT:                      let _32: u64;
// MIR-NEXT:                      let _33: bool;
// MIR-NEXT:                      let mut _34: (u64, bool);
// MIR-NEXT:                      let mut _37: (u64, bool);
// MIR-NEXT:                      let mut _38: u64;
// MIR-NEXT:                      scope 27 {
// MIR-NEXT:                          let _35: u64;
// MIR-NEXT:                          let _36: bool;
// MIR-NEXT:                          scope 28 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 31 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                              scope 32 {
// MIR-NEXT:                              }
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 29 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                          scope 30 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 19 (inlined core::num::<impl u64>::carrying_add) {
// MIR-NEXT:                  let _24: u64;
// MIR-NEXT:                  let _25: bool;
// MIR-NEXT:                  let mut _26: (u64, bool);
// MIR-NEXT:                  let mut _29: (u64, bool);
// MIR-NEXT:                  let mut _30: u64;
// MIR-NEXT:                  let mut _31: bool;
// MIR-NEXT:                  scope 20 {
// MIR-NEXT:                      let _27: u64;
// MIR-NEXT:                      let _28: bool;
// MIR-NEXT:                      scope 21 {
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 24 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                          scope 25 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 22 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                      scope 23 {
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 12 (inlined core::num::<impl u64>::carrying_add) {
// MIR-NEXT:              let _16: u64;
// MIR-NEXT:              let _17: bool;
// MIR-NEXT:              let mut _18: (u64, bool);
// MIR-NEXT:              let mut _21: (u64, bool);
// MIR-NEXT:              let mut _22: u64;
// MIR-NEXT:              let mut _23: bool;
// MIR-NEXT:              scope 13 {
// MIR-NEXT:                  let _19: u64;
// MIR-NEXT:                  let _20: bool;
// MIR-NEXT:                  scope 14 {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 17 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                      scope 18 {
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 15 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                  scope 16 {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined core::num::<impl u64>::carrying_add) {
// MIR-NEXT:          let _12: u64;
// MIR-NEXT:          let _13: bool;
// MIR-NEXT:          let mut _14: (u64, bool);
// MIR-NEXT:          let mut _15: bool;
// MIR-NEXT:          scope 6 {
// MIR-NEXT:              scope 7 {
// MIR-NEXT:              }
// MIR-NEXT:              scope 10 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:                  scope 11 {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 8 (inlined core::num::<impl u64>::overflowing_add) {
// MIR-NEXT:              scope 9 {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy (*_1)[0 of 1];
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy (*_2)[0 of 1];
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = AddWithOverflow(copy _4, copy _5);
// MIR-NEXT:          _12 = copy (_14.0: u64);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy (_14.1: bool);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _15 = std::intrinsics::disjoint_bitor::<bool>(move _13, const false) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy (*_1)[1 of 2];
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy (*_2)[1 of 2];
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = AddWithOverflow(copy _6, copy _7);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy (_18.0: u64);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy (_18.1: bool);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _15 as u64 (IntToInt);
// MIR-NEXT:          _21 = AddWithOverflow(copy _16, copy _22);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          _19 = copy (_21.0: u64);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy (_21.1: bool);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          _23 = std::intrinsics::disjoint_bitor::<bool>(move _17, move _20) -> [return: bb2, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy (*_1)[2 of 3];
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy (*_2)[2 of 3];
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = AddWithOverflow(copy _8, copy _9);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy (_26.0: u64);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = copy (_26.1: bool);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _23 as u64 (IntToInt);
// MIR-NEXT:          _29 = AddWithOverflow(copy _24, copy _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          _27 = copy (_29.0: u64);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy (_29.1: bool);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          _31 = std::intrinsics::disjoint_bitor::<bool>(move _25, move _28) -> [return: bb3, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy (*_1)[3 of 4];
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = copy (*_2)[3 of 4];
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = AddWithOverflow(copy _10, copy _11);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy (_34.0: u64);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          _33 = copy (_34.1: bool);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _31 as u64 (IntToInt);
// MIR-NEXT:          _37 = AddWithOverflow(copy _32, copy _38);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          _35 = copy (_37.0: u64);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = copy (_37.1: bool);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          _0 = std::intrinsics::disjoint_bitor::<bool>(move _33, move _36) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          (*_3)[0 of 1] = copy _12;
// MIR-NEXT:          (*_3)[1 of 2] = copy _19;
// MIR-NEXT:          (*_3)[2 of 3] = copy _27;
// MIR-NEXT:          (*_3)[3 of 4] = copy _35;
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sub_256(_1: &[u64; 4], _2: &[u64; 4], _3: &mut [u64; 4]) -> bool {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug out => _3;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug d0 => _12;
// MIR-NEXT:          debug b0 => _15;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug d1 => _19;
// MIR-NEXT:              debug b1 => _23;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug d2 => _27;
// MIR-NEXT:                  debug b2 => _31;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug d3 => _35;
// MIR-NEXT:                      debug b3 => _0;
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 26 (inlined core::num::<impl u64>::borrowing_sub) {
// MIR-NEXT:                      let _32: u64;
// MIR-NEXT:                      let _33: bool;
// MIR-NEXT:                      let mut _34: (u64, bool);
// MIR-NEXT:                      let mut _37: (u64, bool);
// MIR-NEXT:                      let mut _38: u64;
// MIR-NEXT:                      scope 27 {
// MIR-NEXT:                          let _35: u64;
// MIR-NEXT:                          let _36: bool;
// MIR-NEXT:                          scope 28 {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 31 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                              scope 32 {
// MIR-NEXT:                              }
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 29 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                          scope 30 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 19 (inlined core::num::<impl u64>::borrowing_sub) {
// MIR-NEXT:                  let _24: u64;
// MIR-NEXT:                  let _25: bool;
// MIR-NEXT:                  let mut _26: (u64, bool);
// MIR-NEXT:                  let mut _29: (u64, bool);
// MIR-NEXT:                  let mut _30: u64;
// MIR-NEXT:                  let mut _31: bool;
// MIR-NEXT:                  scope 20 {
// MIR-NEXT:                      let _27: u64;
// MIR-NEXT:                      let _28: bool;
// MIR-NEXT:                      scope 21 {
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 24 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                          scope 25 {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 22 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                      scope 23 {
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 12 (inlined core::num::<impl u64>::borrowing_sub) {
// MIR-NEXT:              let _16: u64;
// MIR-NEXT:              let _17: bool;
// MIR-NEXT:              let mut _18: (u64, bool);
// MIR-NEXT:              let mut _21: (u64, bool);
// MIR-NEXT:              let mut _22: u64;
// MIR-NEXT:              let mut _23: bool;
// MIR-NEXT:              scope 13 {
// MIR-NEXT:                  let _19: u64;
// MIR-NEXT:                  let _20: bool;
// MIR-NEXT:                  scope 14 {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 17 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                      scope 18 {
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 15 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                  scope 16 {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined core::num::<impl u64>::borrowing_sub) {
// MIR-NEXT:          let _12: u64;
// MIR-NEXT:          let _13: bool;
// MIR-NEXT:          let mut _14: (u64, bool);
// MIR-NEXT:          let mut _15: bool;
// MIR-NEXT:          scope 6 {
// MIR-NEXT:              scope 7 {
// MIR-NEXT:              }
// MIR-NEXT:              scope 10 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:                  scope 11 {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 8 (inlined core::num::<impl u64>::overflowing_sub) {
// MIR-NEXT:              scope 9 {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy (*_1)[0 of 1];
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy (*_2)[0 of 1];
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = SubWithOverflow(copy _4, copy _5);
// MIR-NEXT:          _12 = copy (_14.0: u64);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy (_14.1: bool);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _15 = std::intrinsics::disjoint_bitor::<bool>(move _13, const false) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy (*_1)[1 of 2];
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy (*_2)[1 of 2];
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = SubWithOverflow(copy _6, copy _7);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy (_18.0: u64);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy (_18.1: bool);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _15 as u64 (IntToInt);
// MIR-NEXT:          _21 = SubWithOverflow(copy _16, copy _22);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          _19 = copy (_21.0: u64);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy (_21.1: bool);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          _23 = std::intrinsics::disjoint_bitor::<bool>(move _17, move _20) -> [return: bb2, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy (*_1)[2 of 3];
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy (*_2)[2 of 3];
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = SubWithOverflow(copy _8, copy _9);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy (_26.0: u64);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = copy (_26.1: bool);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _23 as u64 (IntToInt);
// MIR-NEXT:          _29 = SubWithOverflow(copy _24, copy _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          _27 = copy (_29.0: u64);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy (_29.1: bool);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          _31 = std::intrinsics::disjoint_bitor::<bool>(move _25, move _28) -> [return: bb3, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy (*_1)[3 of 4];
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = copy (*_2)[3 of 4];
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = SubWithOverflow(copy _10, copy _11);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy (_34.0: u64);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          _33 = copy (_34.1: bool);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _31 as u64 (IntToInt);
// MIR-NEXT:          _37 = SubWithOverflow(copy _32, copy _38);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          _35 = copy (_37.0: u64);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = copy (_37.1: bool);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          _0 = std::intrinsics::disjoint_bitor::<bool>(move _33, move _36) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          (*_3)[0 of 1] = copy _12;
// MIR-NEXT:          (*_3)[1 of 2] = copy _19;
// MIR-NEXT:          (*_3)[2 of 3] = copy _27;
// MIR-NEXT:          (*_3)[3 of 4] = copy _35;
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// ASM-NEXT:      mov rcx, rdx
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      mul rsi
// ASM-NEXT:      add rax, rcx
// ASM-NEXT:      adc rdx, 0
// ASM-NEXT:      add rax, r9
// ASM-NEXT:      adc rdx, 0
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// ASM-NEXT:      mov rax, qword ptr [rdi]
// ASM-NEXT:      mov r8, qword ptr [rsi]
// ASM-NEXT:      add rax, r8
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx ecx, cl
// ASM-NEXT:      mov qword ptr [rdx], rax
// ASM-NEXT:      movzx rax, cl
// ASM-NEXT:      mov r8, qword ptr [rdi+8]
// ASM-NEXT:      mov r9, qword ptr [rsi+8]
// ASM-NEXT:      bt rax, 0
// ASM-NEXT:      adc r8, r9
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx ecx, cl
// ASM-NEXT:      mov qword ptr [rdx+8], r8
// ASM-NEXT:      mov r8, qword ptr [rdi+0x10]
// ASM-NEXT:      mov r9, qword ptr [rsi+0x10]
// ASM-NEXT:      bt rcx, 0
// ASM-NEXT:      adc r8, r9
// ASM-NEXT:      setb al
// ASM-NEXT:      movzx eax, al
// ASM-NEXT:      mov qword ptr [rdx+0x10], r8
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x18]
// ASM-NEXT:      mov rdi, qword ptr [rsi+0x18]
// ASM-NEXT:      bt rax, 0
// ASM-NEXT:      adc rcx, rdi
// ASM-NEXT:      setb sil
// ASM-NEXT:      movzx esi, sil
// ASM-NEXT:      mov qword ptr [rdx+0x18], rcx
// ASM-NEXT:      movzx rax, sil
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// ASM-NEXT:      mov rax, qword ptr [rdi]
// ASM-NEXT:      mov r8, qword ptr [rsi]
// ASM-NEXT:      sub rax, r8
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx ecx, cl
// ASM-NEXT:      mov qword ptr [rdx], rax
// ASM-NEXT:      movzx rax, cl
// ASM-NEXT:      mov r8, qword ptr [rdi+8]
// ASM-NEXT:      mov r9, qword ptr [rsi+8]
// ASM-NEXT:      bt rax, 0
// ASM-NEXT:      sbb r8, r9
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx ecx, cl
// ASM-NEXT:      mov qword ptr [rdx+8], r8
// ASM-NEXT:      mov r8, qword ptr [rdi+0x10]
// ASM-NEXT:      mov r9, qword ptr [rsi+0x10]
// ASM-NEXT:      bt rcx, 0
// ASM-NEXT:      sbb r8, r9
// ASM-NEXT:      setb al
// ASM-NEXT:      movzx eax, al
// ASM-NEXT:      mov qword ptr [rdx+0x10], r8
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x18]
// ASM-NEXT:      mov rdi, qword ptr [rsi+0x18]
// ASM-NEXT:      bt rax, 0
// ASM-NEXT:      sbb rcx, rdi
// ASM-NEXT:      setb sil
// ASM-NEXT:      movzx esi, sil
// ASM-NEXT:      mov qword ptr [rdx+0x18], rcx
// ASM-NEXT:      movzx rax, sil
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// RUSTC-ASM-NEXT:      mov rcx, rdx
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      mul rdi
// RUSTC-ASM-NEXT:      add rax, rcx
// RUSTC-ASM-NEXT:      adc rdx, 0
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rsi]
// RUSTC-ASM-NEXT:      add rcx, qword ptr [rdi]
// RUSTC-ASM-NEXT:      mov r8, qword ptr [rsi + 8]
// RUSTC-ASM-NEXT:      adc r8, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov r9, qword ptr [rsi + 16]
// RUSTC-ASM-NEXT:      adc r9, qword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov rsi, qword ptr [rsi + 24]
// RUSTC-ASM-NEXT:      adc rsi, qword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      mov qword ptr [rdx], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 8], r8
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 16], r9
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 24], rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rdi]
// RUSTC-ASM-NEXT:      sub rcx, qword ptr [rsi]
// RUSTC-ASM-NEXT:      mov r8, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      sbb r8, qword ptr [rsi + 8]
// RUSTC-ASM-NEXT:      mov r9, qword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      sbb r9, qword ptr [rsi + 16]
// RUSTC-ASM-NEXT:      mov rdi, qword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      sbb rdi, qword ptr [rsi + 24]
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      mov qword ptr [rdx], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 8], r8
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 16], r9
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 24], rdi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 800
// MCA-NEXT:      Total Cycles: 407
// MCA-NEXT:      Total uOps: 900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.21
// MCA-NEXT:      IPC: 1.97
// MCA-NEXT:      Block RThroughput: 1.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2900
// MCA-NEXT:      Total Cycles: 2104
// MCA-NEXT:      Total uOps: 2900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.38
// MCA-NEXT:      IPC: 1.38
// MCA-NEXT:      Block RThroughput: 5.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2900
// MCA-NEXT:      Total Cycles: 2104
// MCA-NEXT:      Total uOps: 2900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.38
// MCA-NEXT:      IPC: 1.38
// MCA-NEXT:      Block RThroughput: 5.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 500
// RUSTC-MCA-NEXT:      Total Cycles: 307
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.95
// RUSTC-MCA-NEXT:      IPC: 1.63
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1300
// RUSTC-MCA-NEXT:      Total Cycles: 1003
// RUSTC-MCA-NEXT:      Total uOps: 1700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.69
// RUSTC-MCA-NEXT:      IPC: 1.30
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1300
// RUSTC-MCA-NEXT:      Total Cycles: 1003
// RUSTC-MCA-NEXT:      Total uOps: 1700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.69
// RUSTC-MCA-NEXT:      IPC: 1.30
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-MCA
