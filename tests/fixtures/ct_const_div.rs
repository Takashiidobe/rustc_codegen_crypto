pub fn udiv64_3(x: u64) -> u64 {
    x / 3
}

pub fn urem64_251(x: u64) -> u64 {
    x % 251
}

pub fn udiv32_10(x: u32) -> u32 {
    x / 10
}

pub fn urem8_7(x: u8) -> u8 {
    x % 7
}

pub fn sdiv64_3(x: i64) -> i64 {
    x / 3
}

pub fn sdiv64_neg5(x: i64) -> i64 {
    x / -5
}

pub fn srem32_4(x: i32) -> i32 {
    x % 4
}

pub fn is_mod3_one(x: u64) -> bool {
    (x % 3) == 1
}

pub fn is_div_by_3(x: u64) -> bool {
    (x % 3) == 0
}

pub fn is_not_div_by_6(x: u64) -> bool {
    (x % 6) != 0
}

pub fn is_div_by_7_u32(x: u32) -> bool {
    (x % 7) == 0
}

#[cfg(ct_driver)]
fn main() {
    for x in [0u64, 1, 2, 3, 6, 9, 12, 250, 251, 252, 1000, u64::MAX / 2, u64::MAX - 1, u64::MAX] {
        println!(
            "u64 {x}: div3={} rem251={} mod3_one={} div_by_3={} not_div_by_6={}",
            fixture::udiv64_3(x),
            fixture::urem64_251(x),
            fixture::is_mod3_one(x),
            fixture::is_div_by_3(x),
            fixture::is_not_div_by_6(x),
        );
    }
    for x in [0u32, 6, 7, 9, 10, 11, 14, 12345, u32::MAX] {
        println!("u32 {x}: div10={} div_by_7={}", fixture::udiv32_10(x), fixture::is_div_by_7_u32(x));
    }
    for x in [0u8, 6, 7, 8, 255] {
        println!("u8 {x}: rem7={}", fixture::urem8_7(x));
    }
    for x in [i64::MIN, i64::MIN + 1, -10, -3, -1, 0, 1, 3, 10, i64::MAX] {
        println!(
            "i64 {x}: div3={} div_neg5={}",
            fixture::sdiv64_3(x),
            fixture::sdiv64_neg5(x),
        );
    }
    for x in [i32::MIN, -7, -4, -3, -1, 0, 1, 3, 4, 7, i32::MAX] {
        println!("i32 {x}: rem4={}", fixture::srem32_4(x));
    }
}

// CT-LABEL: {{.*}}is_div_by_3:
// CT-NOT: {{^[[:space:]]+(div|idiv|mulx|j[a-z]+)[[:space:]]}}
// CT: imul
// CT: cmp
// CT: setbe
// CT: ret

