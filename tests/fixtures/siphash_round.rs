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

// X86_64_CT-LABEL: {{.*}}sipround:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: rol
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// X86_64-NEXT:      add rdi, rsi
// X86_64-NEXT:      add rdx, rcx
// X86_64-NEXT:      rol rsi, 0xd
// X86_64-NEXT:      xor rsi, rdi
// X86_64-NEXT:      lea rax, [rdx+rsi]
// X86_64-NEXT:      rol rcx, 0x10
// X86_64-NEXT:      xor rcx, rdx
// X86_64-NEXT:      rol rsi, 0x11
// X86_64-NEXT:      xor rsi, rax
// X86_64-NEXT:      rol rax, 0x20
// X86_64-NEXT:      xor rsi, rax
// X86_64-NEXT:      rol rcx, 0x15
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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
// MCA-NEXT:      Instructions: 1400
// MCA-NEXT:      Total Cycles: 505
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.77
// MCA-NEXT:      IPC: 2.77
// MCA-NEXT:      Block RThroughput: 2.5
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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// AARCH64-NEXT:      add x5, x0, x1
// AARCH64-NEXT:      mov x4, x1
// AARCH64-NEXT:      ror x0, x3, #48
// AARCH64-NEXT:      add x1, x2, x3
// AARCH64-NEXT:      eor x0, x0, x1
// AARCH64-NEXT:      mov x2, x4
// AARCH64-NEXT:      ror x2, x2, #51
// AARCH64-NEXT:      eor x3, x2, x5
// AARCH64-NEXT:      ror x2, x3, #47
// AARCH64-NEXT:      add x3, x1, x3
// AARCH64-NEXT:      ror x1, x3, #32
// AARCH64-NEXT:      ror x0, x0, #43
// AARCH64-NEXT:      eor x2, x2, x3
// AARCH64-NEXT:      eor x1, x2, x1
// AARCH64-NEXT:      eor x0, x1, x0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// RUSTC-AARCH64-NEXT:      add x9, x1, x0
// RUSTC-AARCH64-NEXT:      add x8, x3, x2
// RUSTC-AARCH64-NEXT:      eor x9, x9, x1, ror #51
// RUSTC-AARCH64-NEXT:      ror x10, x9, #47
// RUSTC-AARCH64-NEXT:      add x9, x8, x9
// RUSTC-AARCH64-NEXT:      eor x8, x8, x3, ror #48
// RUSTC-AARCH64-NEXT:      eor x10, x10, x9, ror #32
// RUSTC-AARCH64-NEXT:      eor x8, x10, x8, ror #43
// RUSTC-AARCH64-NEXT:      eor x0, x8, x9
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1500
// AARCH64-MCA-NEXT:      Total Cycles: 704
// AARCH64-MCA-NEXT:      Total uOps: 1500
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.13
// AARCH64-MCA-NEXT:      IPC: 2.13
// AARCH64-MCA-NEXT:      Block RThroughput: 5.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sipround:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 900
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 603
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 900
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.49
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.49
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END RUSTC-AARCH64-MCA
