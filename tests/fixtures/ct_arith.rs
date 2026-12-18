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

// X86_64_CT-LABEL: {{.*}}ct_mask_and_fold:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: cmovb
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      mov r11, rax
// X86_64-NEXT:      rol r11, 1
// X86_64-NEXT:      bt rdx, 0
// X86_64-NEXT:      cmovb rax, r11
// X86_64-NEXT:      mov r11, rax
// X86_64-NEXT:      rol r11, 2
// X86_64-NEXT:      bt rdx, 1
// X86_64-NEXT:      cmovb rax, r11
// X86_64-NEXT:      mov r11, rax
// X86_64-NEXT:      rol r11, 4
// X86_64-NEXT:      bt rdx, 2
// X86_64-NEXT:      cmovb rax, r11
// X86_64-NEXT:      mov r11, rax
// X86_64-NEXT:      rol r11, 8
// X86_64-NEXT:      bt rdx, 3
// X86_64-NEXT:      cmovb rax, r11
// X86_64-NEXT:      mov r11, rax
// X86_64-NEXT:      rol r11, 0x10
// X86_64-NEXT:      bt rdx, 4
// X86_64-NEXT:      cmovb rax, r11
// X86_64-NEXT:      mov r11, rax
// X86_64-NEXT:      rol r11, 0x20
// X86_64-NEXT:      bt rdx, 5
// X86_64-NEXT:      cmovb rax, r11
// X86_64-NEXT:      mov r10, rdi
// X86_64-NEXT:      neg r10
// X86_64-NEXT:      cmp rdi, rsi
// X86_64-NEXT:      cmovb rax, r10
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w3, lo
// AARCH64-NEXT:      neg x4, x0
// AARCH64-NEXT:      neg x16, x2
// AARCH64-NEXT:      ror x0, x1, x16
// AARCH64-NEXT:      cmp x3, #0
// AARCH64-NEXT:      csel x1, x4, x0, ne
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x16, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// RUSTC-AARCH64-NEXT:      neg w8, w2
// RUSTC-AARCH64-NEXT:      cmp x0, x1
// RUSTC-AARCH64-NEXT:      ror x8, x1, x8
// RUSTC-AARCH64-NEXT:      csneg x0, x8, x0, hs
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 800
// AARCH64-MCA-NEXT:      Total Cycles: 503
// AARCH64-MCA-NEXT:      Total uOps: 800
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.59
// AARCH64-MCA-NEXT:      IPC: 1.59
// AARCH64-MCA-NEXT:      Block RThroughput: 2.7
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_mask_and_fold:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 204
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.96
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.96
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// FILECHECK-END RUSTC-AARCH64-MCA