// CT-LABEL: {{.*}}udiv64_3:
// CT-NOT: {{^[[:space:]]+(div|idiv|j[a-z]+)[[:space:]]}}
// CT: mul
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn urem64_251(_1: u64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Rem(copy _1, const 251_u64);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn is_div_by_3(_1: u64) -> bool {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _2: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = Rem(copy _1, const 3_u64);
// MIR-NEXT:          _0 = Eq(move _2, const 0_u64);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn is_mod3_one(_1: u64) -> bool {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _2: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = Rem(copy _1, const 3_u64);
// MIR-NEXT:          _0 = Eq(move _2, const 1_u64);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sdiv64_neg5(_1: i64) -> i64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: i64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Div(copy _1, const -5_i64);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn is_div_by_7_u32(_1: u32) -> bool {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _2: u32;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = Rem(copy _1, const 7_u32);
// MIR-NEXT:          _0 = Eq(move _2, const 0_u32);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn is_not_div_by_6(_1: u64) -> bool {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let mut _2: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          _2 = Rem(copy _1, const 6_u64);
// MIR-NEXT:          _0 = Ne(move _2, const 0_u64);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn urem8_7(_1: u8) -> u8 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u8;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Rem(copy _1, const 7_u8);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sdiv64_3(_1: i64) -> i64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: i64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Div(copy _1, const 3_i64);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn srem32_4(_1: i32) -> i32 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: i32;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Rem(copy _1, const 4_i32);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn udiv64_3(_1: u64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Div(copy _1, const 3_u64);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn udiv32_10(_1: u32) -> u32 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u32;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Div(copy _1, const 10_u32);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// ASM-NEXT:      mov rdx, 0x5197f7d73404147
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      mul rdx
// ASM-NEXT:      mov rsi, rdi
// ASM-NEXT:      sub rsi, rdx
// ASM-NEXT:      shr rsi, 1
// ASM-NEXT:      add rsi, rdx
// ASM-NEXT:      shr rsi, 7
// ASM-NEXT:      mov rcx, 0xfb
// ASM-NEXT:      imul rsi, rcx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      sub rax, rsi
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// ASM-NEXT:      mov rdx, 0xaaaaaaaaaaaaaaab
// ASM-NEXT:      imul rdi, rdx
// ASM-NEXT:      mov r9, 0x5555555555555555
// ASM-NEXT:      cmp rdi, r9
// ASM-NEXT:      setbe al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// ASM-NEXT:      mov rdx, 0x5555555555555556
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      mul rdx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      sub rax, rdx
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      add rax, rdx
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      lea rax, [rax+rax*2]
// ASM-NEXT:      sub rdi, rax
// ASM-NEXT:      cmp rdi, 1
// ASM-NEXT:      sete al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// ASM-NEXT:      mov rdx, rdi
// ASM-NEXT:      neg rdx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      cmp rdi, 0
// ASM-NEXT:      cmovl rax, rdx
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      mov r9, 0x999999999999999a
// ASM-NEXT:      mul r9
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      sub rax, rdx
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      add rax, rdx
// ASM-NEXT:      shr rax, 2
// ASM-NEXT:      sar rdi, 0x3f
// ASM-NEXT:      xor rax, rdi
// ASM-NEXT:      sub rax, rdi
// ASM-NEXT:      neg rax
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// ASM-NEXT:      mov edi, edi
// ASM-NEXT:      mov r8, 0xb6db6db7
// ASM-NEXT:      imul rdi, r8
// ASM-NEXT:      cmp edi, 0x24924924
// ASM-NEXT:      setbe al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// ASM-NEXT:      mov rdx, 0xaaaaaaaaaaaaaaab
// ASM-NEXT:      imul rdi, rdx
// ASM-NEXT:      ror rdi, 1
// ASM-NEXT:      mov rax, 0x2aaaaaaaaaaaaaaa
// ASM-NEXT:      cmp rdi, rax
// ASM-NEXT:      seta al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// ASM-NEXT:      movzx rax, dil
// ASM-NEXT:      mov rdi, 0x25
// ASM-NEXT:      mov r10, rax
// ASM-NEXT:      imul r10, rdi
// ASM-NEXT:      shr r10, 8
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      sub rcx, r10
// ASM-NEXT:      shr rcx, 1
// ASM-NEXT:      add rcx, r10
// ASM-NEXT:      shr rcx, 2
// ASM-NEXT:      mov rdx, 7
// ASM-NEXT:      imul rcx, rdx
// ASM-NEXT:      sub rax, rcx
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// ASM-NEXT:      mov rdx, rdi
// ASM-NEXT:      neg rdx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      cmp rdi, 0
// ASM-NEXT:      cmovl rax, rdx
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      mov r9, 0x5555555555555556
// ASM-NEXT:      mul r9
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      sub rax, rdx
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      add rax, rdx
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      sar rdi, 0x3f
// ASM-NEXT:      xor rax, rdi
// ASM-NEXT:      sub rax, rdi
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// ASM-NEXT:      movsxd rax, edi
// ASM-NEXT:      mov rdi, rax
// ASM-NEXT:      neg rdi
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      cmp rax, 0
// ASM-NEXT:      cmovl rcx, rdi
// ASM-NEXT:      shr rcx, 2
// ASM-NEXT:      mov rdx, rax
// ASM-NEXT:      sar rdx, 0x3f
// ASM-NEXT:      xor rcx, rdx
// ASM-NEXT:      sub rcx, rdx
// ASM-NEXT:      shl rcx, 2
// ASM-NEXT:      sub rax, rcx
// ASM-NEXT:      movsxd rax, eax
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// ASM-NEXT:      mov rdx, 0x5555555555555556
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      mul rdx
// ASM-NEXT:      sub rdi, rdx
// ASM-NEXT:      shr rdi, 1
// ASM-NEXT:      add rdi, rdx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// ASM-NEXT:      mov eax, edi
// ASM-NEXT:      mov rdi, 0x9999999a
// ASM-NEXT:      mov r10, rax
// ASM-NEXT:      imul r10, rdi
// ASM-NEXT:      shr r10, 0x20
// ASM-NEXT:      sub rax, r10
// ASM-NEXT:      shr rax, 1
// ASM-NEXT:      add rax, r10
// ASM-NEXT:      shr rax, 3
// ASM-NEXT:      mov eax, eax
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// RUSTC-ASM-NEXT:      movabs rcx, 367465021388636487
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      mul rcx
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      sub rax, rdx
// RUSTC-ASM-NEXT:      shr rax
// RUSTC-ASM-NEXT:      add rax, rdx
// RUSTC-ASM-NEXT:      shr rax, 7
// RUSTC-ASM-NEXT:      imul rax, rax, 251
// RUSTC-ASM-NEXT:      sub rdi, rax
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// RUSTC-ASM-NEXT:      movabs rax, -6148914691236517205
// RUSTC-ASM-NEXT:      imul rax, rdi
// RUSTC-ASM-NEXT:      movabs rcx, 6148914691236517206
// RUSTC-ASM-NEXT:      cmp rax, rcx
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// RUSTC-ASM-NEXT:      movabs rax, -6148914691236517205
// RUSTC-ASM-NEXT:      imul rax, rdi
// RUSTC-ASM-NEXT:      movabs rcx, 6148914691236517205
// RUSTC-ASM-NEXT:      add rax, rcx
// RUSTC-ASM-NEXT:      cmp rax, rcx
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      movabs rcx, -7378697629483820647
// RUSTC-ASM-NEXT:      imul rcx
// RUSTC-ASM-NEXT:      mov rax, rdx
// RUSTC-ASM-NEXT:      shr rax, 63
// RUSTC-ASM-NEXT:      sar rdx
// RUSTC-ASM-NEXT:      add rax, rdx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// RUSTC-ASM-NEXT:      imul eax, edi, -1227133513
// RUSTC-ASM-NEXT:      cmp eax, 613566757
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// RUSTC-ASM-NEXT:      movabs rax, -6148914691236517205
// RUSTC-ASM-NEXT:      imul rax, rdi
// RUSTC-ASM-NEXT:      ror rax
// RUSTC-ASM-NEXT:      movabs rcx, 3074457345618258602
// RUSTC-ASM-NEXT:      cmp rax, rcx
// RUSTC-ASM-NEXT:      seta al
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// RUSTC-ASM-NEXT:      movzx eax, dil
// RUSTC-ASM-NEXT:      lea ecx, [rax + 8*rax]
// RUSTC-ASM-NEXT:      lea ecx, [rax + 4*rcx]
// RUSTC-ASM-NEXT:      shr ecx, 8
// RUSTC-ASM-NEXT:      mov edx, eax
// RUSTC-ASM-NEXT:      sub dl, cl
// RUSTC-ASM-NEXT:      shr dl
// RUSTC-ASM-NEXT:      add dl, cl
// RUSTC-ASM-NEXT:      shr dl, 2
// RUSTC-ASM-NEXT:      movzx ecx, dl
// RUSTC-ASM-NEXT:      lea edx, [8*rcx]
// RUSTC-ASM-NEXT:      sub edx, ecx
// RUSTC-ASM-NEXT:      sub al, dl
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      movabs rcx, 6148914691236517206
// RUSTC-ASM-NEXT:      imul rcx
// RUSTC-ASM-NEXT:      mov rax, rdx
// RUSTC-ASM-NEXT:      shr rax, 63
// RUSTC-ASM-NEXT:      add rax, rdx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      lea ecx, [rax + 3]
// RUSTC-ASM-NEXT:      test edi, edi
// RUSTC-ASM-NEXT:      cmovns ecx, edi
// RUSTC-ASM-NEXT:      and ecx, -4
// RUSTC-ASM-NEXT:      sub eax, ecx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      movabs rcx, -6148914691236517205
// RUSTC-ASM-NEXT:      mul rcx
// RUSTC-ASM-NEXT:      mov rax, rdx
// RUSTC-ASM-NEXT:      shr rax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// RUSTC-ASM-NEXT:      mov ecx, edi
// RUSTC-ASM-NEXT:      mov eax, 3435973837
// RUSTC-ASM-NEXT:      imul rax, rcx
// RUSTC-ASM-NEXT:      shr rax, 35
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1200
// MCA-NEXT:      Total Cycles: 336
// MCA-NEXT:      Total uOps: 1300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.87
// MCA-NEXT:      IPC: 3.57
// MCA-NEXT:      Block RThroughput: 2.2
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 600
// MCA-NEXT:      Total Cycles: 351
// MCA-NEXT:      Total uOps: 700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.99
// MCA-NEXT:      IPC: 1.71
// MCA-NEXT:      Block RThroughput: 1.2
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1300
// MCA-NEXT:      Total Cycles: 1106
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.27
// MCA-NEXT:      IPC: 1.18
// MCA-NEXT:      Block RThroughput: 2.3
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1700
// MCA-NEXT:      Total Cycles: 460
// MCA-NEXT:      Total uOps: 1800
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.91
// MCA-NEXT:      IPC: 3.70
// MCA-NEXT:      Block RThroughput: 3.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 600
// MCA-NEXT:      Total Cycles: 407
// MCA-NEXT:      Total uOps: 700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.72
// MCA-NEXT:      IPC: 1.47
// MCA-NEXT:      Block RThroughput: 1.2
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 700
// MCA-NEXT:      Total Cycles: 554
// MCA-NEXT:      Total uOps: 900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.62
// MCA-NEXT:      IPC: 1.26
// MCA-NEXT:      Block RThroughput: 2.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1400
// MCA-NEXT:      Total Cycles: 361
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.88
// MCA-NEXT:      IPC: 3.88
// MCA-NEXT:      Block RThroughput: 2.3
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1600
// MCA-NEXT:      Total Cycles: 438
// MCA-NEXT:      Total uOps: 1700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.88
// MCA-NEXT:      IPC: 3.65
// MCA-NEXT:      Block RThroughput: 2.8
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1400
// MCA-NEXT:      Total Cycles: 367
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.81
// MCA-NEXT:      IPC: 3.81
// MCA-NEXT:      Block RThroughput: 2.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 800
// MCA-NEXT:      Total Cycles: 805
// MCA-NEXT:      Total uOps: 900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.12
// MCA-NEXT:      IPC: 0.99
// MCA-NEXT:      Block RThroughput: 1.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1000
// MCA-NEXT:      Total Cycles: 262
// MCA-NEXT:      Total uOps: 1000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.82
// MCA-NEXT:      IPC: 3.82
// MCA-NEXT:      Block RThroughput: 1.7
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1100
// RUSTC-MCA-NEXT:      Total Cycles: 1304
// RUSTC-MCA-NEXT:      Total uOps: 1200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 0.92
// RUSTC-MCA-NEXT:      IPC: 0.84
// RUSTC-MCA-NEXT:      Block RThroughput: 2.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 500
// RUSTC-MCA-NEXT:      Total Cycles: 132
// RUSTC-MCA-NEXT:      Total uOps: 500
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.79
// RUSTC-MCA-NEXT:      IPC: 3.79
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 600
// RUSTC-MCA-NEXT:      Total Cycles: 157
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.82
// RUSTC-MCA-NEXT:      IPC: 3.82
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 700
// RUSTC-MCA-NEXT:      Total Cycles: 211
// RUSTC-MCA-NEXT:      Total uOps: 800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.79
// RUSTC-MCA-NEXT:      IPC: 3.32
// RUSTC-MCA-NEXT:      Block RThroughput: 1.3
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 300
// RUSTC-MCA-NEXT:      Total Cycles: 107
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.80
// RUSTC-MCA-NEXT:      IPC: 2.80
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 600
// RUSTC-MCA-NEXT:      Total Cycles: 222
// RUSTC-MCA-NEXT:      Total uOps: 800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.60
// RUSTC-MCA-NEXT:      IPC: 2.70
// RUSTC-MCA-NEXT:      Block RThroughput: 2.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1300
// RUSTC-MCA-NEXT:      Total Cycles: 335
// RUSTC-MCA-NEXT:      Total uOps: 1300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.88
// RUSTC-MCA-NEXT:      IPC: 3.88
// RUSTC-MCA-NEXT:      Block RThroughput: 2.2
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 600
// RUSTC-MCA-NEXT:      Total Cycles: 183
// RUSTC-MCA-NEXT:      Total uOps: 700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.83
// RUSTC-MCA-NEXT:      IPC: 3.28
// RUSTC-MCA-NEXT:      Block RThroughput: 1.2
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 600
// RUSTC-MCA-NEXT:      Total Cycles: 157
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.82
// RUSTC-MCA-NEXT:      IPC: 3.82
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 500
// RUSTC-MCA-NEXT:      Total Cycles: 158
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.80
// RUSTC-MCA-NEXT:      IPC: 3.16
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 107
// RUSTC-MCA-NEXT:      Total uOps: 400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.74
// RUSTC-MCA-NEXT:      IPC: 3.74
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// FILECHECK-END RUSTC-MCA
