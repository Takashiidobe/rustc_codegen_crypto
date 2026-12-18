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

// X86_64_CT-LABEL: {{.*}}scalar_opt_demo:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// X86_64-NEXT:      movzx rax, dil
// X86_64-NEXT:      movsx rsi, sil
// X86_64-NEXT:      add rax, rsi
// X86_64-NEXT:      lea esi, [rdx+rdx*4]
// X86_64-NEXT:      add rsi, rax
// X86_64-NEXT:      rol rcx, 0x14
// X86_64-NEXT:      xor rcx, rsi
// X86_64-NEXT:      test edx, edx
// X86_64-NEXT:      sete dl
// X86_64-NEXT:      movzx rdx, dl
// X86_64-NEXT:      mov rax, rcx
// X86_64-NEXT:      xor rax, rdx
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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
// MCA-NEXT:      Total Cycles: 355
// MCA-NEXT:      Total uOps: 1200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.38
// MCA-NEXT:      IPC: 3.38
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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// AARCH64-NEXT:      mov x4, x1
// AARCH64-NEXT:      ror x3, x3, #44
// AARCH64-NEXT:      add w1, w2, w2, lsl #2
// AARCH64-NEXT:      uxtb w0, w0
// AARCH64-NEXT:      sxtb x11, w4
// AARCH64-NEXT:      add x0, x0, x11
// AARCH64-NEXT:      add x0, x1, x0
// AARCH64-NEXT:      eor x0, x3, x0
// AARCH64-NEXT:      mov w1, w2
// AARCH64-NEXT:      movz x2, #0
// AARCH64-NEXT:      cmp x1, x2
// AARCH64-NEXT:      cset w1, eq
// AARCH64-NEXT:      eor x0, x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x11, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// RUSTC-AARCH64-NEXT:      sxtb x8, w1
// RUSTC-AARCH64-NEXT:      cmp w2, #0
// RUSTC-AARCH64-NEXT:      add w9, w2, w2, lsl #2
// RUSTC-AARCH64-NEXT:      cset w10, eq
// RUSTC-AARCH64-NEXT:      add x8, x8, w0, uxtb
// RUSTC-AARCH64-NEXT:      eor x10, x10, x3, ror #44
// RUSTC-AARCH64-NEXT:      add x8, x8, x9
// RUSTC-AARCH64-NEXT:      eor x0, x10, x8
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1300
// AARCH64-MCA-NEXT:      Total Cycles: 505
// AARCH64-MCA-NEXT:      Total uOps: 1300
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.57
// AARCH64-MCA-NEXT:      IPC: 2.57
// AARCH64-MCA-NEXT:      Block RThroughput: 4.3
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15scalar_opt_demo:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 800
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 404
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 800
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.98
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.98
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 2.7
// FILECHECK-END RUSTC-AARCH64-MCA
