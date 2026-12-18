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
    let l0 = x0 ^ x0.rotate_right(19) ^ x0.rotate_right(28);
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

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567_89ab_cdef, u64::MAX, 2, 3, 4];
    secret(&mut state);
    let [a, b, c, d, e] = state;
    observe(&mut fixture::ascon_sbox_diffuse(a, b, c, d, e));
}

// X86_64_CT-LABEL: {{.*}}ascon_sbox_diffuse:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: {{rol|ror}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// X86_64-NEXT:      mov rax, r8
// X86_64-NEXT:      xor rdx, rsi
// X86_64-NEXT:      andn r8, rsi, rdx
// X86_64-NEXT:      xor r8, rdi
// X86_64-NEXT:      xor rdi, rax
// X86_64-NEXT:      xor r8, rcx
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      andn r9, rdx, rcx
// X86_64-NEXT:      andn rdx, rax, rdi
// X86_64-NEXT:      andn rax, rdi, rsi
// X86_64-NEXT:      xor r8, rax
// X86_64-NEXT:      rorx rax, r8, 0x13
// X86_64-NEXT:      rorx rdi, r8, 0x1c
// X86_64-NEXT:      xor rax, rdi
// X86_64-NEXT:      xor rax, r9
// X86_64-NEXT:      xor rax, rdx
// X86_64-NEXT:      xor rax, rsi
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      not rax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// RUSTC-ASM-NEXT:      xor rdi, r8
// RUSTC-ASM-NEXT:      xor r8, rcx
// RUSTC-ASM-NEXT:      andn rax, rdi, rsi
// RUSTC-ASM-NEXT:      mov r9, rsi
// RUSTC-ASM-NEXT:      not r9
// RUSTC-ASM-NEXT:      andn r10, rsi, rdx
// RUSTC-ASM-NEXT:      or r10, rax
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      andn rax, r8, rdi
// RUSTC-ASM-NEXT:      xor r8, rdi
// RUSTC-ASM-NEXT:      xor r8, r10
// RUSTC-ASM-NEXT:      rorx rdx, r8, 19
// RUSTC-ASM-NEXT:      xor rdx, r9
// RUSTC-ASM-NEXT:      rorx rdi, r8, 28
// RUSTC-ASM-NEXT:      and rsi, rcx
// RUSTC-ASM-NEXT:      xor rax, rsi
// RUSTC-ASM-NEXT:      xor rax, rdi
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1900
// MCA-NEXT:      Total Cycles: 551
// MCA-NEXT:      Total uOps: 1900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.45
// MCA-NEXT:      IPC: 3.45
// MCA-NEXT:      Block RThroughput: 3.3
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1800
// RUSTC-MCA-NEXT:      Total Cycles: 555
// RUSTC-MCA-NEXT:      Total uOps: 1800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.24
// RUSTC-MCA-NEXT:      IPC: 3.24
// RUSTC-MCA-NEXT:      Block RThroughput: 3.3
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// AARCH64-NEXT:      eor x6, x0, x4
// AARCH64-NEXT:      mvn x8, x1
// AARCH64-NEXT:      eor x10, x2, x1
// AARCH64-NEXT:      and x12, x8, x10
// AARCH64-NEXT:      eor x2, x4, x3
// AARCH64-NEXT:      mvn x4, x6
// AARCH64-NEXT:      and x4, x4, x1
// AARCH64-NEXT:      eor x0, x0, x12
// AARCH64-NEXT:      eor x0, x0, x3
// AARCH64-NEXT:      eor x4, x0, x4
// AARCH64-NEXT:      ror x0, x4, #19
// AARCH64-NEXT:      ror x4, x4, #28
// AARCH64-NEXT:      mvn x5, x10
// AARCH64-NEXT:      and x5, x5, x3
// AARCH64-NEXT:      mvn x2, x2
// AARCH64-NEXT:      and x2, x2, x6
// AARCH64-NEXT:      eor x0, x0, x4
// AARCH64-NEXT:      eor x0, x0, x5
// AARCH64-NEXT:      eor x0, x0, x2
// AARCH64-NEXT:      eor x0, x0, x1
// AARCH64-NEXT:      eor x0, x0, x3
// AARCH64-NEXT:      mvn x0, x0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      mov x10, xzr
// AARCH64-NEXT:      mov x12, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// RUSTC-AARCH64-NEXT:      eor x9, x4, x0
// RUSTC-AARCH64-NEXT:      eor x8, x4, x3
// RUSTC-AARCH64-NEXT:      bic x11, x2, x1
// RUSTC-AARCH64-NEXT:      bic x10, x1, x9
// RUSTC-AARCH64-NEXT:      eor x12, x1, x2
// RUSTC-AARCH64-NEXT:      bic x13, x9, x8
// RUSTC-AARCH64-NEXT:      orr x10, x11, x10
// RUSTC-AARCH64-NEXT:      eor x8, x9, x8
// RUSTC-AARCH64-NEXT:      and x9, x3, x12
// RUSTC-AARCH64-NEXT:      eor x8, x10, x8
// RUSTC-AARCH64-NEXT:      eor x9, x9, x13
// RUSTC-AARCH64-NEXT:      eor x9, x9, x8, ror #28
// RUSTC-AARCH64-NEXT:      eor x8, x9, x8, ror #19
// RUSTC-AARCH64-NEXT:      eon x0, x1, x8
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2200
// AARCH64-MCA-NEXT:      Total Cycles: 1104
// AARCH64-MCA-NEXT:      Total uOps: 2200
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.99
// AARCH64-MCA-NEXT:      IPC: 1.99
// AARCH64-MCA-NEXT:      Block RThroughput: 7.3
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18ascon_sbox_diffuse:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 703
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 4.7
// FILECHECK-END RUSTC-AARCH64-MCA
