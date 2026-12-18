// Full Ascon (NIST SP 800-232) permutation round mutating `&mut [u64; 5]` in place.
pub fn ascon_round(s: &mut [u64; 5], rc: u64) {
    // Constant addition
    s[2] ^= rc;

    // Substitution layer (5-bit bitsliced S-box)
    s[0] ^= s[4];
    s[4] ^= s[3];
    s[2] ^= s[1];
    let t0 = !s[0] & s[1];
    let t1 = !s[1] & s[2];
    let t2 = !s[2] & s[3];
    let t3 = !s[3] & s[4];
    let t4 = !s[4] & s[0];
    s[0] ^= t1;
    s[1] ^= t2;
    s[2] ^= t3;
    s[3] ^= t4;
    s[4] ^= t0;
    s[1] ^= s[0];
    s[0] ^= s[4];
    s[3] ^= s[2];
    s[2] = !s[2];

    // Linear diffusion layer
    s[0] ^= s[0].rotate_right(19) ^ s[0].rotate_right(28);
    s[1] ^= s[1].rotate_right(61) ^ s[1].rotate_right(39);
    s[2] ^= s[2].rotate_right(1) ^ s[2].rotate_right(6);
    s[3] ^= s[3].rotate_right(10) ^ s[3].rotate_right(17);
    s[4] ^= s[4].rotate_right(7) ^ s[4].rotate_right(41);
}

#[cfg(ct_driver)]
fn main() {
    let mut states = [
        [0x8040_0c06_0000_0000, 0x0123_4567_89ab_cdef, 0xfedc_ba98_7654_3210, 0xdead_beef, 0xcafe_babe],
        [0, 0, 0, 0, 0],
        [u64::MAX, 1, 2, 3, 4],
    ];
    for s in &mut states {
        fixture::ascon_round(s, 0xf0);
        println!("{:#x} {:#x} {:#x} {:#x} {:#x}", s[0], s[1], s[2], s[3], s[4]);
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567_89ab_cdef, u64::MAX, 2, 3, 4];
    secret(&mut state);
    fixture::ascon_round(&mut state, 0xf0);
    observe(&mut state);
}

