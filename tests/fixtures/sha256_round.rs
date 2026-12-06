#[inline(always)]
fn rotr32(x: u32, k: u32) -> u32 {
    (x >> k) | (x << (32 - k))
}

// SHA-256 compression round step (Ch, Maj, Sigma0, Sigma1) over 32-bit state words.
pub fn sha256_step(a: u32, b: u32, c: u32, e: u32, f: u32, g: u32) -> u64 {
    let s1 = rotr32(e, 6) ^ rotr32(e, 11) ^ rotr32(e, 25);
    let ch = (e & f) ^ ((!e) & g);
    let s0 = rotr32(a, 2) ^ rotr32(a, 13) ^ rotr32(a, 22);
    let maj = (a & b) ^ (a & c) ^ (b & c);
    let temp1 = s1.wrapping_add(ch).wrapping_add(0x428a_2f98);
    let temp2 = s0.wrapping_add(maj);
    let new_a = temp1.wrapping_add(temp2);
    let new_e = temp1.wrapping_add(a);
    ((new_a as u64) << 32) | (new_e as u64)
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0x510e_527f, 0x9b05_688c, 0x1f83_d9ab),
        (0, 0, 0, 0, 0, 0),
        (u32::MAX, 1, 0xdead_beef, 0xcafe_babe, 0x8000_0000, 0x7fff_ffff),
    ];
    for (a, b, c, e, f, g) in cases {
        println!(
            "{a:#x} {b:#x} {c:#x} {e:#x} {f:#x} {g:#x} -> {:#x}",
            fixture::sha256_step(a, b, c, e, f, g)
        );
    }
}

