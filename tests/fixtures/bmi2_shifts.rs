pub fn shl32(x: u32, count: u32) -> u32 {
    x << count
}
pub fn shr32(x: u32, count: u32) -> u32 {
    x >> count
}
pub fn sar32(x: i32, count: u32) -> i64 {
    (x >> count) as i64
}
pub fn shl64(x: u64, count: u32) -> u64 {
    x << count
}
pub fn shr64(x: u64, count: u32) -> u64 {
    x >> count
}
pub fn sar64(x: i64, count: u32) -> i64 {
    x >> count
}
pub fn shl8(x: u8, count: u32) -> u64 {
    (x << count) as u64
}
pub fn sar16(x: i16, count: u32) -> i64 {
    (x >> count) as i64
}

#[cfg(ct_driver)]
fn main() {
    #[cfg(target_arch = "x86_64")]
    if !is_x86_feature_detected!("bmi2") {
        return;
    }
    for x in [0, 1, 0x8000_0000_8000_8081, u64::MAX] {
        for c in [0, 1, 7, 8, 15, 16, 31, 32, 63, 64, 65, u32::MAX] {
            println!(
                "{:?}",
                (
                    fixture::shl32(x as u32, c),
                    fixture::shr32(x as u32, c),
                    fixture::sar32(x as i32, c),
                    fixture::shl64(x, c),
                    fixture::shr64(x, c),
                    fixture::sar64(x as i64, c),
                    fixture::shl8(x as u8, c),
                    fixture::sar16(x as i16, c),
                )
            );
        }
    }
}

