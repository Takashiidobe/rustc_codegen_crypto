pub struct Words {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub d: u64,
}

pub fn mix9(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64, i: u64) -> Words {
    Words {
        a: a ^ e,
        b: b ^ f,
        c: c ^ g,
        d: d.wrapping_add(h) ^ i,
    }
}

#[cfg(ct_driver)]
fn main() {
    let w = fixture::mix9(1, 2, 4, 8, 16, 32, 64, 128, 256);
    println!("{:?}", [w.a, w.b, w.c, w.d]);
}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// X86_64-NEXT:      xor rsi, r9
// X86_64-NEXT:      mov qword ptr [rdi], rsi
// X86_64-NEXT:      xor rdx, qword ptr [rsp+8]
// X86_64-NEXT:      mov qword ptr [rdi+8], rdx
// X86_64-NEXT:      xor rcx, qword ptr [rsp+0x10]
// X86_64-NEXT:      mov qword ptr [rdi+0x10], rcx
// X86_64-NEXT:      add r8, qword ptr [rsp+0x18]
// X86_64-NEXT:      xor r8, qword ptr [rsp+0x20]
// X86_64-NEXT:      mov qword ptr [rdi+0x18], r8
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      xor rdx, qword ptr [rsp + 8]
// RUSTC-ASM-NEXT:      xor rcx, qword ptr [rsp + 16]
// RUSTC-ASM-NEXT:      add r8, qword ptr [rsp + 24]
// RUSTC-ASM-NEXT:      xor rsi, r9
// RUSTC-ASM-NEXT:      xor r8, qword ptr [rsp + 32]
// RUSTC-ASM-NEXT:      mov qword ptr [rdi], rsi
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 8], rdx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 16], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 24], r8
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1000
// MCA-NEXT:      Total Cycles: 408
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.43
// MCA-NEXT:      IPC: 2.45
// MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1000
// RUSTC-MCA-NEXT:      Total Cycles: 408
// RUSTC-MCA-NEXT:      Total uOps: 1400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.43
// RUSTC-MCA-NEXT:      IPC: 2.45
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// AARCH64-NEXT:      eor x9, x0, x4
// AARCH64-NEXT:      str x9, [x8, #0]
// AARCH64-NEXT:      eor x0, x1, x5
// AARCH64-NEXT:      str x0, [x8, #8]
// AARCH64-NEXT:      eor x0, x2, x6
// AARCH64-NEXT:      str x0, [x8, #16]
// AARCH64-NEXT:      ldr x0, [sp, #0]
// AARCH64-NEXT:      add x1, x3, x7
// AARCH64-NEXT:      eor x2, x0, x1
// AARCH64-NEXT:      str x2, [x8, #24]
// AARCH64-NEXT:      mov x0, xzr
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x7, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      mov x9, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-AARCH64-NEXT:      ldr x10, [sp]
// RUSTC-AARCH64-NEXT:      eor x9, x4, x0
// RUSTC-AARCH64-NEXT:      eor x11, x5, x1
// RUSTC-AARCH64-NEXT:      add x12, x7, x3
// RUSTC-AARCH64-NEXT:      stp x9, x11, [x8]
// RUSTC-AARCH64-NEXT:      eor x9, x6, x2
// RUSTC-AARCH64-NEXT:      eor x10, x10, x12
// RUSTC-AARCH64-NEXT:      stp x9, x10, [x8, #16]
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1000
// AARCH64-MCA-NEXT:      Total Cycles: 506
// AARCH64-MCA-NEXT:      Total uOps: 1400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.77
// AARCH64-MCA-NEXT:      IPC: 1.98
// AARCH64-MCA-NEXT:      Block RThroughput: 4.7
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 800
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 504
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.38
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.59
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-AARCH64-MCA
