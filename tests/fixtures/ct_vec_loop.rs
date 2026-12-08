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

// CT-LABEL: {{.*}}ct_eq_bytes:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// CT: vmovdqu xmm
// CT: vpxor xmm
// CT: vpor xmm
// CT-DAG: vpextrq
// CT-DAG: vmovq
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_eq_bytes(_1: *const u8, _2: *const u8) -> bool {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _3: u8;
// MIR-NEXT:      let mut _5: bool;
// MIR-NEXT:      let mut _6: usize;
// MIR-NEXT:      let mut _7: u8;
// MIR-NEXT:      let mut _8: u8;
// MIR-NEXT:      let mut _9: *const u8;
// MIR-NEXT:      let mut _10: usize;
// MIR-NEXT:      let mut _11: u8;
// MIR-NEXT:      let mut _12: *const u8;
// MIR-NEXT:      let mut _13: usize;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug diff => _3;
// MIR-NEXT:          let mut _4: usize;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug i => _4;
// MIR-NEXT:              scope 3 (inlined #[track_caller] std::ptr::const_ptr::<impl *const u8>::add) {
// MIR-NEXT:              }
// MIR-NEXT:              scope 4 (inlined #[track_caller] std::ptr::const_ptr::<impl *const u8>::add) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _3 = const 0_u8;
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = const 0_usize;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _4;
// MIR-NEXT:          _5 = Lt(move _6, const 70_usize);
// MIR-NEXT:          switchInt(move _5) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _4;
// MIR-NEXT:          _9 = Offset(copy _1, copy _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          _8 = copy (*_9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _4;
// MIR-NEXT:          _12 = Offset(copy _2, copy _13);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          _11 = copy (*_12);
// MIR-NEXT:          _7 = BitXor(move _8, move _11);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _3 = BitOr(copy _3, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          _4 = Add(copy _4, const 1_usize);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = Eq(move _3, const 0_u8);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ct_eq_bytes:
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      vpxor xmm0, xmm0, xmm0
// ASM-NEXT:      mov rcx, 0x40
// ASM-NEXT:      cmp rax, rcx
// ASM-NEXT:      jae short 4
// ASM-NEXT:      lea rdx, [rdi+rax]
// ASM-NEXT:      vmovdqu xmm1, xmmword ptr [rdx]
// ASM-NEXT:      lea rdx, [rsi+rax]
// ASM-NEXT:      vpxor xmm1, xmm1, xmmword ptr [rdx]
// ASM-NEXT:      vpor xmm0, xmm0, xmm1
// ASM-NEXT:      lea rax, [rax+0x10]
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      vmovq rcx, xmm0
// ASM-NEXT:      vpextrq rdx, xmm0, 1
// ASM-NEXT:      or rcx, rdx
// ASM-NEXT:      mov rdx, rcx
// ASM-NEXT:      shr rdx, 0x20
// ASM-NEXT:      or rcx, rdx
// ASM-NEXT:      mov rdx, rcx
// ASM-NEXT:      shr rdx, 0x10
// ASM-NEXT:      or rcx, rdx
// ASM-NEXT:      mov rdx, rcx
// ASM-NEXT:      shr rdx, 8
// ASM-NEXT:      or rcx, rdx
// ASM-NEXT:      movzx rcx, cl
// ASM-NEXT:      cmp rax, 0x46
// ASM-NEXT:      jae short 7
// ASM-NEXT:      movzx rdx, byte ptr [rdi+rax]
// ASM-NEXT:      movzx r8, byte ptr [rsi+rax]
// ASM-NEXT:      xor rdx, r8
// ASM-NEXT:      or rcx, rdx
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      jmp short 5
// ASM-NEXT:      test rcx, rcx
// ASM-NEXT:      sete al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      vpxor xmm0, xmm0, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ct_eq_bytes:
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsi + 64]
// RUSTC-ASM-NEXT:      xor eax, dword ptr [rdi + 64]
// RUSTC-ASM-NEXT:      movd xmm0, eax
// RUSTC-ASM-NEXT:      movdqu xmm1, xmmword ptr [rsi]
// RUSTC-ASM-NEXT:      movdqu xmm2, xmmword ptr [rsi + 16]
// RUSTC-ASM-NEXT:      movdqu xmm3, xmmword ptr [rsi + 32]
// RUSTC-ASM-NEXT:      movdqu xmm4, xmmword ptr [rsi + 48]
// RUSTC-ASM-NEXT:      movdqu xmm5, xmmword ptr [rdi]
// RUSTC-ASM-NEXT:      pxor xmm5, xmm1
// RUSTC-ASM-NEXT:      movdqu xmm1, xmmword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      pxor xmm1, xmm2
// RUSTC-ASM-NEXT:      movdqu xmm2, xmmword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      pxor xmm2, xmm3
// RUSTC-ASM-NEXT:      por xmm2, xmm5
// RUSTC-ASM-NEXT:      movdqu xmm3, xmmword ptr [rdi + 48]
// RUSTC-ASM-NEXT:      pxor xmm3, xmm4
// RUSTC-ASM-NEXT:      por xmm3, xmm1
// RUSTC-ASM-NEXT:      por xmm3, xmm2
// RUSTC-ASM-NEXT:      pshufd xmm1, xmm3, 238
// RUSTC-ASM-NEXT:      por xmm1, xmm3
// RUSTC-ASM-NEXT:      pshufd xmm2, xmm1, 85
// RUSTC-ASM-NEXT:      por xmm2, xmm1
// RUSTC-ASM-NEXT:      movdqa xmm1, xmm2
// RUSTC-ASM-NEXT:      psrld xmm1, 16
// RUSTC-ASM-NEXT:      por xmm1, xmm2
// RUSTC-ASM-NEXT:      movdqa xmm2, xmm1
// RUSTC-ASM-NEXT:      psrlw xmm2, 8
// RUSTC-ASM-NEXT:      por xmm2, xmm1
// RUSTC-ASM-NEXT:      pxor xmm1, xmm1
// RUSTC-ASM-NEXT:      punpcklbw xmm2, xmm1
// RUSTC-ASM-NEXT:      punpcklwd xmm2, xmm1
// RUSTC-ASM-NEXT:      punpckldq xmm2, xmm1
// RUSTC-ASM-NEXT:      por xmm2, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm0, xmm2
// RUSTC-ASM-NEXT:      psrld xmm0, 16
// RUSTC-ASM-NEXT:      por xmm0, xmm2
// RUSTC-ASM-NEXT:      movdqa xmm1, xmm0
// RUSTC-ASM-NEXT:      psrlw xmm1, 8
// RUSTC-ASM-NEXT:      por xmm1, xmm0
// RUSTC-ASM-NEXT:      movzx eax, byte ptr [rsi + 68]
// RUSTC-ASM-NEXT:      xor al, byte ptr [rdi + 68]
// RUSTC-ASM-NEXT:      movd ecx, xmm1
// RUSTC-ASM-NEXT:      movzx edx, byte ptr [rsi + 69]
// RUSTC-ASM-NEXT:      xor dl, byte ptr [rdi + 69]
// RUSTC-ASM-NEXT:      or al, cl
// RUSTC-ASM-NEXT:      or dl, al
// RUSTC-ASM-NEXT:      sete al
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ct_eq_bytes:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 4700
// RUSTC-MCA-NEXT:      Total Cycles: 1262
// RUSTC-MCA-NEXT:      Total uOps: 5000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.96
// RUSTC-MCA-NEXT:      IPC: 3.72
// RUSTC-MCA-NEXT:      Block RThroughput: 8.3
// FILECHECK-END RUSTC-MCA
