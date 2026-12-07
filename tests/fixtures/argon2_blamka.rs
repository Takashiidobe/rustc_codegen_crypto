#[inline(always)]
fn rotr64(x: u64, k: u32) -> u64 {
    (x >> k) | (x << (64 - k))
}

#[inline(always)]
fn fblamka(x: u64, y: u64) -> u64 {
    let x32 = (x as u32) as u64;
    let y32 = (y as u32) as u64;
    x.wrapping_add(y).wrapping_add(2u64.wrapping_mul(x32.wrapping_mul(y32)))
}

// Argon2 GB mixing step (fBlaMka + rotates over 64-bit state words).
pub fn argon2_gb(mut a: u64, mut b: u64, mut c: u64, mut d: u64) -> u64 {
    a = fblamka(a, b);
    d = rotr64(d ^ a, 32);
    c = fblamka(c, d);
    b = rotr64(b ^ c, 24);
    a = fblamka(a, b);
    d = rotr64(d ^ a, 16);
    c = fblamka(c, d);
    b = rotr64(b ^ c, 63);
    a ^ b ^ c ^ d
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x1234_5678_9abc_def0, 0xfedc_ba98_7654_3210, 0xdead_beef_cafe_babe, 0x0102_0304_0506_0708),
        (0, 1, 2, 3),
        (u64::MAX, 0x0000_0000_ffff_ffff, 0x8000_0000_0000_0000, u64::MAX),
    ];
    for (a, b, c, d) in cases {
        println!("{a:#x} {b:#x} {c:#x} {d:#x} -> {:#x}", fixture::argon2_gb(a, b, c, d));
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567_89ab_cdef, u64::MAX, 2, 3];
    secret(&mut state);
    let [a, b, c, d] = state;
    observe(&mut fixture::argon2_gb(a, b, c, d));
}

