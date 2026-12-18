// ChaCha20 ARX quarter-round over four 32-bit state words.
pub fn chacha20_qr(mut a: u32, mut b: u32, mut c: u32, mut d: u32) -> u64 {
    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(16);
    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(12);
    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(8);
    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(7);
    (((a ^ c) as u64) << 32) | ((b ^ d) as u64)
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x1111_1111, 0x0102_0304, 0x9b8d_6f43, 0x0123_4567),
        (0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574),
        (0, 0, 0, 0),
        (u32::MAX, 1, u32::MAX >> 1, 0xdead_beef),
    ];
    for (a, b, c, d) in cases {
        println!("{a:#x} {b:#x} {c:#x} {d:#x} -> {:#x}", fixture::chacha20_qr(a, b, c, d));
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567, u32::MAX, 2, 3];
    secret(&mut state);
    let [a, b, c, d] = state;
    observe(&mut fixture::chacha20_qr(a, b, c, d));
}

// X86_64_CT-LABEL: {{.*}}chacha20_qr:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: rol
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// X86_64-NEXT:      add edi, esi
// X86_64-NEXT:      xor ecx, edi
// X86_64-NEXT:      rol ecx, 0x10
// X86_64-NEXT:      add edx, ecx
// X86_64-NEXT:      xor esi, edx
// X86_64-NEXT:      rol esi, 0xc
// X86_64-NEXT:      add edi, esi
// X86_64-NEXT:      xor ecx, edi
// X86_64-NEXT:      rol ecx, 8
// X86_64-NEXT:      add edx, ecx
// X86_64-NEXT:      xor esi, edx
// X86_64-NEXT:      xor edi, edx
// X86_64-NEXT:      rol esi, 7
// X86_64-NEXT:      xor esi, ecx
// X86_64-NEXT:      shl rdi, 0x20
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      or rax, rsi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 16
// RUSTC-ASM-NEXT:      add edx, ecx
// RUSTC-ASM-NEXT:      xor esi, edx
// RUSTC-ASM-NEXT:      rol esi, 12
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 8
// RUSTC-ASM-NEXT:      add edx, ecx
// RUSTC-ASM-NEXT:      xor esi, edx
// RUSTC-ASM-NEXT:      rol esi, 7
// RUSTC-ASM-NEXT:      xor edx, edi
// RUSTC-ASM-NEXT:      shl rdx, 32
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      lea rax, [rsi + rdx]
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1700
// MCA-NEXT:      Total Cycles: 1304
// MCA-NEXT:      Total uOps: 1700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.30
// MCA-NEXT:      IPC: 1.30
// MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1600
// RUSTC-MCA-NEXT:      Total Cycles: 1304
// RUSTC-MCA-NEXT:      Total uOps: 1600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.23
// RUSTC-MCA-NEXT:      IPC: 1.23
// RUSTC-MCA-NEXT:      Block RThroughput: 2.7
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// AARCH64-NEXT:      add w5, w1, w0
// AARCH64-NEXT:      eor w0, w3, w5
// AARCH64-NEXT:      ror w3, w0, #16
// AARCH64-NEXT:      add w2, w2, w3
// AARCH64-NEXT:      eor w0, w1, w2
// AARCH64-NEXT:      ror w0, w0, #20
// AARCH64-NEXT:      add w4, w5, w0
// AARCH64-NEXT:      eor w1, w3, w4
// AARCH64-NEXT:      ror w1, w1, #24
// AARCH64-NEXT:      add w3, w2, w1
// AARCH64-NEXT:      eor w2, w4, w3
// AARCH64-NEXT:      lsl x2, x2, #32
// AARCH64-NEXT:      eor w0, w0, w3
// AARCH64-NEXT:      ror w0, w0, #25
// AARCH64-NEXT:      eor w0, w0, w1
// AARCH64-NEXT:      orr x0, x2, x0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// RUSTC-AARCH64-NEXT:      add w8, w1, w0
// RUSTC-AARCH64-NEXT:      eor w9, w3, w8
// RUSTC-AARCH64-NEXT:      ror w9, w9, #16
// RUSTC-AARCH64-NEXT:      add w10, w9, w2
// RUSTC-AARCH64-NEXT:      eor w11, w10, w1
// RUSTC-AARCH64-NEXT:      ror w11, w11, #20
// RUSTC-AARCH64-NEXT:      add w8, w11, w8
// RUSTC-AARCH64-NEXT:      eor w9, w8, w9
// RUSTC-AARCH64-NEXT:      ror w9, w9, #24
// RUSTC-AARCH64-NEXT:      add w10, w9, w10
// RUSTC-AARCH64-NEXT:      eor w11, w10, w11
// RUSTC-AARCH64-NEXT:      eor w8, w10, w8
// RUSTC-AARCH64-NEXT:      eor w9, w9, w11, ror #25
// RUSTC-AARCH64-NEXT:      orr x0, x9, x8, lsl #32
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1600
// AARCH64-MCA-NEXT:      Total Cycles: 1403
// AARCH64-MCA-NEXT:      Total uOps: 1600
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.14
// AARCH64-MCA-NEXT:      IPC: 1.14
// AARCH64-MCA-NEXT:      Block RThroughput: 5.3
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1303
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.07
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.07
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 4.7
// FILECHECK-END RUSTC-AARCH64-MCA