// X86_64_CT-NOT: {{(shl|shr|sar) [^,]+, cl}}
// X86_64_CT-DAG: shlx
// X86_64_CT-DAG: shrx
// X86_64_CT-DAG: sarx
// X86_64_CT-NOT: {{(shl|shr|sar) [^,]+, cl}}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// X86_64-NEXT:      mov r9d, esi
// X86_64-NEXT:      movzx r8, dil
// X86_64-NEXT:      and r9, 7
// X86_64-NEXT:      shlx eax, r8d, r9d
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// X86_64-NEXT:      mov r9d, esi
// X86_64-NEXT:      movsx r8, di
// X86_64-NEXT:      and r9, 0xf
// X86_64-NEXT:      sarx eax, r8d, r9d
// X86_64-NEXT:      movsx rax, ax
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// X86_64-NEXT:      movsxd rdi, edi
// X86_64-NEXT:      sarx r9d, edi, esi
// X86_64-NEXT:      movsxd rax, r9d
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// X86_64-NEXT:      sarx rax, rdi, rsi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// X86_64-NEXT:      shlx eax, edi, esi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// X86_64-NEXT:      shlx rax, rdi, rsi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// X86_64-NEXT:      shrx eax, edi, esi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// X86_64-NEXT:      shrx rax, rdi, rsi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// RUSTC-ASM-NEXT:      mov ecx, esi
// RUSTC-ASM-NEXT:      and cl, 7
// RUSTC-ASM-NEXT:      shl dil, cl
// RUSTC-ASM-NEXT:      movzx eax, dil
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// RUSTC-ASM-NEXT:      movsx eax, di
// RUSTC-ASM-NEXT:      and sil, 15
// RUSTC-ASM-NEXT:      sarx eax, eax, esi
// RUSTC-ASM-NEXT:      cdqe
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// RUSTC-ASM-NEXT:      sarx eax, edi, esi
// RUSTC-ASM-NEXT:      cdqe
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// RUSTC-ASM-NEXT:      sarx rax, rdi, rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// RUSTC-ASM-NEXT:      shlx eax, edi, esi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// RUSTC-ASM-NEXT:      shlx rax, rdi, rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// RUSTC-ASM-NEXT:      shrx eax, edi, esi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// RUSTC-ASM-NEXT:      shrx rax, rdi, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 500
// MCA-NEXT:      Total Cycles: 130
// MCA-NEXT:      Total uOps: 500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.85
// MCA-NEXT:      IPC: 3.85
// MCA-NEXT:      Block RThroughput: 1.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 500
// MCA-NEXT:      Total Cycles: 130
// MCA-NEXT:      Total uOps: 500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.85
// MCA-NEXT:      IPC: 3.85
// MCA-NEXT:      Block RThroughput: 1.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 105
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.86
// MCA-NEXT:      IPC: 2.86
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 306
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.96
// RUSTC-MCA-NEXT:      IPC: 1.31
// RUSTC-MCA-NEXT:      Block RThroughput: 1.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 105
// RUSTC-MCA-NEXT:      Total uOps: 400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.81
// RUSTC-MCA-NEXT:      IPC: 3.81
// RUSTC-MCA-NEXT:      Block RThroughput: 0.8
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 54
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.70
// RUSTC-MCA-NEXT:      IPC: 3.70
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// AARCH64-NEXT:      uxtb w2, w0
// AARCH64-NEXT:      mov w0, w1
// AARCH64-NEXT:      movz x1, #7
// AARCH64-NEXT:      and x3, x0, x1
// AARCH64-NEXT:      lsl w0, w2, w3
// AARCH64-NEXT:      uxtb w1, w0
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// AARCH64-NEXT:      sxth x2, w0
// AARCH64-NEXT:      mov w0, w1
// AARCH64-NEXT:      movz x1, #15
// AARCH64-NEXT:      and x3, x0, x1
// AARCH64-NEXT:      asr w0, w2, w3
// AARCH64-NEXT:      sxth x1, w0
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// AARCH64-NEXT:      sxtw x2, w0
// AARCH64-NEXT:      movz x0, #31
// AARCH64-NEXT:      and w3, w1, w0
// AARCH64-NEXT:      asr w0, w2, w3
// AARCH64-NEXT:      sxtw x1, w0
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// AARCH64-NEXT:      movz x2, #63
// AARCH64-NEXT:      and x3, x1, x2
// AARCH64-NEXT:      asr x1, x0, x3
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// AARCH64-NEXT:      movz x2, #31
// AARCH64-NEXT:      and w3, w1, w2
// AARCH64-NEXT:      lsl w1, w0, w3
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// AARCH64-NEXT:      movz x2, #63
// AARCH64-NEXT:      and x3, x1, x2
// AARCH64-NEXT:      lsl x1, x0, x3
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// AARCH64-NEXT:      movz x2, #31
// AARCH64-NEXT:      and w3, w1, w2
// AARCH64-NEXT:      lsr w1, w0, w3
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// AARCH64-NEXT:      movz x2, #63
// AARCH64-NEXT:      and x3, x1, x2
// AARCH64-NEXT:      lsr x1, x0, x3
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// RUSTC-AARCH64-NEXT:      and x8, x1, #0x7
// RUSTC-AARCH64-NEXT:      lsl w8, w0, w8
// RUSTC-AARCH64-NEXT:      and x0, x8, #0xff
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// RUSTC-AARCH64-NEXT:      sxth w8, w0
// RUSTC-AARCH64-NEXT:      and x9, x1, #0xf
// RUSTC-AARCH64-NEXT:      asr w8, w8, w9
// RUSTC-AARCH64-NEXT:      sxtw x0, w8
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// RUSTC-AARCH64-NEXT:      asr w8, w0, w1
// RUSTC-AARCH64-NEXT:      sxtw x0, w8
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// RUSTC-AARCH64-NEXT:      asr x0, x0, x1
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// RUSTC-AARCH64-NEXT:      lsl w0, w0, w1
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// RUSTC-AARCH64-NEXT:      lsl x0, x0, x1
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// RUSTC-AARCH64-NEXT:      lsr w0, w0, w1
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// RUSTC-AARCH64-NEXT:      lsr x0, x0, x1
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 700
// AARCH64-MCA-NEXT:      Total Cycles: 404
// AARCH64-MCA-NEXT:      Total uOps: 700
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.73
// AARCH64-MCA-NEXT:      IPC: 1.73
// AARCH64-MCA-NEXT:      Block RThroughput: 2.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 700
// AARCH64-MCA-NEXT:      Total Cycles: 404
// AARCH64-MCA-NEXT:      Total uOps: 700
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.73
// AARCH64-MCA-NEXT:      IPC: 1.73
// AARCH64-MCA-NEXT:      Block RThroughput: 2.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 600
// AARCH64-MCA-NEXT:      Total Cycles: 404
// AARCH64-MCA-NEXT:      Total uOps: 600
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.49
// AARCH64-MCA-NEXT:      IPC: 1.49
// AARCH64-MCA-NEXT:      Block RThroughput: 2.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 400
// AARCH64-MCA-NEXT:      Total Cycles: 205
// AARCH64-MCA-NEXT:      Total uOps: 400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.95
// AARCH64-MCA-NEXT:      IPC: 1.95
// AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 400
// AARCH64-MCA-NEXT:      Total Cycles: 205
// AARCH64-MCA-NEXT:      Total uOps: 400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.95
// AARCH64-MCA-NEXT:      IPC: 1.95
// AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 400
// AARCH64-MCA-NEXT:      Total Cycles: 205
// AARCH64-MCA-NEXT:      Total uOps: 400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.95
// AARCH64-MCA-NEXT:      IPC: 1.95
// AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 400
// AARCH64-MCA-NEXT:      Total Cycles: 205
// AARCH64-MCA-NEXT:      Total uOps: 400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.95
// AARCH64-MCA-NEXT:      IPC: 1.95
// AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 400
// AARCH64-MCA-NEXT:      Total Cycles: 205
// AARCH64-MCA-NEXT:      Total uOps: 400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.95
// AARCH64-MCA-NEXT:      IPC: 1.95
// AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 300
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 204
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 300
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.47
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.47
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 303
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.32
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.32
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 200
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 203
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.7
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 103
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 100
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.97
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.97
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 103
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 100
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.97
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.97
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 103
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 100
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.97
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.97
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 103
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 100
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.97
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.97
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 103
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 100
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.97
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.97
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.3
// FILECHECK-END RUSTC-AARCH64-MCA