// CT-LABEL: {{.*}}argon2_gb:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: {{rol|ror}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn argon2_gb(_1: u64, _2: u64, _3: u64, _4: u64) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      let mut _12: u64;
// MIR-NEXT:      let mut _13: u64;
// MIR-NEXT:      let mut _14: u64;
// MIR-NEXT:      let mut _15: u64;
// MIR-NEXT:      let mut _16: u64;
// MIR-NEXT:      let mut _17: u64;
// MIR-NEXT:      let mut _18: u64;
// MIR-NEXT:      scope 1 (inlined fblamka) {
// MIR-NEXT:          let _19: u64;
// MIR-NEXT:          let mut _20: u32;
// MIR-NEXT:          let mut _22: u32;
// MIR-NEXT:          let mut _23: u64;
// MIR-NEXT:          let mut _24: u64;
// MIR-NEXT:          let mut _25: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              let _21: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  scope 4 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 5 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 6 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 7 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 8 (inlined rotr64) {
// MIR-NEXT:          let mut _26: u64;
// MIR-NEXT:          let mut _27: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 9 (inlined fblamka) {
// MIR-NEXT:          let _28: u64;
// MIR-NEXT:          let mut _29: u32;
// MIR-NEXT:          let mut _31: u32;
// MIR-NEXT:          let mut _32: u64;
// MIR-NEXT:          let mut _33: u64;
// MIR-NEXT:          let mut _34: u64;
// MIR-NEXT:          scope 10 {
// MIR-NEXT:              let _30: u64;
// MIR-NEXT:              scope 11 {
// MIR-NEXT:                  scope 12 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 13 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 14 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 15 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 16 (inlined rotr64) {
// MIR-NEXT:          let mut _35: u64;
// MIR-NEXT:          let mut _36: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 17 (inlined fblamka) {
// MIR-NEXT:          let _37: u64;
// MIR-NEXT:          let mut _38: u32;
// MIR-NEXT:          let mut _40: u32;
// MIR-NEXT:          let mut _41: u64;
// MIR-NEXT:          let mut _42: u64;
// MIR-NEXT:          let mut _43: u64;
// MIR-NEXT:          scope 18 {
// MIR-NEXT:              let _39: u64;
// MIR-NEXT:              scope 19 {
// MIR-NEXT:                  scope 20 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 21 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 22 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 23 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 24 (inlined rotr64) {
// MIR-NEXT:          let mut _44: u64;
// MIR-NEXT:          let mut _45: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 25 (inlined fblamka) {
// MIR-NEXT:          let _46: u64;
// MIR-NEXT:          let mut _47: u32;
// MIR-NEXT:          let mut _49: u32;
// MIR-NEXT:          let mut _50: u64;
// MIR-NEXT:          let mut _51: u64;
// MIR-NEXT:          let mut _52: u64;
// MIR-NEXT:          scope 26 {
// MIR-NEXT:              let _48: u64;
// MIR-NEXT:              scope 27 {
// MIR-NEXT:                  scope 28 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 29 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 30 (inlined core::num::<impl u64>::wrapping_mul) {
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 31 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 32 (inlined rotr64) {
// MIR-NEXT:          let mut _53: u64;
// MIR-NEXT:          let mut _54: u64;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _2;
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _1 as u32 (IntToInt);
// MIR-NEXT:          _19 = move _20 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _5 as u32 (IntToInt);
// MIR-NEXT:          _21 = move _22 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = Add(copy _1, copy _5);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = Mul(copy _19, copy _21);
// MIR-NEXT:          _24 = Mul(copy _25, const 2_u64);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          _1 = Add(copy _23, copy _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _1;
// MIR-NEXT:          _6 = BitXor(move _4, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = Shr(copy _6, const 32_u32);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = Shl(copy _6, const 32_u32);
// MIR-NEXT:          _4 = BitOr(move _26, move _27);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _4;
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = copy _3 as u32 (IntToInt);
// MIR-NEXT:          _28 = move _29 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          _31 = copy _8 as u32 (IntToInt);
// MIR-NEXT:          _30 = move _31 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = Add(copy _3, copy _8);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = Mul(copy _28, copy _30);
// MIR-NEXT:          _33 = Mul(copy _34, const 2_u64);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          _3 = Add(copy _32, copy _33);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _3;
// MIR-NEXT:          _9 = BitXor(move _2, move _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          _35 = Shr(copy _9, const 24_u32);
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          _36 = Shl(copy _9, const 40_u32);
// MIR-NEXT:          _2 = BitOr(move _35, move _36);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = copy _2;
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          _38 = copy _1 as u32 (IntToInt);
// MIR-NEXT:          _37 = move _38 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          _40 = copy _11 as u32 (IntToInt);
// MIR-NEXT:          _39 = move _40 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          _41 = Add(copy _1, copy _11);
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          _43 = Mul(copy _37, copy _39);
// MIR-NEXT:          _42 = Mul(copy _43, const 2_u64);
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          _1 = Add(copy _41, copy _42);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _1;
// MIR-NEXT:          _12 = BitXor(move _4, move _13);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = Shr(copy _12, const 16_u32);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          _45 = Shl(copy _12, const 48_u32);
// MIR-NEXT:          _4 = BitOr(move _44, move _45);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _4;
// MIR-NEXT:          StorageLive(_46);
// MIR-NEXT:          StorageLive(_47);
// MIR-NEXT:          _47 = copy _3 as u32 (IntToInt);
// MIR-NEXT:          _46 = move _47 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_47);
// MIR-NEXT:          StorageLive(_48);
// MIR-NEXT:          StorageLive(_49);
// MIR-NEXT:          _49 = copy _14 as u32 (IntToInt);
// MIR-NEXT:          _48 = move _49 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_49);
// MIR-NEXT:          StorageLive(_50);
// MIR-NEXT:          _50 = Add(copy _3, copy _14);
// MIR-NEXT:          StorageLive(_51);
// MIR-NEXT:          StorageLive(_52);
// MIR-NEXT:          _52 = Mul(copy _46, copy _48);
// MIR-NEXT:          _51 = Mul(copy _52, const 2_u64);
// MIR-NEXT:          StorageDead(_52);
// MIR-NEXT:          _3 = Add(copy _50, copy _51);
// MIR-NEXT:          StorageDead(_51);
// MIR-NEXT:          StorageDead(_50);
// MIR-NEXT:          StorageDead(_48);
// MIR-NEXT:          StorageDead(_46);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _3;
// MIR-NEXT:          _15 = BitXor(move _2, move _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_53);
// MIR-NEXT:          _53 = Shr(copy _15, const 63_u32);
// MIR-NEXT:          StorageLive(_54);
// MIR-NEXT:          _54 = Shl(copy _15, const 1_u32);
// MIR-NEXT:          _2 = BitOr(move _53, move _54);
// MIR-NEXT:          StorageDead(_54);
// MIR-NEXT:          StorageDead(_53);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = BitXor(move _1, move _2);
// MIR-NEXT:          _17 = BitXor(move _18, move _3);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          _0 = BitXor(move _17, move _4);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// ASM-NEXT:      mov r10d, esi
// ASM-NEXT:      mov r9d, edi
// ASM-NEXT:      imul r9, r10
// ASM-NEXT:      lea rax, [rdi+rsi]
// ASM-NEXT:      mov r10d, edx
// ASM-NEXT:      shl r9, 1
// ASM-NEXT:      add r9, rax
// ASM-NEXT:      xor rcx, r9
// ASM-NEXT:      mov eax, r9d
// ASM-NEXT:      rol rcx, 0x20
// ASM-NEXT:      lea r8, [rdx+rcx]
// ASM-NEXT:      mov edi, ecx
// ASM-NEXT:      imul r10, rdi
// ASM-NEXT:      shl r10, 1
// ASM-NEXT:      add r10, r8
// ASM-NEXT:      xor rsi, r10
// ASM-NEXT:      mov r8d, r10d
// ASM-NEXT:      rol rsi, 0x28
// ASM-NEXT:      add r9, rsi
// ASM-NEXT:      mov edi, esi
// ASM-NEXT:      imul rax, rdi
// ASM-NEXT:      shl rax, 1
// ASM-NEXT:      add rax, r9
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      rol rcx, 0x30
// ASM-NEXT:      add r10, rcx
// ASM-NEXT:      mov edi, ecx
// ASM-NEXT:      imul r8, rdi
// ASM-NEXT:      shl r8, 1
// ASM-NEXT:      add r8, r10
// ASM-NEXT:      xor rsi, r8
// ASM-NEXT:      rol rsi, 1
// ASM-NEXT:      xor rax, rsi
// ASM-NEXT:      xor r8, rax
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      xor rax, r8
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// RUSTC-ASM-NEXT:      mov r8d, esi
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      add rax, rax
// RUSTC-ASM-NEXT:      imul rax, r8
// RUSTC-ASM-NEXT:      add rax, rsi
// RUSTC-ASM-NEXT:      add rax, rdi
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 32
// RUSTC-ASM-NEXT:      mov edi, ecx
// RUSTC-ASM-NEXT:      lea r8, [rcx + rdx]
// RUSTC-ASM-NEXT:      mov edx, edx
// RUSTC-ASM-NEXT:      add rdx, rdx
// RUSTC-ASM-NEXT:      imul rdx, rdi
// RUSTC-ASM-NEXT:      add rdx, r8
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      rol rsi, 40
// RUSTC-ASM-NEXT:      mov edi, esi
// RUSTC-ASM-NEXT:      lea r8, [rsi + rax]
// RUSTC-ASM-NEXT:      mov eax, eax
// RUSTC-ASM-NEXT:      add rax, rax
// RUSTC-ASM-NEXT:      imul rax, rdi
// RUSTC-ASM-NEXT:      add rax, r8
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 48
// RUSTC-ASM-NEXT:      mov edi, ecx
// RUSTC-ASM-NEXT:      lea r8, [rcx + rdx]
// RUSTC-ASM-NEXT:      mov edx, edx
// RUSTC-ASM-NEXT:      add rdx, rdx
// RUSTC-ASM-NEXT:      imul rdx, rdi
// RUSTC-ASM-NEXT:      add rdx, r8
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      rol rsi
// RUSTC-ASM-NEXT:      xor rax, rcx
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      xor rax, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 3600
// MCA-NEXT:      Total Cycles: 3307
// MCA-NEXT:      Total uOps: 3700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.12
// MCA-NEXT:      IPC: 1.09
// MCA-NEXT:      Block RThroughput: 6.2
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 3500
// RUSTC-MCA-NEXT:      Total Cycles: 3005
// RUSTC-MCA-NEXT:      Total uOps: 3600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.20
// RUSTC-MCA-NEXT:      IPC: 1.16
// RUSTC-MCA-NEXT:      Block RThroughput: 6.0
// FILECHECK-END RUSTC-MCA