// CT-LABEL: {{.*}}sha256_step:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: {{rol|ror}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn sha256_step(_1: u32, _2: u32, _3: u32, _4: u32, _5: u32, _6: u32) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug e => _4;
// MIR-NEXT:      debug f => _5;
// MIR-NEXT:      debug g => _6;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _7: u32;
// MIR-NEXT:      let mut _8: u32;
// MIR-NEXT:      let mut _9: u32;
// MIR-NEXT:      let mut _10: u32;
// MIR-NEXT:      let mut _11: u32;
// MIR-NEXT:      let mut _13: u32;
// MIR-NEXT:      let mut _14: u32;
// MIR-NEXT:      let mut _15: u32;
// MIR-NEXT:      let mut _17: u32;
// MIR-NEXT:      let mut _18: u32;
// MIR-NEXT:      let mut _19: u32;
// MIR-NEXT:      let mut _20: u32;
// MIR-NEXT:      let mut _22: u32;
// MIR-NEXT:      let mut _23: u32;
// MIR-NEXT:      let mut _24: u32;
// MIR-NEXT:      let mut _25: u32;
// MIR-NEXT:      let mut _27: u32;
// MIR-NEXT:      let mut _31: u64;
// MIR-NEXT:      let mut _32: u64;
// MIR-NEXT:      let mut _33: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug s1 => _7;
// MIR-NEXT:          let _12: u32;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug ch => _12;
// MIR-NEXT:              let _16: u32;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug s0 => _16;
// MIR-NEXT:                  let _21: u32;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug maj => _21;
// MIR-NEXT:                      let _26: u32;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug temp1 => _26;
// MIR-NEXT:                          let _28: u32;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug temp2 => _28;
// MIR-NEXT:                              let _29: u32;
// MIR-NEXT:                              scope 7 {
// MIR-NEXT:                                  debug new_a => _29;
// MIR-NEXT:                                  let _30: u32;
// MIR-NEXT:                                  scope 8 {
// MIR-NEXT:                                      debug new_e => _30;
// MIR-NEXT:                                  }
// MIR-NEXT:                                  scope 19 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                                  }
// MIR-NEXT:                              }
// MIR-NEXT:                              scope 18 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                              }
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 17 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 15 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 16 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 12 (inlined rotr32) {
// MIR-NEXT:                  let mut _40: u32;
// MIR-NEXT:                  let mut _41: u32;
// MIR-NEXT:              }
// MIR-NEXT:              scope 13 (inlined rotr32) {
// MIR-NEXT:                  let mut _42: u32;
// MIR-NEXT:                  let mut _43: u32;
// MIR-NEXT:              }
// MIR-NEXT:              scope 14 (inlined rotr32) {
// MIR-NEXT:                  let mut _44: u32;
// MIR-NEXT:                  let mut _45: u32;
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 9 (inlined rotr32) {
// MIR-NEXT:          let mut _34: u32;
// MIR-NEXT:          let mut _35: u32;
// MIR-NEXT:      }
// MIR-NEXT:      scope 10 (inlined rotr32) {
// MIR-NEXT:          let mut _36: u32;
// MIR-NEXT:          let mut _37: u32;
// MIR-NEXT:      }
// MIR-NEXT:      scope 11 (inlined rotr32) {
// MIR-NEXT:          let mut _38: u32;
// MIR-NEXT:          let mut _39: u32;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = Shr(copy _4, const 6_u32);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          _35 = Shl(copy _4, const 26_u32);
// MIR-NEXT:          _9 = BitOr(move _34, move _35);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = Shr(copy _4, const 11_u32);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          _37 = Shl(copy _4, const 21_u32);
// MIR-NEXT:          _10 = BitOr(move _36, move _37);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          _8 = BitXor(move _9, move _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = Shr(copy _4, const 25_u32);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          _39 = Shl(copy _4, const 7_u32);
// MIR-NEXT:          _11 = BitOr(move _38, move _39);
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          _7 = BitXor(move _8, move _11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = BitAnd(copy _4, copy _5);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = Not(copy _4);
// MIR-NEXT:          _14 = BitAnd(copy _6, move _15);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          _12 = BitXor(move _13, move _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          _40 = Shr(copy _1, const 2_u32);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          _41 = Shl(copy _1, const 30_u32);
// MIR-NEXT:          _18 = BitOr(move _40, move _41);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = Shr(copy _1, const 13_u32);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          _43 = Shl(copy _1, const 19_u32);
// MIR-NEXT:          _19 = BitOr(move _42, move _43);
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          _17 = BitXor(move _18, move _19);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = Shr(copy _1, const 22_u32);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          _45 = Shl(copy _1, const 10_u32);
// MIR-NEXT:          _20 = BitOr(move _44, move _45);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          _16 = BitXor(move _17, move _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = BitAnd(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = BitAnd(copy _1, copy _3);
// MIR-NEXT:          _22 = BitXor(move _23, move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = BitAnd(copy _2, copy _3);
// MIR-NEXT:          _21 = BitXor(move _22, move _25);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = Add(copy _7, copy _12);
// MIR-NEXT:          _26 = Add(copy _27, const 1116352408_u32);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = Add(copy _16, copy _21);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = Add(copy _26, copy _28);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = Add(copy _1, copy _26);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy _29 as u64 (IntToInt);
// MIR-NEXT:          _31 = Shl(move _32, const 32_i32);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          _33 = copy _30 as u64 (IntToInt);
// MIR-NEXT:          _0 = BitOr(move _31, move _33);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// ASM-NEXT:      push rbp
// ASM-NEXT:      mov rbp, rsp
// ASM-NEXT:      push rbx
// ASM-NEXT:      push r12
// ASM-NEXT:      push r13
// ASM-NEXT:      push r14
// ASM-NEXT:      push r15
// ASM-NEXT:      mov r14, r8
// ASM-NEXT:      mov r10, rcx
// ASM-NEXT:      not r10d
// ASM-NEXT:      mov rbx, rcx
// ASM-NEXT:      rol ebx, 0x15
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      rol eax, 0x1a
// ASM-NEXT:      mov r13, rdi
// ASM-NEXT:      and r13d, edx
// ASM-NEXT:      mov r15, rdx
// ASM-NEXT:      mov rdx, rdi
// ASM-NEXT:      and edx, esi
// ASM-NEXT:      mov r12, rdi
// ASM-NEXT:      rol r12d, 0x13
// ASM-NEXT:      mov r8, rdi
// ASM-NEXT:      rol r8d, 0x1e
// ASM-NEXT:      and r9d, r10d
// ASM-NEXT:      mov r10, rcx
// ASM-NEXT:      and r10d, r14d
// ASM-NEXT:      rol ecx, 7
// ASM-NEXT:      xor eax, ebx
// ASM-NEXT:      mov rbx, r15
// ASM-NEXT:      and esi, ebx
// ASM-NEXT:      xor edx, r13d
// ASM-NEXT:      mov rbx, rdi
// ASM-NEXT:      rol ebx, 0xa
// ASM-NEXT:      xor r8d, r12d
// ASM-NEXT:      xor r10d, r9d
// ASM-NEXT:      xor eax, ecx
// ASM-NEXT:      xor edx, esi
// ASM-NEXT:      xor r8d, ebx
// ASM-NEXT:      lea eax, [rax+r10]
// ASM-NEXT:      lea ecx, [r8+rdx]
// ASM-NEXT:      add eax, 0x428a2f98
// ASM-NEXT:      lea ecx, [rax+rcx]
// ASM-NEXT:      shl rcx, 0x20
// ASM-NEXT:      lea eax, [rdi+rax]
// ASM-NEXT:      or rax, rcx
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
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      mov eax, ecx
// RUSTC-ASM-NEXT:      mov r10d, ecx
// RUSTC-ASM-NEXT:      mov r11d, ecx
// RUSTC-ASM-NEXT:      rol r11d, 26
// RUSTC-ASM-NEXT:      xor r8d, r9d
// RUSTC-ASM-NEXT:      and r8d, ecx
// RUSTC-ASM-NEXT:      rol eax, 21
// RUSTC-ASM-NEXT:      xor eax, r11d
// RUSTC-ASM-NEXT:      rol r10d, 7
// RUSTC-ASM-NEXT:      xor r10d, eax
// RUSTC-ASM-NEXT:      mov ecx, edi
// RUSTC-ASM-NEXT:      mov r11d, edi
// RUSTC-ASM-NEXT:      mov ebx, edx
// RUSTC-ASM-NEXT:      xor ebx, esi
// RUSTC-ASM-NEXT:      and ebx, edi
// RUSTC-ASM-NEXT:      xor r8d, r9d
// RUSTC-ASM-NEXT:      lea eax, [r8 + r10]
// RUSTC-ASM-NEXT:      add eax, edi
// RUSTC-ASM-NEXT:      add eax, 1116352408
// RUSTC-ASM-NEXT:      rol edi, 30
// RUSTC-ASM-NEXT:      rol ecx, 19
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol r11d, 10
// RUSTC-ASM-NEXT:      xor r11d, ecx
// RUSTC-ASM-NEXT:      and edx, esi
// RUSTC-ASM-NEXT:      xor ebx, edx
// RUSTC-ASM-NEXT:      add ebx, r11d
// RUSTC-ASM-NEXT:      lea ecx, [r8 + r10]
// RUSTC-ASM-NEXT:      add ecx, 1116352408
// RUSTC-ASM-NEXT:      add ecx, ebx
// RUSTC-ASM-NEXT:      shl rcx, 32
// RUSTC-ASM-NEXT:      or rax, rcx
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 5200
// MCA-NEXT:      Total Cycles: 1311
// MCA-NEXT:      Total uOps: 7000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 5.34
// MCA-NEXT:      IPC: 3.97
// MCA-NEXT:      Block RThroughput: 11.7
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 3400
// RUSTC-MCA-NEXT:      Total Cycles: 857
// RUSTC-MCA-NEXT:      Total uOps: 3700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 4.32
// RUSTC-MCA-NEXT:      IPC: 3.97
// RUSTC-MCA-NEXT:      Block RThroughput: 6.3
// FILECHECK-END RUSTC-MCA
