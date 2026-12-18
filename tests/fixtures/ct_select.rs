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

// X86_64_CT-LABEL: {{.*}}ct_select:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|set[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: cmovne
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// X86_64-NEXT:      mov rax, rdx
// X86_64-NEXT:      test dil, dil
// X86_64-NEXT:      cmovne rax, rsi
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 79
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.80
// MCA-NEXT:      IPC: 3.80
// MCA-NEXT:      Block RThroughput: 0.5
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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// AARCH64-NEXT:      uxtb w3, w0
// AARCH64-NEXT:      cmp x3, #0
// AARCH64-NEXT:      csel x0, x1, x2, ne
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// RUSTC-AARCH64-NEXT:      cmp w0, #0
// RUSTC-AARCH64-NEXT:      csel x0, x1, x2, ne
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 300
// AARCH64-MCA-NEXT:      Total Cycles: 303
// AARCH64-MCA-NEXT:      Total uOps: 300
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// AARCH64-MCA-NEXT:      IPC: 0.99
// AARCH64-MCA-NEXT:      Block RThroughput: 1.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 200
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 203
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.7
// FILECHECK-END RUSTC-AARCH64-MCA
