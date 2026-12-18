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

// X86_64_CT-LABEL: {{.*}}blake2b_g:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: {{rol|ror}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// X86_64-NEXT:      add rdi, rsi
// X86_64-NEXT:      add r8, rdi
// X86_64-NEXT:      xor rcx, r8
// X86_64-NEXT:      rol rcx, 0x20
// X86_64-NEXT:      add rdx, rcx
// X86_64-NEXT:      xor rsi, rdx
// X86_64-NEXT:      rol rsi, 0x28
// X86_64-NEXT:      add r8, rsi
// X86_64-NEXT:      add r9, r8
// X86_64-NEXT:      xor rcx, r9
// X86_64-NEXT:      rol rcx, 0x30
// X86_64-NEXT:      add rdx, rcx
// X86_64-NEXT:      xor rsi, rdx
// X86_64-NEXT:      rol rsi, 1
// X86_64-NEXT:      xor r9, rsi
// X86_64-NEXT:      xor r9, rdx
// X86_64-NEXT:      mov rax, r9
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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
// MCA-NEXT:      Total Cycles: 1507
// MCA-NEXT:      Total uOps: 1900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.26
// MCA-NEXT:      IPC: 1.19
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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// AARCH64-NEXT:      mov x7, x2
// AARCH64-NEXT:      add x0, x0, x1
// AARCH64-NEXT:      mov x6, x1
// AARCH64-NEXT:      add x2, x4, x0
// AARCH64-NEXT:      eor x0, x3, x2
// AARCH64-NEXT:      ror x1, x0, #32
// AARCH64-NEXT:      mov x0, x7
// AARCH64-NEXT:      add x0, x0, x1
// AARCH64-NEXT:      mov x3, x6
// AARCH64-NEXT:      eor x3, x3, x0
// AARCH64-NEXT:      ror x3, x3, #24
// AARCH64-NEXT:      add x2, x2, x3
// AARCH64-NEXT:      add x2, x5, x2
// AARCH64-NEXT:      eor x1, x1, x2
// AARCH64-NEXT:      ror x1, x1, #16
// AARCH64-NEXT:      add x0, x0, x1
// AARCH64-NEXT:      eor x3, x3, x0
// AARCH64-NEXT:      ror x3, x3, #63
// AARCH64-NEXT:      eor x2, x2, x3
// AARCH64-NEXT:      eor x0, x2, x0
// AARCH64-NEXT:      eor x0, x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x7, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// RUSTC-AARCH64-NEXT:      add x8, x1, x0
// RUSTC-AARCH64-NEXT:      add x8, x8, x4
// RUSTC-AARCH64-NEXT:      eor x9, x8, x3
// RUSTC-AARCH64-NEXT:      add x8, x5, x8
// RUSTC-AARCH64-NEXT:      ror x9, x9, #32
// RUSTC-AARCH64-NEXT:      add x10, x9, x2
// RUSTC-AARCH64-NEXT:      eor x11, x10, x1
// RUSTC-AARCH64-NEXT:      ror x11, x11, #24
// RUSTC-AARCH64-NEXT:      add x8, x8, x11
// RUSTC-AARCH64-NEXT:      eor x9, x8, x9
// RUSTC-AARCH64-NEXT:      ror x9, x9, #16
// RUSTC-AARCH64-NEXT:      add x10, x9, x10
// RUSTC-AARCH64-NEXT:      eor x11, x10, x11
// RUSTC-AARCH64-NEXT:      eor x9, x9, x10
// RUSTC-AARCH64-NEXT:      eor x8, x8, x11, ror #63
// RUSTC-AARCH64-NEXT:      eor x0, x8, x9
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2100
// AARCH64-MCA-NEXT:      Total Cycles: 1703
// AARCH64-MCA-NEXT:      Total uOps: 2100
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.23
// AARCH64-MCA-NEXT:      IPC: 1.23
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2b_g:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1600
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1403
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.14
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.14
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 5.3
// FILECHECK-END RUSTC-AARCH64-MCA
