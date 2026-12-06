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

// CT-LABEL: {{.*}}xor_blocks:
// CT: lea {{[a-z0-9]+}}, [{{[a-z0-9]+\+[a-z0-9]+}}]
// CT: vpxor ymm
// CT-LABEL: {{.*}}copy_blocks:
// CT: vmovdqu ymm{{[0-9]+}}, ymmword ptr [{{[a-z0-9]+\+[a-z0-9]+}}]
// CT: vmovdqu ymmword ptr [{{[a-z0-9]+\+[a-z0-9]+}}], ymm{{[0-9]+}}
// CT-LABEL: {{.*}}xor_words:
// CT: mov {{[a-z0-9]+}}, dword ptr [{{[a-z0-9]+\+[a-z0-9]+\*8\+4}}]
// CT: mov dword ptr [{{[a-z0-9]+\+[a-z0-9]+\*8\+4}}], {{[a-z0-9]+}}

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn xor_blocks(_1: *mut std::arch::x86_64::__m256i, _2: *const std::arch::x86_64::__m256i) -> () {
// MIR-NEXT:      debug blocks => _1;
// MIR-NEXT:      debug mask => _2;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let _3: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _5: bool;
// MIR-NEXT:      let mut _6: usize;
// MIR-NEXT:      let mut _8: usize;
// MIR-NEXT:      let mut _9: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _10: std::arch::x86_64::__m256i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug mask => _3;
// MIR-NEXT:          let mut _4: usize;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug i => _4;
// MIR-NEXT:              let _7: *mut std::arch::x86_64::__m256i;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug block => _7;
// MIR-NEXT:                  scope 4 (inlined std::arch::x86_64::_mm256_xor_si256) {
// MIR-NEXT:                      let mut _11: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                      let mut _12: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                      let mut _13: core::core_arch::simd::Simd<i64, 4>;
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy (*_2);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = const 0_usize;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _4;
// MIR-NEXT:          _5 = Lt(move _6, const 4_usize);
// MIR-NEXT:          switchInt(move _5) -> [0: bb4, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _4;
// MIR-NEXT:          _7 = std::ptr::mut_ptr::<impl *mut std::arch::x86_64::__m256i>::add(copy _1, move _8) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy (*_7);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = std::arch::x86_64::__m256i::as_i64x4(move _10) -> [return: bb5, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = std::arch::x86_64::__m256i::as_i64x4(copy _3) -> [return: bb6, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          _11 = std::intrinsics::simd::simd_xor::<core::core_arch::simd::Simd<i64, 4>>(move _12, move _13) -> [return: bb7, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          _9 = move _11 as std::arch::x86_64::__m256i (Transmute);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          (*_7) = move _9;
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          _4 = Add(copy _4, const 1_usize);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn copy_blocks(_1: *mut std::arch::x86_64::__m256i, _2: *const std::arch::x86_64::__m256i) -> () {
// MIR-NEXT:      debug output => _1;
// MIR-NEXT:      debug input => _2;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _3: usize;
// MIR-NEXT:      let mut _4: bool;
// MIR-NEXT:      let mut _5: usize;
// MIR-NEXT:      let mut _6: std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _7: *const std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _8: usize;
// MIR-NEXT:      let mut _9: *mut std::arch::x86_64::__m256i;
// MIR-NEXT:      let mut _10: usize;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug i => _3;
// MIR-NEXT:          scope 2 (inlined #[track_caller] std::ptr::const_ptr::<impl *const std::arch::x86_64::__m256i>::add) {
// MIR-NEXT:          }
// MIR-NEXT:          scope 3 (inlined #[track_caller] std::ptr::mut_ptr::<impl *mut std::arch::x86_64::__m256i>::add) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = const 0_usize;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _3;
// MIR-NEXT:          _4 = Lt(move _5, const 4_usize);
// MIR-NEXT:          switchInt(move _4) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _3;
// MIR-NEXT:          _7 = Offset(copy _2, copy _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _6 = copy (*_7);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _3;
// MIR-NEXT:          _9 = Offset(copy _1, copy _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          (*_9) = move _6;
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _3 = Add(copy _3, const 1_usize);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn xor_words(_1: *mut WordPair, _2: u32) -> () {
// MIR-NEXT:      debug words => _1;
// MIR-NEXT:      debug mask => _2;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let mut _3: usize;
// MIR-NEXT:      let mut _4: bool;
// MIR-NEXT:      let mut _5: usize;
// MIR-NEXT:      let mut _6: *mut WordPair;
// MIR-NEXT:      let mut _7: usize;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug i => _3;
// MIR-NEXT:          scope 2 (inlined #[track_caller] std::ptr::mut_ptr::<impl *mut WordPair>::add) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = const 0_usize;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _3;
// MIR-NEXT:          _4 = Lt(move _5, const 4_usize);
// MIR-NEXT:          switchInt(move _4) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _3;
// MIR-NEXT:          _6 = Offset(copy _1, copy _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          ((*_6).1: u32) = BitXor(copy _2, copy ((*_6).1: u32));
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _3 = Add(copy _3, const 1_usize);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10xor_blocks:
// ASM-NEXT:      vmovdqu ymm10, ymmword ptr [rsi]
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      cmp rax, 4
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx rcx, cl
// ASM-NEXT:      test rcx, rcx
// ASM-NEXT:      jne short 3
// ASM-NEXT:      jmp short 8
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      shl rcx, 5
// ASM-NEXT:      lea rcx, [rdi+rcx]
// ASM-NEXT:      vmovdqu ymm0, ymmword ptr [rcx]
// ASM-NEXT:      vmovdqa ymm1, ymm10
// ASM-NEXT:      vpxor ymm0, ymm0, ymm1
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      vmovdqu ymmword ptr [rcx], ymm0
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11copy_blocks:
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      cmp rax, 4
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx rcx, cl
// ASM-NEXT:      test rcx, rcx
// ASM-NEXT:      jne short 3
// ASM-NEXT:      jmp short 4
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      shl rcx, 5
// ASM-NEXT:      vmovdqu ymm5, ymmword ptr [rsi+rcx]
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      vmovdqu ymmword ptr [rdi+rcx], ymm5
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      vzeroupper
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9xor_words:
// ASM-NEXT:      mov r9d, esi
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      cmp rax, 4
// ASM-NEXT:      setb cl
// ASM-NEXT:      movzx rcx, cl
// ASM-NEXT:      test rcx, rcx
// ASM-NEXT:      jne short 3
// ASM-NEXT:      jmp short 4
// ASM-NEXT:      mov ecx, dword ptr [rdi+rax*8+4]
// ASM-NEXT:      mov rdx, r9
// ASM-NEXT:      xor edx, ecx
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      add rcx, 1
// ASM-NEXT:      mov dword ptr [rdi+rax*8+4], edx
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
