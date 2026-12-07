// Lower mask-based select to register-only `cmov` (see RUSTC-ASM); non-rr `cmov` is rejected by audit.
pub fn ct_select(choice: bool, a: u64, b: u64) -> u64 {
    let mask = (choice as u64).wrapping_neg();
    (a & mask) | (b & !mask)
}

#[cfg(ct_driver)]
fn main() {
    let values = [0, 1, 0xdead_beef, 0x1234_5678_9abc_def0, u64::MAX >> 1, u64::MAX];
    for choice in [false, true] {
        for a in values {
            for b in values {
                println!("{choice} {a:#x} {b:#x} -> {:#x}", fixture::ct_select(choice, a, b));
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
    for mut choice in [false, true] {
        let mut values = (0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210);
        secret(&mut choice);
        secret(&mut values);
        observe(&mut fixture::ct_select(choice, values.0, values.1));
    }
}

// CT-LABEL: {{.*}}ct_select:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|set[a-z]+|call|div|idiv)[[:space:]]}}
// CT: cmovne
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_select(_1: bool, _2: u64, _3: u64) -> u64 {
// MIR-NEXT:      debug choice => _1;
// MIR-NEXT:      debug a => _2;
// MIR-NEXT:      debug b => _3;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug mask => _4;
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::wrapping_neg) {
// MIR-NEXT:          scope 3 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _1 as u64 (IntToInt);
// MIR-NEXT:          _4 = Sub(const 0_u64, copy _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = BitAnd(copy _2, copy _4);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = Not(copy _4);
// MIR-NEXT:          _7 = BitAnd(copy _3, move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _0 = BitOr(move _6, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// ASM-NEXT:      movzx rdi, dil
// ASM-NEXT:      mov rax, rdx
// ASM-NEXT:      test edi, edi
// ASM-NEXT:      cmovne rax, rsi
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      test edi, edi
// RUSTC-ASM-NEXT:      cmove rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 400
// MCA-NEXT:      Total Cycles: 105
// MCA-NEXT:      Total uOps: 400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.81
// MCA-NEXT:      IPC: 3.81
// MCA-NEXT:      Block RThroughput: 0.8
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 300
// RUSTC-MCA-NEXT:      Total Cycles: 79
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.80
// RUSTC-MCA-NEXT:      IPC: 3.80
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END RUSTC-MCA
