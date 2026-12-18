#[inline(always)]
fn rotr64(x: u64, k: u32) -> u64 {
    (x >> k) | (x << (64 - k))
}

#[inline(always)]
fn fblamka(x: u64, y: u64) -> u64 {
    let x32 = (x as u32) as u64;
    let y32 = (y as u32) as u64;
    x.wrapping_add(y).wrapping_add(2u64.wrapping_mul(x32.wrapping_mul(y32)))
}

// Argon2 GB mixing step (fBlaMka + rotates over 64-bit state words).
pub fn argon2_gb(mut a: u64, mut b: u64, mut c: u64, mut d: u64) -> u64 {
    a = fblamka(a, b);
    d = rotr64(d ^ a, 32);
    c = fblamka(c, d);
    b = rotr64(b ^ c, 24);
    a = fblamka(a, b);
    d = rotr64(d ^ a, 16);
    c = fblamka(c, d);
    b = rotr64(b ^ c, 63);
    a ^ b ^ c ^ d
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x1234_5678_9abc_def0, 0xfedc_ba98_7654_3210, 0xdead_beef_cafe_babe, 0x0102_0304_0506_0708),
        (0, 1, 2, 3),
        (u64::MAX, 0x0000_0000_ffff_ffff, 0x8000_0000_0000_0000, u64::MAX),
    ];
    for (a, b, c, d) in cases {
        println!("{a:#x} {b:#x} {c:#x} {d:#x} -> {:#x}", fixture::argon2_gb(a, b, c, d));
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
    observe(&mut fixture::argon2_gb(a, b, c, d));
}

