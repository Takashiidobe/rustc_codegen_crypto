#[inline(always)]
fn rotr32(x: u32, k: u32) -> u32 {
    (x >> k) | (x << (32 - k))
}

// BLAKE2s G mixing function over 32-bit state words (a, b, c, d) and message words (x, y).
pub fn blake2s_g(
    mut a: u32,
    mut b: u32,
    mut c: u32,
    mut d: u32,
    x: u32,
    y: u32,
) -> u64 {
    a = a.wrapping_add(b).wrapping_add(x);
    d = rotr32(d ^ a, 16);
    c = c.wrapping_add(d);
    b = rotr32(b ^ c, 12);
    a = a.wrapping_add(b).wrapping_add(y);
    d = rotr32(d ^ a, 8);
    c = c.wrapping_add(d);
    b = rotr32(b ^ c, 7);
    (((a ^ c) as u64) << 32) | ((b ^ d) as u64)
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a, 0x510e_527f, 0x9b05_688c),
        (0, 1, 2, 3, 4, 5),
        (u32::MAX, 1, u32::MAX >> 1, 0xdead_beef, 0xcafe_babe, 0x0123_4567),
    ];
    for (a, b, c, d, x, y) in cases {
        println!(
            "{a:#x} {b:#x} {c:#x} {d:#x} {x:#x} {y:#x} -> {:#x}",
            fixture::blake2s_g(a, b, c, d, x, y)
        );
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567, u32::MAX, 2, 3, 4, 5];
    secret(&mut state);
    let [a, b, c, d, x, y] = state;
    observe(&mut fixture::blake2s_g(a, b, c, d, x, y));
}

// CT-LABEL: {{.*}}blake2s_g:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: {{rol|ror}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn blake2s_g(_1: u32, _2: u32, _3: u32, _4: u32, _5: u32, _6: u32) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      debug x => _5;
// MIR-NEXT:      debug y => _6;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _7: u32;
// MIR-NEXT:      let mut _8: u32;
// MIR-NEXT:      let mut _9: u32;
// MIR-NEXT:      let mut _10: u32;
// MIR-NEXT:      let mut _11: u32;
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
// MIR-NEXT:      let mut _23: u64;
// MIR-NEXT:      let mut _24: u64;
// MIR-NEXT:      let mut _25: u32;
// MIR-NEXT:      let mut _26: u64;
// MIR-NEXT:      let mut _27: u32;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined rotr32) {
// MIR-NEXT:          let mut _28: u32;
// MIR-NEXT:          let mut _29: u32;
// MIR-NEXT:      }
// MIR-NEXT:      scope 4 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined rotr32) {
// MIR-NEXT:          let mut _30: u32;
// MIR-NEXT:          let mut _31: u32;
// MIR-NEXT:      }
// MIR-NEXT:      scope 6 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 7 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 8 (inlined rotr32) {
// MIR-NEXT:          let mut _32: u32;
// MIR-NEXT:          let mut _33: u32;
// MIR-NEXT:      }
// MIR-NEXT:      scope 9 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 10 (inlined rotr32) {
// MIR-NEXT:          let mut _34: u32;
// MIR-NEXT:          let mut _35: u32;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _2;
// MIR-NEXT:          _7 = Add(copy _1, copy _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _1 = Add(copy _5, copy _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _1;
// MIR-NEXT:          _9 = BitXor(move _4, move _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = Shr(copy _9, const 16_u32);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = Shl(copy _9, const 16_u32);
// MIR-NEXT:          _4 = BitOr(move _28, move _29);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = copy _4;
// MIR-NEXT:          _11 = Add(copy _3, copy _12);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          _3 = move _11;
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _3;
// MIR-NEXT:          _13 = BitXor(move _2, move _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = Shr(copy _13, const 12_u32);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          _31 = Shl(copy _13, const 20_u32);
// MIR-NEXT:          _2 = BitOr(move _30, move _31);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _2;
// MIR-NEXT:          _15 = Add(copy _1, copy _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          _1 = Add(copy _6, copy _15);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = copy _1;
// MIR-NEXT:          _17 = BitXor(move _4, move _18);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = Shr(copy _17, const 8_u32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          _33 = Shl(copy _17, const 24_u32);
// MIR-NEXT:          _4 = BitOr(move _32, move _33);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _4;
// MIR-NEXT:          _19 = Add(copy _3, copy _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          _3 = move _19;
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _3;
// MIR-NEXT:          _21 = BitXor(move _2, move _22);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          _34 = Shr(copy _21, const 7_u32);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          _35 = Shl(copy _21, const 25_u32);
// MIR-NEXT:          _2 = BitOr(move _34, move _35);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = BitXor(move _1, move _3);
// MIR-NEXT:          _24 = move _25 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          _23 = Shl(move _24, const 32_i32);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = BitXor(move _2, move _4);
// MIR-NEXT:          _26 = move _27 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          _0 = BitOr(move _23, move _26);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// ASM-NEXT:      add edi, esi
// ASM-NEXT:      add r8d, edi
// ASM-NEXT:      xor ecx, r8d
// ASM-NEXT:      rol ecx, 0x10
// ASM-NEXT:      add edx, ecx
// ASM-NEXT:      xor esi, edx
// ASM-NEXT:      rol esi, 0x14
// ASM-NEXT:      add r8d, esi
// ASM-NEXT:      add r9d, r8d
// ASM-NEXT:      xor ecx, r9d
// ASM-NEXT:      rol ecx, 0x18
// ASM-NEXT:      add edx, ecx
// ASM-NEXT:      xor esi, edx
// ASM-NEXT:      xor r9d, edx
// ASM-NEXT:      rol esi, 0x19
// ASM-NEXT:      xor esi, ecx
// ASM-NEXT:      shl r9, 0x20
// ASM-NEXT:      mov rax, r9
// ASM-NEXT:      or rax, rsi
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      add edi, r8d
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 16
// RUSTC-ASM-NEXT:      lea eax, [rdx + rcx]
// RUSTC-ASM-NEXT:      xor esi, eax
// RUSTC-ASM-NEXT:      rol esi, 20
// RUSTC-ASM-NEXT:      add edi, r9d
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 24
// RUSTC-ASM-NEXT:      add eax, ecx
// RUSTC-ASM-NEXT:      xor esi, eax
// RUSTC-ASM-NEXT:      rol esi, 25
// RUSTC-ASM-NEXT:      xor eax, edi
// RUSTC-ASM-NEXT:      shl rax, 32
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      or rax, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1900
// MCA-NEXT:      Total Cycles: 1504
// MCA-NEXT:      Total uOps: 1900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.26
// MCA-NEXT:      IPC: 1.26
// MCA-NEXT:      Block RThroughput: 3.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1800
// RUSTC-MCA-NEXT:      Total Cycles: 1404
// RUSTC-MCA-NEXT:      Total uOps: 1800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.28
// RUSTC-MCA-NEXT:      IPC: 1.28
// RUSTC-MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END RUSTC-MCA
