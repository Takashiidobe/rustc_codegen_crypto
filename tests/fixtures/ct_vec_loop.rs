pub unsafe fn ct_eq_bytes(a: *const u8, b: *const u8) -> bool {
    let mut diff: u8 = 0;
    let mut i: usize = 0;
    while i < 70 {
        diff |= unsafe { *a.add(i) ^ *b.add(i) };
        i += 1;
    }
    diff == 0
}

#[cfg(ct_driver)]
fn main() {
    let a = [0x42u8; 70];
    let mut b = [0x42u8; 70];
    println!("eq={}", unsafe { fixture::ct_eq_bytes(a.as_ptr(), b.as_ptr()) });
    b[0] = 0x43;
    println!("diff_first={}", unsafe { fixture::ct_eq_bytes(a.as_ptr(), b.as_ptr()) });
    b[0] = 0x42;
    b[69] = 0x43;
    println!("diff_tail={}", unsafe { fixture::ct_eq_bytes(a.as_ptr(), b.as_ptr()) });
}

// X86_64_CT-LABEL: {{.*}}ct_eq_bytes:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: vmovdqu xmm
// X86_64_CT: vpxor xmm
// X86_64_CT: vpor xmm
// X86_64_CT-DAG: vpextrq
// X86_64_CT-DAG: vmovq
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ct_eq_bytes:
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm0
// X86_64-NEXT:      mov rcx, 0x40
// X86_64-NEXT:      cmp rax, rcx
// X86_64-NEXT:      jae short 4
// X86_64-NEXT:      lea rdx, [rdi+rax]
// X86_64-NEXT:      vmovdqu xmm1, xmmword ptr [rdx]
// X86_64-NEXT:      lea rdx, [rsi+rax]
// X86_64-NEXT:      vpxor xmm1, xmm1, xmmword ptr [rdx]
// X86_64-NEXT:      vpor xmm0, xmm0, xmm1
// X86_64-NEXT:      lea rax, [rax+0x10]
// X86_64-NEXT:      jmp short 2
// X86_64-NEXT:      vmovq rcx, xmm0
// X86_64-NEXT:      vpextrq rdx, xmm0, 1
// X86_64-NEXT:      or rcx, rdx
// X86_64-NEXT:      mov rdx, rcx
// X86_64-NEXT:      shr rdx, 0x20
// X86_64-NEXT:      or rcx, rdx
// X86_64-NEXT:      mov rdx, rcx
// X86_64-NEXT:      shr rdx, 0x10
// X86_64-NEXT:      or rcx, rdx
// X86_64-NEXT:      mov rdx, rcx
// X86_64-NEXT:      shr rdx, 8
// X86_64-NEXT:      or rcx, rdx
// X86_64-NEXT:      movzx rcx, cl
// X86_64-NEXT:      cmp rax, 0x46
// X86_64-NEXT:      jae short 7
// X86_64-NEXT:      movzx rdx, byte ptr [rdi+rax]
// X86_64-NEXT:      movzx r8, byte ptr [rsi+rax]
// X86_64-NEXT:      xor rdx, r8
// X86_64-NEXT:      or rcx, rdx
// X86_64-NEXT:      add rax, 1
// X86_64-NEXT:      jmp short 5
// X86_64-NEXT:      test rcx, rcx
// X86_64-NEXT:      sete al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm0
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ct_eq_bytes:
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsi + 64]
// RUSTC-ASM-NEXT:      xor eax, dword ptr [rdi + 64]
// RUSTC-ASM-NEXT:      vmovd xmm0, eax
// RUSTC-ASM-NEXT:      vmovdqu ymm1, ymmword ptr [rsi]
// RUSTC-ASM-NEXT:      vmovdqu ymm2, ymmword ptr [rsi + 32]
// RUSTC-ASM-NEXT:      vpxor ymm2, ymm2, ymmword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      vpxor ymm1, ymm1, ymmword ptr [rdi]
// RUSTC-ASM-NEXT:      vpor ymm1, ymm2, ymm1
// RUSTC-ASM-NEXT:      vextracti128 xmm2, ymm1, 1
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm2
// RUSTC-ASM-NEXT:      vpshufd xmm2, xmm1, 238
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm2
// RUSTC-ASM-NEXT:      vpshufd xmm2, xmm1, 85
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm2
// RUSTC-ASM-NEXT:      vpsrld xmm2, xmm1, 16
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm2
// RUSTC-ASM-NEXT:      vpsrlw xmm2, xmm1, 8
// RUSTC-ASM-NEXT:      vpor xmm1, xmm1, xmm2
// RUSTC-ASM-NEXT:      vpmovzxbq xmm1, xmm1
// RUSTC-ASM-NEXT:      vpor xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vpsrld xmm1, xmm0, 16
// RUSTC-ASM-NEXT:      vpor xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vpsrlw xmm1, xmm0, 8
// RUSTC-ASM-NEXT:      vpor xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      movzx eax, byte ptr [rsi + 68]
// RUSTC-ASM-NEXT:      xor al, byte ptr [rdi + 68]
// RUSTC-ASM-NEXT:      vmovd ecx, xmm0
// RUSTC-ASM-NEXT:      movzx edx, byte ptr [rsi + 69]
// RUSTC-ASM-NEXT:      xor dl, byte ptr [rdi + 69]
// RUSTC-ASM-NEXT:      or al, cl
// RUSTC-ASM-NEXT:      or dl, al
// RUSTC-ASM-NEXT:      sete al
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ct_eq_bytes:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 3300
// RUSTC-MCA-NEXT:      Total Cycles: 871
// RUSTC-MCA-NEXT:      Total uOps: 4100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 4.71
// RUSTC-MCA-NEXT:      IPC: 3.79
// RUSTC-MCA-NEXT:      Block RThroughput: 6.8
// FILECHECK-END RUSTC-MCA