// X86_64_CT-LABEL: {{.*}}argon2_gb:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: {{rol|ror}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// X86_64-NEXT:      mov eax, edi
// X86_64-NEXT:      add rdi, rsi
// X86_64-NEXT:      mov r8d, esi
// X86_64-NEXT:      imul rax, r8
// X86_64-NEXT:      mov r8d, edx
// X86_64-NEXT:      shl rax, 1
// X86_64-NEXT:      add rdi, rax
// X86_64-NEXT:      xor rcx, rdi
// X86_64-NEXT:      mov eax, edi
// X86_64-NEXT:      rol rcx, 0x20
// X86_64-NEXT:      add rdx, rcx
// X86_64-NEXT:      mov r9d, ecx
// X86_64-NEXT:      imul r8, r9
// X86_64-NEXT:      shl r8, 1
// X86_64-NEXT:      add rdx, r8
// X86_64-NEXT:      xor rsi, rdx
// X86_64-NEXT:      mov r8d, edx
// X86_64-NEXT:      rol rsi, 0x28
// X86_64-NEXT:      add rdi, rsi
// X86_64-NEXT:      mov r9d, esi
// X86_64-NEXT:      imul rax, r9
// X86_64-NEXT:      shl rax, 1
// X86_64-NEXT:      add rdi, rax
// X86_64-NEXT:      xor rcx, rdi
// X86_64-NEXT:      rol rcx, 0x30
// X86_64-NEXT:      add rdx, rcx
// X86_64-NEXT:      mov eax, ecx
// X86_64-NEXT:      imul r8, rax
// X86_64-NEXT:      shl r8, 1
// X86_64-NEXT:      add rdx, r8
// X86_64-NEXT:      xor rsi, rdx
// X86_64-NEXT:      rol rsi, 1
// X86_64-NEXT:      xor rdi, rsi
// X86_64-NEXT:      xor rdi, rdx
// X86_64-NEXT:      mov rax, rdi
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
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// RUSTC-ASM-NEXT:      mov r8d, esi
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      add rax, rax
// RUSTC-ASM-NEXT:      imul rax, r8
// RUSTC-ASM-NEXT:      add rax, rsi
// RUSTC-ASM-NEXT:      add rax, rdi
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 32
// RUSTC-ASM-NEXT:      mov edi, ecx
// RUSTC-ASM-NEXT:      lea r8, [rcx + rdx]
// RUSTC-ASM-NEXT:      mov edx, edx
// RUSTC-ASM-NEXT:      add rdx, rdx
// RUSTC-ASM-NEXT:      imul rdx, rdi
// RUSTC-ASM-NEXT:      add rdx, r8
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      rol rsi, 40
// RUSTC-ASM-NEXT:      mov edi, esi
// RUSTC-ASM-NEXT:      lea r8, [rsi + rax]
// RUSTC-ASM-NEXT:      mov eax, eax
// RUSTC-ASM-NEXT:      add rax, rax
// RUSTC-ASM-NEXT:      imul rax, rdi
// RUSTC-ASM-NEXT:      add rax, r8
// RUSTC-ASM-NEXT:      xor rcx, rax
// RUSTC-ASM-NEXT:      rol rcx, 48
// RUSTC-ASM-NEXT:      mov edi, ecx
// RUSTC-ASM-NEXT:      lea r8, [rcx + rdx]
// RUSTC-ASM-NEXT:      mov edx, edx
// RUSTC-ASM-NEXT:      add rdx, rdx
// RUSTC-ASM-NEXT:      imul rdx, rdi
// RUSTC-ASM-NEXT:      add rdx, r8
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      rol rsi
// RUSTC-ASM-NEXT:      xor rax, rcx
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      xor rax, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 3600
// MCA-NEXT:      Total Cycles: 3505
// MCA-NEXT:      Total uOps: 3700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.06
// MCA-NEXT:      IPC: 1.03
// MCA-NEXT:      Block RThroughput: 6.2
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 3500
// RUSTC-MCA-NEXT:      Total Cycles: 3005
// RUSTC-MCA-NEXT:      Total uOps: 3600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.20
// RUSTC-MCA-NEXT:      IPC: 1.16
// RUSTC-MCA-NEXT:      Block RThroughput: 6.0
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// AARCH64-NEXT:      mov x4, x3
// AARCH64-NEXT:      add x5, x0, x1
// AARCH64-NEXT:      mov w3, w0
// AARCH64-NEXT:      mov w0, w1
// AARCH64-NEXT:      mov x6, x1
// AARCH64-NEXT:      mul x0, x3, x0
// AARCH64-NEXT:      lsl x0, x0, #1
// AARCH64-NEXT:      add x3, x5, x0
// AARCH64-NEXT:      mov x0, x4
// AARCH64-NEXT:      eor x0, x0, x3
// AARCH64-NEXT:      ror x1, x0, #32
// AARCH64-NEXT:      add x0, x2, x1
// AARCH64-NEXT:      mov w2, w2
// AARCH64-NEXT:      mov w4, w1
// AARCH64-NEXT:      mul x2, x2, x4
// AARCH64-NEXT:      lsl x2, x2, #1
// AARCH64-NEXT:      add x2, x0, x2
// AARCH64-NEXT:      mov x0, x6
// AARCH64-NEXT:      eor x0, x0, x2
// AARCH64-NEXT:      ror x0, x0, #24
// AARCH64-NEXT:      add x4, x3, x0
// AARCH64-NEXT:      mov w3, w3
// AARCH64-NEXT:      mov w5, w0
// AARCH64-NEXT:      mul x3, x3, x5
// AARCH64-NEXT:      lsl x3, x3, #1
// AARCH64-NEXT:      add x3, x4, x3
// AARCH64-NEXT:      eor x1, x1, x3
// AARCH64-NEXT:      ror x1, x1, #16
// AARCH64-NEXT:      add x4, x2, x1
// AARCH64-NEXT:      mov w2, w2
// AARCH64-NEXT:      mov w5, w1
// AARCH64-NEXT:      mul x2, x2, x5
// AARCH64-NEXT:      lsl x2, x2, #1
// AARCH64-NEXT:      add x2, x4, x2
// AARCH64-NEXT:      eor x0, x0, x2
// AARCH64-NEXT:      ror x0, x0, #63
// AARCH64-NEXT:      eor x0, x3, x0
// AARCH64-NEXT:      eor x0, x0, x2
// AARCH64-NEXT:      eor x0, x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// RUSTC-AARCH64-NEXT:      ubfiz x8, x0, #1, #32
// RUSTC-AARCH64-NEXT:      mov w9, w1
// RUSTC-AARCH64-NEXT:      add x10, x1, x0
// RUSTC-AARCH64-NEXT:      madd x8, x8, x9, x10
// RUSTC-AARCH64-NEXT:      ubfiz x10, x2, #1, #32
// RUSTC-AARCH64-NEXT:      eor x9, x8, x3
// RUSTC-AARCH64-NEXT:      ror x9, x9, #32
// RUSTC-AARCH64-NEXT:      mov w11, w9
// RUSTC-AARCH64-NEXT:      add x12, x9, x2
// RUSTC-AARCH64-NEXT:      madd x10, x10, x11, x12
// RUSTC-AARCH64-NEXT:      ubfiz x12, x8, #1, #32
// RUSTC-AARCH64-NEXT:      eor x11, x10, x1
// RUSTC-AARCH64-NEXT:      ror x11, x11, #24
// RUSTC-AARCH64-NEXT:      mov w13, w11
// RUSTC-AARCH64-NEXT:      add x8, x11, x8
// RUSTC-AARCH64-NEXT:      madd x8, x12, x13, x8
// RUSTC-AARCH64-NEXT:      ubfiz x12, x10, #1, #32
// RUSTC-AARCH64-NEXT:      eor x9, x8, x9
// RUSTC-AARCH64-NEXT:      ror x9, x9, #16
// RUSTC-AARCH64-NEXT:      mov w13, w9
// RUSTC-AARCH64-NEXT:      add x10, x9, x10
// RUSTC-AARCH64-NEXT:      madd x10, x12, x13, x10
// RUSTC-AARCH64-NEXT:      eor x11, x10, x11
// RUSTC-AARCH64-NEXT:      eor x9, x9, x10
// RUSTC-AARCH64-NEXT:      eor x8, x8, x11, ror #63
// RUSTC-AARCH64-NEXT:      eor x0, x8, x9
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 3900
// AARCH64-MCA-NEXT:      Total Cycles: 3904
// AARCH64-MCA-NEXT:      Total uOps: 3900
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.00
// AARCH64-MCA-NEXT:      IPC: 1.00
// AARCH64-MCA-NEXT:      Block RThroughput: 13.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9argon2_gb:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 2600
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 2903
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 2600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.90
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.90
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 12.0
// FILECHECK-END RUSTC-AARCH64-MCA
