// Full Ascon (NIST SP 800-232) permutation round mutating `&mut [u64; 5]` in place.
pub fn ascon_round(s: &mut [u64; 5], rc: u64) {
    // Constant addition
    s[2] ^= rc;

    // Substitution layer (5-bit bitsliced S-box)
    s[0] ^= s[4];
    s[4] ^= s[3];
    s[2] ^= s[1];
    let t0 = !s[0] & s[1];
    let t1 = !s[1] & s[2];
    let t2 = !s[2] & s[3];
    let t3 = !s[3] & s[4];
    let t4 = !s[4] & s[0];
    s[0] ^= t1;
    s[1] ^= t2;
    s[2] ^= t3;
    s[3] ^= t4;
    s[4] ^= t0;
    s[1] ^= s[0];
    s[0] ^= s[4];
    s[3] ^= s[2];
    s[2] = !s[2];

    // Linear diffusion layer
    s[0] ^= s[0].rotate_right(19) ^ s[0].rotate_right(28);
    s[1] ^= s[1].rotate_right(61) ^ s[1].rotate_right(39);
    s[2] ^= s[2].rotate_right(1) ^ s[2].rotate_right(6);
    s[3] ^= s[3].rotate_right(10) ^ s[3].rotate_right(17);
    s[4] ^= s[4].rotate_right(7) ^ s[4].rotate_right(41);
}

#[cfg(ct_driver)]
fn main() {
    let mut states = [
        [0x8040_0c06_0000_0000, 0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210, 0xdead_beef, 0xcafe_babe],
        [0, 0, 0, 0, 0],
        [u64::MAX, 1, 2, 3, 4],
    ];
    for s in &mut states {
        fixture::ascon_round(s, 0xf0);
        println!("{:#x} {:#x} {:#x} {:#x} {:#x}", s[0], s[1], s[2], s[3], s[4]);
    }
}

