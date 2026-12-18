pub fn add_256(a: &[u64; 4], b: &[u64; 4], out: &mut [u64; 4]) -> bool {
    let (s0, c0) = a[0].carrying_add(b[0], false);
    let (s1, c1) = a[1].carrying_add(b[1], c0);
    let (s2, c2) = a[2].carrying_add(b[2], c1);
    let (s3, c3) = a[3].carrying_add(b[3], c2);
    out[0] = s0;
    out[1] = s1;
    out[2] = s2;
    out[3] = s3;
    c3
}

pub fn sub_256(a: &[u64; 4], b: &[u64; 4], out: &mut [u64; 4]) -> bool {
    let (d0, b0) = a[0].borrowing_sub(b[0], false);
    let (d1, b1) = a[1].borrowing_sub(b[1], b0);
    let (d2, b2) = a[2].borrowing_sub(b[2], b1);
    let (d3, b3) = a[3].borrowing_sub(b[3], b2);
    out[0] = d0;
    out[1] = d1;
    out[2] = d2;
    out[3] = d3;
    b3
}

pub fn mul_acc_64(a: u64, b: u64, carry: u64) -> (u64, u64) {
    a.carrying_mul(b, carry)
}

#[cfg(ct_driver)]
fn main() {
    let a = [u64::MAX, u64::MAX, u64::MAX, 1];
    let b = [1, 0, 0, u64::MAX - 1];
    let mut out = [0u64; 4];
    let c = fixture::add_256(&a, &b, &mut out);
    println!("add: {out:?} carry={c}");

    let a2 = [0, 0, 0, 1];
    let b2 = [1, 0, 0, 2];
    let br = fixture::sub_256(&a2, &b2, &mut out);
    println!("sub: {out:?} borrow={br}");

    for (x, y, k) in [(u64::MAX, u64::MAX, u64::MAX), (0x1234_5678, 0x9abc_def0, 42)] {
        let (lo, hi) = fixture::mul_acc_64(x, y, k);
        println!("cmul: lo={lo:#x} hi={hi:#x}");
    }
}

// X86_64_CT-LABEL: {{.*}}add_256:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: add
// X86_64_CT: adc
// X86_64_CT: adc
// X86_64_CT: adc
// X86_64_CT: ret

