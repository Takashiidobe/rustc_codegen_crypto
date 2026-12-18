pub fn sum_while(mut x: u64) -> u64 {
    let mut i = 0u64;
    while i < 10 {
        x = x.wrapping_add(i).rotate_left(7);
        i += 1;
    }
    x
}

pub fn sum_for(mut x: u32) -> u32 {
    for i in 0..10u32 {
        x = x.wrapping_add(i) ^ x.rotate_right(5);
    }
    x
}

macro_rules! qr {
    ($a:expr, $b:expr, $c:expr, $d:expr) => {
        $a = $a.wrapping_add($b);
        $d = ($d ^ $a).rotate_left(16);
        $c = $c.wrapping_add($d);
        $b = ($b ^ $c).rotate_left(12);
        $a = $a.wrapping_add($b);
        $d = ($d ^ $a).rotate_left(8);
        $c = $c.wrapping_add($d);
        $b = ($b ^ $c).rotate_left(7);
    };
}

// Real 20-round ChaCha20 permutation (10 double rounds) using a counted loop.
pub fn chacha20_20_rounds(s: &mut [u32; 16]) {
    let mut x0 = s[0];
    let mut x1 = s[1];
    let mut x2 = s[2];
    let mut x3 = s[3];
    let mut x4 = s[4];
    let mut x5 = s[5];
    let mut x6 = s[6];
    let mut x7 = s[7];
    let mut x8 = s[8];
    let mut x9 = s[9];
    let mut x10 = s[10];
    let mut x11 = s[11];
    let mut x12 = s[12];
    let mut x13 = s[13];
    let mut x14 = s[14];
    let mut x15 = s[15];

    let mut round = 0u32;
    while round < 10 {
        qr!(x0, x4, x8, x12);
        qr!(x1, x5, x9, x13);
        qr!(x2, x6, x10, x14);
        qr!(x3, x7, x11, x15);
        qr!(x0, x5, x10, x15);
        qr!(x1, x6, x11, x12);
        qr!(x2, x7, x8, x13);
        qr!(x3, x4, x9, x14);
        round += 1;
    }

    s[0] = x0;
    s[1] = x1;
    s[2] = x2;
    s[3] = x3;
    s[4] = x4;
    s[5] = x5;
    s[6] = x6;
    s[7] = x7;
    s[8] = x8;
    s[9] = x9;
    s[10] = x10;
    s[11] = x11;
    s[12] = x12;
    s[13] = x13;
    s[14] = x14;
    s[15] = x15;
}

#[cfg(ct_driver)]
fn main() {
    println!("while={:#x}", fixture::sum_while(0x1234_5678_9abc_def0));
    println!("for={:#x}", fixture::sum_for(0xdead_beef));
    let mut st: [u32; 16] = [
        0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574,
        0x0302_0100, 0x0706_0504, 0x0b0a_0908, 0x0f0e_0d0c,
        0x1312_1110, 0x1716_1514, 0x1b1a_1918, 0x1f1e_1d1c,
        0x0000_0001, 0x0900_0000, 0x4a00_0000, 0x0000_0000,
    ];
    fixture::chacha20_20_rounds(&mut st);
    println!("{:#x} {:#x} {:#x} {:#x}", st[0], st[5], st[10], st[15]);
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = std::array::from_fn(|word| word as u32);
    let mut input = 0x1234_5678_9abc_def0;
    secret(&mut state);
    secret(&mut input);
    observe(&mut fixture::sum_while(input));
    observe(&mut fixture::sum_for(input as u32));
    fixture::chacha20_20_rounds(&mut state);
    observe(&mut state);
}