// CT-LABEL: {{.*}}ascon_round:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ror
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ascon_round(_1: &mut [u64; 5], _2: u64) -> () {
// MIR-NEXT:      debug s => _1;
// MIR-NEXT:      debug rc => _2;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _3: u64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      let mut _12: u64;
// MIR-NEXT:      let mut _13: u64;
// MIR-NEXT:      let mut _15: u64;
// MIR-NEXT:      let mut _16: u64;
// MIR-NEXT:      let mut _17: u64;
// MIR-NEXT:      let mut _19: u64;
// MIR-NEXT:      let mut _20: u64;
// MIR-NEXT:      let mut _21: u64;
// MIR-NEXT:      let mut _23: u64;
// MIR-NEXT:      let mut _24: u64;
// MIR-NEXT:      let mut _25: u64;
// MIR-NEXT:      let mut _26: u64;
// MIR-NEXT:      let mut _27: u64;
// MIR-NEXT:      let mut _28: u64;
// MIR-NEXT:      let mut _29: u64;
// MIR-NEXT:      let mut _30: u64;
// MIR-NEXT:      let mut _31: u64;
// MIR-NEXT:      let mut _32: u64;
// MIR-NEXT:      let mut _33: u64;
// MIR-NEXT:      let mut _34: u64;
// MIR-NEXT:      let mut _35: u64;
// MIR-NEXT:      let mut _36: u64;
// MIR-NEXT:      let mut _37: u64;
// MIR-NEXT:      let mut _38: u64;
// MIR-NEXT:      let mut _39: u64;
// MIR-NEXT:      let mut _40: u64;
// MIR-NEXT:      let mut _41: u64;
// MIR-NEXT:      let mut _42: u64;
// MIR-NEXT:      let mut _43: u64;
// MIR-NEXT:      let mut _44: u64;
// MIR-NEXT:      let mut _45: u64;
// MIR-NEXT:      let mut _46: u64;
// MIR-NEXT:      let mut _47: u64;
// MIR-NEXT:      let mut _48: u64;
// MIR-NEXT:      let mut _49: u64;
// MIR-NEXT:      let mut _50: u64;
// MIR-NEXT:      let mut _51: u64;
// MIR-NEXT:      let mut _52: u64;
// MIR-NEXT:      let mut _53: u64;
// MIR-NEXT:      let mut _54: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug t0 => _6;
// MIR-NEXT:          let _10: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug t1 => _10;
// MIR-NEXT:              let _14: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug t2 => _14;
// MIR-NEXT:                  let _18: u64;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug t3 => _18;
// MIR-NEXT:                      let _22: u64;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug t4 => _22;
// MIR-NEXT:                          scope 6 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 7 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 8 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 9 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 10 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 11 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 12 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 13 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 14 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 15 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          (*_1)[2 of 3] = BitXor(copy (*_1)[2 of 3], copy _2);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy (*_1)[4 of 5];
// MIR-NEXT:          (*_1)[0 of 1] = BitXor(copy (*_1)[0 of 1], move _3);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy (*_1)[3 of 4];
// MIR-NEXT:          (*_1)[4 of 5] = BitXor(copy (*_1)[4 of 5], move _4);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy (*_1)[1 of 2];
// MIR-NEXT:          (*_1)[2 of 3] = BitXor(copy (*_1)[2 of 3], move _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy (*_1)[0 of 1];
// MIR-NEXT:          _7 = Not(move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy (*_1)[1 of 2];
// MIR-NEXT:          _6 = BitAnd(move _7, move _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = copy (*_1)[1 of 2];
// MIR-NEXT:          _11 = Not(move _12);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy (*_1)[2 of 3];
// MIR-NEXT:          _10 = BitAnd(move _11, move _13);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy (*_1)[2 of 3];
// MIR-NEXT:          _15 = Not(move _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = copy (*_1)[3 of 4];
// MIR-NEXT:          _14 = BitAnd(move _15, move _17);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy (*_1)[3 of 4];
// MIR-NEXT:          _19 = Not(move _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          _21 = copy (*_1)[4 of 5];
// MIR-NEXT:          _18 = BitAnd(move _19, move _21);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy (*_1)[4 of 5];
// MIR-NEXT:          _23 = Not(move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = copy (*_1)[0 of 1];
// MIR-NEXT:          _22 = BitAnd(move _23, move _25);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          (*_1)[0 of 1] = BitXor(copy (*_1)[0 of 1], copy _10);
// MIR-NEXT:          (*_1)[1 of 2] = BitXor(copy (*_1)[1 of 2], copy _14);
// MIR-NEXT:          (*_1)[2 of 3] = BitXor(copy (*_1)[2 of 3], copy _18);
// MIR-NEXT:          (*_1)[3 of 4] = BitXor(copy (*_1)[3 of 4], copy _22);
// MIR-NEXT:          (*_1)[4 of 5] = BitXor(copy (*_1)[4 of 5], copy _6);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = copy (*_1)[0 of 1];
// MIR-NEXT:          (*_1)[1 of 2] = BitXor(copy (*_1)[1 of 2], move _26);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = copy (*_1)[4 of 5];
// MIR-NEXT:          (*_1)[0 of 1] = BitXor(copy (*_1)[0 of 1], move _27);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy (*_1)[2 of 3];
// MIR-NEXT:          (*_1)[3 of 4] = BitXor(copy (*_1)[3 of 4], move _28);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = copy (*_1)[2 of 3];
// MIR-NEXT:          (*_1)[2 of 3] = Not(move _29);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy (*_1)[0 of 1];
// MIR-NEXT:          _31 = std::intrinsics::rotate_right::<u64>(move _32, const 19_u32) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = copy (*_1)[0 of 1];
// MIR-NEXT:          _33 = std::intrinsics::rotate_right::<u64>(move _34, const 28_u32) -> [return: bb2, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          _30 = BitXor(move _31, move _33);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          (*_1)[0 of 1] = BitXor(copy (*_1)[0 of 1], move _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          _37 = copy (*_1)[1 of 2];
// MIR-NEXT:          _36 = std::intrinsics::rotate_right::<u64>(move _37, const 61_u32) -> [return: bb3, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          _39 = copy (*_1)[1 of 2];
// MIR-NEXT:          _38 = std::intrinsics::rotate_right::<u64>(move _39, const 39_u32) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          _35 = BitXor(move _36, move _38);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          (*_1)[1 of 2] = BitXor(copy (*_1)[1 of 2], move _35);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = copy (*_1)[2 of 3];
// MIR-NEXT:          _41 = std::intrinsics::rotate_right::<u64>(move _42, const 1_u32) -> [return: bb5, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = copy (*_1)[2 of 3];
// MIR-NEXT:          _43 = std::intrinsics::rotate_right::<u64>(move _44, const 6_u32) -> [return: bb6, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          _40 = BitXor(move _41, move _43);
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          (*_1)[2 of 3] = BitXor(copy (*_1)[2 of 3], move _40);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          _47 = copy (*_1)[3 of 4];
// MIR-NEXT:          _46 = std::intrinsics::rotate_right::<u64>(move _47, const 10_u32) -> [return: bb7, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          _49 = copy (*_1)[3 of 4];
// MIR-NEXT:          _48 = std::intrinsics::rotate_right::<u64>(move _49, const 17_u32) -> [return: bb8, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          _45 = BitXor(move _46, move _48);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          (*_1)[3 of 4] = BitXor(copy (*_1)[3 of 4], move _45);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          _52 = copy (*_1)[4 of 5];
// MIR-NEXT:          _51 = std::intrinsics::rotate_right::<u64>(move _52, const 7_u32) -> [return: bb9, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          _54 = copy (*_1)[4 of 5];
// MIR-NEXT:          _53 = std::intrinsics::rotate_right::<u64>(move _54, const 41_u32) -> [return: bb10, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb10: {
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          _50 = BitXor(move _51, move _53);
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          (*_1)[4 of 5] = BitXor(copy (*_1)[4 of 5], move _50);
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// ASM-NEXT:      mov r8, qword ptr [rdi+0x10]
// ASM-NEXT:      xor rsi, r8
// ASM-NEXT:      mov qword ptr [rdi+0x10], rsi
// ASM-NEXT:      mov rax, qword ptr [rdi]
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x20]
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      mov qword ptr [rdi], rcx
// ASM-NEXT:      mov rax, qword ptr [rdi+0x20]
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x18]
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      mov qword ptr [rdi+0x20], rcx
// ASM-NEXT:      mov rax, qword ptr [rdi+0x10]
// ASM-NEXT:      mov rcx, qword ptr [rdi+8]
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      mov qword ptr [rdi+0x10], rcx
// ASM-NEXT:      mov rax, qword ptr [rdi+8]
// ASM-NEXT:      mov r8, qword ptr [rdi+0x10]
// ASM-NEXT:      mov rcx, qword ptr [rdi]
// ASM-NEXT:      mov rdx, qword ptr [rdi+0x20]
// ASM-NEXT:      mov rsi, qword ptr [rdi+0x18]
// ASM-NEXT:      mov r10, rax
// ASM-NEXT:      not r10
// ASM-NEXT:      mov r9, r8
// ASM-NEXT:      and r9, r10
// ASM-NEXT:      mov r10, rcx
// ASM-NEXT:      xor r10, r9
// ASM-NEXT:      mov qword ptr [rdi], r10
// ASM-NEXT:      mov r9, qword ptr [rdi+8]
// ASM-NEXT:      not r8
// ASM-NEXT:      mov r10, rsi
// ASM-NEXT:      and r10, r8
// ASM-NEXT:      xor r9, r10
// ASM-NEXT:      mov qword ptr [rdi+8], r9
// ASM-NEXT:      mov r8, qword ptr [rdi+0x10]
// ASM-NEXT:      not rsi
// ASM-NEXT:      mov r9, rdx
// ASM-NEXT:      and r9, rsi
// ASM-NEXT:      xor r8, r9
// ASM-NEXT:      mov qword ptr [rdi+0x10], r8
// ASM-NEXT:      mov r10, qword ptr [rdi+0x18]
// ASM-NEXT:      not rdx
// ASM-NEXT:      mov rsi, rcx
// ASM-NEXT:      and rsi, rdx
// ASM-NEXT:      xor r10, rsi
// ASM-NEXT:      mov qword ptr [rdi+0x18], r10
// ASM-NEXT:      mov rdx, qword ptr [rdi+0x20]
// ASM-NEXT:      not rcx
// ASM-NEXT:      and rax, rcx
// ASM-NEXT:      xor rdx, rax
// ASM-NEXT:      mov qword ptr [rdi+0x20], rdx
// ASM-NEXT:      mov rax, qword ptr [rdi+8]
// ASM-NEXT:      mov rcx, qword ptr [rdi]
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      mov qword ptr [rdi+8], rcx
// ASM-NEXT:      mov rax, qword ptr [rdi]
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x20]
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      mov qword ptr [rdi], rcx
// ASM-NEXT:      mov rax, qword ptr [rdi+0x18]
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x10]
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      mov qword ptr [rdi+0x18], rcx
// ASM-NEXT:      mov rax, qword ptr [rdi+0x10]
// ASM-NEXT:      not rax
// ASM-NEXT:      mov qword ptr [rdi+0x10], rax
// ASM-NEXT:      mov rax, qword ptr [rdi]
// ASM-NEXT:      mov rdx, rax
// ASM-NEXT:      ror rdx, 0x1c
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      ror rcx, 0x13
// ASM-NEXT:      xor rcx, rdx
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      mov qword ptr [rdi], rax
// ASM-NEXT:      mov rax, qword ptr [rdi+8]
// ASM-NEXT:      mov rdx, rax
// ASM-NEXT:      ror rdx, 0x27
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      ror rcx, 0x3d
// ASM-NEXT:      xor rcx, rdx
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      mov qword ptr [rdi+8], rax
// ASM-NEXT:      mov rax, qword ptr [rdi+0x10]
// ASM-NEXT:      mov r10, rax
// ASM-NEXT:      ror r10, 6
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      ror rcx, 1
// ASM-NEXT:      xor rcx, r10
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      mov qword ptr [rdi+0x10], rax
// ASM-NEXT:      mov rax, qword ptr [rdi+0x18]
// ASM-NEXT:      mov rdx, rax
// ASM-NEXT:      ror rdx, 0x11
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      ror rcx, 0xa
// ASM-NEXT:      xor rcx, rdx
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      mov qword ptr [rdi+0x18], rax
// ASM-NEXT:      mov rax, qword ptr [rdi+0x20]
// ASM-NEXT:      mov rdx, rax
// ASM-NEXT:      ror rdx, 0x29
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      ror rcx, 7
// ASM-NEXT:      xor rcx, rdx
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      mov qword ptr [rdi+0x20], rax
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      xor rsi, qword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov r11, qword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      mov r9, qword ptr [rdi]
// RUSTC-ASM-NEXT:      xor r9, r11
// RUSTC-ASM-NEXT:      mov rdx, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov r10, qword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      mov rcx, r10
// RUSTC-ASM-NEXT:      xor rcx, r11
// RUSTC-ASM-NEXT:      mov rbx, rdx
// RUSTC-ASM-NEXT:      xor rbx, rsi
// RUSTC-ASM-NEXT:      mov rax, r9
// RUSTC-ASM-NEXT:      not rax
// RUSTC-ASM-NEXT:      and rax, rdx
// RUSTC-ASM-NEXT:      mov r8, rdx
// RUSTC-ASM-NEXT:      not r8
// RUSTC-ASM-NEXT:      and r8, rsi
// RUSTC-ASM-NEXT:      mov rsi, r10
// RUSTC-ASM-NEXT:      not rsi
// RUSTC-ASM-NEXT:      and rsi, r11
// RUSTC-ASM-NEXT:      xor rsi, rbx
// RUSTC-ASM-NEXT:      not rbx
// RUSTC-ASM-NEXT:      and rbx, r10
// RUSTC-ASM-NEXT:      xor rax, rcx
// RUSTC-ASM-NEXT:      not rcx
// RUSTC-ASM-NEXT:      and rcx, r9
// RUSTC-ASM-NEXT:      xor r8, r9
// RUSTC-ASM-NEXT:      xor rcx, r10
// RUSTC-ASM-NEXT:      xor rdx, r8
// RUSTC-ASM-NEXT:      xor rdx, rbx
// RUSTC-ASM-NEXT:      xor r8, rax
// RUSTC-ASM-NEXT:      mov r9, r8
// RUSTC-ASM-NEXT:      rol r9, 45
// RUSTC-ASM-NEXT:      xor rcx, rsi
// RUSTC-ASM-NEXT:      mov r10, r8
// RUSTC-ASM-NEXT:      rol r10, 36
// RUSTC-ASM-NEXT:      not rsi
// RUSTC-ASM-NEXT:      xor r10, r9
// RUSTC-ASM-NEXT:      xor r10, r8
// RUSTC-ASM-NEXT:      mov qword ptr [rdi], r10
// RUSTC-ASM-NEXT:      mov r8, rdx
// RUSTC-ASM-NEXT:      rol r8, 3
// RUSTC-ASM-NEXT:      mov r9, rdx
// RUSTC-ASM-NEXT:      rol r9, 25
// RUSTC-ASM-NEXT:      xor r9, r8
// RUSTC-ASM-NEXT:      xor r9, rdx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 8], r9
// RUSTC-ASM-NEXT:      mov rdx, rsi
// RUSTC-ASM-NEXT:      ror rdx
// RUSTC-ASM-NEXT:      mov r8, rsi
// RUSTC-ASM-NEXT:      rol r8, 58
// RUSTC-ASM-NEXT:      xor r8, rdx
// RUSTC-ASM-NEXT:      xor r8, rsi
// RUSTC-ASM-NEXT:      mov rdx, rcx
// RUSTC-ASM-NEXT:      rol rdx, 54
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 16], r8
// RUSTC-ASM-NEXT:      mov rsi, rcx
// RUSTC-ASM-NEXT:      rol rsi, 47
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      mov rdx, rax
// RUSTC-ASM-NEXT:      rol rdx, 57
// RUSTC-ASM-NEXT:      xor rsi, rcx
// RUSTC-ASM-NEXT:      mov rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 23
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 24], rsi
// RUSTC-ASM-NEXT:      xor rcx, rdx
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 32], rcx
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 10500
// MCA-NEXT:      Total Cycles: 1813
// MCA-NEXT:      Total uOps: 10600
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 5.85
// MCA-NEXT:      IPC: 5.79
// MCA-NEXT:      Block RThroughput: 18.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 6900
// RUSTC-MCA-NEXT:      Total Cycles: 1807
// RUSTC-MCA-NEXT:      Total uOps: 7400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 4.10
// RUSTC-MCA-NEXT:      IPC: 3.82
// RUSTC-MCA-NEXT:      Block RThroughput: 12.5
// FILECHECK-END RUSTC-MCA
