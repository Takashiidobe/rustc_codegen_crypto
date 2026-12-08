#![feature(register_tool)]
#![register_tool(crypto)]

pub fn bswap32(x: u32) -> u32 {
    x.swap_bytes()
}

pub fn bswap64(x: u64) -> u64 {
    x.swap_bytes()
}

pub fn load_be32(p: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*p)
}

pub fn load_be64(p: &[u8; 8]) -> u64 {
    u64::from_be_bytes(*p)
}

pub fn ct_lookup_16(table: *const u32, idx: u64) -> u32 {
    let mut acc = 0u32;
    let mut i = 0u64;
    while i < 16 {
        let mask = ((i == idx) as u32).wrapping_neg();
        let val = unsafe { *table.add(i as usize) };
        acc |= val & mask;
        i += 1;
    }
    acc
}

#[crypto::constant_time(unroll, no_branches)]
pub fn unrolled_rounds(mut x: u64) -> u64 {
    let mut i = 0u64;
    while i < 10 {
        x = x.wrapping_add(i).rotate_left(7);
        i += 1;
    }
    x
}

#[cfg(ct_driver)]
fn main() {
    println!("bswap32: {:#x}", fixture::bswap32(0x1234_5678));
    println!("bswap64: {:#x}", fixture::bswap64(0x0123_4567_89ab_cdef));
    println!("be32: {:#x}", fixture::load_be32(&[0xde, 0xad, 0xbe, 0xef]));
    println!("be64: {:#x}", fixture::load_be64(&[1, 2, 3, 4, 5, 6, 7, 8]));

    let table: [u32; 16] = [
        10, 21, 32, 43, 54, 65, 76, 87, 98, 109, 120, 131, 142, 153, 164, 175,
    ];
    for idx in 0..16u64 {
        println!("lookup[{idx}]={}", fixture::ct_lookup_16(table.as_ptr(), idx));
    }
    println!("unrolled={:#x}", fixture::unrolled_rounds(0xfeed_face_cafe_babe));
}

// CT-LABEL: {{.*}}ct_lookup_16:
// CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: vpcmpeqd xmm
// CT: vpand xmm
// CT: vpor xmm
// CT: ret

// CT-LABEL: {{.*}}unrolled_rounds:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret

// CT-LABEL: {{.*}}bswap32:
// CT: bswap
// CT: ret

