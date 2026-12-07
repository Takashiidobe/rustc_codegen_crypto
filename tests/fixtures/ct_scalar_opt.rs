// Exercises scalar x86_64 optimizations:
// - 8/16-bit promotion to 32-bit, zext/sext dominance, mask-to-movzx
// - rotate fusion, cmp-with-0 -> test, mul by 3/5/9 -> lea
pub fn scalar_opt_demo(a: u8, b: i8, c: u32, d: u64) -> u64 {
    let ext_a = (a as u32) & 0xff;
    let ext_b = (b as i32) as i64;
    let mul5 = (c.wrapping_mul(5)) as u64;
    let r1 = (d << 7) | (d >> 57);
    let r2 = (r1 << 13) | (r1 >> 51);
    let is_zero = ((c == 0) as u8) & 1;
    let sum = (ext_a as u64).wrapping_add(ext_b as u64).wrapping_add(mul5);
    sum ^ r2 ^ (is_zero as u64)
}

#[cfg(ct_driver)]
fn main() {
    let u8s = [0u8, 1, 0x7f, 0xff];
    let i8s = [i8::MIN, -1, 0, 1, i8::MAX];
    let u32s = [0u32, 1, 7, 0xdead_beef, u32::MAX];
    let u64s = [0u64, 1, 0x0123_4567_89ab_cdef, u64::MAX];
    for a in u8s {
        for b in i8s {
            for c in u32s {
                for d in u64s {
                    println!(
                        "{a} {b} {c:#x} {d:#x} -> {:#x}",
                        fixture::scalar_opt_demo(a, b, c, d)
                    );
                }
            }
        }
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut input = (u8::MAX, -9, 0, u64::MAX);
    secret(&mut input);
    observe(&mut fixture::scalar_opt_demo(input.0, input.1, input.2, input.3));
}

// CT-LABEL: {{.*}}scalar_opt_demo:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn scalar_opt_demo(_1: u8, _2: i8, _3: u32, _4: u64) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _5: u32;
// MIR-NEXT:      let mut _6: u32;
// MIR-NEXT:      let mut _8: i32;
// MIR-NEXT:      let mut _10: u32;
// MIR-NEXT:      let mut _12: u64;
// MIR-NEXT:      let mut _13: u64;
// MIR-NEXT:      let mut _15: u64;
// MIR-NEXT:      let mut _16: u64;
// MIR-NEXT:      let mut _18: u8;
// MIR-NEXT:      let mut _19: bool;
// MIR-NEXT:      let mut _21: u64;
// MIR-NEXT:      let mut _22: u64;
// MIR-NEXT:      let mut _23: u64;
// MIR-NEXT:      let mut _24: u64;
// MIR-NEXT:      let mut _25: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug ext_a => _5;
// MIR-NEXT:          let _7: i64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug ext_b => _7;
// MIR-NEXT:              let _9: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug mul5 => _9;
// MIR-NEXT:                  let _11: u64;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug r1 => _11;
// MIR-NEXT:                      let _14: u64;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug r2 => _14;
// MIR-NEXT:                          let _17: u8;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug is_zero => _17;
// MIR-NEXT:                              let _20: u64;
// MIR-NEXT:                              scope 7 {
// MIR-NEXT:                                  debug sum => _20;
// MIR-NEXT:                              }
// MIR-NEXT:                              scope 9 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                              }
// MIR-NEXT:                              scope 10 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:                              }
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 8 (inlined core::num::<impl u32>::wrapping_mul) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _1 as u32 (IntToInt);
// MIR-NEXT:          _5 = BitAnd(move _6, const 255_u32);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _2 as i32 (IntToInt);
// MIR-NEXT:          _7 = move _8 as i64 (IntToInt);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = Mul(copy _3, const 5_u32);
// MIR-NEXT:          _9 = move _10 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = Shl(copy _4, const 7_i32);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = Shr(copy _4, const 57_i32);
// MIR-NEXT:          _11 = BitOr(move _12, move _13);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = Shl(copy _11, const 13_i32);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = Shr(copy _11, const 51_i32);
// MIR-NEXT:          _14 = BitOr(move _15, move _16);
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          _19 = Eq(copy _3, const 0_u32);
// MIR-NEXT:          _18 = move _19 as u8 (IntToInt);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          _17 = BitAnd(move _18, const 1_u8);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          _22 = copy _5 as u64 (IntToInt);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = copy _7 as u64 (IntToInt);
// MIR-NEXT:          _21 = Add(copy _22, copy _23);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          _20 = Add(copy _9, copy _21);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          _24 = BitXor(copy _14, copy _20);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = copy _17 as u64 (IntToInt);
// MIR-NEXT:          _0 = BitXor(move _24, move _25);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// ASM-NEXT:      movzx r10, dil
// ASM-NEXT:      movsx rax, sil
// ASM-NEXT:      add r10, rax
// ASM-NEXT:      lea eax, [rdx+rdx*4]
// ASM-NEXT:      add rax, r10
// ASM-NEXT:      mov edx, edx
// ASM-NEXT:      rol rcx, 0x14
// ASM-NEXT:      xor rcx, rax
// ASM-NEXT:      test rdx, rdx
// ASM-NEXT:      sete al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// RUSTC-ASM-NEXT:      movsx rsi, sil
// RUSTC-ASM-NEXT:      lea r8d, [rdx + 4*rdx]
// RUSTC-ASM-NEXT:      rol rcx, 20
// RUSTC-ASM-NEXT:      xor eax, eax
// RUSTC-ASM-NEXT:      test edx, edx
// RUSTC-ASM-NEXT:      sete al
// RUSTC-ASM-NEXT:      movzx edx, dil
// RUSTC-ASM-NEXT:      add rdx, rsi
// RUSTC-ASM-NEXT:      add rdx, r8
// RUSTC-ASM-NEXT:      xor rax, rcx
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1200
// MCA-NEXT:      Total Cycles: 305
// MCA-NEXT:      Total uOps: 1200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.93
// MCA-NEXT:      IPC: 3.93
// MCA-NEXT:      Block RThroughput: 2.3
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1100
// RUSTC-MCA-NEXT:      Total Cycles: 255
// RUSTC-MCA-NEXT:      Total uOps: 1100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 4.31
// RUSTC-MCA-NEXT:      IPC: 4.31
// RUSTC-MCA-NEXT:      Block RThroughput: 1.8
// FILECHECK-END RUSTC-MCA
