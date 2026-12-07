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

// CT-LABEL: {{.*}}sub_u128_mem:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: sbb
// CT: adc
// CT: ret
// CT-LABEL: {{.*}}widen_mac_44:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: mul
// CT: adc
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn sub_u128_mem(_1: &mut [u128; 2], _2: u128) -> () {
// MIR-NEXT:      debug limbs => _1;
// MIR-NEXT:      debug subtrahend => _2;
// MIR-NEXT:      let mut _0: ();
// MIR-NEXT:      let _3: u128;
// MIR-NEXT:      let mut _4: u128;
// MIR-NEXT:      let mut _5: u128;
// MIR-NEXT:      let mut _6: u128;
// MIR-NEXT:      let mut _7: u128;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug diff => _3;
// MIR-NEXT:          scope 3 (inlined core::num::<impl u128>::wrapping_add) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u128>::wrapping_sub) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy (*_1)[0 of 1];
// MIR-NEXT:          _3 = Sub(copy _4, copy _2);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          (*_1)[0 of 1] = copy _3;
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy (*_1)[1 of 2];
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = Shr(copy _3, const 64_i32);
// MIR-NEXT:          _5 = Add(copy _6, copy _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          (*_1)[1 of 2] = move _5;
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = const ();
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn widen_mac_44(_1: u128, _2: u64, _3: u64) -> u128 {
// MIR-NEXT:      debug acc => _1;
// MIR-NEXT:      debug a => _2;
// MIR-NEXT:      debug b => _3;
// MIR-NEXT:      let mut _0: u128;
// MIR-NEXT:      let _4: u128;
// MIR-NEXT:      let mut _5: u128;
// MIR-NEXT:      let mut _6: u128;
// MIR-NEXT:      let mut _10: u128;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug prod => _4;
// MIR-NEXT:          let _7: u128;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug sum => _7;
// MIR-NEXT:              let _8: u128;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug carry => _8;
// MIR-NEXT:                  let _9: u128;
// MIR-NEXT:                  scope 4 {
// MIR-NEXT:                      debug limb => _9;
// MIR-NEXT:                      scope 6 (inlined core::num::<impl u128>::wrapping_sub) {
// MIR-NEXT:                      }
// MIR-NEXT:                      scope 7 (inlined core::num::<impl u128>::wrapping_add) {
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 5 (inlined core::num::<impl u128>::wrapping_add) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _2 as u128 (IntToInt);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _3 as u128 (IntToInt);
// MIR-NEXT:          _4 = Mul(move _5, move _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = Add(copy _1, copy _4);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = Shr(copy _7, const 44_i32);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = BitAnd(copy _7, const 17592186044415_u128);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = Sub(copy _8, const 1_u128);
// MIR-NEXT:          _0 = Add(copy _9, copy _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12sub_u128_mem:
// ASM-NEXT:      mov rcx, qword ptr [rdi]
// ASM-NEXT:      mov r8, qword ptr [rdi+8]
// ASM-NEXT:      mov rax, r8
// ASM-NEXT:      sub rcx, rsi
// ASM-NEXT:      sbb rax, rdx
// ASM-NEXT:      mov qword ptr [rdi], rcx
// ASM-NEXT:      mov qword ptr [rdi+8], rax
// ASM-NEXT:      mov rcx, qword ptr [rdi+0x10]
// ASM-NEXT:      mov rdx, qword ptr [rdi+0x18]
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      mov rsi, rdx
// ASM-NEXT:      add rcx, rax
// ASM-NEXT:      adc rsi, r8
// ASM-NEXT:      mov qword ptr [rdi+0x10], rcx
// ASM-NEXT:      mov qword ptr [rdi+0x18], rsi
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12widen_mac_44:
// ASM-NEXT:      mulx rax, rcx, rcx
// ASM-NEXT:      mov rdx, rsi
// ASM-NEXT:      add rdi, rcx
// ASM-NEXT:      adc rdx, rax
// ASM-NEXT:      mov r10, rdi
// ASM-NEXT:      shr r10, 0x2c
// ASM-NEXT:      mov rcx, rdx
// ASM-NEXT:      shr rcx, 0x2c
// ASM-NEXT:      shl rdx, 0x14
// ASM-NEXT:      or r10, rdx
// ASM-NEXT:      mov rdx, 0xfffffffffff
// ASM-NEXT:      and rdi, rdx
// ASM-NEXT:      mov rsi, 1
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      mov r9, rcx
// ASM-NEXT:      sub r10, rsi
// ASM-NEXT:      sbb r9, r8
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      mov rdx, rcx
// ASM-NEXT:      add rax, r10
// ASM-NEXT:      adc rdx, r9
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
// MCA-NEXT:      Instructions: 2200
// MCA-NEXT:      Total Cycles: 1028
// MCA-NEXT:      Total uOps: 2400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.33
// MCA-NEXT:      IPC: 2.14
// MCA-NEXT:      Block RThroughput: 4.0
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
