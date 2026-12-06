#[inline(always)]
fn rotl64(x: u64, k: u32) -> u64 {
    (x << k) | (x >> (64 - k))
}

// SipHash-2-4 SipRound ARX compression over four 64-bit state words.
pub fn sipround(mut v0: u64, mut v1: u64, mut v2: u64, mut v3: u64) -> u64 {
    v0 = v0.wrapping_add(v1);
    v1 = rotl64(v1, 13);
    v1 ^= v0;
    v0 = rotl64(v0, 32);
    v2 = v2.wrapping_add(v3);
    v3 = rotl64(v3, 16);
    v3 ^= v2;
    v0 = v0.wrapping_add(v3);
    v3 = rotl64(v3, 21);
    v3 ^= v0;
    v2 = v2.wrapping_add(v1);
    v1 = rotl64(v1, 17);
    v1 ^= v2;
    v2 = rotl64(v2, 32);
    v0 ^ v1 ^ v2 ^ v3
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x736f_6d65_7073_6575, 0x646f_7261_6e64_6f6d, 0x6c79_6765_6e65_7261, 0x7465_6462_7974_6573),
        (0, 1, 2, 3),
        (u64::MAX, 0xdead_beef_cafe_babe, 1 << 63, 0x0123_4567_89ab_cdef),
    ];
    for (v0, v1, v2, v3) in cases {
        println!("{v0:#x} {v1:#x} {v2:#x} {v3:#x} -> {:#x}", fixture::sipround(v0, v1, v2, v3));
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
    observe(&mut fixture::sipround(a, b, c, d));
}

// CT-LABEL: {{.*}}sipround:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: rol
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn sipround(_1: u64, _2: u64, _3: u64, _4: u64) -> u64 {
// MIR-NEXT:      debug v0 => _1;
// MIR-NEXT:      debug v1 => _2;
// MIR-NEXT:      debug v2 => _3;
// MIR-NEXT:      debug v3 => _4;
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
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined rotl64) {
// MIR-NEXT:          let mut _19: u64;
// MIR-NEXT:          let mut _20: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined rotl64) {
// MIR-NEXT:          let mut _21: u64;
// MIR-NEXT:          let mut _22: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 4 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined rotl64) {
// MIR-NEXT:          let mut _23: u64;
// MIR-NEXT:          let mut _24: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 6 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 7 (inlined rotl64) {
// MIR-NEXT:          let mut _25: u64;
// MIR-NEXT:          let mut _26: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 8 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 9 (inlined rotl64) {
// MIR-NEXT:          let mut _27: u64;
// MIR-NEXT:          let mut _28: u64;
// MIR-NEXT:      }
// MIR-NEXT:      scope 10 (inlined rotl64) {
// MIR-NEXT:          let mut _29: u64;
// MIR-NEXT:          let mut _30: u64;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _2;
// MIR-NEXT:          _5 = Add(copy _1, copy _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _1 = move _5;
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          _19 = Shl(copy _2, const 13_u32);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = Shr(copy _2, const 51_u32);
// MIR-NEXT:          _2 = BitOr(move _19, move _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _1;
// MIR-NEXT:          _2 = BitXor(copy _2, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          _21 = Shl(copy _1, const 32_u32);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = Shr(copy _1, const 32_u32);
// MIR-NEXT:          _1 = BitOr(move _21, move _22);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy _4;
// MIR-NEXT:          _8 = Add(copy _3, copy _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          _3 = move _8;
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = Shl(copy _4, const 16_u32);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = Shr(copy _4, const 48_u32);
// MIR-NEXT:          _4 = BitOr(move _23, move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _3;
// MIR-NEXT:          _4 = BitXor(copy _4, move _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = copy _4;
// MIR-NEXT:          _11 = Add(copy _1, copy _12);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          _1 = move _11;
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = Shl(copy _4, const 21_u32);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          _26 = Shr(copy _4, const 43_u32);
// MIR-NEXT:          _4 = BitOr(move _25, move _26);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _1;
// MIR-NEXT:          _4 = BitXor(copy _4, move _13);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = copy _2;
// MIR-NEXT:          _14 = Add(copy _3, copy _15);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          _3 = move _14;
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = Shl(copy _2, const 17_u32);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = Shr(copy _2, const 47_u32);
// MIR-NEXT:          _2 = BitOr(move _27, move _28);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _3;
// MIR-NEXT:          _2 = BitXor(copy _2, move _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = Shl(copy _3, const 32_u32);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = Shr(copy _3, const 32_u32);
// MIR-NEXT:          _3 = BitOr(move _29, move _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageDead(_29);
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
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// ASM-NEXT:      mov r8, rdx
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      rol rax, 0xd
// ASM-NEXT:      lea rdx, [rsi+rdi]
// ASM-NEXT:      mov rdi, rdx
// ASM-NEXT:      xor rdi, rax
// ASM-NEXT:      mov rax, r8
// ASM-NEXT:      lea rsi, [rcx+rax]
// ASM-NEXT:      rol rcx, 0x10
// ASM-NEXT:      mov r8, rcx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      rol rax, 0x11
// ASM-NEXT:      lea rcx, [rdi+rsi]
// ASM-NEXT:      mov rdi, r8
// ASM-NEXT:      xor rsi, rdi
// ASM-NEXT:      rol rdx, 0x20
// ASM-NEXT:      mov rdi, rcx
// ASM-NEXT:      xor rdi, rax
// ASM-NEXT:      lea rax, [rdx+rsi]
// ASM-NEXT:      mov rdx, rax
// ASM-NEXT:      xor rdx, rdi
// ASM-NEXT:      rol rcx, 0x20
// ASM-NEXT:      rol rsi, 0x15
// ASM-NEXT:      xor rcx, rdx
// ASM-NEXT:      xor rax, rsi
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// RUSTC-ASM-NEXT:      add rdi, rsi
// RUSTC-ASM-NEXT:      rol rsi, 13
// RUSTC-ASM-NEXT:      add rdx, rcx
// RUSTC-ASM-NEXT:      rol rcx, 16
// RUSTC-ASM-NEXT:      xor rcx, rdx
// RUSTC-ASM-NEXT:      rol rcx, 21
// RUSTC-ASM-NEXT:      xor rdi, rsi
// RUSTC-ASM-NEXT:      add rdx, rdi
// RUSTC-ASM-NEXT:      rol rdi, 17
// RUSTC-ASM-NEXT:      mov rax, rdx
// RUSTC-ASM-NEXT:      rol rax, 32
// RUSTC-ASM-NEXT:      xor rdi, rcx
// RUSTC-ASM-NEXT:      xor rax, rdi
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2600
// MCA-NEXT:      Total Cycles: 806
// MCA-NEXT:      Total uOps: 2600
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.23
// MCA-NEXT:      IPC: 3.23
// MCA-NEXT:      Block RThroughput: 4.3
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1400
// RUSTC-MCA-NEXT:      Total Cycles: 407
// RUSTC-MCA-NEXT:      Total uOps: 1400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.44
// RUSTC-MCA-NEXT:      IPC: 3.44
// RUSTC-MCA-NEXT:      Block RThroughput: 2.5
// FILECHECK-END RUSTC-MCA
