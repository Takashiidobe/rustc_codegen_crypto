#![feature(register_tool)]
#![register_tool(crypto)]

#[crypto::constant_time]
fn ct_step(a: u64, b: u64) -> u64 {
    a.wrapping_add(b) ^ a.rotate_left(7)
}

#[crypto::constant_time]
pub fn ct_public_rounds(#[crypto::public] rounds: u64, mut acc: u64, key: u64) -> u64 {
    let mut i = 0u64;
    while i < rounds {
        acc = ct_step(acc, key ^ i);
        i = i.wrapping_add(1);
    }
    acc
}

#[cfg(ct_driver)]
fn main() {
    for rounds in [0, 1, 4, 8] {
        println!(
            "{rounds} -> {:#x}",
            fixture::ct_public_rounds(rounds, 0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210)
        );
    }
}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_public_rounds:
// X86_64-NEXT:      push rbx
// X86_64-NEXT:      push rbp
// X86_64-NEXT:      push r12
// X86_64-NEXT:      xor r12d, r12d
// X86_64-NEXT:      mov rbp, rdi
// X86_64-NEXT:      mov rdi, rsi
// X86_64-NEXT:      cmp rbp, r12
// X86_64-NEXT:      jbe short 4
// X86_64-NEXT:      mov rbx, rdx
// X86_64-NEXT:      mov rsi, rbx
// X86_64-NEXT:      xor rsi, r12
// X86_64-NEXT:      call _RNvCs{{[0-9A-Za-z]+}}_7fixture7ct_step
// X86_64-NEXT:      add r12, 1
// X86_64-NEXT:      mov rdx, rbx
// X86_64-NEXT:      mov rdi, rax
// X86_64-NEXT:      jmp short 2
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      pxor xmm0, xmm0
// X86_64-NEXT:      pxor xmm1, xmm1
// X86_64-NEXT:      pxor xmm2, xmm2
// X86_64-NEXT:      pxor xmm3, xmm3
// X86_64-NEXT:      pxor xmm4, xmm4
// X86_64-NEXT:      pxor xmm5, xmm5
// X86_64-NEXT:      pxor xmm6, xmm6
// X86_64-NEXT:      pxor xmm7, xmm7
// X86_64-NEXT:      pxor xmm8, xmm8
// X86_64-NEXT:      pxor xmm9, xmm9
// X86_64-NEXT:      pxor xmm10, xmm10
// X86_64-NEXT:      pxor xmm11, xmm11
// X86_64-NEXT:      pxor xmm12, xmm12
// X86_64-NEXT:      pxor xmm13, xmm13
// X86_64-NEXT:      pxor xmm14, xmm14
// X86_64-NEXT:      pxor xmm15, xmm15
// X86_64-NEXT:      pop r12
// X86_64-NEXT:      pop rbp
// X86_64-NEXT:      pop rbx
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7ct_step:
// X86_64-NEXT:      add rsi, rdi
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      xor rax, rdi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_public_rounds:
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      test rdi, rdi
// RUSTC-ASM-NEXT:      je .LBB0_5
// RUSTC-ASM-NEXT:      mov ecx, edi
// RUSTC-ASM-NEXT:      and ecx, 3
// RUSTC-ASM-NEXT:      cmp rdi, 4
// RUSTC-ASM-NEXT:      jae .LBB0_6
// RUSTC-ASM-NEXT:      xor esi, esi
// RUSTC-ASM-NEXT:      jmp .LBB0_4
// RUSTC-ASM-NEXT:  .LBB0_6:
// RUSTC-ASM-NEXT:      and rdi, -4
// RUSTC-ASM-NEXT:      xor esi, esi
// RUSTC-ASM-NEXT:  .LBB0_7:
// RUSTC-ASM-NEXT:      mov r8, rsi
// RUSTC-ASM-NEXT:      xor r8, rdx
// RUSTC-ASM-NEXT:      add r8, rax
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      xor rax, r8
// RUSTC-ASM-NEXT:      lea r8, [rsi + 1]
// RUSTC-ASM-NEXT:      xor r8, rdx
// RUSTC-ASM-NEXT:      add r8, rax
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      xor rax, r8
// RUSTC-ASM-NEXT:      lea r8, [rsi + 2]
// RUSTC-ASM-NEXT:      xor r8, rdx
// RUSTC-ASM-NEXT:      add r8, rax
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      xor rax, r8
// RUSTC-ASM-NEXT:      lea r8, [rsi + 3]
// RUSTC-ASM-NEXT:      xor r8, rdx
// RUSTC-ASM-NEXT:      add r8, rax
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      xor rax, r8
// RUSTC-ASM-NEXT:      add rsi, 4
// RUSTC-ASM-NEXT:      cmp rsi, rdi
// RUSTC-ASM-NEXT:      jne .LBB0_7
// RUSTC-ASM-NEXT:      test rcx, rcx
// RUSTC-ASM-NEXT:      je .LBB0_5
// RUSTC-ASM-NEXT:  .LBB0_4:
// RUSTC-ASM-NEXT:      mov rdi, rsi
// RUSTC-ASM-NEXT:      xor rdi, rdx
// RUSTC-ASM-NEXT:      add rdi, rax
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      xor rax, rdi
// RUSTC-ASM-NEXT:      inc rsi
// RUSTC-ASM-NEXT:      dec rcx
// RUSTC-ASM-NEXT:      jne .LBB0_4
// RUSTC-ASM-NEXT:  .LBB0_5:
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7ct_step:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 400
// MCA-NEXT:      Total Cycles: 105
// MCA-NEXT:      Total uOps: 400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.81
// MCA-NEXT:      IPC: 3.81
// MCA-NEXT:      Block RThroughput: 0.8
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END RUSTC-MCA