// X86_64_CT-LABEL: {{.*}}sub_256:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: sub
// X86_64_CT: sbb
// X86_64_CT: sbb
// X86_64_CT: sbb
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// X86_64-NEXT:      mov rcx, rdx
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      mul rsi
// X86_64-NEXT:      add rax, rcx
// X86_64-NEXT:      adc rdx, 0
// X86_64-NEXT:      add rax, r9
// X86_64-NEXT:      adc rdx, 0
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// X86_64-NEXT:      mov rax, qword ptr [rdi]
// X86_64-NEXT:      mov r8, qword ptr [rsi]
// X86_64-NEXT:      add rax, r8
// X86_64-NEXT:      setb cl
// X86_64-NEXT:      movzx ecx, cl
// X86_64-NEXT:      mov qword ptr [rdx], rax
// X86_64-NEXT:      movzx rax, cl
// X86_64-NEXT:      mov r8, qword ptr [rdi+8]
// X86_64-NEXT:      mov r9, qword ptr [rsi+8]
// X86_64-NEXT:      bt rax, 0
// X86_64-NEXT:      adc r8, r9
// X86_64-NEXT:      setb cl
// X86_64-NEXT:      movzx ecx, cl
// X86_64-NEXT:      mov qword ptr [rdx+8], r8
// X86_64-NEXT:      mov r8, qword ptr [rdi+0x10]
// X86_64-NEXT:      mov r9, qword ptr [rsi+0x10]
// X86_64-NEXT:      bt rcx, 0
// X86_64-NEXT:      adc r8, r9
// X86_64-NEXT:      setb al
// X86_64-NEXT:      movzx eax, al
// X86_64-NEXT:      mov qword ptr [rdx+0x10], r8
// X86_64-NEXT:      mov rcx, qword ptr [rdi+0x18]
// X86_64-NEXT:      mov rdi, qword ptr [rsi+0x18]
// X86_64-NEXT:      bt rax, 0
// X86_64-NEXT:      adc rcx, rdi
// X86_64-NEXT:      setb sil
// X86_64-NEXT:      movzx esi, sil
// X86_64-NEXT:      mov qword ptr [rdx+0x18], rcx
// X86_64-NEXT:      movzx rax, sil
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// X86_64-NEXT:      mov rax, qword ptr [rdi]
// X86_64-NEXT:      mov r8, qword ptr [rsi]
// X86_64-NEXT:      sub rax, r8
// X86_64-NEXT:      setb cl
// X86_64-NEXT:      movzx ecx, cl
// X86_64-NEXT:      mov qword ptr [rdx], rax
// X86_64-NEXT:      movzx rax, cl
// X86_64-NEXT:      mov r8, qword ptr [rdi+8]
// X86_64-NEXT:      mov r9, qword ptr [rsi+8]
// X86_64-NEXT:      bt rax, 0
// X86_64-NEXT:      sbb r8, r9
// X86_64-NEXT:      setb cl
// X86_64-NEXT:      movzx ecx, cl
// X86_64-NEXT:      mov qword ptr [rdx+8], r8
// X86_64-NEXT:      mov r8, qword ptr [rdi+0x10]
// X86_64-NEXT:      mov r9, qword ptr [rsi+0x10]
// X86_64-NEXT:      bt rcx, 0
// X86_64-NEXT:      sbb r8, r9
// X86_64-NEXT:      setb al
// X86_64-NEXT:      movzx eax, al
// X86_64-NEXT:      mov qword ptr [rdx+0x10], r8
// X86_64-NEXT:      mov rcx, qword ptr [rdi+0x18]
// X86_64-NEXT:      mov rdi, qword ptr [rsi+0x18]
// X86_64-NEXT:      bt rax, 0
// X86_64-NEXT:      sbb rcx, rdi
// X86_64-NEXT:      setb sil
// X86_64-NEXT:      movzx esi, sil
// X86_64-NEXT:      mov qword ptr [rdx+0x18], rcx
// X86_64-NEXT:      movzx rax, sil
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// RUSTC-ASM-NEXT:      mov rcx, rdx
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      mul rdi
// RUSTC-ASM-NEXT:      add rax, rcx
// RUSTC-ASM-NEXT:      adc rdx, 0
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rsi]
// RUSTC-ASM-NEXT:      add rcx, qword ptr [rdi]
// RUSTC-ASM-NEXT:      mov r8, qword ptr [rsi + 8]
// RUSTC-ASM-NEXT:      adc r8, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      mov r9, qword ptr [rsi + 16]
// RUSTC-ASM-NEXT:      adc r9, qword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      mov rsi, qword ptr [rsi + 24]
// RUSTC-ASM-NEXT:      adc rsi, qword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      mov qword ptr [rdx], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 8], r8
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 16], r9
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 24], rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// RUSTC-ASM-NEXT:      mov rcx, qword ptr [rdi]
// RUSTC-ASM-NEXT:      sub rcx, qword ptr [rsi]
// RUSTC-ASM-NEXT:      mov r8, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      sbb r8, qword ptr [rsi + 8]
// RUSTC-ASM-NEXT:      mov r9, qword ptr [rdi + 16]
// RUSTC-ASM-NEXT:      sbb r9, qword ptr [rsi + 16]
// RUSTC-ASM-NEXT:      mov rdi, qword ptr [rdi + 24]
// RUSTC-ASM-NEXT:      sbb rdi, qword ptr [rsi + 24]
// RUSTC-ASM-NEXT:      setb al
// RUSTC-ASM-NEXT:      mov qword ptr [rdx], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 8], r8
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 16], r9
// RUSTC-ASM-NEXT:      mov qword ptr [rdx + 24], rdi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 800
// MCA-NEXT:      Total Cycles: 407
// MCA-NEXT:      Total uOps: 900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.21
// MCA-NEXT:      IPC: 1.97
// MCA-NEXT:      Block RThroughput: 1.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2900
// MCA-NEXT:      Total Cycles: 2104
// MCA-NEXT:      Total uOps: 2900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.38
// MCA-NEXT:      IPC: 1.38
// MCA-NEXT:      Block RThroughput: 5.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2900
// MCA-NEXT:      Total Cycles: 2104
// MCA-NEXT:      Total uOps: 2900
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.38
// MCA-NEXT:      IPC: 1.38
// MCA-NEXT:      Block RThroughput: 5.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 500
// RUSTC-MCA-NEXT:      Total Cycles: 307
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.95
// RUSTC-MCA-NEXT:      IPC: 1.63
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1300
// RUSTC-MCA-NEXT:      Total Cycles: 1003
// RUSTC-MCA-NEXT:      Total uOps: 1700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.69
// RUSTC-MCA-NEXT:      IPC: 1.30
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1300
// RUSTC-MCA-NEXT:      Total Cycles: 1003
// RUSTC-MCA-NEXT:      Total uOps: 1700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.69
// RUSTC-MCA-NEXT:      IPC: 1.30
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// AARCH64-NEXT:      mov x8, x1
// AARCH64-NEXT:      mov x10, x0
// AARCH64-NEXT:      movz x3, #0
// AARCH64-NEXT:      mul x0, x10, x8
// AARCH64-NEXT:      umulh x1, x10, x8
// AARCH64-NEXT:      adds x0, x0, x2
// AARCH64-NEXT:      adc x1, x1, xzr
// AARCH64-NEXT:      adds x0, x0, x3
// AARCH64-NEXT:      adc x1, x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      mov x10, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// AARCH64-NEXT:      ldr x3, [x0, #0]
// AARCH64-NEXT:      ldr x6, [x1, #0]
// AARCH64-NEXT:      movz x8, #0
// AARCH64-NEXT:      cmp x8, #1
// AARCH64-NEXT:      adcs x10, x3, x6
// AARCH64-NEXT:      cset w3, cs
// AARCH64-NEXT:      str x10, [x2, #0]
// AARCH64-NEXT:      ldr x14, [x0, #8]
// AARCH64-NEXT:      ldr x4, [x1, #8]
// AARCH64-NEXT:      uxtb w3, w3
// AARCH64-NEXT:      cmp x3, #1
// AARCH64-NEXT:      adcs x4, x14, x4
// AARCH64-NEXT:      cset w3, cs
// AARCH64-NEXT:      str x4, [x2, #8]
// AARCH64-NEXT:      ldr x4, [x0, #16]
// AARCH64-NEXT:      ldr x5, [x1, #16]
// AARCH64-NEXT:      cmp x3, #1
// AARCH64-NEXT:      adcs x4, x4, x5
// AARCH64-NEXT:      cset w3, cs
// AARCH64-NEXT:      str x4, [x2, #16]
// AARCH64-NEXT:      ldr x0, [x0, #24]
// AARCH64-NEXT:      ldr x1, [x1, #24]
// AARCH64-NEXT:      cmp x3, #1
// AARCH64-NEXT:      adcs x1, x0, x1
// AARCH64-NEXT:      cset w0, cs
// AARCH64-NEXT:      str x1, [x2, #24]
// AARCH64-NEXT:      uxtb w0, w0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      mov x10, xzr
// AARCH64-NEXT:      mov x14, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// AARCH64-NEXT:      ldr x3, [x0, #0]
// AARCH64-NEXT:      ldr x6, [x1, #0]
// AARCH64-NEXT:      movz x8, #0
// AARCH64-NEXT:      cmp xzr, x8
// AARCH64-NEXT:      sbcs x10, x3, x6
// AARCH64-NEXT:      cset w3, cc
// AARCH64-NEXT:      str x10, [x2, #0]
// AARCH64-NEXT:      ldr x14, [x0, #8]
// AARCH64-NEXT:      ldr x4, [x1, #8]
// AARCH64-NEXT:      uxtb w3, w3
// AARCH64-NEXT:      cmp xzr, x3
// AARCH64-NEXT:      sbcs x4, x14, x4
// AARCH64-NEXT:      cset w3, cc
// AARCH64-NEXT:      str x4, [x2, #8]
// AARCH64-NEXT:      ldr x4, [x0, #16]
// AARCH64-NEXT:      ldr x5, [x1, #16]
// AARCH64-NEXT:      cmp xzr, x3
// AARCH64-NEXT:      sbcs x4, x4, x5
// AARCH64-NEXT:      cset w3, cc
// AARCH64-NEXT:      str x4, [x2, #16]
// AARCH64-NEXT:      ldr x0, [x0, #24]
// AARCH64-NEXT:      ldr x1, [x1, #24]
// AARCH64-NEXT:      cmp xzr, x3
// AARCH64-NEXT:      sbcs x1, x0, x1
// AARCH64-NEXT:      cset w0, cc
// AARCH64-NEXT:      str x1, [x2, #24]
// AARCH64-NEXT:      uxtb w0, w0
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      mov x10, xzr
// AARCH64-NEXT:      mov x14, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// RUSTC-AARCH64-NEXT:      mul x8, x1, x0
// RUSTC-AARCH64-NEXT:      umulh x9, x1, x0
// RUSTC-AARCH64-NEXT:      adds x0, x8, x2
// RUSTC-AARCH64-NEXT:      cinc x1, x9, hs
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// RUSTC-AARCH64-NEXT:      ldp x8, x11, [x1]
// RUSTC-AARCH64-NEXT:      ldp x9, x10, [x0]
// RUSTC-AARCH64-NEXT:      ldp x12, x13, [x1, #16]
// RUSTC-AARCH64-NEXT:      adds x8, x8, x9
// RUSTC-AARCH64-NEXT:      adcs x10, x11, x10
// RUSTC-AARCH64-NEXT:      ldp x9, x11, [x0, #16]
// RUSTC-AARCH64-NEXT:      stp x8, x10, [x2]
// RUSTC-AARCH64-NEXT:      adcs x9, x12, x9
// RUSTC-AARCH64-NEXT:      adcs x11, x13, x11
// RUSTC-AARCH64-NEXT:      cset w0, hs
// RUSTC-AARCH64-NEXT:      stp x9, x11, [x2, #16]
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// RUSTC-AARCH64-NEXT:      ldp x8, x11, [x1]
// RUSTC-AARCH64-NEXT:      ldp x9, x10, [x0]
// RUSTC-AARCH64-NEXT:      subs x8, x9, x8
// RUSTC-AARCH64-NEXT:      ldp x9, x13, [x0, #16]
// RUSTC-AARCH64-NEXT:      cset w12, lo
// RUSTC-AARCH64-NEXT:      subs x10, x10, x11
// RUSTC-AARCH64-NEXT:      cset w11, lo
// RUSTC-AARCH64-NEXT:      subs x10, x10, x12
// RUSTC-AARCH64-NEXT:      ldp x12, x14, [x1, #16]
// RUSTC-AARCH64-NEXT:      csinc w11, w11, wzr, hs
// RUSTC-AARCH64-NEXT:      stp x8, x10, [x2]
// RUSTC-AARCH64-NEXT:      subs x9, x9, x12
// RUSTC-AARCH64-NEXT:      cset w12, lo
// RUSTC-AARCH64-NEXT:      subs x9, x9, x11
// RUSTC-AARCH64-NEXT:      csinc w11, w12, wzr, hs
// RUSTC-AARCH64-NEXT:      subs x12, x13, x14
// RUSTC-AARCH64-NEXT:      cset w13, lo
// RUSTC-AARCH64-NEXT:      subs x11, x12, x11
// RUSTC-AARCH64-NEXT:      csinc w0, w13, wzr, hs
// RUSTC-AARCH64-NEXT:      stp x9, x11, [x2, #16]
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 900
// AARCH64-MCA-NEXT:      Total Cycles: 1103
// AARCH64-MCA-NEXT:      Total uOps: 900
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.82
// AARCH64-MCA-NEXT:      IPC: 0.82
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2700
// AARCH64-MCA-NEXT:      Total Cycles: 1703
// AARCH64-MCA-NEXT:      Total uOps: 3100
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.82
// AARCH64-MCA-NEXT:      IPC: 1.59
// AARCH64-MCA-NEXT:      Block RThroughput: 10.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2700
// AARCH64-MCA-NEXT:      Total Cycles: 1703
// AARCH64-MCA-NEXT:      Total uOps: 3100
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.82
// AARCH64-MCA-NEXT:      IPC: 1.59
// AARCH64-MCA-NEXT:      Block RThroughput: 10.3
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10mul_acc_64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 400
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 903
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.44
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.44
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7add_256:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 911
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1900
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.09
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.21
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 6.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7sub_256:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 2000
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 1205
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 2800
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.32
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.66
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 9.3
// FILECHECK-END RUSTC-AARCH64-MCA
