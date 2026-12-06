#[inline(always)]
fn rotr64(x: u64, k: u32) -> u64 {
    (x >> k) | (x << (64 - k))
}

// Ascon (NIST SP 800-232) bitsliced 5-bit S-box + linear diffusion on lane 0.
pub fn ascon_sbox_diffuse(mut x0: u64, mut x1: u64, mut x2: u64, mut x3: u64, mut x4: u64) -> u64 {
    x0 ^= x4;
    x4 ^= x3;
    x2 ^= x1;
    let t0 = !x0 & x1;
    let t1 = !x1 & x2;
    let t2 = !x2 & x3;
    let t3 = !x3 & x4;
    let t4 = !x4 & x0;
    x0 ^= t1;
    x1 ^= t2;
    x2 ^= t3;
    x3 ^= t4;
    x4 ^= t0;
    x1 ^= x0;
    x0 ^= x4;
    x3 ^= x2;
    x2 = !x2;
    let l0 = x0 ^ rotr64(x0, 19) ^ rotr64(x0, 28);
    l0 ^ x1 ^ x2 ^ x3 ^ x4
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x8040_0c06_0000_0000, 0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210, 0xdead_beef, 0xcafe_babe),
        (0, 0, 0, 0, 0),
        (u64::MAX, 1, 2, 3, 4),
    ];
    for (x0, x1, x2, x3, x4) in cases {
        println!(
            "{x0:#x} {x1:#x} {x2:#x} {x3:#x} {x4:#x} -> {:#x}",
            fixture::ascon_sbox_diffuse(x0, x1, x2, x3, x4)
        );
    }
}

