// Exercises 128-bit arithmetic: widening mul (rdx:rax), add/adc, sub/sbb,
// constant shifts (including >> 44 limb carry), and &mut [u128; 2] load/store.
pub fn widen_mac_44(acc: u128, a: u64, b: u64) -> u128 {
    let prod = (a as u128) * (b as u128);
    let sum = acc.wrapping_add(prod);
    let carry = sum >> 44;
    let limb = sum & ((1u128 << 44) - 1);
    limb.wrapping_add(carry.wrapping_sub(1))
}

pub fn sub_u128_mem(limbs: &mut [u128; 2], subtrahend: u128) {
    let diff = limbs[0].wrapping_sub(subtrahend);
    limbs[0] = diff;
    limbs[1] = limbs[1].wrapping_add(diff >> 64);
}

#[cfg(ct_driver)]
fn main() {
    let u64s = [0u64, 1, 0xffff_ffff_ffff_ffff, 0x1234_5678_9abc_def0, 1 << 63];
    for a in u64s {
        for b in u64s {
            for acc in [0u128, 1, (1u128 << 80) | 0xdead_beef, u128::MAX] {
                println!(
                    "mac {acc:#x} {a:#x} {b:#x} -> {:#x}",
                    fixture::widen_mac_44(acc, a, b)
                );
            }
        }
    }
    for (x0, x1, sub) in [
        (0u128, 0u128, 1u128),
        (1u128 << 64, 5u128, 1u128),
        (u128::MAX, 10u128, (1u128 << 100) | 0x1234),
    ] {
        let mut limbs = [x0, x1];
        fixture::sub_u128_mem(&mut limbs, sub);
        println!("sub {x0:#x} {x1:#x} {sub:#x} -> {:#x} {:#x}", limbs[0], limbs[1]);
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [u128::MAX, 0];
    let mut input = (0xfedc_ba98_7654_3210, 0x0123_4567_89ab_cdef);
    secret(&mut state);
    secret(&mut input);
    observe(&mut fixture::widen_mac_44(state[0], input.0, input.1));
    fixture::sub_u128_mem(&mut state, u128::from(input.0));
    observe(&mut state);
}

// X86_64_CT-LABEL: {{.*}}sub_u128_mem:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: sbb
// X86_64_CT: adc
// X86_64_CT: ret
// X86_64_CT-LABEL: {{.*}}widen_mac_44:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: mul
// X86_64_CT: adc
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// X86_64-NEXT:      mov rcx, qword ptr [rdi]
// X86_64-NEXT:      mov r8, qword ptr [rdi+8]
// X86_64-NEXT:      mov rax, r8
// X86_64-NEXT:      sub rcx, rsi
// X86_64-NEXT:      sbb rax, rdx
// X86_64-NEXT:      mov qword ptr [rdi], rcx
// X86_64-NEXT:      mov qword ptr [rdi+8], rax
// X86_64-NEXT:      mov rcx, qword ptr [rdi+0x10]
// X86_64-NEXT:      mov rdx, qword ptr [rdi+0x18]
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      mov rsi, rdx
// X86_64-NEXT:      add rcx, rax
// X86_64-NEXT:      adc rsi, r8
// X86_64-NEXT:      mov qword ptr [rdi+0x10], rcx
// X86_64-NEXT:      mov qword ptr [rdi+0x18], rsi
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// X86_64-NEXT:      mulx rax, rcx, rcx
// X86_64-NEXT:      mov rdx, rsi
// X86_64-NEXT:      add rdi, rcx
// X86_64-NEXT:      adc rdx, rax
// X86_64-NEXT:      mov r10, rdi
// X86_64-NEXT:      shr r10, 0x2c
// X86_64-NEXT:      mov rcx, rdx
// X86_64-NEXT:      shr rcx, 0x2c
// X86_64-NEXT:      shl rdx, 0x14
// X86_64-NEXT:      or r10, rdx
// X86_64-NEXT:      mov rdx, 0xfffffffffff
// X86_64-NEXT:      and rdi, rdx
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      mov r8, 1
// X86_64-NEXT:      mov rsi, rcx
// X86_64-NEXT:      sub r10, r8
// X86_64-NEXT:      sbb rsi, r9
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      mov rdx, r9
// X86_64-NEXT:      add rax, r10
// X86_64-NEXT:      adc rdx, rsi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// RUSTC-ASM-NEXT:      sub qword ptr [rdi], rsi
// RUSTC-ASM-NEXT:      mov rax, qword ptr [rdi + 8]
// RUSTC-ASM-NEXT:      sbb rax, rdx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 8], rax
// RUSTC-ASM-NEXT:      add qword ptr [rdi + 16], rax
// RUSTC-ASM-NEXT:      adc qword ptr [rdi + 24], 0
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// RUSTC-ASM-NEXT:      mulx rdx, rcx, rcx
// RUSTC-ASM-NEXT:      add rcx, rdi
// RUSTC-ASM-NEXT:      adc rdx, rsi
// RUSTC-ASM-NEXT:      mov al, 44
// RUSTC-ASM-NEXT:      bzhi rax, rcx, rax
// RUSTC-ASM-NEXT:      shrd rcx, rdx, 44
// RUSTC-ASM-NEXT:      shr rdx, 44
// RUSTC-ASM-NEXT:      add rax, rcx
// RUSTC-ASM-NEXT:      adc rdx, 0
// RUSTC-ASM-NEXT:      add rax, -1
// RUSTC-ASM-NEXT:      adc rdx, -1
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1500
// MCA-NEXT:      Total Cycles: 409
// MCA-NEXT:      Total uOps: 1500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.67
// MCA-NEXT:      IPC: 3.67
// MCA-NEXT:      Block RThroughput: 4.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2100
// MCA-NEXT:      Total Cycles: 1028
// MCA-NEXT:      Total uOps: 2300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.24
// MCA-NEXT:      IPC: 2.04
// MCA-NEXT:      Block RThroughput: 3.8
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 600
// RUSTC-MCA-NEXT:      Total Cycles: 1710
// RUSTC-MCA-NEXT:      Total uOps: 1500
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 0.88
// RUSTC-MCA-NEXT:      IPC: 0.35
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1100
// RUSTC-MCA-NEXT:      Total Cycles: 1103
// RUSTC-MCA-NEXT:      Total uOps: 1300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.18
// RUSTC-MCA-NEXT:      IPC: 1.00
// RUSTC-MCA-NEXT:      Block RThroughput: 2.2
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// AARCH64-NEXT:      ldr x1, [x0, #0]
// AARCH64-NEXT:      ldr x4, [x0, #8]
// AARCH64-NEXT:      subs x5, x1, x2
// AARCH64-NEXT:      sbc x6, x4, x3
// AARCH64-NEXT:      str x5, [x0, #0]
// AARCH64-NEXT:      str x6, [x0, #8]
// AARCH64-NEXT:      ldr x1, [x0, #16]
// AARCH64-NEXT:      ldr x2, [x0, #24]
// AARCH64-NEXT:      movz x3, #0
// AARCH64-NEXT:      adds x4, x1, x6
// AARCH64-NEXT:      adc x5, x2, x3
// AARCH64-NEXT:      str x4, [x0, #16]
// AARCH64-NEXT:      str x5, [x0, #24]
// AARCH64-NEXT:      mov x0, xzr
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// AARCH64-NEXT:      mul x4, x2, x3
// AARCH64-NEXT:      umulh x5, x2, x3
// AARCH64-NEXT:      adds x2, x0, x4
// AARCH64-NEXT:      adc x3, x1, x5
// AARCH64-NEXT:      movz x0, #65535
// AARCH64-NEXT:      movk x0, #65535, lsl #16
// AARCH64-NEXT:      movk x0, #4095, lsl #32
// AARCH64-NEXT:      and x1, x2, x0
// AARCH64-NEXT:      movz x0, #0
// AARCH64-NEXT:      lsr x4, x2, #44
// AARCH64-NEXT:      lsl x2, x3, #20
// AARCH64-NEXT:      orr x5, x4, x2
// AARCH64-NEXT:      lsr x2, x3, #44
// AARCH64-NEXT:      movz x3, #1
// AARCH64-NEXT:      subs x4, x5, x3
// AARCH64-NEXT:      sbc x6, x2, x0
// AARCH64-NEXT:      adds x2, x1, x4
// AARCH64-NEXT:      adc x3, x0, x6
// AARCH64-NEXT:      mov x16, x2
// AARCH64-NEXT:      mov x1, x3
// AARCH64-NEXT:      mov x0, x16
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x16, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// RUSTC-AARCH64-NEXT:      ldp x8, x9, [x0]
// RUSTC-AARCH64-NEXT:      ldp x10, x11, [x0, #16]
// RUSTC-AARCH64-NEXT:      subs x8, x8, x2
// RUSTC-AARCH64-NEXT:      sbc x9, x9, x3
// RUSTC-AARCH64-NEXT:      stp x8, x9, [x0]
// RUSTC-AARCH64-NEXT:      adds x8, x10, x9
// RUSTC-AARCH64-NEXT:      cinc x9, x11, hs
// RUSTC-AARCH64-NEXT:      stp x8, x9, [x0, #16]
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// RUSTC-AARCH64-NEXT:      mul x8, x3, x2
// RUSTC-AARCH64-NEXT:      umulh x9, x3, x2
// RUSTC-AARCH64-NEXT:      adds x8, x8, x0
// RUSTC-AARCH64-NEXT:      adc x9, x9, x1
// RUSTC-AARCH64-NEXT:      extr x10, x9, x8, #44
// RUSTC-AARCH64-NEXT:      lsr x9, x9, #44
// RUSTC-AARCH64-NEXT:      and x8, x8, #0xfffffffffff
// RUSTC-AARCH64-NEXT:      adds x8, x10, x8
// RUSTC-AARCH64-NEXT:      cinc x9, x9, hs
// RUSTC-AARCH64-NEXT:      subs x0, x8, #1
// RUSTC-AARCH64-NEXT:      sbc x1, x9, xzr
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1300
// AARCH64-MCA-NEXT:      Total Cycles: 606
// AARCH64-MCA-NEXT:      Total uOps: 1700
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.81
// AARCH64-MCA-NEXT:      IPC: 2.15
// AARCH64-MCA-NEXT:      Block RThroughput: 5.7
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 2100
// AARCH64-MCA-NEXT:      Total Cycles: 1494
// AARCH64-MCA-NEXT:      Total uOps: 2100
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.41
// AARCH64-MCA-NEXT:      IPC: 1.41
// AARCH64-MCA-NEXT:      Block RThroughput: 7.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 800
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 606
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1400
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.31
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.32
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 4.7
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 1100
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 810
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.48
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.36
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 8.0
// FILECHECK-END RUSTC-AARCH64-MCA
