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

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_public_rounds(_1: u64, _2: u64, _3: u64) -> u64 {
// MIR-NEXT:      debug rounds => _1;
// MIR-NEXT:      debug acc => _2;
// MIR-NEXT:      debug key => _3;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: bool;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug i => _4;
// MIR-NEXT:          scope 2 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _4 = const 0_u64;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _4;
// MIR-NEXT:          _5 = Gt(copy _1, move _6);
// MIR-NEXT:          switchInt(move _5) -> [0: bb4, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy _4;
// MIR-NEXT:          _8 = BitXor(copy _3, move _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          _7 = ct_step(move _2, move _8) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _2 = move _7;
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = Add(copy _4, const 1_u64);
// MIR-NEXT:          _4 = move _10;
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = copy _2;
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn ct_step(_1: u64, _2: u64) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _3: u64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::rotate_left) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = Add(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = std::intrinsics::rotate_left::<u64>(move _1, const 7_u32) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          _0 = BitXor(move _3, move _4);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture16ct_public_rounds:
// ASM-NEXT:      push rbx
// ASM-NEXT:      push rbp
// ASM-NEXT:      push r12
// ASM-NEXT:      xor r12d, r12d
// ASM-NEXT:      mov rbp, rdi
// ASM-NEXT:      mov rdi, rsi
// ASM-NEXT:      cmp rbp, r12
// ASM-NEXT:      jbe short 4
// ASM-NEXT:      mov rbx, rdx
// ASM-NEXT:      mov rsi, rbx
// ASM-NEXT:      xor rsi, r12
// ASM-NEXT:      call _RNvCs{{[0-9A-Za-z]+}}_7fixture7ct_step
// ASM-NEXT:      add r12, 1
// ASM-NEXT:      mov rdx, rbx
// ASM-NEXT:      mov rdi, rax
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      vpxor xmm0, xmm0, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm4, xmm4, xmm4
// ASM-NEXT:      vpxor xmm5, xmm5, xmm5
// ASM-NEXT:      vpxor xmm6, xmm6, xmm6
// ASM-NEXT:      vpxor xmm7, xmm7, xmm7
// ASM-NEXT:      vpxor xmm8, xmm8, xmm8
// ASM-NEXT:      vpxor xmm9, xmm9, xmm9
// ASM-NEXT:      vpxor xmm10, xmm10, xmm10
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      vpxor xmm12, xmm12, xmm12
// ASM-NEXT:      vpxor xmm13, xmm13, xmm13
// ASM-NEXT:      vpxor xmm14, xmm14, xmm14
// ASM-NEXT:      vpxor xmm15, xmm15, xmm15
// ASM-NEXT:      pop r12
// ASM-NEXT:      pop rbp
// ASM-NEXT:      pop rbx
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7ct_step:
// ASM-NEXT:      add rsi, rdi
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      xor rax, rdi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