// CT-LABEL: {{.*}}ascon_sbox_diffuse:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: {{rol|ror}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ascon_sbox_diffuse(_1: u64, _2: u64, _3: u64, _4: u64, _5: u64) -> u64 {
// MIR-NEXT:      debug x0 => _1;
// MIR-NEXT:      debug x1 => _2;
// MIR-NEXT:      debug x2 => _3;
// MIR-NEXT:      debug x3 => _4;
// MIR-NEXT:      debug x4 => _5;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      let mut _12: u64;
// MIR-NEXT:      let mut _14: u64;
// MIR-NEXT:      let mut _15: u64;
// MIR-NEXT:      let mut _16: u64;
// MIR-NEXT:      let mut _18: u64;
// MIR-NEXT:      let mut _19: u64;
// MIR-NEXT:      let mut _20: u64;
// MIR-NEXT:      let mut _22: u64;
// MIR-NEXT:      let mut _23: u64;
// MIR-NEXT:      let mut _24: u64;
// MIR-NEXT:      let mut _26: u64;
// MIR-NEXT:      let mut _27: u64;
// MIR-NEXT:      let mut _28: u64;
// MIR-NEXT:      let mut _29: u64;
// MIR-NEXT:      let mut _30: u64;
// MIR-NEXT:      let mut _31: u64;
// MIR-NEXT:      let mut _32: u64;
// MIR-NEXT:      let mut _34: u64;
// MIR-NEXT:      let mut _35: u64;
// MIR-NEXT:      let mut _36: u64;
// MIR-NEXT:      let mut _37: u64;
// MIR-NEXT:      let mut _38: u64;
// MIR-NEXT:      let mut _39: u64;
// MIR-NEXT:      let mut _40: u64;
// MIR-NEXT:      let mut _41: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug t0 => _9;
// MIR-NEXT:          let _13: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug t1 => _13;
// MIR-NEXT:              let _17: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug t2 => _17;
// MIR-NEXT:                  let _21: u64;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug t3 => _21;
// MIR-NEXT:                      let _25: u64;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug t4 => _25;
// MIR-NEXT:                          let _33: u64;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug l0 => _33;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 7 (inlined rotr64) {
// MIR-NEXT:                              let mut _42: u64;
// MIR-NEXT:                              let mut _43: u64;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 8 (inlined rotr64) {
// MIR-NEXT:                              let mut _44: u64;
// MIR-NEXT:                              let mut _45: u64;
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _5;
// MIR-NEXT:          _1 = BitXor(copy _1, move _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _4;
// MIR-NEXT:          _5 = BitXor(copy _5, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _2;
// MIR-NEXT:          _3 = BitXor(copy _3, move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = copy _1;
// MIR-NEXT:          _10 = Not(move _11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = copy _2;
// MIR-NEXT:          _9 = BitAnd(move _10, move _12);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = copy _2;
// MIR-NEXT:          _14 = Not(move _15);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = copy _3;
// MIR-NEXT:          _13 = BitAnd(move _14, move _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          _19 = copy _3;
// MIR-NEXT:          _18 = Not(move _19);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = copy _4;
// MIR-NEXT:          _17 = BitAnd(move _18, move _20);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = copy _4;
// MIR-NEXT:          _22 = Not(move _23);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = copy _5;
// MIR-NEXT:          _21 = BitAnd(move _22, move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          StorageLive(_26);
// MIR-NEXT:          StorageLive(_27);
// MIR-NEXT:          _27 = copy _5;
// MIR-NEXT:          _26 = Not(move _27);
// MIR-NEXT:          StorageDead(_27);
// MIR-NEXT:          StorageLive(_28);
// MIR-NEXT:          _28 = copy _1;
// MIR-NEXT:          _25 = BitAnd(move _26, move _28);
// MIR-NEXT:          StorageDead(_28);
// MIR-NEXT:          StorageDead(_26);
// MIR-NEXT:          _1 = BitXor(copy _1, copy _13);
// MIR-NEXT:          _2 = BitXor(copy _2, copy _17);
// MIR-NEXT:          _3 = BitXor(copy _3, copy _21);
// MIR-NEXT:          _4 = BitXor(copy _4, copy _25);
// MIR-NEXT:          _5 = BitXor(copy _5, copy _9);
// MIR-NEXT:          StorageLive(_29);
// MIR-NEXT:          _29 = copy _1;
// MIR-NEXT:          _2 = BitXor(copy _2, move _29);
// MIR-NEXT:          StorageDead(_29);
// MIR-NEXT:          StorageLive(_30);
// MIR-NEXT:          _30 = copy _5;
// MIR-NEXT:          _1 = BitXor(copy _1, move _30);
// MIR-NEXT:          StorageDead(_30);
// MIR-NEXT:          StorageLive(_31);
// MIR-NEXT:          _31 = copy _3;
// MIR-NEXT:          _4 = BitXor(copy _4, move _31);
// MIR-NEXT:          StorageDead(_31);
// MIR-NEXT:          StorageLive(_32);
// MIR-NEXT:          _32 = copy _3;
// MIR-NEXT:          _3 = Not(move _32);
// MIR-NEXT:          StorageDead(_32);
// MIR-NEXT:          StorageLive(_33);
// MIR-NEXT:          StorageLive(_34);
// MIR-NEXT:          StorageLive(_35);
// MIR-NEXT:          _35 = copy _1;
// MIR-NEXT:          StorageLive(_36);
// MIR-NEXT:          StorageLive(_37);
// MIR-NEXT:          _37 = copy _1;
// MIR-NEXT:          StorageLive(_42);
// MIR-NEXT:          _42 = Shr(copy _37, const 19_u32);
// MIR-NEXT:          StorageLive(_43);
// MIR-NEXT:          _43 = Shl(copy _37, const 45_u32);
// MIR-NEXT:          _36 = BitOr(move _42, move _43);
// MIR-NEXT:          StorageDead(_43);
// MIR-NEXT:          StorageDead(_42);
// MIR-NEXT:          StorageDead(_37);
// MIR-NEXT:          _34 = BitXor(move _35, move _36);
// MIR-NEXT:          StorageDead(_36);
// MIR-NEXT:          StorageDead(_35);
// MIR-NEXT:          StorageLive(_38);
// MIR-NEXT:          StorageLive(_44);
// MIR-NEXT:          _44 = Shr(copy _1, const 28_u32);
// MIR-NEXT:          StorageLive(_45);
// MIR-NEXT:          _45 = Shl(copy _1, const 36_u32);
// MIR-NEXT:          _38 = BitOr(move _44, move _45);
// MIR-NEXT:          StorageDead(_45);
// MIR-NEXT:          StorageDead(_44);
// MIR-NEXT:          _33 = BitXor(move _34, move _38);
// MIR-NEXT:          StorageDead(_38);
// MIR-NEXT:          StorageDead(_34);
// MIR-NEXT:          StorageLive(_39);
// MIR-NEXT:          StorageLive(_40);
// MIR-NEXT:          StorageLive(_41);
// MIR-NEXT:          _41 = BitXor(copy _33, move _2);
// MIR-NEXT:          _40 = BitXor(move _41, move _3);
// MIR-NEXT:          StorageDead(_41);
// MIR-NEXT:          _39 = BitXor(move _40, move _4);
// MIR-NEXT:          StorageDead(_40);
// MIR-NEXT:          _0 = BitXor(move _39, move _5);
// MIR-NEXT:          StorageDead(_39);
// MIR-NEXT:          StorageDead(_33);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// ASM-NEXT:      push rbp
// ASM-NEXT:      mov rbp, rsp
// ASM-NEXT:      push rbx
// ASM-NEXT:      push r12
// ASM-NEXT:      mov r9, rdx
// ASM-NEXT:      xor rdi, r8
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      not rax
// ASM-NEXT:      mov rdx, rsi
// ASM-NEXT:      and rdx, rax
// ASM-NEXT:      mov rbx, rcx
// ASM-NEXT:      xor rbx, r8
// ASM-NEXT:      mov rax, rbx
// ASM-NEXT:      xor rax, rdx
// ASM-NEXT:      mov r8, rsi
// ASM-NEXT:      not r8
// ASM-NEXT:      mov rdx, rsi
// ASM-NEXT:      xor rdx, r9
// ASM-NEXT:      mov r10, rdx
// ASM-NEXT:      and r10, r8
// ASM-NEXT:      mov r9, rdi
// ASM-NEXT:      xor r9, r10
// ASM-NEXT:      mov r10, r9
// ASM-NEXT:      xor r10, rax
// ASM-NEXT:      mov r8, r10
// ASM-NEXT:      rol r8, 0x24
// ASM-NEXT:      mov r12, r10
// ASM-NEXT:      rol r12, 0x2d
// ASM-NEXT:      xor r10, r12
// ASM-NEXT:      xor r10, r8
// ASM-NEXT:      mov r12, rdx
// ASM-NEXT:      not r12
// ASM-NEXT:      mov r8, rcx
// ASM-NEXT:      and r8, r12
// ASM-NEXT:      xor rsi, r8
// ASM-NEXT:      xor r9, rsi
// ASM-NEXT:      xor r9, r10
// ASM-NEXT:      mov r8, rcx
// ASM-NEXT:      not r8
// ASM-NEXT:      mov rsi, rbx
// ASM-NEXT:      and rsi, r8
// ASM-NEXT:      xor rdx, rsi
// ASM-NEXT:      mov rsi, rdx
// ASM-NEXT:      not rsi
// ASM-NEXT:      xor rsi, r9
// ASM-NEXT:      not rbx
// ASM-NEXT:      and rdi, rbx
// ASM-NEXT:      xor rcx, rdi
// ASM-NEXT:      xor rdx, rcx
// ASM-NEXT:      xor rdx, rsi
// ASM-NEXT:      xor rax, rdx
// ASM-NEXT:      pop r12
// ASM-NEXT:      pop rbx
// ASM-NEXT:      mov rsp, rbp
// ASM-NEXT:      pop rbp
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// RUSTC-ASM-NEXT:      xor rdi, r8
// RUSTC-ASM-NEXT:      xor r8, rcx
// RUSTC-ASM-NEXT:      mov r9, r8
// RUSTC-ASM-NEXT:      not r9
// RUSTC-ASM-NEXT:      and r9, rdi
// RUSTC-ASM-NEXT:      xor r8, rdi
// RUSTC-ASM-NEXT:      not rdi
// RUSTC-ASM-NEXT:      and rdi, rsi
// RUSTC-ASM-NEXT:      mov r10, rsi
// RUSTC-ASM-NEXT:      not r10
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      and rdx, r10
// RUSTC-ASM-NEXT:      or rdi, rdx
// RUSTC-ASM-NEXT:      xor rdi, r8
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      rol rax, 45
// RUSTC-ASM-NEXT:      rol rdi, 36
// RUSTC-ASM-NEXT:      and rsi, rcx
// RUSTC-ASM-NEXT:      xor r9, rsi
// RUSTC-ASM-NEXT:      xor r9, rdi
// RUSTC-ASM-NEXT:      xor rax, r10
// RUSTC-ASM-NEXT:      xor rax, r9
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 5500
// MCA-NEXT:      Total Cycles: 1410
// MCA-NEXT:      Total uOps: 6400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.54
// MCA-NEXT:      IPC: 3.90
// MCA-NEXT:      Block RThroughput: 13.3
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 2200
// RUSTC-MCA-NEXT:      Total Cycles: 607
// RUSTC-MCA-NEXT:      Total uOps: 2200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.62
// RUSTC-MCA-NEXT:      IPC: 3.62
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// FILECHECK-END RUSTC-MCA
