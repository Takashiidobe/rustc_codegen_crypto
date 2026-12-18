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

// X86_64_CT-LABEL: {{.*}}is_div_by_3:
// X86_64_CT-NOT: {{^[[:space:]]+(div|idiv|mulx|j[a-z]+)[[:space:]]}}
// X86_64_CT: imul
// X86_64_CT: cmp
// X86_64_CT: setbe
// X86_64_CT: ret

// X86_64_CT-LABEL: {{.*}}udiv64_3:
// X86_64_CT-NOT: {{^[[:space:]]+(div|idiv|j[a-z]+)[[:space:]]}}
// X86_64_CT: mul
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// X86_64-NEXT:      mov rdx, 0x5197f7d73404147
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      mul rdx
// X86_64-NEXT:      mov rsi, rdi
// X86_64-NEXT:      sub rsi, rdx
// X86_64-NEXT:      shr rsi, 1
// X86_64-NEXT:      add rsi, rdx
// X86_64-NEXT:      shr rsi, 7
// X86_64-NEXT:      mov rcx, 0xfb
// X86_64-NEXT:      imul rsi, rcx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      sub rax, rsi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// X86_64-NEXT:      mov rdx, 0xaaaaaaaaaaaaaaab
// X86_64-NEXT:      imul rdi, rdx
// X86_64-NEXT:      mov r9, 0x5555555555555555
// X86_64-NEXT:      cmp rdi, r9
// X86_64-NEXT:      setbe al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// X86_64-NEXT:      mov rdx, 0x5555555555555556
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      mul rdx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      sub rax, rdx
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      add rax, rdx
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      lea rax, [rax+rax*2]
// X86_64-NEXT:      sub rdi, rax
// X86_64-NEXT:      cmp rdi, 1
// X86_64-NEXT:      sete al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// X86_64-NEXT:      mov rdx, rdi
// X86_64-NEXT:      neg rdx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      cmp rdi, 0
// X86_64-NEXT:      cmovl rax, rdx
// X86_64-NEXT:      mov rcx, rax
// X86_64-NEXT:      mov r9, 0x999999999999999a
// X86_64-NEXT:      mul r9
// X86_64-NEXT:      mov rax, rcx
// X86_64-NEXT:      sub rax, rdx
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      add rax, rdx
// X86_64-NEXT:      shr rax, 2
// X86_64-NEXT:      sar rdi, 0x3f
// X86_64-NEXT:      xor rax, rdi
// X86_64-NEXT:      sub rax, rdi
// X86_64-NEXT:      neg rax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// X86_64-NEXT:      mov edi, edi
// X86_64-NEXT:      mov r8, 0xb6db6db7
// X86_64-NEXT:      imul rdi, r8
// X86_64-NEXT:      cmp edi, 0x24924924
// X86_64-NEXT:      setbe al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// X86_64-NEXT:      mov rdx, 0xaaaaaaaaaaaaaaab
// X86_64-NEXT:      imul rdi, rdx
// X86_64-NEXT:      ror rdi, 1
// X86_64-NEXT:      mov rax, 0x2aaaaaaaaaaaaaaa
// X86_64-NEXT:      cmp rdi, rax
// X86_64-NEXT:      seta al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// X86_64-NEXT:      movzx rax, dil
// X86_64-NEXT:      mov rdi, 0x25
// X86_64-NEXT:      mov r10, rax
// X86_64-NEXT:      imul r10, rdi
// X86_64-NEXT:      shr r10, 8
// X86_64-NEXT:      mov rcx, rax
// X86_64-NEXT:      sub rcx, r10
// X86_64-NEXT:      shr rcx, 1
// X86_64-NEXT:      add rcx, r10
// X86_64-NEXT:      shr rcx, 2
// X86_64-NEXT:      mov rdx, 7
// X86_64-NEXT:      imul rcx, rdx
// X86_64-NEXT:      sub rax, rcx
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// X86_64-NEXT:      mov rdx, rdi
// X86_64-NEXT:      neg rdx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      cmp rdi, 0
// X86_64-NEXT:      cmovl rax, rdx
// X86_64-NEXT:      mov rcx, rax
// X86_64-NEXT:      mov r9, 0x5555555555555556
// X86_64-NEXT:      mul r9
// X86_64-NEXT:      mov rax, rcx
// X86_64-NEXT:      sub rax, rdx
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      add rax, rdx
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      sar rdi, 0x3f
// X86_64-NEXT:      xor rax, rdi
// X86_64-NEXT:      sub rax, rdi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// X86_64-NEXT:      movsxd rax, edi
// X86_64-NEXT:      mov rdi, rax
// X86_64-NEXT:      neg rdi
// X86_64-NEXT:      mov rcx, rax
// X86_64-NEXT:      cmp rax, 0
// X86_64-NEXT:      cmovl rcx, rdi
// X86_64-NEXT:      shr rcx, 2
// X86_64-NEXT:      mov rdx, rax
// X86_64-NEXT:      sar rdx, 0x3f
// X86_64-NEXT:      xor rcx, rdx
// X86_64-NEXT:      sub rcx, rdx
// X86_64-NEXT:      shl rcx, 2
// X86_64-NEXT:      sub rax, rcx
// X86_64-NEXT:      movsxd rax, eax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// X86_64-NEXT:      mov rdx, 0x5555555555555556
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      mul rdx
// X86_64-NEXT:      sub rdi, rdx
// X86_64-NEXT:      shr rdi, 1
// X86_64-NEXT:      add rdi, rdx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// X86_64-NEXT:      mov eax, edi
// X86_64-NEXT:      mov rdi, 0x9999999a
// X86_64-NEXT:      mov r10, rax
// X86_64-NEXT:      imul r10, rdi
// X86_64-NEXT:      shr r10, 0x20
// X86_64-NEXT:      sub rax, r10
// X86_64-NEXT:      shr rax, 1
// X86_64-NEXT:      add rax, r10
// X86_64-NEXT:      shr rax, 3
// X86_64-NEXT:      mov eax, eax
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// AARCH64-NEXT:      movz x1, #16711
// AARCH64-NEXT:      movk x1, #29504, lsl #16
// AARCH64-NEXT:      movk x1, #32637, lsl #32
// AARCH64-NEXT:      movk x1, #1305, lsl #48
// AARCH64-NEXT:      mul x2, x0, x1
// AARCH64-NEXT:      umulh x3, x0, x1
// AARCH64-NEXT:      sub x1, x0, x3
// AARCH64-NEXT:      lsr x2, x1, #1
// AARCH64-NEXT:      add x1, x2, x3
// AARCH64-NEXT:      lsr x2, x1, #7
// AARCH64-NEXT:      movz x1, #251
// AARCH64-NEXT:      mul x3, x2, x1
// AARCH64-NEXT:      sub x1, x0, x3
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// AARCH64-NEXT:      movz x1, #43691
// AARCH64-NEXT:      movk x1, #43690, lsl #16
// AARCH64-NEXT:      movk x1, #43690, lsl #32
// AARCH64-NEXT:      movk x1, #43690, lsl #48
// AARCH64-NEXT:      mul x2, x0, x1
// AARCH64-NEXT:      movz x0, #21845
// AARCH64-NEXT:      movk x0, #21845, lsl #16
// AARCH64-NEXT:      movk x0, #21845, lsl #32
// AARCH64-NEXT:      movk x0, #21845, lsl #48
// AARCH64-NEXT:      cmp x2, x0
// AARCH64-NEXT:      cset w1, ls
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// AARCH64-NEXT:      movz x1, #21846
// AARCH64-NEXT:      movk x1, #21845, lsl #16
// AARCH64-NEXT:      movk x1, #21845, lsl #32
// AARCH64-NEXT:      movk x1, #21845, lsl #48
// AARCH64-NEXT:      mul x2, x0, x1
// AARCH64-NEXT:      umulh x3, x0, x1
// AARCH64-NEXT:      sub x1, x0, x3
// AARCH64-NEXT:      movz x2, #1
// AARCH64-NEXT:      lsr x4, x1, x2
// AARCH64-NEXT:      add x1, x4, x3
// AARCH64-NEXT:      lsr x3, x1, x2
// AARCH64-NEXT:      add x1, x3, x3, lsl #1
// AARCH64-NEXT:      sub x3, x0, x1
// AARCH64-NEXT:      cmp x3, x2
// AARCH64-NEXT:      cset w0, eq
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// AARCH64-NEXT:      movz x1, #0
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, lt
// AARCH64-NEXT:      neg x1, x0
// AARCH64-NEXT:      cmp x2, #0
// AARCH64-NEXT:      csel x3, x1, x0, ne
// AARCH64-NEXT:      movz x1, #39322
// AARCH64-NEXT:      movk x1, #39321, lsl #16
// AARCH64-NEXT:      movk x1, #39321, lsl #32
// AARCH64-NEXT:      movk x1, #39321, lsl #48
// AARCH64-NEXT:      mul x2, x3, x1
// AARCH64-NEXT:      umulh x4, x3, x1
// AARCH64-NEXT:      sub x1, x3, x4
// AARCH64-NEXT:      lsr x2, x1, #1
// AARCH64-NEXT:      add x1, x2, x4
// AARCH64-NEXT:      lsr x2, x1, #2
// AARCH64-NEXT:      asr x1, x0, #63
// AARCH64-NEXT:      eor x0, x2, x1
// AARCH64-NEXT:      sub x2, x0, x1
// AARCH64-NEXT:      neg x0, x2
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// AARCH64-NEXT:      mov w1, w0
// AARCH64-NEXT:      movz x0, #28087
// AARCH64-NEXT:      movk x0, #46811, lsl #16
// AARCH64-NEXT:      mul x2, x1, x0
// AARCH64-NEXT:      mov w0, w2
// AARCH64-NEXT:      movz x1, #18724
// AARCH64-NEXT:      movk x1, #9362, lsl #16
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, ls
// AARCH64-NEXT:      mov x0, x2
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// AARCH64-NEXT:      movz x1, #43691
// AARCH64-NEXT:      movk x1, #43690, lsl #16
// AARCH64-NEXT:      movk x1, #43690, lsl #32
// AARCH64-NEXT:      movk x1, #43690, lsl #48
// AARCH64-NEXT:      mul x2, x0, x1
// AARCH64-NEXT:      ror x0, x2, #1
// AARCH64-NEXT:      movz x1, #43690
// AARCH64-NEXT:      movk x1, #43690, lsl #16
// AARCH64-NEXT:      movk x1, #43690, lsl #32
// AARCH64-NEXT:      movk x1, #10922, lsl #48
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, hi
// AARCH64-NEXT:      mov x0, x2
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// AARCH64-NEXT:      uxtb w1, w0
// AARCH64-NEXT:      movz x0, #37
// AARCH64-NEXT:      mul x2, x1, x0
// AARCH64-NEXT:      lsr x0, x2, #8
// AARCH64-NEXT:      sub x2, x1, x0
// AARCH64-NEXT:      lsr x3, x2, #1
// AARCH64-NEXT:      add x2, x3, x0
// AARCH64-NEXT:      lsr x0, x2, #2
// AARCH64-NEXT:      movz x2, #7
// AARCH64-NEXT:      mul x3, x0, x2
// AARCH64-NEXT:      sub x0, x1, x3
// AARCH64-NEXT:      uxtb w1, w0
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// AARCH64-NEXT:      movz x1, #0
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, lt
// AARCH64-NEXT:      neg x1, x0
// AARCH64-NEXT:      cmp x2, #0
// AARCH64-NEXT:      csel x3, x1, x0, ne
// AARCH64-NEXT:      movz x1, #21846
// AARCH64-NEXT:      movk x1, #21845, lsl #16
// AARCH64-NEXT:      movk x1, #21845, lsl #32
// AARCH64-NEXT:      movk x1, #21845, lsl #48
// AARCH64-NEXT:      mul x2, x3, x1
// AARCH64-NEXT:      umulh x4, x3, x1
// AARCH64-NEXT:      sub x1, x3, x4
// AARCH64-NEXT:      lsr x2, x1, #1
// AARCH64-NEXT:      add x1, x2, x4
// AARCH64-NEXT:      lsr x2, x1, #1
// AARCH64-NEXT:      asr x1, x0, #63
// AARCH64-NEXT:      eor x0, x2, x1
// AARCH64-NEXT:      sub x2, x0, x1
// AARCH64-NEXT:      mov x0, x2
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// AARCH64-NEXT:      sxtw x1, w0
// AARCH64-NEXT:      movz x0, #0
// AARCH64-NEXT:      cmp x1, x0
// AARCH64-NEXT:      cset w2, lt
// AARCH64-NEXT:      neg x0, x1
// AARCH64-NEXT:      cmp x2, #0
// AARCH64-NEXT:      csel x3, x0, x1, ne
// AARCH64-NEXT:      lsr x0, x3, #2
// AARCH64-NEXT:      asr x2, x1, #63
// AARCH64-NEXT:      eor x3, x0, x2
// AARCH64-NEXT:      sub x0, x3, x2
// AARCH64-NEXT:      lsl x2, x0, #2
// AARCH64-NEXT:      sub x0, x1, x2
// AARCH64-NEXT:      sxtw x1, w0
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// AARCH64-NEXT:      movz x1, #21846
// AARCH64-NEXT:      movk x1, #21845, lsl #16
// AARCH64-NEXT:      movk x1, #21845, lsl #32
// AARCH64-NEXT:      movk x1, #21845, lsl #48
// AARCH64-NEXT:      mul x2, x0, x1
// AARCH64-NEXT:      umulh x3, x0, x1
// AARCH64-NEXT:      sub x1, x0, x3
// AARCH64-NEXT:      lsr x0, x1, #1
// AARCH64-NEXT:      add x1, x0, x3
// AARCH64-NEXT:      lsr x0, x1, #1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// AARCH64-NEXT:      mov w1, w0
// AARCH64-NEXT:      movz x0, #39322
// AARCH64-NEXT:      movk x0, #39321, lsl #16
// AARCH64-NEXT:      mul x2, x1, x0
// AARCH64-NEXT:      lsr x0, x2, #32
// AARCH64-NEXT:      sub x2, x1, x0
// AARCH64-NEXT:      lsr x1, x2, #1
// AARCH64-NEXT:      add x2, x1, x0
// AARCH64-NEXT:      lsr x0, x2, #3
// AARCH64-NEXT:      mov w1, w0
// AARCH64-NEXT:      mov x0, x1
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// RUSTC-AARCH64-NEXT:      mov x8, #16711
// RUSTC-AARCH64-NEXT:      movk x8, #29504, lsl #16
// RUSTC-AARCH64-NEXT:      movk x8, #32637, lsl #32
// RUSTC-AARCH64-NEXT:      movk x8, #1305, lsl #48
// RUSTC-AARCH64-NEXT:      umulh x8, x0, x8
// RUSTC-AARCH64-NEXT:      sub x9, x0, x8
// RUSTC-AARCH64-NEXT:      add x8, x8, x9, lsr #1
// RUSTC-AARCH64-NEXT:      mov w9, #251
// RUSTC-AARCH64-NEXT:      lsr x8, x8, #7
// RUSTC-AARCH64-NEXT:      msub x0, x8, x9, x0
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// RUSTC-AARCH64-NEXT:      mov x8, #-6148914691236517206
// RUSTC-AARCH64-NEXT:      mov x9, #6148914691236517205
// RUSTC-AARCH64-NEXT:      movk x8, #43691
// RUSTC-AARCH64-NEXT:      mul x8, x0, x8
// RUSTC-AARCH64-NEXT:      cmp x8, x9
// RUSTC-AARCH64-NEXT:      cset w0, ls
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// RUSTC-AARCH64-NEXT:      mov x8, #-6148914691236517206
// RUSTC-AARCH64-NEXT:      mov x9, #6148914691236517205
// RUSTC-AARCH64-NEXT:      movk x8, #43691
// RUSTC-AARCH64-NEXT:      madd x8, x0, x8, x9
// RUSTC-AARCH64-NEXT:      cmp x8, x9
// RUSTC-AARCH64-NEXT:      cset w0, lo
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// RUSTC-AARCH64-NEXT:      mov x8, #-7378697629483820647
// RUSTC-AARCH64-NEXT:      smulh x8, x0, x8
// RUSTC-AARCH64-NEXT:      asr x9, x8, #1
// RUSTC-AARCH64-NEXT:      add x0, x9, x8, lsr #63
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// RUSTC-AARCH64-NEXT:      mov w8, #28087
// RUSTC-AARCH64-NEXT:      mov w9, #18725
// RUSTC-AARCH64-NEXT:      movk w8, #46811, lsl #16
// RUSTC-AARCH64-NEXT:      movk w9, #9362, lsl #16
// RUSTC-AARCH64-NEXT:      mul w8, w0, w8
// RUSTC-AARCH64-NEXT:      cmp w8, w9
// RUSTC-AARCH64-NEXT:      cset w0, lo
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// RUSTC-AARCH64-NEXT:      mov x8, #-6148914691236517206
// RUSTC-AARCH64-NEXT:      mov x9, #-6148914691236517206
// RUSTC-AARCH64-NEXT:      movk x8, #43691
// RUSTC-AARCH64-NEXT:      movk x9, #10922, lsl #48
// RUSTC-AARCH64-NEXT:      mul x8, x0, x8
// RUSTC-AARCH64-NEXT:      ror x8, x8, #1
// RUSTC-AARCH64-NEXT:      cmp x8, x9
// RUSTC-AARCH64-NEXT:      cset w0, hi
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// RUSTC-AARCH64-NEXT:      mov w8, #37
// RUSTC-AARCH64-NEXT:      and w9, w0, #0xff
// RUSTC-AARCH64-NEXT:      mul w8, w9, w8
// RUSTC-AARCH64-NEXT:      lsr w8, w8, #8
// RUSTC-AARCH64-NEXT:      sub w9, w0, w8
// RUSTC-AARCH64-NEXT:      and w9, w9, #0xfe
// RUSTC-AARCH64-NEXT:      add w8, w8, w9, lsr #1
// RUSTC-AARCH64-NEXT:      lsr w8, w8, #2
// RUSTC-AARCH64-NEXT:      sub w8, w8, w8, lsl #3
// RUSTC-AARCH64-NEXT:      add w0, w0, w8
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// RUSTC-AARCH64-NEXT:      mov x8, #6148914691236517205
// RUSTC-AARCH64-NEXT:      movk x8, #21846
// RUSTC-AARCH64-NEXT:      smulh x8, x0, x8
// RUSTC-AARCH64-NEXT:      add x0, x8, x8, lsr #63
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// RUSTC-AARCH64-NEXT:      negs w8, w0
// RUSTC-AARCH64-NEXT:      and w9, w0, #0x3
// RUSTC-AARCH64-NEXT:      and w8, w8, #0x3
// RUSTC-AARCH64-NEXT:      csneg w0, w9, w8, mi
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// RUSTC-AARCH64-NEXT:      mov x8, #-6148914691236517206
// RUSTC-AARCH64-NEXT:      movk x8, #43691
// RUSTC-AARCH64-NEXT:      umulh x8, x0, x8
// RUSTC-AARCH64-NEXT:      lsr x0, x8, #1
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// RUSTC-AARCH64-NEXT:      mov w8, #52429
// RUSTC-AARCH64-NEXT:      movk w8, #52428, lsl #16
// RUSTC-AARCH64-NEXT:      umull x8, w0, w8
// RUSTC-AARCH64-NEXT:      lsr x0, x8, #35
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1400
// AARCH64-MCA-NEXT:      Total Cycles: 1507
// AARCH64-MCA-NEXT:      Total uOps: 1400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.93
// AARCH64-MCA-NEXT:      IPC: 0.93
// AARCH64-MCA-NEXT:      Block RThroughput: 10.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1200
// AARCH64-MCA-NEXT:      Total Cycles: 707
// AARCH64-MCA-NEXT:      Total uOps: 1200
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.70
// AARCH64-MCA-NEXT:      IPC: 1.70
// AARCH64-MCA-NEXT:      Block RThroughput: 4.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1500
// AARCH64-MCA-NEXT:      Total Cycles: 1307
// AARCH64-MCA-NEXT:      Total uOps: 1500
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.15
// AARCH64-MCA-NEXT:      IPC: 1.15
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2000
// AARCH64-MCA-NEXT:      Total Cycles: 1605
// AARCH64-MCA-NEXT:      Total uOps: 2000
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.25
// AARCH64-MCA-NEXT:      IPC: 1.25
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1000
// AARCH64-MCA-NEXT:      Total Cycles: 904
// AARCH64-MCA-NEXT:      Total uOps: 1000
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.11
// AARCH64-MCA-NEXT:      IPC: 1.11
// AARCH64-MCA-NEXT:      Block RThroughput: 3.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1300
// AARCH64-MCA-NEXT:      Total Cycles: 807
// AARCH64-MCA-NEXT:      Total uOps: 1300
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.61
// AARCH64-MCA-NEXT:      IPC: 1.61
// AARCH64-MCA-NEXT:      Block RThroughput: 4.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1300
// AARCH64-MCA-NEXT:      Total Cycles: 1703
// AARCH64-MCA-NEXT:      Total uOps: 1300
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.76
// AARCH64-MCA-NEXT:      IPC: 0.76
// AARCH64-MCA-NEXT:      Block RThroughput: 6.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2000
// AARCH64-MCA-NEXT:      Total Cycles: 1605
// AARCH64-MCA-NEXT:      Total uOps: 2000
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.25
// AARCH64-MCA-NEXT:      IPC: 1.25
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1500
// AARCH64-MCA-NEXT:      Total Cycles: 1203
// AARCH64-MCA-NEXT:      Total uOps: 1500
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.25
// AARCH64-MCA-NEXT:      IPC: 1.25
// AARCH64-MCA-NEXT:      Block RThroughput: 5.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1000
// AARCH64-MCA-NEXT:      Total Cycles: 907
// AARCH64-MCA-NEXT:      Total uOps: 1000
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.10
// AARCH64-MCA-NEXT:      IPC: 1.10
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1100
// AARCH64-MCA-NEXT:      Total Cycles: 1204
// AARCH64-MCA-NEXT:      Total uOps: 1100
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.91
// AARCH64-MCA-NEXT:      IPC: 0.91
// AARCH64-MCA-NEXT:      Block RThroughput: 3.7
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10urem64_251:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1000
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1307
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1000
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.77
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.77
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 8.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_div_by_3:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 600
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 605
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 3.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11is_mod3_one:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 600
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 605
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 3.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11sdiv64_neg5:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 804
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.50
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.50
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 5.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_div_by_7_u32:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 700
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 405
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 700
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.73
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.73
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 2.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15is_not_div_by_6:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 800
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 705
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 800
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.13
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.13
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 3.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7urem8_7:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1000
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1103
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1000
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.91
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.91
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 3.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8sdiv64_3:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 705
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.57
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.57
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 5.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8srem32_4:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 303
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.32
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.32
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture8udiv64_3:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 605
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.66
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.66
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9udiv32_10:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 305
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.31
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.31
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 1.3
// FILECHECK-END RUSTC-AARCH64-MCA
