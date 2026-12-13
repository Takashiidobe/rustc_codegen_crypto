// Exercises SSA optimizations (identity/constant folding, 0-x -> neg, DCE),
// immediate operands, variable shifts and rotates, and comparisons under regalloc2.
pub fn ct_mask_and_fold(a: u64, b: u64, shift: u32) -> u64 {
    let zero = a ^ a;
    let neg_a = zero.wrapping_sub(a);
    let folded = (neg_a.wrapping_add(0) & !0u64) ^ 0;
    let shifted = (b << shift) | (b >> (64 - shift));
    let lt = (a < b) as u64;
    let mask = 0u64.wrapping_sub(lt);
    (folded & mask) | (shifted & !mask)
}

#[cfg(ct_driver)]
fn main() {
    let vals = [0, 1, 7, 0xdead_beef, 0x8000_0000_0000_0000, u64::MAX];
    for a in vals {
        for b in vals {
            for shift in [1, 7, 13, 31, 63] {
                println!(
                    "{a:#x} {b:#x} {shift} -> {:#x}",
                    fixture::ct_mask_and_fold(a, b, shift)
                );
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
    let mut input = (0x0123_4567_89ab_cdef, u64::MAX, 17);
    secret(&mut input);
    observe(&mut fixture::ct_mask_and_fold(input.0, input.1, input.2));
}

// CT-LABEL: {{.*}}ct_mask_and_fold:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// CT: cmovb
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_mask_and_fold(_1: u64, _2: u64, _3: u32) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug shift => _3;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u32;
// MIR-NEXT:      let mut _10: bool;
// MIR-NEXT:      let mut _12: u64;
// MIR-NEXT:      let mut _13: u64;
// MIR-NEXT:      let mut _14: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug zero => const 0_u64;
// MIR-NEXT:          let _4: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug neg_a => _4;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug folded => _4;
// MIR-NEXT:                  let _5: u64;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug shifted => _5;
// MIR-NEXT:                      let _9: u64;
// MIR-NEXT:                      scope 5 {
// MIR-NEXT:                          debug lt => _9;
// MIR-NEXT:                          let _11: u64;
// MIR-NEXT:                          scope 6 {
// MIR-NEXT:                              debug mask => _11;
// MIR-NEXT:                          }
// MIR-NEXT:                          scope 9 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 8 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 7 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = Sub(const 0_u64, copy _1);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = Shl(copy _2, copy _3);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = Sub(const 64_u32, copy _3);
// MIR-NEXT:          _7 = Shr(copy _2, move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _5 = BitOr(move _6, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = Lt(copy _1, copy _2);
// MIR-NEXT:          _9 = move _10 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = Sub(const 0_u64, copy _9);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = BitAnd(copy _4, copy _11);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = Not(copy _11);
// MIR-NEXT:          _13 = BitAnd(copy _5, move _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _0 = BitOr(move _12, move _13);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      mov r11, rax
// ASM-NEXT:      rol r11, 1
// ASM-NEXT:      bt rdx, 0
// ASM-NEXT:      cmovb rax, r11
// ASM-NEXT:      mov r11, rax
// ASM-NEXT:      rol r11, 2
// ASM-NEXT:      bt rdx, 1
// ASM-NEXT:      cmovb rax, r11
// ASM-NEXT:      mov r11, rax
// ASM-NEXT:      rol r11, 4
// ASM-NEXT:      bt rdx, 2
// ASM-NEXT:      cmovb rax, r11
// ASM-NEXT:      mov r11, rax
// ASM-NEXT:      rol r11, 8
// ASM-NEXT:      bt rdx, 3
// ASM-NEXT:      cmovb rax, r11
// ASM-NEXT:      mov r11, rax
// ASM-NEXT:      rol r11, 0x10
// ASM-NEXT:      bt rdx, 4
// ASM-NEXT:      cmovb rax, r11
// ASM-NEXT:      mov r11, rax
// ASM-NEXT:      rol r11, 0x20
// ASM-NEXT:      bt rdx, 5
// ASM-NEXT:      cmovb rax, r11
// ASM-NEXT:      mov r10, rdi
// ASM-NEXT:      neg r10
// ASM-NEXT:      cmp rdi, rsi
// ASM-NEXT:      cmovb rax, r10
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// RUSTC-ASM-NEXT:      mov ecx, edx
// RUSTC-ASM-NEXT:      mov rdx, rdi
// RUSTC-ASM-NEXT:      neg rdx
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      rol rax, cl
// RUSTC-ASM-NEXT:      cmp rdi, rsi
// RUSTC-ASM-NEXT:      cmovb rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2900
// MCA-NEXT:      Total Cycles: 1010
// MCA-NEXT:      Total uOps: 3000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.97
// MCA-NEXT:      IPC: 2.87
// MCA-NEXT:      Block RThroughput: 10.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 700
// RUSTC-MCA-NEXT:      Total Cycles: 231
// RUSTC-MCA-NEXT:      Total uOps: 900
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.90
// RUSTC-MCA-NEXT:      IPC: 3.03
// RUSTC-MCA-NEXT:      Block RThroughput: 2.0
// FILECHECK-END RUSTC-MCA
