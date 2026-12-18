#[inline(always)]
fn rotr32(x: u32, k: u32) -> u32 {
    (x >> k) | (x << (32 - k))
}

// SHA-256 compression round step (Ch, Maj, Sigma0, Sigma1) over 32-bit state words.
pub fn sha256_step(a: u32, b: u32, c: u32, e: u32, f: u32, g: u32) -> u64 {
    let s1 = rotr32(e, 6) ^ rotr32(e, 11) ^ rotr32(e, 25);
    let ch = (e & f) ^ ((!e) & g);
    let s0 = rotr32(a, 2) ^ rotr32(a, 13) ^ rotr32(a, 22);
    let maj = (a & b) ^ (a & c) ^ (b & c);
    let temp1 = s1.wrapping_add(ch).wrapping_add(0x428a_2f98);
    let temp2 = s0.wrapping_add(maj);
    let new_a = temp1.wrapping_add(temp2);
    let new_e = temp1.wrapping_add(a);
    ((new_a as u64) << 32) | (new_e as u64)
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x6a09_e667, 0xbb67_ae85, 0x3c6e_f372, 0x510e_527f, 0x9b05_688c, 0x1f83_d9ab),
        (0, 0, 0, 0, 0, 0),
        (u32::MAX, 1, 0xdead_beef, 0xcafe_babe, 0x8000_0000, 0x7fff_ffff),
    ];
    for (a, b, c, e, f, g) in cases {
        println!(
            "{a:#x} {b:#x} {c:#x} {e:#x} {f:#x} {g:#x} -> {:#x}",
            fixture::sha256_step(a, b, c, e, f, g)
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
    let [a, b, c, e, f, g] = state;
    observe(&mut fixture::sha256_step(a, b, c, e, f, g));
}

// X86_64_CT-LABEL: {{.*}}sha256_step:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: {{rol|ror}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// X86_64-NEXT:      and r8d, ecx
// X86_64-NEXT:      andn eax, ecx, r9d
// X86_64-NEXT:      xor r8d, eax
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      mov rsi, rdx
// X86_64-NEXT:      xor esi, eax
// X86_64-NEXT:      and edx, eax
// X86_64-NEXT:      and esi, edi
// X86_64-NEXT:      xor esi, edx
// X86_64-NEXT:      mov rax, rcx
// X86_64-NEXT:      rorx ecx, eax, 6
// X86_64-NEXT:      rorx edx, eax, 0xb
// X86_64-NEXT:      xor ecx, edx
// X86_64-NEXT:      rorx eax, eax, 0x19
// X86_64-NEXT:      xor ecx, eax
// X86_64-NEXT:      add ecx, r8d
// X86_64-NEXT:      rorx eax, edi, 2
// X86_64-NEXT:      rorx edx, edi, 0xd
// X86_64-NEXT:      xor eax, edx
// X86_64-NEXT:      rorx edx, edi, 0x16
// X86_64-NEXT:      xor eax, edx
// X86_64-NEXT:      add eax, esi
// X86_64-NEXT:      add ecx, 0x428a2f98
// X86_64-NEXT:      add eax, ecx
// X86_64-NEXT:      add edi, ecx
// X86_64-NEXT:      shl rax, 0x20
// X86_64-NEXT:      or rax, rdi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// RUSTC-ASM-NEXT:      rorx eax, ecx, 6
// RUSTC-ASM-NEXT:      rorx r10d, ecx, 11
// RUSTC-ASM-NEXT:      xor r10d, eax
// RUSTC-ASM-NEXT:      rorx eax, ecx, 25
// RUSTC-ASM-NEXT:      xor eax, r10d
// RUSTC-ASM-NEXT:      and r8d, ecx
// RUSTC-ASM-NEXT:      andn ecx, ecx, r9d
// RUSTC-ASM-NEXT:      or ecx, r8d
// RUSTC-ASM-NEXT:      rorx r8d, edi, 2
// RUSTC-ASM-NEXT:      rorx r9d, edi, 13
// RUSTC-ASM-NEXT:      xor r9d, r8d
// RUSTC-ASM-NEXT:      rorx r8d, edi, 22
// RUSTC-ASM-NEXT:      xor r8d, r9d
// RUSTC-ASM-NEXT:      mov r9d, edx
// RUSTC-ASM-NEXT:      xor r9d, esi
// RUSTC-ASM-NEXT:      and r9d, edi
// RUSTC-ASM-NEXT:      and edx, esi
// RUSTC-ASM-NEXT:      xor r9d, edx
// RUSTC-ASM-NEXT:      add r9d, r8d
// RUSTC-ASM-NEXT:      mov edx, ecx
// RUSTC-ASM-NEXT:      add ecx, eax
// RUSTC-ASM-NEXT:      add edx, eax
// RUSTC-ASM-NEXT:      add edx, 1116352408
// RUSTC-ASM-NEXT:      add edx, r9d
// RUSTC-ASM-NEXT:      lea eax, [rdi + rcx]
// RUSTC-ASM-NEXT:      add eax, 1116352408
// RUSTC-ASM-NEXT:      shl rdx, 32
// RUSTC-ASM-NEXT:      or rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2700
// MCA-NEXT:      Total Cycles: 758
// MCA-NEXT:      Total uOps: 2700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.56
// MCA-NEXT:      IPC: 3.56
// MCA-NEXT:      Block RThroughput: 4.8
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 2800
// RUSTC-MCA-NEXT:      Total Cycles: 706
// RUSTC-MCA-NEXT:      Total uOps: 2800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.97
// RUSTC-MCA-NEXT:      IPC: 3.97
// RUSTC-MCA-NEXT:      Block RThroughput: 4.8
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// AARCH64-NEXT:      ror w7, w3, #6
// AARCH64-NEXT:      ror w9, w3, #11
// AARCH64-NEXT:      eor w11, w7, w9
// AARCH64-NEXT:      ror w13, w3, #25
// AARCH64-NEXT:      eor w15, w11, w13
// AARCH64-NEXT:      and w4, w4, w3
// AARCH64-NEXT:      mvn w3, w3
// AARCH64-NEXT:      and w3, w5, w3
// AARCH64-NEXT:      eor w3, w4, w3
// AARCH64-NEXT:      add w3, w15, w3
// AARCH64-NEXT:      movz x4, #12184
// AARCH64-NEXT:      movk x4, #17034, lsl #16
// AARCH64-NEXT:      add w3, w3, w4
// AARCH64-NEXT:      ror w4, w0, #2
// AARCH64-NEXT:      ror w5, w0, #13
// AARCH64-NEXT:      eor w4, w4, w5
// AARCH64-NEXT:      ror w5, w0, #22
// AARCH64-NEXT:      eor w4, w4, w5
// AARCH64-NEXT:      eor w5, w2, w1
// AARCH64-NEXT:      and w5, w0, w5
// AARCH64-NEXT:      and w1, w2, w1
// AARCH64-NEXT:      eor w1, w5, w1
// AARCH64-NEXT:      add w1, w4, w1
// AARCH64-NEXT:      add w1, w3, w1
// AARCH64-NEXT:      lsl x1, x1, #32
// AARCH64-NEXT:      add w0, w0, w3
// AARCH64-NEXT:      orr x0, x1, x0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x7, xzr
// AARCH64-NEXT:      mov x9, xzr
// AARCH64-NEXT:      mov x11, xzr
// AARCH64-NEXT:      mov x13, xzr
// AARCH64-NEXT:      mov x15, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// RUSTC-AARCH64-NEXT:      ror w8, w3, #6
// RUSTC-AARCH64-NEXT:      ror w9, w0, #2
// RUSTC-AARCH64-NEXT:      and w10, w4, w3
// RUSTC-AARCH64-NEXT:      bic w11, w5, w3
// RUSTC-AARCH64-NEXT:      eor w12, w2, w1
// RUSTC-AARCH64-NEXT:      and w13, w2, w1
// RUSTC-AARCH64-NEXT:      eor w8, w8, w3, ror #11
// RUSTC-AARCH64-NEXT:      eor w9, w9, w0, ror #13
// RUSTC-AARCH64-NEXT:      orr w10, w10, w11
// RUSTC-AARCH64-NEXT:      mov w11, #12184
// RUSTC-AARCH64-NEXT:      and w12, w12, w0
// RUSTC-AARCH64-NEXT:      eor w8, w8, w3, ror #25
// RUSTC-AARCH64-NEXT:      eor w9, w9, w0, ror #22
// RUSTC-AARCH64-NEXT:      movk w11, #17034, lsl #16
// RUSTC-AARCH64-NEXT:      eor w12, w12, w13
// RUSTC-AARCH64-NEXT:      add w10, w10, w11
// RUSTC-AARCH64-NEXT:      add w8, w10, w8
// RUSTC-AARCH64-NEXT:      add w9, w12, w9
// RUSTC-AARCH64-NEXT:      add w9, w9, w8
// RUSTC-AARCH64-NEXT:      add w8, w8, w0
// RUSTC-AARCH64-NEXT:      orr x0, x8, x9, lsl #32
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2700
// AARCH64-MCA-NEXT:      Total Cycles: 908
// AARCH64-MCA-NEXT:      Total uOps: 2700
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.97
// AARCH64-MCA-NEXT:      IPC: 2.97
// AARCH64-MCA-NEXT:      Block RThroughput: 9.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sha256_step:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 2100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 707
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 2100
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.97
// RUSTC-AARCH64-MCA-NEXT:      IPC: 2.97
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// FILECHECK-END RUSTC-AARCH64-MCA