// X86_64_CT-LABEL: {{.*}}chacha20_20_rounds:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: {{j[a-z]+}}
// X86_64_CT: ret
//
// X86_64_CT-LABEL: {{.*}}sum_for:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: {{j[a-z]+}}
// X86_64_CT: ret
//
// X86_64_CT-LABEL: {{.*}}sum_while:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: {{j[a-z]+}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18chacha20_20_rounds:
// X86_64-NEXT:      push rbx
// X86_64-NEXT:      push rbp
// X86_64-NEXT:      push r12
// X86_64-NEXT:      push r13
// X86_64-NEXT:      push r14
// X86_64-NEXT:      push r15
// X86_64-NEXT:      mov eax, dword ptr [rdi]
// X86_64-NEXT:      mov qword ptr [rsp-0x40], rax
// X86_64-NEXT:      mov r14d, dword ptr [rdi+4]
// X86_64-NEXT:      mov qword ptr [rsp-0x38], r14
// X86_64-NEXT:      mov ebp, dword ptr [rdi+8]
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rbp
// X86_64-NEXT:      mov r13d, dword ptr [rdi+0xc]
// X86_64-NEXT:      mov qword ptr [rsp-0x28], r13
// X86_64-NEXT:      mov esi, dword ptr [rdi+0x20]
// X86_64-NEXT:      mov qword ptr [rsp-0x20], rsi
// X86_64-NEXT:      mov r12d, dword ptr [rdi+0x24]
// X86_64-NEXT:      mov esi, dword ptr [rdi+0x28]
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rsi
// X86_64-NEXT:      mov edx, dword ptr [rdi+0x2c]
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rdx
// X86_64-NEXT:      mov eax, dword ptr [rdi+0x3c]
// X86_64-NEXT:      mov r15d, dword ptr [rdi+0x14]
// X86_64-NEXT:      mov r9d, dword ptr [rdi+0x30]
// X86_64-NEXT:      mov ecx, dword ptr [rdi+0x18]
// X86_64-NEXT:      mov r10d, dword ptr [rdi+0x34]
// X86_64-NEXT:      mov edx, dword ptr [rdi+0x1c]
// X86_64-NEXT:      mov ebx, dword ptr [rdi+0x38]
// X86_64-NEXT:      mov r8d, dword ptr [rdi+0x10]
// X86_64-NEXT:      mov qword ptr [rsp-0x48], rdi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      mov qword ptr [rsp-8], rsi
// X86_64-NEXT:      cmp rsi, 0xa
// X86_64-NEXT:      jae short 4
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x40]
// X86_64-NEXT:      mov qword ptr [rsp-8], rsi
// X86_64-NEXT:      add ebp, r8d
// X86_64-NEXT:      mov rsi, qword ptr [rsp-0x38]
// X86_64-NEXT:      mov qword ptr [rsp-0x40], rbp
// X86_64-NEXT:      add esi, r15d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      add r14d, ecx
// X86_64-NEXT:      mov r13, qword ptr [rsp-0x28]
// X86_64-NEXT:      mov qword ptr [rsp-0x30], r14
// X86_64-NEXT:      add r13d, edx
// X86_64-NEXT:      xor r9d, ebp
// X86_64-NEXT:      xor r10d, esi
// X86_64-NEXT:      mov qword ptr [rsp-0x38], rsi
// X86_64-NEXT:      xor ebx, r14d
// X86_64-NEXT:      xor eax, r13d
// X86_64-NEXT:      rol r9d, 0x10
// X86_64-NEXT:      rol r10d, 0x10
// X86_64-NEXT:      rol ebx, 0x10
// X86_64-NEXT:      rol eax, 0x10
// X86_64-NEXT:      mov rsi, qword ptr [rsp-0x20]
// X86_64-NEXT:      add esi, r9d
// X86_64-NEXT:      add r12d, r10d
// X86_64-NEXT:      mov rdi, qword ptr [rsp-0x18]
// X86_64-NEXT:      add edi, ebx
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      add ebp, eax
// X86_64-NEXT:      xor r8d, esi
// X86_64-NEXT:      xor r15d, r12d
// X86_64-NEXT:      xor ecx, edi
// X86_64-NEXT:      xor edx, ebp
// X86_64-NEXT:      rol r8d, 0xc
// X86_64-NEXT:      rol r15d, 0xc
// X86_64-NEXT:      rol ecx, 0xc
// X86_64-NEXT:      rol edx, 0xc
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x40]
// X86_64-NEXT:      add r14d, r8d
// X86_64-NEXT:      mov qword ptr [rsp-0x40], r14
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x38]
// X86_64-NEXT:      add r14d, r15d
// X86_64-NEXT:      mov qword ptr [rsp-0x38], r14
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      add r14d, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x30], r14
// X86_64-NEXT:      add r13d, edx
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x38]
// X86_64-NEXT:      xor r10d, r14d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      xor ebx, r14d
// X86_64-NEXT:      xor eax, r13d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x40]
// X86_64-NEXT:      xor r9d, r14d
// X86_64-NEXT:      rol r10d, 8
// X86_64-NEXT:      rol ebx, 8
// X86_64-NEXT:      rol eax, 8
// X86_64-NEXT:      rol r9d, 8
// X86_64-NEXT:      add r12d, r10d
// X86_64-NEXT:      add edi, ebx
// X86_64-NEXT:      add ebp, eax
// X86_64-NEXT:      add esi, r9d
// X86_64-NEXT:      xor r15d, r12d
// X86_64-NEXT:      xor ecx, edi
// X86_64-NEXT:      xor edx, ebp
// X86_64-NEXT:      xor r8d, esi
// X86_64-NEXT:      rol r15d, 7
// X86_64-NEXT:      rol ecx, 7
// X86_64-NEXT:      rol edx, 7
// X86_64-NEXT:      rol r8d, 7
// X86_64-NEXT:      add r14d, r15d
// X86_64-NEXT:      mov qword ptr [rsp-0x40], r14
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x38]
// X86_64-NEXT:      add r14d, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x38], r14
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      add r14d, edx
// X86_64-NEXT:      mov qword ptr [rsp-0x30], r14
// X86_64-NEXT:      add r13d, r8d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x40]
// X86_64-NEXT:      xor eax, r14d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x38]
// X86_64-NEXT:      xor r9d, r14d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      xor r10d, r14d
// X86_64-NEXT:      xor ebx, r13d
// X86_64-NEXT:      rol eax, 0x10
// X86_64-NEXT:      rol r9d, 0x10
// X86_64-NEXT:      rol r10d, 0x10
// X86_64-NEXT:      rol ebx, 0x10
// X86_64-NEXT:      add edi, eax
// X86_64-NEXT:      add ebp, r9d
// X86_64-NEXT:      add esi, r10d
// X86_64-NEXT:      add r12d, ebx
// X86_64-NEXT:      xor r15d, edi
// X86_64-NEXT:      xor ecx, ebp
// X86_64-NEXT:      xor edx, esi
// X86_64-NEXT:      xor r8d, r12d
// X86_64-NEXT:      rol r15d, 0xc
// X86_64-NEXT:      rol ecx, 0xc
// X86_64-NEXT:      rol edx, 0xc
// X86_64-NEXT:      rol r8d, 0xc
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x40]
// X86_64-NEXT:      add r14d, r15d
// X86_64-NEXT:      mov qword ptr [rsp-0x40], r14
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x38]
// X86_64-NEXT:      add r14d, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x38], r14
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      add r14d, edx
// X86_64-NEXT:      mov qword ptr [rsp-0x30], r14
// X86_64-NEXT:      add r13d, r8d
// X86_64-NEXT:      xor r10d, r14d
// X86_64-NEXT:      xor ebx, r13d
// X86_64-NEXT:      mov qword ptr [rsp-0x28], r13
// X86_64-NEXT:      mov r13, qword ptr [rsp-0x40]
// X86_64-NEXT:      xor eax, r13d
// X86_64-NEXT:      mov r13, qword ptr [rsp-0x38]
// X86_64-NEXT:      xor r9d, r13d
// X86_64-NEXT:      rol r10d, 8
// X86_64-NEXT:      rol ebx, 8
// X86_64-NEXT:      rol eax, 8
// X86_64-NEXT:      rol r9d, 8
// X86_64-NEXT:      add esi, r10d
// X86_64-NEXT:      add r12d, ebx
// X86_64-NEXT:      add edi, eax
// X86_64-NEXT:      add ebp, r9d
// X86_64-NEXT:      xor r15d, edi
// X86_64-NEXT:      xor ecx, ebp
// X86_64-NEXT:      xor edx, esi
// X86_64-NEXT:      xor r8d, r12d
// X86_64-NEXT:      rol r15d, 7
// X86_64-NEXT:      rol ecx, 7
// X86_64-NEXT:      rol edx, 7
// X86_64-NEXT:      rol r8d, 7
// X86_64-NEXT:      mov r13, qword ptr [rsp-8]
// X86_64-NEXT:      add r13d, 1
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rbp
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rdi
// X86_64-NEXT:      mov qword ptr [rsp-0x20], rsi
// X86_64-NEXT:      mov rsi, r13
// X86_64-NEXT:      jmp short 2
// X86_64-NEXT:      mov rsi, qword ptr [rsp-0x20]
// X86_64-NEXT:      mov rdi, qword ptr [rsp-0x18]
// X86_64-NEXT:      mov r13, qword ptr [rsp-0x48]
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x40]
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      mov dword ptr [r13], r14d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x38]
// X86_64-NEXT:      mov dword ptr [r13+4], r14d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x30]
// X86_64-NEXT:      mov dword ptr [r13+8], r14d
// X86_64-NEXT:      mov r14, qword ptr [rsp-0x28]
// X86_64-NEXT:      mov dword ptr [r13+0xc], r14d
// X86_64-NEXT:      mov dword ptr [r13+0x10], r8d
// X86_64-NEXT:      mov dword ptr [r13+0x14], r15d
// X86_64-NEXT:      mov dword ptr [r13+0x18], ecx
// X86_64-NEXT:      mov dword ptr [r13+0x1c], edx
// X86_64-NEXT:      mov dword ptr [r13+0x20], esi
// X86_64-NEXT:      mov dword ptr [r13+0x24], r12d
// X86_64-NEXT:      mov dword ptr [r13+0x28], edi
// X86_64-NEXT:      mov dword ptr [r13+0x2c], ebp
// X86_64-NEXT:      mov dword ptr [r13+0x30], r9d
// X86_64-NEXT:      mov dword ptr [r13+0x34], r10d
// X86_64-NEXT:      mov dword ptr [r13+0x38], ebx
// X86_64-NEXT:      mov dword ptr [r13+0x3c], eax
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      mov qword ptr [rsp-0x48], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x40], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x38], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x30], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x28], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x20], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x18], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x10], r11
// X86_64-NEXT:      mov qword ptr [rsp-8], r11
// X86_64-NEXT:      pop r15
// X86_64-NEXT:      pop r14
// X86_64-NEXT:      pop r13
// X86_64-NEXT:      pop r12
// X86_64-NEXT:      pop rbp
// X86_64-NEXT:      pop rbx
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sum_for:
// X86_64-NEXT:      mov eax, edi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      cmp rcx, 0xa
// X86_64-NEXT:      jae short 4
// X86_64-NEXT:      lea edx, [rcx+rax]
// X86_64-NEXT:      ror eax, 5
// X86_64-NEXT:      xor edx, eax
// X86_64-NEXT:      add ecx, 1
// X86_64-NEXT:      mov rax, rdx
// X86_64-NEXT:      jmp short 2
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9sum_while:
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      cmp rcx, 0xa
// X86_64-NEXT:      jae short 4
// X86_64-NEXT:      add rax, rcx
// X86_64-NEXT:      rol rax, 7
// X86_64-NEXT:      add rcx, 1
// X86_64-NEXT:      jmp short 2
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture18chacha20_20_rounds:
// RUSTC-ASM-NEXT:      push rbp
// RUSTC-ASM-NEXT:      push r15
// RUSTC-ASM-NEXT:      push r14
// RUSTC-ASM-NEXT:      push r13
// RUSTC-ASM-NEXT:      push r12
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rdi]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 4]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 20], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 24], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 12]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 28], eax
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov ebp, dword ptr [rdi + 20]
// RUSTC-ASM-NEXT:      mov r15d, dword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      mov r13d, dword ptr [rdi + 28]
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rdi + 36]
// RUSTC-ASM-NEXT:      mov r10d, dword ptr [rdi + 40]
// RUSTC-ASM-NEXT:      mov r11d, dword ptr [rdi + 44]
// RUSTC-ASM-NEXT:      mov r14d, dword ptr [rdi + 48]
// RUSTC-ASM-NEXT:      mov r12d, dword ptr [rdi + 52]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 56]
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 8], rdi
// RUSTC-ASM-NEXT:      mov ebx, dword ptr [rdi + 60]
// RUSTC-ASM-NEXT:      mov edi, edx
// RUSTC-ASM-NEXT:      mov edx, 10
// RUSTC-ASM-NEXT:  .LBB0_1:
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 12], edx
// RUSTC-ASM-NEXT:      add edi, ecx
// RUSTC-ASM-NEXT:      xor r14d, edi
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      add esi, r14d
// RUSTC-ASM-NEXT:      xor ecx, esi
// RUSTC-ASM-NEXT:      rol ecx, 12
// RUSTC-ASM-NEXT:      add edi, ecx
// RUSTC-ASM-NEXT:      xor r14d, edi
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add esi, r14d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 16], esi
// RUSTC-ASM-NEXT:      xor ecx, esi
// RUSTC-ASM-NEXT:      rol ecx, 7
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 20]
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 16
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 12
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 8
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 7
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 24]
// RUSTC-ASM-NEXT:      add esi, r15d
// RUSTC-ASM-NEXT:      xor eax, esi
// RUSTC-ASM-NEXT:      rol eax, 16
// RUSTC-ASM-NEXT:      add r10d, eax
// RUSTC-ASM-NEXT:      xor r15d, r10d
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add esi, r15d
// RUSTC-ASM-NEXT:      xor eax, esi
// RUSTC-ASM-NEXT:      rol eax, 8
// RUSTC-ASM-NEXT:      add r10d, eax
// RUSTC-ASM-NEXT:      xor r15d, r10d
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      mov r8d, dword ptr [rsp - 28]
// RUSTC-ASM-NEXT:      add r8d, r13d
// RUSTC-ASM-NEXT:      xor ebx, r8d
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      add r11d, ebx
// RUSTC-ASM-NEXT:      xor r13d, r11d
// RUSTC-ASM-NEXT:      rol r13d, 12
// RUSTC-ASM-NEXT:      add r8d, r13d
// RUSTC-ASM-NEXT:      xor ebx, r8d
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add r11d, ebx
// RUSTC-ASM-NEXT:      xor r13d, r11d
// RUSTC-ASM-NEXT:      rol r13d, 7
// RUSTC-ASM-NEXT:      add edi, ebp
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor ebp, r10d
// RUSTC-ASM-NEXT:      rol ebp, 12
// RUSTC-ASM-NEXT:      add edi, ebp
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor ebp, r10d
// RUSTC-ASM-NEXT:      rol ebp, 7
// RUSTC-ASM-NEXT:      add edx, r15d
// RUSTC-ASM-NEXT:      xor r14d, edx
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      add r11d, r14d
// RUSTC-ASM-NEXT:      xor r15d, r11d
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add edx, r15d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 20], edx
// RUSTC-ASM-NEXT:      xor r14d, edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 12]
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add r11d, r14d
// RUSTC-ASM-NEXT:      xor r15d, r11d
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      add esi, r13d
// RUSTC-ASM-NEXT:      xor r12d, esi
// RUSTC-ASM-NEXT:      rol r12d, 16
// RUSTC-ASM-NEXT:      add dword ptr [rsp - 16], r12d
// RUSTC-ASM-NEXT:      xor r13d, dword ptr [rsp - 16]
// RUSTC-ASM-NEXT:      rol r13d, 12
// RUSTC-ASM-NEXT:      add esi, r13d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 24], esi
// RUSTC-ASM-NEXT:      xor r12d, esi
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 16]
// RUSTC-ASM-NEXT:      rol r12d, 8
// RUSTC-ASM-NEXT:      add esi, r12d
// RUSTC-ASM-NEXT:      xor r13d, esi
// RUSTC-ASM-NEXT:      rol r13d, 7
// RUSTC-ASM-NEXT:      add r8d, ecx
// RUSTC-ASM-NEXT:      xor eax, r8d
// RUSTC-ASM-NEXT:      rol eax, 16
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor ecx, r9d
// RUSTC-ASM-NEXT:      rol ecx, 12
// RUSTC-ASM-NEXT:      add r8d, ecx
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 28], r8d
// RUSTC-ASM-NEXT:      xor eax, r8d
// RUSTC-ASM-NEXT:      rol eax, 8
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor ecx, r9d
// RUSTC-ASM-NEXT:      rol ecx, 7
// RUSTC-ASM-NEXT:      dec edx
// RUSTC-ASM-NEXT:      jne .LBB0_1
// RUSTC-ASM-NEXT:      mov edx, edi
// RUSTC-ASM-NEXT:      mov rdi, qword ptr [rsp - 8]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi], edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 20]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 4], edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 24]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 8], edx
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 28]
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 12], edx
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 16], ecx
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 20], ebp
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 24], r15d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 28], r13d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 32], esi
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 36], r9d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 40], r10d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 44], r11d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 48], r14d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 52], r12d
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 56], eax
// RUSTC-ASM-NEXT:      mov dword ptr [rdi + 60], ebx
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      pop r12
// RUSTC-ASM-NEXT:      pop r13
// RUSTC-ASM-NEXT:      pop r14
// RUSTC-ASM-NEXT:      pop r15
// RUSTC-ASM-NEXT:      pop rbp
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sum_for:
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, edi
// RUSTC-ASM-NEXT:      lea ecx, [rax + 1]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 2]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 3]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 4]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 5]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 6]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 7]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 8]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      lea ecx, [rax + 9]
// RUSTC-ASM-NEXT:      rol eax, 27
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9sum_while:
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
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sum_for:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 3000
// RUSTC-MCA-NEXT:      Total Cycles: 786
// RUSTC-MCA-NEXT:      Total uOps: 3000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.82
// RUSTC-MCA-NEXT:      IPC: 3.82
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9sum_while:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1900
// RUSTC-MCA-NEXT:      Total Cycles: 511
// RUSTC-MCA-NEXT:      Total uOps: 1900
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.72
// RUSTC-MCA-NEXT:      IPC: 3.72
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// FILECHECK-END RUSTC-MCA