// X86_64_CT-LABEL: {{.*}}ascon_round:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: ror
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// X86_64-NEXT:      push rbx
// X86_64-NEXT:      push rbp
// X86_64-NEXT:      push r14
// X86_64-NEXT:      mov rcx, qword ptr [rdi]
// X86_64-NEXT:      mov r9, qword ptr [rdi+0x20]
// X86_64-NEXT:      mov rax, qword ptr [rdi+8]
// X86_64-NEXT:      xor rsi, qword ptr [rdi+0x10]
// X86_64-NEXT:      xor rsi, rax
// X86_64-NEXT:      andn r10, rax, rsi
// X86_64-NEXT:      mov r14, rcx
// X86_64-NEXT:      xor r14, r9
// X86_64-NEXT:      mov r8, r14
// X86_64-NEXT:      xor r8, r10
// X86_64-NEXT:      mov qword ptr [rdi], r8
// X86_64-NEXT:      mov rbx, qword ptr [rdi+0x18]
// X86_64-NEXT:      xor r9, rbx
// X86_64-NEXT:      andn rdx, rsi, rbx
// X86_64-NEXT:      xor rdx, rax
// X86_64-NEXT:      xor r8, rdx
// X86_64-NEXT:      mov qword ptr [rdi+8], rdx
// X86_64-NEXT:      andn rdx, rbx, r9
// X86_64-NEXT:      xor rsi, rdx
// X86_64-NEXT:      andn rdx, r9, r14
// X86_64-NEXT:      andn rax, r14, rax
// X86_64-NEXT:      xor rdx, rbx
// X86_64-NEXT:      mov rbp, rcx
// X86_64-NEXT:      xor rbp, r10
// X86_64-NEXT:      xor rcx, r10
// X86_64-NEXT:      xor rbp, rbx
// X86_64-NEXT:      xor rcx, rbx
// X86_64-NEXT:      xor rbp, rax
// X86_64-NEXT:      xor rcx, rax
// X86_64-NEXT:      xor rax, r9
// X86_64-NEXT:      mov qword ptr [rdi+0x10], rsi
// X86_64-NEXT:      mov qword ptr [rdi+0x18], rdx
// X86_64-NEXT:      mov qword ptr [rdi+0x20], r9
// X86_64-NEXT:      xor rdx, rsi
// X86_64-NEXT:      not rsi
// X86_64-NEXT:      mov qword ptr [rdi+0x20], rax
// X86_64-NEXT:      rorx r9, rbp, 0x13
// X86_64-NEXT:      xor rcx, r9
// X86_64-NEXT:      rorx r9, rbp, 0x1c
// X86_64-NEXT:      xor rcx, r9
// X86_64-NEXT:      mov qword ptr [rdi], rcx
// X86_64-NEXT:      rorx r9, r8, 0x3d
// X86_64-NEXT:      rorx r10, r8, 0x27
// X86_64-NEXT:      xor r9, r10
// X86_64-NEXT:      xor r8, r9
// X86_64-NEXT:      mov qword ptr [rdi+8], r8
// X86_64-NEXT:      rorx rcx, rsi, 1
// X86_64-NEXT:      rorx r8, rsi, 6
// X86_64-NEXT:      xor rcx, r8
// X86_64-NEXT:      xor rsi, rcx
// X86_64-NEXT:      mov qword ptr [rdi+0x10], rsi
// X86_64-NEXT:      rorx rcx, rdx, 0xa
// X86_64-NEXT:      rorx rsi, rdx, 0x11
// X86_64-NEXT:      xor rcx, rsi
// X86_64-NEXT:      xor rdx, rcx
// X86_64-NEXT:      mov qword ptr [rdi+0x18], rdx
// X86_64-NEXT:      rorx rcx, rax, 7
// X86_64-NEXT:      rorx rdx, rax, 0x29
// X86_64-NEXT:      xor rcx, rdx
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      mov qword ptr [rdi+0x20], rax
// X86_64-NEXT:      pop r14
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
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// RUSTC-ASM-NEXT:      push r14
// RUSTC-ASM-NEXT:      push rbx
// RUSTC-ASM-NEXT:      xor rsi, qword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rdi + 32]
// RUSTC-ASM-NEXT:      mov r8, qword ptr [rdi]
// RUSTC-ASM-NEXT:      xor r8, rcx
// RUSTC-ASM-NEXT:      mov r9, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov r10, qword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      mov r11, r10
// RUSTC-ASM-NEXT:      xor r11, rcx
// RUSTC-ASM-NEXT:      mov rbx, r9
// RUSTC-ASM-NEXT:      xor rbx, rsi
// RUSTC-ASM-NEXT:      andn rax, r8, r9
// RUSTC-ASM-NEXT:      andn r14, r9, rsi
// RUSTC-ASM-NEXT:      andn rsi, rbx, r10
// RUSTC-ASM-NEXT:      andn rdx, r10, rcx
// RUSTC-ASM-NEXT:      andn rcx, r11, r8
// RUSTC-ASM-NEXT:      xor r14, r8
// RUSTC-ASM-NEXT:      xor rsi, r9
// RUSTC-ASM-NEXT:      xor rdx, rbx
// RUSTC-ASM-NEXT:      xor rcx, r10
// RUSTC-ASM-NEXT:      xor rax, r11
// RUSTC-ASM-NEXT:      xor rsi, r14
// RUSTC-ASM-NEXT:      xor r14, rax
// RUSTC-ASM-NEXT:      xor rcx, rdx
// RUSTC-ASM-NEXT:      not rdx
// RUSTC-ASM-NEXT:      rorx r8, r14, 19
// RUSTC-ASM-NEXT:      rorx r9, r14, 28
// RUSTC-ASM-NEXT:      xor r9, r8
// RUSTC-ASM-NEXT:      xor r9, r14
// RUSTC-ASM-NEXT:      mov qword ptr [rdi], r9
// RUSTC-ASM-NEXT:      rorx r8, rsi, 61
// RUSTC-ASM-NEXT:      rorx r9, rsi, 39
// RUSTC-ASM-NEXT:      xor r9, r8
// RUSTC-ASM-NEXT:      xor r9, rsi
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 8], r9
// RUSTC-ASM-NEXT:      rorx rsi, rdx, 1
// RUSTC-ASM-NEXT:      rorx r8, rdx, 6
// RUSTC-ASM-NEXT:      xor r8, rsi
// RUSTC-ASM-NEXT:      xor r8, rdx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 16], r8
// RUSTC-ASM-NEXT:      rorx rdx, rcx, 10
// RUSTC-ASM-NEXT:      rorx rsi, rcx, 17
// RUSTC-ASM-NEXT:      xor rsi, rdx
// RUSTC-ASM-NEXT:      xor rsi, rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 24], rsi
// RUSTC-ASM-NEXT:      rorx rcx, rax, 7
// RUSTC-ASM-NEXT:      rorx rdx, rax, 41
// RUSTC-ASM-NEXT:      xor rdx, rcx
// RUSTC-ASM-NEXT:      xor rdx, rax
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 32], rdx
// RUSTC-ASM-NEXT:      pop rbx
// RUSTC-ASM-NEXT:      pop r14
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 6700
// MCA-NEXT:      Total Cycles: 1701
// MCA-NEXT:      Total uOps: 7700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 4.53
// MCA-NEXT:      IPC: 3.94
// MCA-NEXT:      Block RThroughput: 14.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 5300
// RUSTC-MCA-NEXT:      Total Cycles: 1508
// RUSTC-MCA-NEXT:      Total uOps: 6000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.98
// RUSTC-MCA-NEXT:      IPC: 3.51
// RUSTC-MCA-NEXT:      Block RThroughput: 10.0
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// AARCH64-NEXT:      ldr x3, [x0, #0]
// AARCH64-NEXT:      ldr x2, [x0, #32]
// AARCH64-NEXT:      eor x9, x3, x2
// AARCH64-NEXT:      ldr x11, [x0, #8]
// AARCH64-NEXT:      mvn x12, x11
// AARCH64-NEXT:      ldr x13, [x0, #16]
// AARCH64-NEXT:      eor x1, x13, x1
// AARCH64-NEXT:      eor x5, x1, x11
// AARCH64-NEXT:      and x7, x12, x5
// AARCH64-NEXT:      eor x4, x9, x7
// AARCH64-NEXT:      str x4, [x0, #0]
// AARCH64-NEXT:      mvn x1, x5
// AARCH64-NEXT:      ldr x8, [x0, #24]
// AARCH64-NEXT:      and x1, x1, x8
// AARCH64-NEXT:      eor x6, x11, x1
// AARCH64-NEXT:      str x6, [x0, #8]
// AARCH64-NEXT:      mvn x1, x8
// AARCH64-NEXT:      eor x10, x2, x8
// AARCH64-NEXT:      and x1, x1, x10
// AARCH64-NEXT:      eor x2, x5, x1
// AARCH64-NEXT:      str x2, [x0, #16]
// AARCH64-NEXT:      mvn x1, x10
// AARCH64-NEXT:      and x1, x1, x9
// AARCH64-NEXT:      eor x5, x8, x1
// AARCH64-NEXT:      str x5, [x0, #24]
// AARCH64-NEXT:      str x10, [x0, #32]
// AARCH64-NEXT:      mvn x1, x9
// AARCH64-NEXT:      and x9, x1, x11
// AARCH64-NEXT:      eor x1, x10, x9
// AARCH64-NEXT:      str x1, [x0, #32]
// AARCH64-NEXT:      eor x10, x3, x7
// AARCH64-NEXT:      eor x10, x10, x8
// AARCH64-NEXT:      eor x10, x10, x9
// AARCH64-NEXT:      ror x11, x10, #19
// AARCH64-NEXT:      ror x10, x10, #28
// AARCH64-NEXT:      eor x3, x3, x7
// AARCH64-NEXT:      eor x3, x3, x8
// AARCH64-NEXT:      eor x3, x3, x9
// AARCH64-NEXT:      eor x3, x3, x11
// AARCH64-NEXT:      eor x3, x3, x10
// AARCH64-NEXT:      str x3, [x0, #0]
// AARCH64-NEXT:      eor x3, x6, x4
// AARCH64-NEXT:      ror x11, x3, #61
// AARCH64-NEXT:      ror x13, x3, #39
// AARCH64-NEXT:      eor x15, x11, x13
// AARCH64-NEXT:      eor x3, x3, x15
// AARCH64-NEXT:      str x3, [x0, #8]
// AARCH64-NEXT:      mvn x3, x2
// AARCH64-NEXT:      ror x4, x3, #1
// AARCH64-NEXT:      ror x6, x3, #6
// AARCH64-NEXT:      eor x4, x4, x6
// AARCH64-NEXT:      eor x3, x3, x4
// AARCH64-NEXT:      str x3, [x0, #16]
// AARCH64-NEXT:      eor x2, x5, x2
// AARCH64-NEXT:      ror x3, x2, #10
// AARCH64-NEXT:      ror x4, x2, #17
// AARCH64-NEXT:      eor x3, x3, x4
// AARCH64-NEXT:      eor x2, x2, x3
// AARCH64-NEXT:      str x2, [x0, #24]
// AARCH64-NEXT:      ror x2, x1, #7
// AARCH64-NEXT:      ror x3, x1, #41
// AARCH64-NEXT:      eor x2, x2, x3
// AARCH64-NEXT:      eor x1, x1, x2
// AARCH64-NEXT:      str x1, [x0, #32]
// AARCH64-NEXT:      mov x0, xzr
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x7, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      mov x9, xzr
// AARCH64-NEXT:      mov x10, xzr
// AARCH64-NEXT:      mov x11, xzr
// AARCH64-NEXT:      mov x12, xzr
// AARCH64-NEXT:      mov x13, xzr
// AARCH64-NEXT:      mov x15, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// RUSTC-AARCH64-NEXT:      ldp x8, x10, [x0, #16]
// RUSTC-AARCH64-NEXT:      ldr x9, [x0, #32]
// RUSTC-AARCH64-NEXT:      ldp x11, x12, [x0]
// RUSTC-AARCH64-NEXT:      eor x8, x8, x1
// RUSTC-AARCH64-NEXT:      eor x13, x10, x9
// RUSTC-AARCH64-NEXT:      eor x11, x11, x9
// RUSTC-AARCH64-NEXT:      eor x14, x12, x8
// RUSTC-AARCH64-NEXT:      bic x8, x8, x12
// RUSTC-AARCH64-NEXT:      bic x15, x12, x11
// RUSTC-AARCH64-NEXT:      bic x16, x10, x14
// RUSTC-AARCH64-NEXT:      eor x8, x8, x11
// RUSTC-AARCH64-NEXT:      eor x15, x15, x13
// RUSTC-AARCH64-NEXT:      bic x9, x9, x10
// RUSTC-AARCH64-NEXT:      bic x11, x11, x13
// RUSTC-AARCH64-NEXT:      eor x12, x16, x12
// RUSTC-AARCH64-NEXT:      eor x13, x8, x15
// RUSTC-AARCH64-NEXT:      eor x16, x14, x9
// RUSTC-AARCH64-NEXT:      eor x8, x12, x8
// RUSTC-AARCH64-NEXT:      ror x12, x13, #28
// RUSTC-AARCH64-NEXT:      eor x10, x11, x10
// RUSTC-AARCH64-NEXT:      eon x9, x14, x9
// RUSTC-AARCH64-NEXT:      ror x11, x8, #39
// RUSTC-AARCH64-NEXT:      eor x10, x16, x10
// RUSTC-AARCH64-NEXT:      ror x14, x9, #6
// RUSTC-AARCH64-NEXT:      eor x12, x12, x13, ror #19
// RUSTC-AARCH64-NEXT:      ror x17, x10, #17
// RUSTC-AARCH64-NEXT:      eor x11, x11, x8, ror #61
// RUSTC-AARCH64-NEXT:      eor x9, x14, x9, ror #1
// RUSTC-AARCH64-NEXT:      ror x14, x15, #41
// RUSTC-AARCH64-NEXT:      eor x12, x12, x13
// RUSTC-AARCH64-NEXT:      eor x13, x17, x10, ror #10
// RUSTC-AARCH64-NEXT:      eor x8, x11, x8
// RUSTC-AARCH64-NEXT:      eor x11, x14, x15, ror #7
// RUSTC-AARCH64-NEXT:      stp x12, x8, [x0]
// RUSTC-AARCH64-NEXT:      eon x9, x16, x9
// RUSTC-AARCH64-NEXT:      eor x8, x13, x10
// RUSTC-AARCH64-NEXT:      stp x9, x8, [x0, #16]
// RUSTC-AARCH64-NEXT:      eor x8, x11, x15
// RUSTC-AARCH64-NEXT:      str x8, [x0, #32]
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 6400
// AARCH64-MCA-NEXT:      Total Cycles: 2605
// AARCH64-MCA-NEXT:      Total uOps: 7500
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.88
// AARCH64-MCA-NEXT:      IPC: 2.46
// AARCH64-MCA-NEXT:      Block RThroughput: 25.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11ascon_round:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 3900
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1607
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 4600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.86
// RUSTC-AARCH64-MCA-NEXT:      IPC: 2.43
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 15.3
// FILECHECK-END RUSTC-AARCH64-MCA
