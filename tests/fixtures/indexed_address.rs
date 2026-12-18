use std::arch::x86_64::{__m256i, _mm256_xor_si256};

#[repr(C)]
pub struct WordPair {
    pub first: u32,
    pub second: u32,
}

pub unsafe fn xor_words(words: *mut WordPair, mask: u32) {
    let mut i = 0;
    while i < 4 {
        unsafe { (*words.add(i)).second ^= mask };
        i += 1;
    }
}

#[target_feature(enable = "avx2")]
pub unsafe fn xor_blocks(blocks: *mut __m256i, mask: *const __m256i) {
    let mask = unsafe { *mask };
    let mut i = 0;
    while i < 4 {
        unsafe {
            let block = blocks.add(i);
            *block = _mm256_xor_si256(*block, mask);
        }
        i += 1;
    }
}

pub unsafe fn copy_blocks(output: *mut __m256i, input: *const __m256i) {
    let mut i = 0;
    while i < 4 {
        unsafe { *output.add(i) = *input.add(i) };
        i += 1;
    }
}

#[cfg(any(ct_driver, ct_timecop))]
fn words() -> [fixture::WordPair; 4] {
    std::array::from_fn(|i| fixture::WordPair { first: i as u32, second: (i as u32).wrapping_mul(0xabcd) })
}

#[cfg(any(ct_driver, ct_timecop))]
fn blocks() -> [__m256i; 4] {
    let words = std::array::from_fn::<_, 4, _>(|i| [i as u32; 8]);
    unsafe { std::mem::transmute(words) }
}

#[cfg(ct_driver)]
fn main() {
    let mut words = words();
    let mut blocks = blocks();
    let mut output = blocks;
    let vector_mask = unsafe { std::mem::transmute::<[u32; 8], __m256i>([0x1234; 8]) };
    unsafe {
        fixture::xor_words(words.as_mut_ptr(), 0x4321);
        fixture::xor_blocks(blocks.as_mut_ptr(), &vector_mask);
        fixture::copy_blocks(output.as_mut_ptr(), blocks.as_ptr());
    }
    println!("{:?}", words.map(|word| (word.first, word.second)));
    println!("{:?}", unsafe { std::mem::transmute::<_, [[u32; 8]; 4]>(output) });
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    let mut words = words();
    let mut blocks = blocks();
    let mut output = blocks;
    let mut scalar_mask = 0x4321;
    let mut vector_mask = unsafe { std::mem::transmute::<[u32; 8], __m256i>([0x1234; 8]) };
    timecop::secret(&mut words);
    timecop::secret(&mut blocks);
    timecop::secret(&mut scalar_mask);
    timecop::secret(&mut vector_mask);
    unsafe {
        fixture::xor_words(words.as_mut_ptr(), scalar_mask);
        fixture::xor_blocks(blocks.as_mut_ptr(), &vector_mask);
        fixture::copy_blocks(output.as_mut_ptr(), blocks.as_ptr());
    }
    timecop::observe(&mut words);
    timecop::observe(&mut blocks);
    timecop::observe(&mut output);
}

