macro_rules! quarter_round {
    ($a:ident, $b:ident, $c:ident, $d:ident) => {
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

macro_rules! xor_word {
    ($block:ident, $state:ident, $word:literal, $value:ident) => {
        (*$block)[$word] ^= $value.wrapping_add($state[$word]);
    };
}

/// # Safety
/// `data` must hold 16 writable blocks disjoint from `state`, with no counter wrap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn chacha20_xor_16(state: &mut [u32; 16], data: *mut [u32; 16]) {
    let mut block_index = 0;
    while block_index < 16 {
        let mut x0 = state[0];
        let mut x1 = state[1];
        let mut x2 = state[2];
        let mut x3 = state[3];
        let mut x4 = state[4];
        let mut x5 = state[5];
        let mut x6 = state[6];
        let mut x7 = state[7];
        let mut x8 = state[8];
        let mut x9 = state[9];
        let mut x10 = state[10];
        let mut x11 = state[11];
        let mut x12 = state[12];
        let mut x13 = state[13];
        let mut x14 = state[14];
        let mut x15 = state[15];

        let mut round = 0;
        while round < 10 {
            quarter_round!(x0, x4, x8, x12);
            quarter_round!(x1, x5, x9, x13);
            quarter_round!(x2, x6, x10, x14);
            quarter_round!(x3, x7, x11, x15);
            quarter_round!(x0, x5, x10, x15);
            quarter_round!(x1, x6, x11, x12);
            quarter_round!(x2, x7, x8, x13);
            quarter_round!(x3, x4, x9, x14);
            round += 1;
        }

        unsafe {
            let block = data.add(block_index);
            xor_word!(block, state, 0, x0);
            xor_word!(block, state, 1, x1);
            xor_word!(block, state, 2, x2);
            xor_word!(block, state, 3, x3);
            xor_word!(block, state, 4, x4);
            xor_word!(block, state, 5, x5);
            xor_word!(block, state, 6, x6);
            xor_word!(block, state, 7, x7);
            xor_word!(block, state, 8, x8);
            xor_word!(block, state, 9, x9);
            xor_word!(block, state, 10, x10);
            xor_word!(block, state, 11, x11);
            xor_word!(block, state, 12, x12);
            xor_word!(block, state, 13, x13);
            xor_word!(block, state, 14, x14);
            xor_word!(block, state, 15, x15);
        }
        state[12] = state[12].wrapping_add(1);
        block_index += 1;
    }
}

#[cfg(any(ct_driver, ct_timecop))]
fn inputs() -> ([u32; 16], [[u32; 16]; 16]) {
    let state = [
        0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574,
        0x0302_0100, 0x0706_0504, 0x0b0a_0908, 0x0f0e_0d0c,
        0x1312_1110, 0x1716_1514, 0x1b1a_1918, 0x1f1e_1d1c,
        1, 0x0900_0000, 0x4a00_0000, 0,
    ];
    let data = std::array::from_fn(|block| {
        std::array::from_fn(|word| (block as u32).wrapping_mul(0x9e37_79b9 ^ word as u32))
    });
    (state, data)
}

#[cfg(ct_driver)]
fn main() {
    let (mut state, mut data) = inputs();
    let mut expected_state = state;
    expected_state[12] += 16;
    unsafe { fixture::chacha20_xor_16(&mut state, data.as_mut_ptr()) };
    assert_eq!(data[0], [
        0xe4e7_f110, 0x1559_3bd1, 0x1fdd_0f50, 0xc471_20a3,
        0xc7f4_d1c7, 0x0368_c033, 0x9aaa_2204, 0x4e6c_d4c3,
        0x4664_82d2, 0x09aa_9f07, 0x05d7_c214, 0xa202_8bd9,
        0xd19c_12b5, 0xb94e_16de, 0xe883_d0cb, 0x4e3c_50a2,
    ]);
    assert_eq!(state, expected_state);
    println!("{data:08x?}");
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    let (mut state, mut data) = inputs();
    timecop::secret(&mut state);
    timecop::secret(&mut data);
    unsafe { fixture::chacha20_xor_16(&mut state, data.as_mut_ptr()) };
    timecop::observe(&mut state);
    timecop::observe(&mut data);
}

// X86_64_CT-LABEL: chacha20_xor_16:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT-DAG: {{j[a-z]+}}
// X86_64_CT-DAG: mov dword ptr [{{[a-z0-9]+\+[a-z0-9]+}}+0x3c],
// X86_64_CT-DAG: ret
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: chacha20_xor_16:
// X86_64-NEXT:      push rbx
// X86_64-NEXT:      push rbp
// X86_64-NEXT:      push r12
// X86_64-NEXT:      push r13
// X86_64-NEXT:      push r14
// X86_64-NEXT:      push r15
// X86_64-NEXT:      mov qword ptr [rsp-0x58], rdi
// X86_64-NEXT:      mov qword ptr [rsp-0x50], rsi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      mov qword ptr [rsp-8], rsi
// X86_64-NEXT:      cmp rsi, 0x10
// X86_64-NEXT:      jae short 4
// X86_64-NEXT:      mov r10, qword ptr [rsp-0x58]
// X86_64-NEXT:      mov qword ptr [rsp-8], rsi
// X86_64-NEXT:      mov ecx, dword ptr [r10]
// X86_64-NEXT:      mov qword ptr [rsp-0x40], rcx
// X86_64-NEXT:      mov esi, dword ptr [r10+4]
// X86_64-NEXT:      mov qword ptr [rsp-0x38], rsi
// X86_64-NEXT:      mov edi, dword ptr [r10+8]
// X86_64-NEXT:      mov esi, dword ptr [r10+0xc]
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rsi
// X86_64-NEXT:      mov eax, dword ptr [r10+0x20]
// X86_64-NEXT:      mov qword ptr [rsp-0x28], rax
// X86_64-NEXT:      mov r12d, dword ptr [r10+0x24]
// X86_64-NEXT:      mov qword ptr [rsp-0x20], r12
// X86_64-NEXT:      mov ebx, dword ptr [r10+0x28]
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rbx
// X86_64-NEXT:      mov ebp, dword ptr [r10+0x2c]
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rbp
// X86_64-NEXT:      mov ecx, dword ptr [r10+0x3c]
// X86_64-NEXT:      mov r15d, dword ptr [r10+0x14]
// X86_64-NEXT:      mov r9d, dword ptr [r10+0x30]
// X86_64-NEXT:      mov r14d, dword ptr [r10+0x18]
// X86_64-NEXT:      mov r8d, dword ptr [r10+0x34]
// X86_64-NEXT:      mov r13d, dword ptr [r10+0x1c]
// X86_64-NEXT:      mov edx, dword ptr [r10+0x38]
// X86_64-NEXT:      mov r12d, dword ptr [r10+0x10]
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      mov qword ptr [rsp-0x48], r10
// X86_64-NEXT:      jmp short 5
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      mov qword ptr [rsp-0x58], r11
// X86_64-NEXT:      mov qword ptr [rsp-0x50], r11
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
// X86_64-NEXT:      cmp r10, 0xa
// X86_64-NEXT:      jge short 7
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x40]
// X86_64-NEXT:      mov qword ptr [rsp-0x48], r10
// X86_64-NEXT:      add eax, r12d
// X86_64-NEXT:      mov rbx, qword ptr [rsp-0x38]
// X86_64-NEXT:      add ebx, r15d
// X86_64-NEXT:      add edi, r14d
// X86_64-NEXT:      mov rsi, qword ptr [rsp-0x30]
// X86_64-NEXT:      add esi, r13d
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rsi
// X86_64-NEXT:      xor r9d, eax
// X86_64-NEXT:      xor r8d, ebx
// X86_64-NEXT:      xor edx, edi
// X86_64-NEXT:      xor ecx, esi
// X86_64-NEXT:      rol r9d, 0x10
// X86_64-NEXT:      rol r8d, 0x10
// X86_64-NEXT:      rol edx, 0x10
// X86_64-NEXT:      rol ecx, 0x10
// X86_64-NEXT:      mov rsi, qword ptr [rsp-0x28]
// X86_64-NEXT:      add esi, r9d
// X86_64-NEXT:      mov r10, qword ptr [rsp-0x20]
// X86_64-NEXT:      add r10d, r8d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      add ebp, edx
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rbp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      add ebp, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rbp
// X86_64-NEXT:      xor r12d, esi
// X86_64-NEXT:      xor r15d, r10d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      xor r14d, ebp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      xor r13d, ebp
// X86_64-NEXT:      rol r12d, 0xc
// X86_64-NEXT:      rol r15d, 0xc
// X86_64-NEXT:      rol r14d, 0xc
// X86_64-NEXT:      rol r13d, 0xc
// X86_64-NEXT:      add eax, r12d
// X86_64-NEXT:      add ebx, r15d
// X86_64-NEXT:      add edi, r14d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x30]
// X86_64-NEXT:      add ebp, r13d
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rbp
// X86_64-NEXT:      xor r8d, ebx
// X86_64-NEXT:      xor edx, edi
// X86_64-NEXT:      xor ecx, ebp
// X86_64-NEXT:      xor r9d, eax
// X86_64-NEXT:      rol r8d, 8
// X86_64-NEXT:      rol edx, 8
// X86_64-NEXT:      rol ecx, 8
// X86_64-NEXT:      rol r9d, 8
// X86_64-NEXT:      add r10d, r8d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      add ebp, edx
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rbp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      add ebp, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rbp
// X86_64-NEXT:      add esi, r9d
// X86_64-NEXT:      xor r15d, r10d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      xor r14d, ebp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      xor r13d, ebp
// X86_64-NEXT:      xor r12d, esi
// X86_64-NEXT:      rol r15d, 7
// X86_64-NEXT:      rol r14d, 7
// X86_64-NEXT:      rol r13d, 7
// X86_64-NEXT:      rol r12d, 7
// X86_64-NEXT:      add eax, r15d
// X86_64-NEXT:      add ebx, r14d
// X86_64-NEXT:      add edi, r13d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x30]
// X86_64-NEXT:      add ebp, r12d
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rbp
// X86_64-NEXT:      xor ecx, eax
// X86_64-NEXT:      xor r9d, ebx
// X86_64-NEXT:      xor r8d, edi
// X86_64-NEXT:      xor edx, ebp
// X86_64-NEXT:      rol ecx, 0x10
// X86_64-NEXT:      rol r9d, 0x10
// X86_64-NEXT:      rol r8d, 0x10
// X86_64-NEXT:      rol edx, 0x10
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      add ebp, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rbp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      add ebp, r9d
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rbp
// X86_64-NEXT:      add esi, r8d
// X86_64-NEXT:      add r10d, edx
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      xor r15d, ebp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      xor r14d, ebp
// X86_64-NEXT:      xor r13d, esi
// X86_64-NEXT:      xor r12d, r10d
// X86_64-NEXT:      rol r15d, 0xc
// X86_64-NEXT:      rol r14d, 0xc
// X86_64-NEXT:      rol r13d, 0xc
// X86_64-NEXT:      rol r12d, 0xc
// X86_64-NEXT:      add eax, r15d
// X86_64-NEXT:      add ebx, r14d
// X86_64-NEXT:      add edi, r13d
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x30]
// X86_64-NEXT:      add ebp, r12d
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rbp
// X86_64-NEXT:      xor r8d, edi
// X86_64-NEXT:      xor edx, ebp
// X86_64-NEXT:      xor ecx, eax
// X86_64-NEXT:      xor r9d, ebx
// X86_64-NEXT:      rol r8d, 8
// X86_64-NEXT:      rol edx, 8
// X86_64-NEXT:      rol ecx, 8
// X86_64-NEXT:      rol r9d, 8
// X86_64-NEXT:      add esi, r8d
// X86_64-NEXT:      add r10d, edx
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      add ebp, ecx
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rbp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      add ebp, r9d
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rbp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x18]
// X86_64-NEXT:      xor r15d, ebp
// X86_64-NEXT:      mov rbp, qword ptr [rsp-0x10]
// X86_64-NEXT:      xor r14d, ebp
// X86_64-NEXT:      xor r13d, esi
// X86_64-NEXT:      mov qword ptr [rsp-0x28], rsi
// X86_64-NEXT:      xor r12d, r10d
// X86_64-NEXT:      mov qword ptr [rsp-0x20], r10
// X86_64-NEXT:      rol r15d, 7
// X86_64-NEXT:      rol r14d, 7
// X86_64-NEXT:      rol r13d, 7
// X86_64-NEXT:      rol r12d, 7
// X86_64-NEXT:      mov r10, qword ptr [rsp-0x48]
// X86_64-NEXT:      add r10d, 1
// X86_64-NEXT:      mov qword ptr [rsp-0x40], rax
// X86_64-NEXT:      mov qword ptr [rsp-0x38], rbx
// X86_64-NEXT:      jmp short 5
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x40]
// X86_64-NEXT:      mov r10, qword ptr [rsp-8]
// X86_64-NEXT:      mov rbx, qword ptr [rsp-0x38]
// X86_64-NEXT:      mov rsi, r10
// X86_64-NEXT:      shl rsi, 6
// X86_64-NEXT:      mov r10, qword ptr [rsp-0x58]
// X86_64-NEXT:      add eax, dword ptr [r10]
// X86_64-NEXT:      mov r10, qword ptr [rsp-0x50]
// X86_64-NEXT:      xor eax, dword ptr [r10+rsi]
// X86_64-NEXT:      mov dword ptr [r10+rsi], eax
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x58]
// X86_64-NEXT:      add ebx, dword ptr [rax+4]
// X86_64-NEXT:      xor ebx, dword ptr [r10+rsi+4]
// X86_64-NEXT:      mov dword ptr [r10+rsi+4], ebx
// X86_64-NEXT:      add edi, dword ptr [rax+8]
// X86_64-NEXT:      xor edi, dword ptr [r10+rsi+8]
// X86_64-NEXT:      mov dword ptr [r10+rsi+8], edi
// X86_64-NEXT:      mov rdi, qword ptr [rsp-0x30]
// X86_64-NEXT:      add edi, dword ptr [rax+0xc]
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rdi
// X86_64-NEXT:      xor edi, dword ptr [r10+rsi+0xc]
// X86_64-NEXT:      mov qword ptr [rsp-0x30], rdi
// X86_64-NEXT:      mov dword ptr [r10+rsi+0xc], edi
// X86_64-NEXT:      add r12d, dword ptr [rax+0x10]
// X86_64-NEXT:      xor r12d, dword ptr [r10+rsi+0x10]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x10], r12d
// X86_64-NEXT:      add r15d, dword ptr [rax+0x14]
// X86_64-NEXT:      xor r15d, dword ptr [r10+rsi+0x14]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x14], r15d
// X86_64-NEXT:      mov rdi, qword ptr [rsp-0x58]
// X86_64-NEXT:      add r14d, dword ptr [rdi+0x18]
// X86_64-NEXT:      xor r14d, dword ptr [r10+rsi+0x18]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x18], r14d
// X86_64-NEXT:      add r13d, dword ptr [rax+0x1c]
// X86_64-NEXT:      xor r13d, dword ptr [r10+rsi+0x1c]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x1c], r13d
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x28]
// X86_64-NEXT:      add eax, dword ptr [rdi+0x20]
// X86_64-NEXT:      xor eax, dword ptr [r10+rsi+0x20]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x20], eax
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x20]
// X86_64-NEXT:      add eax, dword ptr [rdi+0x24]
// X86_64-NEXT:      xor eax, dword ptr [r10+rsi+0x24]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x24], eax
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x18]
// X86_64-NEXT:      add eax, dword ptr [rdi+0x28]
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rax
// X86_64-NEXT:      xor eax, dword ptr [r10+rsi+0x28]
// X86_64-NEXT:      mov qword ptr [rsp-0x18], rax
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x28], eax
// X86_64-NEXT:      mov rax, qword ptr [rsp-0x58]
// X86_64-NEXT:      mov rdi, qword ptr [rsp-0x10]
// X86_64-NEXT:      add edi, dword ptr [rax+0x2c]
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rdi
// X86_64-NEXT:      xor edi, dword ptr [r10+rsi+0x2c]
// X86_64-NEXT:      mov qword ptr [rsp-0x10], rdi
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x2c], edi
// X86_64-NEXT:      add r9d, dword ptr [rax+0x30]
// X86_64-NEXT:      xor r9d, dword ptr [r10+rsi+0x30]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x30], r9d
// X86_64-NEXT:      add r8d, dword ptr [rax+0x34]
// X86_64-NEXT:      xor r8d, dword ptr [r10+rsi+0x34]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x34], r8d
// X86_64-NEXT:      add edx, dword ptr [rax+0x38]
// X86_64-NEXT:      xor edx, dword ptr [r10+rsi+0x38]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x38], edx
// X86_64-NEXT:      add ecx, dword ptr [rax+0x3c]
// X86_64-NEXT:      xor ecx, dword ptr [r10+rsi+0x3c]
// X86_64-NEXT:      mov dword ptr [r10+rsi+0x3c], ecx
// X86_64-NEXT:      mov eax, dword ptr [rax+0x30]
// X86_64-NEXT:      add eax, 1
// X86_64-NEXT:      mov rcx, qword ptr [rsp-8]
// X86_64-NEXT:      add rcx, 1
// X86_64-NEXT:      mov qword ptr [rsp-8], rcx
// X86_64-NEXT:      mov rcx, qword ptr [rsp-0x58]
// X86_64-NEXT:      mov dword ptr [rcx+0x30], eax
// X86_64-NEXT:      mov rsi, qword ptr [rsp-8]
// X86_64-NEXT:      mov qword ptr [rsp-0x50], r10
// X86_64-NEXT:      jmp short 2
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: chacha20_xor_16:
// RUSTC-ASM-NEXT:      push rbp
// RUSTC-ASM-NEXT:      push r15
// RUSTC-ASM-NEXT:      push r14
// RUSTC-ASM-NEXT:      push r13
// RUSTC-ASM-NEXT:      push r12
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 8], rsi
// RUSTC-ASM-NEXT:      mov r8d, dword ptr [rdi]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 4]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 32], eax
// RUSTC-ASM-NEXT:      movdqu xmm0, xmmword ptr [rdi + 4]
// RUSTC-ASM-NEXT:      movdqu xmm1, xmmword ptr [rdi + 20]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 20]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 36], eax
// RUSTC-ASM-NEXT:      movups xmm2, xmmword ptr [rdi + 36]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 40]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 40], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 36]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 44], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 44]
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rdi + 52]
// RUSTC-ASM-NEXT:      mov ebx, dword ptr [rdi + 56]
// RUSTC-ASM-NEXT:      mov r11d, dword ptr [rdi + 60]
// RUSTC-ASM-NEXT:      mov ebp, dword ptr [rdi + 48]
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 64], ecx
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 12]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 68], ecx
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 72], ecx
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 48], eax
// RUSTC-ASM-NEXT:      movd xmm3, eax
// RUSTC-ASM-NEXT:      shufps xmm3, xmm2, 48
// RUSTC-ASM-NEXT:      shufps xmm2, xmm3, 132
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 76], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 28]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 80], eax
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 16], rdi
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 84], eax
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 96], 0
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 28], r8d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 52], esi
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 56], ebx
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 60], r11d
// RUSTC-ASM-NEXT:  .LBB0_1:
// RUSTC-ASM-NEXT:      mov ecx, 10
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rsp - 32]
// RUSTC-ASM-NEXT:      mov edi, dword ptr [rsp - 64]
// RUSTC-ASM-NEXT:      mov r13d, dword ptr [rsp - 68]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 84]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], eax
// RUSTC-ASM-NEXT:      mov r10d, dword ptr [rsp - 44]
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 40]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 108], eax
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 48]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 100], eax
// RUSTC-ASM-NEXT:      mov r14d, r11d
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 36]
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 24], ebp
// RUSTC-ASM-NEXT:      mov r12d, dword ptr [rsp - 76]
// RUSTC-ASM-NEXT:      mov r11d, esi
// RUSTC-ASM-NEXT:      mov r15d, dword ptr [rsp - 80]
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 72]
// RUSTC-ASM-NEXT:  .LBB0_2:
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 104], ecx
// RUSTC-ASM-NEXT:      add r8d, esi
// RUSTC-ASM-NEXT:      xor ebp, r8d
// RUSTC-ASM-NEXT:      rol ebp, 16
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      add ecx, ebp
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      rol esi, 12
// RUSTC-ASM-NEXT:      add r8d, esi
// RUSTC-ASM-NEXT:      xor ebp, r8d
// RUSTC-ASM-NEXT:      rol ebp, 8
// RUSTC-ASM-NEXT:      add ecx, ebp
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], ecx
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      rol esi, 7
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor r11d, r9d
// RUSTC-ASM-NEXT:      rol r11d, 16
// RUSTC-ASM-NEXT:      add r10d, r11d
// RUSTC-ASM-NEXT:      xor eax, r10d
// RUSTC-ASM-NEXT:      rol eax, 12
// RUSTC-ASM-NEXT:      add r9d, eax
// RUSTC-ASM-NEXT:      xor r11d, r9d
// RUSTC-ASM-NEXT:      rol r11d, 8
// RUSTC-ASM-NEXT:      add r10d, r11d
// RUSTC-ASM-NEXT:      xor eax, r10d
// RUSTC-ASM-NEXT:      rol eax, 7
// RUSTC-ASM-NEXT:      add edi, r12d
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 108]
// RUSTC-ASM-NEXT:      add ecx, ebx
// RUSTC-ASM-NEXT:      xor r12d, ecx
// RUSTC-ASM-NEXT:      rol r12d, 12
// RUSTC-ASM-NEXT:      add edi, r12d
// RUSTC-ASM-NEXT:      xor ebx, edi
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add ecx, ebx
// RUSTC-ASM-NEXT:      xor r12d, ecx
// RUSTC-ASM-NEXT:      rol r12d, 7
// RUSTC-ASM-NEXT:      add r13d, r15d
// RUSTC-ASM-NEXT:      xor r14d, r13d
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      mov edx, dword ptr [rsp - 100]
// RUSTC-ASM-NEXT:      add edx, r14d
// RUSTC-ASM-NEXT:      xor r15d, edx
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add r13d, r15d
// RUSTC-ASM-NEXT:      xor r14d, r13d
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add edx, r14d
// RUSTC-ASM-NEXT:      xor r15d, edx
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      add r8d, eax
// RUSTC-ASM-NEXT:      xor r14d, r8d
// RUSTC-ASM-NEXT:      rol r14d, 16
// RUSTC-ASM-NEXT:      add ecx, r14d
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      rol eax, 12
// RUSTC-ASM-NEXT:      add r8d, eax
// RUSTC-ASM-NEXT:      xor r14d, r8d
// RUSTC-ASM-NEXT:      rol r14d, 8
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 16
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 12
// RUSTC-ASM-NEXT:      add edi, r15d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 108], edi
// RUSTC-ASM-NEXT:      xor r11d, edi
// RUSTC-ASM-NEXT:      rol r11d, 16
// RUSTC-ASM-NEXT:      mov edi, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      add edi, r11d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], edi
// RUSTC-ASM-NEXT:      xor r15d, edi
// RUSTC-ASM-NEXT:      mov edi, dword ptr [rsp - 108]
// RUSTC-ASM-NEXT:      rol r15d, 12
// RUSTC-ASM-NEXT:      add r13d, esi
// RUSTC-ASM-NEXT:      xor ebx, r13d
// RUSTC-ASM-NEXT:      rol ebx, 16
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor esi, r10d
// RUSTC-ASM-NEXT:      rol esi, 12
// RUSTC-ASM-NEXT:      add r9d, r12d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 20], r9d
// RUSTC-ASM-NEXT:      add edi, r15d
// RUSTC-ASM-NEXT:      xor r11d, edi
// RUSTC-ASM-NEXT:      rol r11d, 8
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      add r9d, r11d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 112], r9d
// RUSTC-ASM-NEXT:      xor r15d, r9d
// RUSTC-ASM-NEXT:      mov r9d, dword ptr [rsp - 20]
// RUSTC-ASM-NEXT:      rol r15d, 7
// RUSTC-ASM-NEXT:      add r13d, esi
// RUSTC-ASM-NEXT:      xor ebx, r13d
// RUSTC-ASM-NEXT:      rol ebx, 8
// RUSTC-ASM-NEXT:      add ecx, r14d
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 108], ecx
// RUSTC-ASM-NEXT:      xor eax, ecx
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 104]
// RUSTC-ASM-NEXT:      rol eax, 7
// RUSTC-ASM-NEXT:      xor ebp, r9d
// RUSTC-ASM-NEXT:      rol ebp, 8
// RUSTC-ASM-NEXT:      add edx, ebp
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 100], edx
// RUSTC-ASM-NEXT:      xor r12d, edx
// RUSTC-ASM-NEXT:      rol r12d, 7
// RUSTC-ASM-NEXT:      add r10d, ebx
// RUSTC-ASM-NEXT:      xor esi, r10d
// RUSTC-ASM-NEXT:      rol esi, 7
// RUSTC-ASM-NEXT:      dec ecx
// RUSTC-ASM-NEXT:      jne .LBB0_2
// RUSTC-ASM-NEXT:      mov dword ptr [rsp - 104], r10d
// RUSTC-ASM-NEXT:      mov rdx, qword ptr [rsp - 96]
// RUSTC-ASM-NEXT:      shl rdx, 6
// RUSTC-ASM-NEXT:      mov ecx, dword ptr [rsp - 28]
// RUSTC-ASM-NEXT:      add r8d, ecx
// RUSTC-ASM-NEXT:      mov r10, qword ptr [rsp - 8]
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx], r8d
// RUSTC-ASM-NEXT:      mov r8d, ecx
// RUSTC-ASM-NEXT:      movd xmm4, esi
// RUSTC-ASM-NEXT:      movd xmm3, r13d
// RUSTC-ASM-NEXT:      movd xmm6, edi
// RUSTC-ASM-NEXT:      movd xmm5, r9d
// RUSTC-ASM-NEXT:      movd xmm7, dword ptr [rsp - 112]
// RUSTC-ASM-NEXT:      movd xmm8, r15d
// RUSTC-ASM-NEXT:      movd xmm9, r12d
// RUSTC-ASM-NEXT:      movd xmm10, eax
// RUSTC-ASM-NEXT:      movd xmm11, ebp
// RUSTC-ASM-NEXT:      movd xmm12, dword ptr [rsp - 100]
// RUSTC-ASM-NEXT:      movd xmm13, dword ptr [rsp - 108]
// RUSTC-ASM-NEXT:      movd xmm14, dword ptr [rsp - 104]
// RUSTC-ASM-NEXT:      punpckldq xmm3, xmm4
// RUSTC-ASM-NEXT:      punpckldq xmm5, xmm6
// RUSTC-ASM-NEXT:      punpcklqdq xmm5, xmm3
// RUSTC-ASM-NEXT:      paddd xmm5, xmm0
// RUSTC-ASM-NEXT:      movdqu xmm3, xmmword ptr [r10 + rdx + 4]
// RUSTC-ASM-NEXT:      pxor xmm3, xmm5
// RUSTC-ASM-NEXT:      movdqu xmm4, xmmword ptr [r10 + rdx + 20]
// RUSTC-ASM-NEXT:      movdqu xmm5, xmmword ptr [r10 + rdx + 36]
// RUSTC-ASM-NEXT:      movdqu xmmword ptr [r10 + rdx + 4], xmm3
// RUSTC-ASM-NEXT:      punpckldq xmm8, xmm7
// RUSTC-ASM-NEXT:      punpckldq xmm10, xmm9
// RUSTC-ASM-NEXT:      punpcklqdq xmm10, xmm8
// RUSTC-ASM-NEXT:      paddd xmm10, xmm1
// RUSTC-ASM-NEXT:      pxor xmm10, xmm4
// RUSTC-ASM-NEXT:      movdqu xmmword ptr [r10 + rdx + 20], xmm10
// RUSTC-ASM-NEXT:      punpckldq xmm12, xmm11
// RUSTC-ASM-NEXT:      punpckldq xmm14, xmm13
// RUSTC-ASM-NEXT:      punpcklqdq xmm14, xmm12
// RUSTC-ASM-NEXT:      mov ebp, dword ptr [rsp - 24]
// RUSTC-ASM-NEXT:      movd xmm3, ebp
// RUSTC-ASM-NEXT:      shufps xmm3, xmm2, 228
// RUSTC-ASM-NEXT:      movaps xmm4, xmm2
// RUSTC-ASM-NEXT:      shufps xmm4, xmm3, 36
// RUSTC-ASM-NEXT:      paddd xmm4, xmm14
// RUSTC-ASM-NEXT:      pxor xmm4, xmm5
// RUSTC-ASM-NEXT:      movdqu xmmword ptr [r10 + rdx + 36], xmm4
// RUSTC-ASM-NEXT:      mov esi, dword ptr [rsp - 52]
// RUSTC-ASM-NEXT:      add r11d, esi
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx + 52], r11d
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rsp - 56]
// RUSTC-ASM-NEXT:      add ebx, eax
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx + 56], ebx
// RUSTC-ASM-NEXT:      mov ebx, eax
// RUSTC-ASM-NEXT:      mov r11d, dword ptr [rsp - 60]
// RUSTC-ASM-NEXT:      add r14d, r11d
// RUSTC-ASM-NEXT:      xor dword ptr [r10 + rdx + 60], r14d
// RUSTC-ASM-NEXT:      inc ebp
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rsp - 96]
// RUSTC-ASM-NEXT:      inc rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rsp - 96], rcx
// RUSTC-ASM-NEXT:      cmp rcx, 16
// RUSTC-ASM-NEXT:      jne .LBB0_1
// RUSTC-ASM-NEXT:      mov rax, qword ptr [rsp - 16]
// RUSTC-ASM-NEXT:      mov dword ptr [rax + 48], ebp
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      pop r12
// RUSTC-ASM-NEXT:      pop r13
// RUSTC-ASM-NEXT:      pop r14
// RUSTC-ASM-NEXT:      pop r15
// RUSTC-ASM-NEXT:      pop rbp
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// FILECHECK-END RUSTC-MCA
