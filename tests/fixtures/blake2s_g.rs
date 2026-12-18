#[inline(always)]
fn rotr32(x: u32, k: u32) -> u32 {
    (x >> k) | (x << (32 - k))
}

// BLAKE2s G mixing function over 32-bit state words (a, b, c, d) and message words (x, y).
pub fn blake2s_g(
    mut a: u32,
    mut b: u32,
    mut c: u32,
    mut d: u32,
    x: u32,
    y: u32,
) -> u64 {
    a = a.wrapping_add(b).wrapping_add(x);
    d = rotr32(d ^ a, 16);
    c = c.wrapping_add(d);
    b = rotr32(b ^ c, 12);
    a = a.wrapping_add(b).wrapping_add(y);
    d = rotr32(d ^ a, 8);
    c = c.wrapping_add(d);
    b = rotr32(b ^ c, 7);
    (((a ^ c) as u64) << 32) | ((b ^ d) as u64)
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0xa54f_f53a, 0x510e_527f, 0x9b05_688c),
        (0, 1, 2, 3, 4, 5),
        (u32::MAX, 1, u32::MAX >> 1, 0xdead_beef, 0xcafe_babe, 0x0123_4567),
    ];
    for (a, b, c, d, x, y) in cases {
        println!(
            "{a:#x} {b:#x} {c:#x} {d:#x} {x:#x} {y:#x} -> {:#x}",
            fixture::blake2s_g(a, b, c, d, x, y)
        );
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567, u32::MAX, 2, 3, 4, 5];
    secret(&mut state);
    let [a, b, c, d, x, y] = state;
    observe(&mut fixture::blake2s_g(a, b, c, d, x, y));
}

// X86_64_CT-LABEL: {{.*}}blake2s_g:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: {{rol|ror}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// X86_64-NEXT:      add edi, esi
// X86_64-NEXT:      add r8d, edi
// X86_64-NEXT:      xor ecx, r8d
// X86_64-NEXT:      rol ecx, 0x10
// X86_64-NEXT:      add edx, ecx
// X86_64-NEXT:      xor esi, edx
// X86_64-NEXT:      rol esi, 0x14
// X86_64-NEXT:      add r8d, esi
// X86_64-NEXT:      add r9d, r8d
// X86_64-NEXT:      xor ecx, r9d
// X86_64-NEXT:      rol ecx, 0x18
// X86_64-NEXT:      add edx, ecx
// X86_64-NEXT:      xor esi, edx
// X86_64-NEXT:      xor r9d, edx
// X86_64-NEXT:      rol esi, 0x19
// X86_64-NEXT:      xor esi, ecx
// X86_64-NEXT:      shl r9, 0x20
// X86_64-NEXT:      mov rax, r9
// X86_64-NEXT:      or rax, rsi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      add edi, r8d
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 16
// RUSTC-ASM-NEXT:      lea eax, [rdx + rcx]
// RUSTC-ASM-NEXT:      xor esi, eax
// RUSTC-ASM-NEXT:      rol esi, 20
// RUSTC-ASM-NEXT:      add edi, r9d
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 24
// RUSTC-ASM-NEXT:      add eax, ecx
// RUSTC-ASM-NEXT:      xor esi, eax
// RUSTC-ASM-NEXT:      rol esi, 25
// RUSTC-ASM-NEXT:      xor eax, edi
// RUSTC-ASM-NEXT:      shl rax, 32
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      or rax, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1900
// MCA-NEXT:      Total Cycles: 1504
// MCA-NEXT:      Total uOps: 1900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.26
// MCA-NEXT:      IPC: 1.26
// MCA-NEXT:      Block RThroughput: 3.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1800
// RUSTC-MCA-NEXT:      Total Cycles: 1404
// RUSTC-MCA-NEXT:      Total uOps: 1800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.28
// RUSTC-MCA-NEXT:      IPC: 1.28
// RUSTC-MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// AARCH64-NEXT:      mov x6, x2
// AARCH64-NEXT:      add w0, w1, w0
// AARCH64-NEXT:      add w9, w4, w0
// AARCH64-NEXT:      eor w0, w3, w9
// AARCH64-NEXT:      ror w2, w0, #16
// AARCH64-NEXT:      mov x0, x6
// AARCH64-NEXT:      add w15, w0, w2
// AARCH64-NEXT:      eor w0, w1, w15
// AARCH64-NEXT:      ror w0, w0, #12
// AARCH64-NEXT:      add w1, w9, w0
// AARCH64-NEXT:      add w1, w5, w1
// AARCH64-NEXT:      eor w2, w2, w1
// AARCH64-NEXT:      ror w2, w2, #8
// AARCH64-NEXT:      add w3, w15, w2
// AARCH64-NEXT:      eor w1, w1, w3
// AARCH64-NEXT:      lsl x1, x1, #32
// AARCH64-NEXT:      eor w0, w0, w3
// AARCH64-NEXT:      ror w0, w0, #7
// AARCH64-NEXT:      eor w0, w0, w2
// AARCH64-NEXT:      orr x0, x1, x0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x9, xzr
// AARCH64-NEXT:      mov x15, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// RUSTC-AARCH64-NEXT:      add w8, w1, w0
// RUSTC-AARCH64-NEXT:      add w8, w8, w4
// RUSTC-AARCH64-NEXT:      eor w9, w8, w3
// RUSTC-AARCH64-NEXT:      add w8, w5, w8
// RUSTC-AARCH64-NEXT:      ror w9, w9, #16
// RUSTC-AARCH64-NEXT:      add w10, w9, w2
// RUSTC-AARCH64-NEXT:      eor w11, w10, w1
// RUSTC-AARCH64-NEXT:      ror w11, w11, #12
// RUSTC-AARCH64-NEXT:      add w8, w8, w11
// RUSTC-AARCH64-NEXT:      eor w9, w8, w9
// RUSTC-AARCH64-NEXT:      ror w9, w9, #8
// RUSTC-AARCH64-NEXT:      add w10, w9, w10
// RUSTC-AARCH64-NEXT:      eor w11, w10, w11
// RUSTC-AARCH64-NEXT:      eor w8, w10, w8
// RUSTC-AARCH64-NEXT:      eor w9, w9, w11, ror #7
// RUSTC-AARCH64-NEXT:      orr x0, x9, x8, lsl #32
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2000
// AARCH64-MCA-NEXT:      Total Cycles: 1603
// AARCH64-MCA-NEXT:      Total uOps: 2000
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.25
// AARCH64-MCA-NEXT:      IPC: 1.25
// AARCH64-MCA-NEXT:      Block RThroughput: 6.7
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9blake2s_g:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1600
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1403
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.14
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.14
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 5.3
// FILECHECK-END RUSTC-AARCH64-MCA