// CT-LABEL: {{.*}}bswap64:
// CT: bswap
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_lookup_16(_1: *const u32, _2: u64) -> u32 {
// MIR-NEXT:      debug table => _1;
// MIR-NEXT:      debug idx => _2;
// MIR-NEXT:      let mut _0: u32;
// MIR-NEXT:      let mut _4: bool;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _7: u32;
// MIR-NEXT:      let mut _8: bool;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _11: *const u32;
// MIR-NEXT:      let mut _12: usize;
// MIR-NEXT:      let mut _13: u64;
// MIR-NEXT:      let mut _14: u32;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug acc => _0;
// MIR-NEXT:          let mut _3: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug i => _3;
// MIR-NEXT:              let _6: u32;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug mask => _6;
// MIR-NEXT:                  let _10: u32;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug val => _10;
// MIR-NEXT:                  }
// MIR-NEXT:                  scope 7 (inlined #[track_caller] std::ptr::const_ptr::<impl *const u32>::add) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 5 (inlined core::num::<impl u32>::wrapping_neg) {
// MIR-NEXT:                  scope 6 (inlined core::num::<impl u32>::wrapping_sub) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = const 0_u32;
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = const 0_u64;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _3;
// MIR-NEXT:          _4 = Lt(move _5, const 16_u64);
// MIR-NEXT:          switchInt(move _4) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = copy _3;
// MIR-NEXT:          _8 = Eq(copy _2, move _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          _7 = move _8 as u32 (IntToInt);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _6 = Sub(const 0_u32, copy _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = copy _3;
// MIR-NEXT:          _12 = move _13 as usize (IntToInt);
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          _11 = Offset(copy _1, copy _12);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          _10 = copy (*_11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = BitAnd(copy _6, copy _10);
// MIR-NEXT:          _0 = BitOr(copy _0, move _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _3 = Add(copy _3, const 1_u64);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn unrolled_rounds(_1: u64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _2: u64;
// MIR-NEXT:      let mut _3: bool;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug i => _2;
// MIR-NEXT:          scope 2 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:          }
// MIR-NEXT:          scope 3 (inlined core::num::<impl u64>::rotate_left) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = const 0_u64;
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy _2;
// MIR-NEXT:          _3 = Lt(move _4, const 10_u64);
// MIR-NEXT:          switchInt(move _3) -> [0: bb3, otherwise: bb2];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _2;
// MIR-NEXT:          _5 = Add(copy _1, copy _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _1 = std::intrinsics::rotate_left::<u64>(move _5, const 7_u32) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          _0 = copy _1;
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _2 = Add(copy _2, const 1_u64);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          goto -> bb1;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn bswap32(_1: u32) -> u32 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u32;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u32>::swap_bytes) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = std::intrinsics::bswap::<u32>(move _1) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn bswap64(_1: u64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::swap_bytes) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = std::intrinsics::bswap::<u64>(move _1) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn load_be32(_1: &[u8; 4]) -> u32 {
// MIR-NEXT:      debug p => _1;
// MIR-NEXT:      let mut _0: u32;
// MIR-NEXT:      let mut _2: [u8; 4];
// MIR-NEXT:      scope 1 (inlined core::num::<impl u32>::from_be_bytes) {
// MIR-NEXT:          let mut _3: u32;
// MIR-NEXT:          scope 2 (inlined core::num::<impl u32>::from_ne_bytes) {
// MIR-NEXT:          }
// MIR-NEXT:          scope 3 (inlined core::num::<impl u32>::from_be) {
// MIR-NEXT:              scope 4 (inlined core::num::<impl u32>::swap_bytes) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = copy (*_1);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy _2 as u32 (Transmute);
// MIR-NEXT:          _0 = std::intrinsics::bswap::<u32>(move _3) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn load_be64(_1: &[u8; 8]) -> u64 {
// MIR-NEXT:      debug p => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _2: [u8; 8];
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::from_be_bytes) {
// MIR-NEXT:          let mut _3: u64;
// MIR-NEXT:          scope 2 (inlined core::num::<impl u64>::from_ne_bytes) {
// MIR-NEXT:          }
// MIR-NEXT:          scope 3 (inlined core::num::<impl u64>::from_be) {
// MIR-NEXT:              scope 4 (inlined core::num::<impl u64>::swap_bytes) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = copy (*_1);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = copy _2 as u64 (Transmute);
// MIR-NEXT:          _0 = std::intrinsics::bswap::<u64>(move _3) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12ct_lookup_16:
// ASM-NEXT:      vmovd xmm0, esi
// ASM-NEXT:      vpbroadcastd xmm0, xmm0
// ASM-NEXT:      vmovdqa xmm1, xmmword ptr [rip + .Lcrypto_const1]
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vmovdqa xmm3, xmmword ptr [rip + .Lcrypto_const0]
// ASM-NEXT:      cmp r8, 0x10
// ASM-NEXT:      jae short 4
// ASM-NEXT:      vpcmpeqd xmm8, xmm3, xmm0
// ASM-NEXT:      vpaddd xmm3, xmm3, xmm1
// ASM-NEXT:      vpand xmm11, xmm8, xmmword ptr [rdi]
// ASM-NEXT:      vpor xmm2, xmm2, xmm11
// ASM-NEXT:      lea r8, [r8+4]
// ASM-NEXT:      add rdi, 0x10
// ASM-NEXT:      jmp short 2
// ASM-NEXT:      vmovq rax, xmm2
// ASM-NEXT:      vpextrq rcx, xmm2, 1
// ASM-NEXT:      or rax, rcx
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      shr rcx, 0x20
// ASM-NEXT:      or eax, ecx
// ASM-NEXT:      vpxor xmm0, xmm0, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm8, xmm8, xmm8
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rdi, 1
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rdi, 2
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rdi, 3
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rdi, 4
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      mov rax, 5
// ASM-NEXT:      add rdi, 5
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      add rdi, rax
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      add rdi, rax
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      add rdi, rax
// ASM-NEXT:      add rax, 1
// ASM-NEXT:      rol rdi, 7
// ASM-NEXT:      add rdi, rax
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      rol rax, 7
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// ASM-NEXT:      mov eax, edi
// ASM-NEXT:      bswap eax
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      bswap rax
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// ASM-NEXT:      mov eax, dword ptr [rdi]
// ASM-NEXT:      bswap eax
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// ASM-NEXT:      mov rax, qword ptr [rdi]
// ASM-NEXT:      bswap rax
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12ct_lookup_16:
// RUSTC-ASM-NEXT:      movq xmm0, rsi
// RUSTC-ASM-NEXT:      pshufd xmm0, xmm0, 68
// RUSTC-ASM-NEXT:      movdqa xmm2, xmmword ptr [rip + .LCPI0_0]
// RUSTC-ASM-NEXT:      pcmpeqd xmm2, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm1, xmmword ptr [rip + .LCPI0_1]
// RUSTC-ASM-NEXT:      pcmpeqd xmm1, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm3, xmm1
// RUSTC-ASM-NEXT:      shufps xmm3, xmm2, 221
// RUSTC-ASM-NEXT:      shufps xmm1, xmm2, 136
// RUSTC-ASM-NEXT:      andps xmm1, xmm3
// RUSTC-ASM-NEXT:      movdqa xmm3, xmmword ptr [rip + .LCPI0_2]
// RUSTC-ASM-NEXT:      pcmpeqd xmm3, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm2, xmmword ptr [rip + .LCPI0_3]
// RUSTC-ASM-NEXT:      pcmpeqd xmm2, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm4, xmm2
// RUSTC-ASM-NEXT:      shufps xmm4, xmm3, 221
// RUSTC-ASM-NEXT:      shufps xmm2, xmm3, 136
// RUSTC-ASM-NEXT:      andps xmm2, xmm4
// RUSTC-ASM-NEXT:      movdqa xmm3, xmmword ptr [rip + .LCPI0_4]
// RUSTC-ASM-NEXT:      pcmpeqd xmm3, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm4, xmmword ptr [rip + .LCPI0_5]
// RUSTC-ASM-NEXT:      pcmpeqd xmm4, xmm0
// RUSTC-ASM-NEXT:      movdqa xmm5, xmm4
// RUSTC-ASM-NEXT:      shufps xmm5, xmm3, 221
// RUSTC-ASM-NEXT:      shufps xmm4, xmm3, 136
// RUSTC-ASM-NEXT:      andps xmm4, xmm5
// RUSTC-ASM-NEXT:      movdqa xmm3, xmmword ptr [rip + .LCPI0_6]
// RUSTC-ASM-NEXT:      pcmpeqd xmm3, xmm0
// RUSTC-ASM-NEXT:      pcmpeqd xmm0, xmmword ptr [rip + .LCPI0_7]
// RUSTC-ASM-NEXT:      movdqa xmm5, xmm0
// RUSTC-ASM-NEXT:      shufps xmm5, xmm3, 221
// RUSTC-ASM-NEXT:      shufps xmm0, xmm3, 136
// RUSTC-ASM-NEXT:      andps xmm0, xmm5
// RUSTC-ASM-NEXT:      movups xmm3, xmmword ptr [rdi]
// RUSTC-ASM-NEXT:      andps xmm3, xmm4
// RUSTC-ASM-NEXT:      movups xmm4, xmmword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      andps xmm4, xmm1
// RUSTC-ASM-NEXT:      movups xmm1, xmmword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      andps xmm1, xmm0
// RUSTC-ASM-NEXT:      orps xmm1, xmm3
// RUSTC-ASM-NEXT:      movups xmm0, xmmword ptr [rdi + 48]
// RUSTC-ASM-NEXT:      andps xmm0, xmm2
// RUSTC-ASM-NEXT:      orps xmm0, xmm4
// RUSTC-ASM-NEXT:      orps xmm0, xmm1
// RUSTC-ASM-NEXT:      pshufd xmm1, xmm0, 238
// RUSTC-ASM-NEXT:      por xmm1, xmm0
// RUSTC-ASM-NEXT:      pshufd xmm0, xmm1, 85
// RUSTC-ASM-NEXT:      por xmm0, xmm1
// RUSTC-ASM-NEXT:      movd eax, xmm0
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// RUSTC-ASM-NEXT:      rol rdi, 7
// RUSTC-ASM-NEXT:      lea rax, [rdi + 1]
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 2
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 3
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 4
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 5
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 6
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 7
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 8
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 9
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      bswap eax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      bswap rax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi]
// RUSTC-ASM-NEXT:      bswap eax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// RUSTC-ASM-NEXT:      mov rax, qword ptr [rdi]
// RUSTC-ASM-NEXT:      bswap rax
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2500
// MCA-NEXT:      Total Cycles: 1805
// MCA-NEXT:      Total uOps: 2500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.39
// MCA-NEXT:      IPC: 1.39
// MCA-NEXT:      Block RThroughput: 5.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 54
// MCA-NEXT:      Total uOps: 200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.70
// MCA-NEXT:      IPC: 3.70
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 80
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.75
// MCA-NEXT:      IPC: 2.50
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 58
// MCA-NEXT:      Total uOps: 200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.45
// MCA-NEXT:      IPC: 3.45
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 59
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 5.08
// MCA-NEXT:      IPC: 3.39
// MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12ct_lookup_16:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 4900
// RUSTC-MCA-NEXT:      Total Cycles: 1389
// RUSTC-MCA-NEXT:      Total uOps: 5000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.60
// RUSTC-MCA-NEXT:      IPC: 3.53
// RUSTC-MCA-NEXT:      Block RThroughput: 12.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1900
// RUSTC-MCA-NEXT:      Total Cycles: 511
// RUSTC-MCA-NEXT:      Total uOps: 1900
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.72
// RUSTC-MCA-NEXT:      IPC: 3.72
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 54
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.70
// RUSTC-MCA-NEXT:      IPC: 3.70
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 80
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.75
// RUSTC-MCA-NEXT:      IPC: 2.50
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 58
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.45
// RUSTC-MCA-NEXT:      IPC: 3.45
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 59
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 5.08
// RUSTC-MCA-NEXT:      IPC: 3.39
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END RUSTC-MCA
