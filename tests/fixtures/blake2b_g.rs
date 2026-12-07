#[inline(always)]
fn rotr64(x: u64, k: u32) -> u64 {
    (x >> k) | (x << (64 - k))
}

// BLAKE2b G mixing function over 64-bit state words (a, b, c, d) and message words (x, y).
pub fn blake2b_g(
    mut a: u64,
    mut b: u64,
    mut c: u64,
    mut d: u64,
    x: u64,
    y: u64,
) -> u64 {
    a = a.wrapping_add(b).wrapping_add(x);
    d = rotr64(d ^ a, 32);
    c = c.wrapping_add(d);
    b = rotr64(b ^ c, 24);
    a = a.wrapping_add(b).wrapping_add(y);
    d = rotr64(d ^ a, 16);
    c = c.wrapping_add(d);
    b = rotr64(b ^ c, 63);
    a ^ b ^ c ^ d
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (
            0x6a09_e667_f3bc_c908,
            0xbb67_ae85_84ca_a73b,
            0x3c6e_f372_fe94_f82b,
            0xa54f_f53a_5f1d_36f1,
            0x510e_527f_ade6_82d1,
            0x9b05_688c_2b3e_6c1f,
        ),
        (0, 1, 2, 3, 4, 5),
        (u64::MAX, 1, u64::MAX >> 1, 0xdead_beef, 0xcafe_babe, 0x0123_4567_89ab_cdef),
    ];
    for (a, b, c, d, x, y) in cases {
        println!(
            "{a:#x} {b:#x} {c:#x} {d:#x} {x:#x} {y:#x} -> {:#x}",
            fixture::blake2b_g(a, b, c, d, x, y)
        );
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567_89ab_cdef, u64::MAX, 2, 3, 4, 5];
    secret(&mut state);
    let [a, b, c, d, x, y] = state;
    observe(&mut fixture::blake2b_g(a, b, c, d, x, y));
}

// CT-LABEL: {{.*}}blake2b_g:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: {{rol|ror}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn blake2b_g(_1: u64, _2: u64, _3: u64, _4: u64, _5: u64, _6: u64) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      debug x => _5;
// MIR-NEXT:      debug y => _6;
// MIR-NEXT:      let mut _0: u64;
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
// MIR-NEXT:      let mut _19: u64;
// MIR-NEXT:      let mut _20: u64;
// MIR-NEXT:      let mut _21: u64;
// MIR-NEXT:      let mut _22: u64;
// MIR-NEXT:      let mut _23: u64;
// MIR-NEXT:      let mut _24: u64;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined rotr64) {
// MIR-NEXT:          let mut _25: u64;
// MIR-NEXT:          let mut _26: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 4 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined rotr64) {
// MIR-NEXT:          let mut _27: u64;
// MIR-NEXT:          let mut _28: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 6 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 7 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 8 (inlined rotr64) {
// MIR-NEXT:          let mut _29: u64;
// MIR-NEXT:          let mut _30: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 9 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 10 (inlined rotr64) {
// MIR-NEXT:          let mut _31: u64;
// MIR-NEXT:          let mut _32: u64;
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
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = Shr(copy _9, const 32_u32);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = Shl(copy _9, const 32_u32);
// MIR-NEXT:          _4 = BitOr(move _25, move _26);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_25);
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
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = Shr(copy _13, const 24_u32);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = Shl(copy _13, const 40_u32);
// MIR-NEXT:          _2 = BitOr(move _27, move _28);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_27);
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
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = Shr(copy _17, const 16_u32);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = Shl(copy _17, const 48_u32);
// MIR-NEXT:          _4 = BitOr(move _29, move _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_29);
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
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          _31 = Shr(copy _21, const 63_u32);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = Shl(copy _21, const 1_u32);
// MIR-NEXT:          _2 = BitOr(move _31, move _32);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = BitXor(move _1, move _2);
// MIR-NEXT:          _23 = BitXor(move _24, move _3);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          _0 = BitXor(move _23, move _4);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// ASM-NEXT:      add rdi, rsi
// ASM-NEXT:      add r8, rdi
// ASM-NEXT:      xor rcx, r8
// ASM-NEXT:      rol rcx, 0x20
// ASM-NEXT:      add rdx, rcx
// ASM-NEXT:      xor rsi, rdx
// ASM-NEXT:      rol rsi, 0x28
// ASM-NEXT:      add r8, rsi
// ASM-NEXT:      add r9, r8
// ASM-NEXT:      xor rcx, r9
// ASM-NEXT:      rol rcx, 0x30
// ASM-NEXT:      add rdx, rcx
// ASM-NEXT:      xor rsi, rdx
// ASM-NEXT:      rol rsi, 1
// ASM-NEXT:      xor r9, rsi
// ASM-NEXT:      xor rdx, r9
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      xor rax, rdx
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// RUSTC-ASM-NEXT:      lea rax, [rdi + rsi]
// RUSTC-ASM-NEXT:      add rax, r8
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 32
// RUSTC-ASM-NEXT:      add rdx, rcx
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      rol rsi, 40
// RUSTC-ASM-NEXT:      add rax, r9
// RUSTC-ASM-NEXT:      add rax, rsi
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 48
// RUSTC-ASM-NEXT:      add rdx, rcx
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      rol rsi
// RUSTC-ASM-NEXT:      xor rax, rcx
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      xor rax, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1800
// MCA-NEXT:      Total Cycles: 1506
// MCA-NEXT:      Total uOps: 1900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.26
// MCA-NEXT:      IPC: 1.20
// MCA-NEXT:      Block RThroughput: 3.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1700
// RUSTC-MCA-NEXT:      Total Cycles: 1404
// RUSTC-MCA-NEXT:      Total uOps: 1800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.28
// RUSTC-MCA-NEXT:      IPC: 1.21
// RUSTC-MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END RUSTC-MCA