// X86_64_CT-LABEL: {{.*}}xor_blocks:
// X86_64_CT: vpxor ymm{{[0-9]+}}, ymm{{[0-9]+}}, ymmword ptr [{{[a-z0-9]+\+[a-z0-9]+}}]
// X86_64_CT-LABEL: {{.*}}copy_blocks:
// X86_64_CT: vmovdqu ymm{{[0-9]+}}, ymmword ptr [{{[a-z0-9]+\+[a-z0-9]+}}]
// X86_64_CT: vmovdqu ymmword ptr [{{[a-z0-9]+\+[a-z0-9]+}}], ymm{{[0-9]+}}
// X86_64_CT-LABEL: {{.*}}xor_words:
// X86_64_CT: {{mov|xor}} {{[a-z0-9]+}}, dword ptr [{{[a-z0-9]+\+[a-z0-9]+\*8\+4}}]
// X86_64_CT: mov dword ptr [{{[a-z0-9]+\+[a-z0-9]+\*8\+4}}], {{[a-z0-9]+}}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10xor_blocks:
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      vmovdqu ymm0, ymmword ptr [rsi]
// X86_64-NEXT:      vpxor ymm1, ymm0, ymmword ptr [rdi+r8]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+r8], ymm1
// X86_64-NEXT:      mov rax, 0x20
// X86_64-NEXT:      vpxor ymm1, ymm0, ymmword ptr [rdi+rax]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+rax], ymm1
// X86_64-NEXT:      mov rax, 0x40
// X86_64-NEXT:      vpxor ymm4, ymm0, ymmword ptr [rdi+rax]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+rax], ymm4
// X86_64-NEXT:      mov rax, 0x60
// X86_64-NEXT:      vpxor ymm9, ymm0, ymmword ptr [rdi+rax]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+rax], ymm9
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm0
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      vpxor xmm4, xmm4, xmm4
// X86_64-NEXT:      vpxor xmm9, xmm9, xmm9
// X86_64-NEXT:      vzeroupper
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11copy_blocks:
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      vmovdqu ymm0, ymmword ptr [rsi+r8]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+r8], ymm0
// X86_64-NEXT:      mov rax, 0x20
// X86_64-NEXT:      vmovdqu ymm0, ymmword ptr [rsi+rax]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+rax], ymm0
// X86_64-NEXT:      mov rax, 0x40
// X86_64-NEXT:      vmovdqu ymm2, ymmword ptr [rsi+rax]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+rax], ymm2
// X86_64-NEXT:      mov rax, 0x60
// X86_64-NEXT:      vmovdqu ymm7, ymmword ptr [rsi+rax]
// X86_64-NEXT:      vmovdqu ymmword ptr [rdi+rax], ymm7
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm0
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      vpxor xmm7, xmm7, xmm7
// X86_64-NEXT:      vzeroupper
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9xor_words:
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      mov r9, rsi
// X86_64-NEXT:      xor r9d, dword ptr [rdi+r8*8+4]
// X86_64-NEXT:      mov dword ptr [rdi+r8*8+4], r9d
// X86_64-NEXT:      mov rax, 1
// X86_64-NEXT:      mov rcx, rsi
// X86_64-NEXT:      xor ecx, dword ptr [rdi+rax*8+4]
// X86_64-NEXT:      mov dword ptr [rdi+rax*8+4], ecx
// X86_64-NEXT:      mov rax, 2
// X86_64-NEXT:      mov rcx, rsi
// X86_64-NEXT:      xor ecx, dword ptr [rdi+rax*8+4]
// X86_64-NEXT:      mov dword ptr [rdi+rax*8+4], ecx
// X86_64-NEXT:      mov rax, 3
// X86_64-NEXT:      xor esi, dword ptr [rdi+rax*8+4]
// X86_64-NEXT:      mov dword ptr [rdi+rax*8+4], esi
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10xor_blocks:
// RUSTC-ASM-NEXT:      vmovaps ymm0, ymmword ptr [rsi]
// RUSTC-ASM-NEXT:      vxorps ymm1, ymm0, ymmword ptr [rdi]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi], ymm1
// RUSTC-ASM-NEXT:      vxorps ymm1, ymm0, ymmword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi + 32], ymm1
// RUSTC-ASM-NEXT:      vxorps ymm1, ymm0, ymmword ptr [rdi + 64]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi + 64], ymm1
// RUSTC-ASM-NEXT:      vxorps ymm0, ymm0, ymmword ptr [rdi + 96]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi + 96], ymm0
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11copy_blocks:
// RUSTC-ASM-NEXT:      vmovaps ymm0, ymmword ptr [rsi]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi], ymm0
// RUSTC-ASM-NEXT:      vmovaps ymm0, ymmword ptr [rsi + 32]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi + 32], ymm0
// RUSTC-ASM-NEXT:      vmovaps ymm0, ymmword ptr [rsi + 64]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi + 64], ymm0
// RUSTC-ASM-NEXT:      vmovaps ymm0, ymmword ptr [rsi + 96]
// RUSTC-ASM-NEXT:      vmovaps ymmword ptr [rdi + 96], ymm0
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9xor_words:
// RUSTC-ASM-NEXT:      xor dword ptr [rdi + 4], esi
// RUSTC-ASM-NEXT:      xor dword ptr [rdi + 12], esi
// RUSTC-ASM-NEXT:      xor dword ptr [rdi + 20], esi
// RUSTC-ASM-NEXT:      xor dword ptr [rdi + 28], esi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10xor_blocks:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1400
// MCA-NEXT:      Total Cycles: 510
// MCA-NEXT:      Total uOps: 2500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.90
// MCA-NEXT:      IPC: 2.75
// MCA-NEXT:      Block RThroughput: 4.2
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11copy_blocks:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1300
// MCA-NEXT:      Total Cycles: 410
// MCA-NEXT:      Total uOps: 2000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.88
// MCA-NEXT:      IPC: 3.17
// MCA-NEXT:      Block RThroughput: 4.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9xor_words:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1500
// MCA-NEXT:      Total Cycles: 414
// MCA-NEXT:      Total uOps: 1900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.59
// MCA-NEXT:      IPC: 3.62
// MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10xor_blocks:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1000
// RUSTC-MCA-NEXT:      Total Cycles: 411
// RUSTC-MCA-NEXT:      Total uOps: 2100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 5.11
// RUSTC-MCA-NEXT:      IPC: 2.43
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11copy_blocks:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 900
// RUSTC-MCA-NEXT:      Total Cycles: 410
// RUSTC-MCA-NEXT:      Total uOps: 1600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.90
// RUSTC-MCA-NEXT:      IPC: 2.20
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9xor_words:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 409
// RUSTC-MCA-NEXT:      Total uOps: 1200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.93
// RUSTC-MCA-NEXT:      IPC: 0.98
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-MCA
