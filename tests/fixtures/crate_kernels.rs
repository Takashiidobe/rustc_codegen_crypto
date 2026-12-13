use corpus::subtle::{Choice, ConditionallySelectable, ConstantTimeEq};

pub fn subtle_eq(a: u64, b: u64) -> u8 {
    a.ct_eq(&b).unwrap_u8()
}

pub fn subtle_select(a: u64, b: u64, c: bool) -> u64 {
    u64::conditional_select(&a, &b, Choice::from(c as u8))
}

pub fn ctutils_lt(a: u64, b: u64) -> u8 {
    corpus::ctutils::Choice::from_u64_lt(a, b).to_u8()
}

pub fn ctutils_le(a: u64, b: u64) -> u8 {
    corpus::ctutils::Choice::from_u64_le(a, b).to_u8()
}

#[cfg(ct_driver)]
fn main() {
    let values = [
        0,
        1,
        (1 << 63) - 1,
        1 << 63,
        0xdead_beef_1234_5678,
        u64::MAX,
    ];
    for a in values {
        for b in values {
            println!(
                "{} {} {} {} {}",
                fixture::subtle_eq(a, b),
                fixture::ctutils_le(a, b),
                fixture::ctutils_lt(a, b),
                fixture::subtle_select(a, b, false),
                fixture::subtle_select(a, b, true)
            );
        }
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut inputs = (1u64, u64::MAX, true);
    secret(&mut inputs);
    let (a, b, c) = inputs;
    observe(&mut fixture::subtle_eq(a, b));
    observe(&mut fixture::ctutils_le(a, b));
    observe(&mut fixture::ctutils_lt(a, b));
    observe(&mut fixture::subtle_select(a, b, c));
}

// BOTH: .text
// BOTH-NOT: {{^[[:space:]]+(j[a-z]+|loop[a-z]*|call|i?div)[[:space:]]}}
// BOTH-NOT: {{^[[:space:]]+(sh[lr]|sar|ro[lr])[[:space:]].*,[[:space:]]*cl}}
// BOTH-NOT: {{cmov[a-z]+ .*\[}}

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ctutils_le(_1: u64, _2: u64) -> u8 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: u8;
// MIR-NEXT:      scope 1 (inlined corpus::ctutils::Choice::from_u64_le) {
// MIR-NEXT:          scope 2 (inlined corpus::ctutils::primitives::le_u64) {
// MIR-NEXT:              let _3: u64;
// MIR-NEXT:              let mut _4: u64;
// MIR-NEXT:              let mut _5: u64;
// MIR-NEXT:              let mut _6: u64;
// MIR-NEXT:              let mut _7: u64;
// MIR-NEXT:              let mut _8: u64;
// MIR-NEXT:              let mut _9: u64;
// MIR-NEXT:              let mut _10: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  scope 5 (inlined corpus::ctutils::Choice::from_u64_lsb) {
// MIR-NEXT:                      let mut _11: u8;
// MIR-NEXT:                      let mut _12: u64;
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 4 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 6 (inlined corpus::ctutils::Choice::to_u8) {
// MIR-NEXT:          scope 7 (inlined std::hint::black_box::<u8>) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = Not(copy _1);
// MIR-NEXT:          _5 = BitOr(copy _2, move _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = BitXor(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = Sub(copy _2, copy _1);
// MIR-NEXT:          _9 = Not(move _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          _7 = BitOr(move _8, move _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _4 = BitAnd(move _5, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _3 = Shr(move _4, const 63_u32);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = BitAnd(copy _3, const 1_u64);
// MIR-NEXT:          _11 = move _12 as u8 (IntToInt);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          _0 = std::intrinsics::black_box::<u8>(move _11) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn ctutils_lt(_1: u64, _2: u64) -> u8 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: u8;
// MIR-NEXT:      scope 1 (inlined corpus::ctutils::Choice::from_u64_lt) {
// MIR-NEXT:          scope 2 (inlined corpus::ctutils::primitives::lt_u64) {
// MIR-NEXT:              let _3: u64;
// MIR-NEXT:              let mut _4: u64;
// MIR-NEXT:              let mut _5: u64;
// MIR-NEXT:              let mut _6: u64;
// MIR-NEXT:              let mut _7: u64;
// MIR-NEXT:              let mut _8: u64;
// MIR-NEXT:              let mut _9: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  scope 5 (inlined corpus::ctutils::Choice::from_u64_lsb) {
// MIR-NEXT:                      let mut _10: u8;
// MIR-NEXT:                      let mut _11: u64;
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 4 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 6 (inlined corpus::ctutils::Choice::to_u8) {
// MIR-NEXT:          scope 7 (inlined std::hint::black_box::<u8>) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _6 = Not(copy _1);
// MIR-NEXT:          _5 = BitAnd(copy _2, copy _6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = BitOr(copy _2, copy _6);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = Sub(copy _1, copy _2);
// MIR-NEXT:          _7 = BitAnd(move _8, move _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _4 = BitOr(move _5, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _3 = Shr(move _4, const 63_u32);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = BitAnd(copy _3, const 1_u64);
// MIR-NEXT:          _10 = move _11 as u8 (IntToInt);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _0 = std::intrinsics::black_box::<u8>(move _10) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn subtle_select(_1: u64, _2: u64, _3: bool) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _4: u8;
// MIR-NEXT:      scope 1 (inlined <corpus::subtle::Choice as std::convert::From<u8>>::from) {
// MIR-NEXT:          let mut _5: u8;
// MIR-NEXT:          scope 2 (inlined std::hint::black_box::<u8>) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined <u64 as corpus::subtle::ConditionallySelectable>::conditional_select) {
// MIR-NEXT:          let _6: u64;
// MIR-NEXT:          let mut _7: i64;
// MIR-NEXT:          let mut _8: i64;
// MIR-NEXT:          let mut _9: u64;
// MIR-NEXT:          let mut _10: u64;
// MIR-NEXT:          scope 4 {
// MIR-NEXT:              scope 6 (inlined #[track_caller] <&u64 as std::ops::BitXor>::bitxor) {
// MIR-NEXT:                  scope 7 (inlined <u64 as std::ops::BitXor>::bitxor) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 8 (inlined #[track_caller] <&u64 as std::ops::BitXor<u64>>::bitxor) {
// MIR-NEXT:                  scope 9 (inlined <u64 as std::ops::BitXor>::bitxor) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 5 (inlined corpus::subtle::Choice::unwrap_u8) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = copy _3 as u8 (IntToInt);
// MIR-NEXT:          _5 = std::intrinsics::black_box::<u8>(move _4) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = copy _5 as i64 (IntToInt);
// MIR-NEXT:          _7 = Neg(move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _6 = move _7 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = BitXor(copy _1, copy _2);
// MIR-NEXT:          _9 = BitAnd(copy _6, move _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          _0 = BitXor(copy _1, copy _9);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn subtle_eq(_1: u64, _2: u64) -> u8 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: u8;
// MIR-NEXT:      scope 1 (inlined <u64 as corpus::subtle::ConstantTimeEq>::ct_eq) {
// MIR-NEXT:          let _3: u64;
// MIR-NEXT:          let mut _5: u64;
// MIR-NEXT:          let mut _6: u64;
// MIR-NEXT:          let mut _7: u8;
// MIR-NEXT:          let mut _8: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              let _4: u64;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  scope 8 (inlined #[track_caller] <u8 as std::convert::Into<corpus::subtle::Choice>>::into) {
// MIR-NEXT:                      scope 9 (inlined <corpus::subtle::Choice as std::convert::From<u8>>::from) {
// MIR-NEXT:                          scope 10 (inlined std::hint::black_box::<u8>) {
// MIR-NEXT:                          }
// MIR-NEXT:                      }
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:              scope 6 (inlined core::num::<impl u64>::wrapping_neg) {
// MIR-NEXT:                  scope 7 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:                  }
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:          scope 4 (inlined #[track_caller] <&u64 as std::ops::BitXor>::bitxor) {
// MIR-NEXT:              scope 5 (inlined <u64 as std::ops::BitXor>::bitxor) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 11 (inlined corpus::subtle::Choice::unwrap_u8) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = BitXor(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = Sub(const 0_u64, copy _3);
// MIR-NEXT:          _5 = BitOr(copy _3, move _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _4 = Shr(move _5, const 63_i32);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = BitXor(copy _4, const 1_u64);
// MIR-NEXT:          _7 = move _8 as u8 (IntToInt);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _0 = std::intrinsics::black_box::<u8>(move _7) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_le:
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      sub rax, rdi
// ASM-NEXT:      not rax
// ASM-NEXT:      mov r9, rdi
// ASM-NEXT:      not r9
// ASM-NEXT:      xor rdi, rsi
// ASM-NEXT:      or rsi, r9
// ASM-NEXT:      or rdi, rax
// ASM-NEXT:      and rsi, rdi
// ASM-NEXT:      shr rsi, 0x3f
// ASM-NEXT:      and rsi, 1
// ASM-NEXT:      movzx rax, sil
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_lt:
// ASM-NEXT:      mov r8, rdi
// ASM-NEXT:      not r8
// ASM-NEXT:      sub rdi, rsi
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      or rax, r8
// ASM-NEXT:      and rsi, r8
// ASM-NEXT:      and rax, rdi
// ASM-NEXT:      or rsi, rax
// ASM-NEXT:      shr rsi, 0x3f
// ASM-NEXT:      and rsi, 1
// ASM-NEXT:      movzx rax, sil
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13subtle_select:
// ASM-NEXT:      movzx r9, dl
// ASM-NEXT:      movzx rcx, r9b
// ASM-NEXT:      neg rcx
// ASM-NEXT:      xor rsi, rdi
// ASM-NEXT:      and rcx, rsi
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9subtle_eq:
// ASM-NEXT:      xor rdi, rsi
// ASM-NEXT:      mov r9, rdi
// ASM-NEXT:      neg r9
// ASM-NEXT:      or rdi, r9
// ASM-NEXT:      shr rdi, 0x3f
// ASM-NEXT:      xor rdi, 1
// ASM-NEXT:      movzx rax, dil
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_le:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      not rax
// RUSTC-ASM-NEXT:      or rax, rsi
// RUSTC-ASM-NEXT:      mov rcx, rsi
// RUSTC-ASM-NEXT:      xor rcx, rdi
// RUSTC-ASM-NEXT:      not rsi
// RUSTC-ASM-NEXT:      add rsi, rdi
// RUSTC-ASM-NEXT:      or rsi, rcx
// RUSTC-ASM-NEXT:      and rsi, rax
// RUSTC-ASM-NEXT:      shr rsi, 63
// RUSTC-ASM-NEXT:      mov byte ptr [rsp - 1], sil
// RUSTC-ASM-NEXT:      lea rax, [rsp - 1]
// RUSTC-ASM-NEXT:      movzx eax, byte ptr [rsp - 1]
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_lt:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      not rax
// RUSTC-ASM-NEXT:      mov rcx, rsi
// RUSTC-ASM-NEXT:      and rcx, rax
// RUSTC-ASM-NEXT:      or rax, rsi
// RUSTC-ASM-NEXT:      sub rdi, rsi
// RUSTC-ASM-NEXT:      and rdi, rax
// RUSTC-ASM-NEXT:      or rdi, rcx
// RUSTC-ASM-NEXT:      shr rdi, 63
// RUSTC-ASM-NEXT:      mov byte ptr [rsp - 1], dil
// RUSTC-ASM-NEXT:      lea rax, [rsp - 1]
// RUSTC-ASM-NEXT:      movzx eax, byte ptr [rsp - 1]
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13subtle_select:
// RUSTC-ASM-NEXT:      mov byte ptr [rsp - 1], dl
// RUSTC-ASM-NEXT:      lea rax, [rsp - 1]
// RUSTC-ASM-NEXT:      movzx eax, byte ptr [rsp - 1]
// RUSTC-ASM-NEXT:      neg rax
// RUSTC-ASM-NEXT:      xor rsi, rdi
// RUSTC-ASM-NEXT:      and rax, rsi
// RUSTC-ASM-NEXT:      xor rax, rdi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9subtle_eq:
// RUSTC-ASM-NEXT:      cmp rdi, rsi
// RUSTC-ASM-NEXT:      sete byte ptr [rsp - 1]
// RUSTC-ASM-NEXT:      lea rax, [rsp - 1]
// RUSTC-ASM-NEXT:      movzx eax, byte ptr [rsp - 1]
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_le:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1200
// MCA-NEXT:      Total Cycles: 704
// MCA-NEXT:      Total uOps: 1200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.70
// MCA-NEXT:      IPC: 1.70
// MCA-NEXT:      Block RThroughput: 2.8
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_lt:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1100
// MCA-NEXT:      Total Cycles: 605
// MCA-NEXT:      Total uOps: 1100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.82
// MCA-NEXT:      IPC: 1.82
// MCA-NEXT:      Block RThroughput: 2.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13subtle_select:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 700
// MCA-NEXT:      Total Cycles: 180
// MCA-NEXT:      Total uOps: 700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.89
// MCA-NEXT:      IPC: 3.89
// MCA-NEXT:      Block RThroughput: 1.8
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9subtle_eq:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 700
// MCA-NEXT:      Total Cycles: 604
// MCA-NEXT:      Total uOps: 700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.16
// MCA-NEXT:      IPC: 1.16
// MCA-NEXT:      Block RThroughput: 1.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_le:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1300
// RUSTC-MCA-NEXT:      Total Cycles: 504
// RUSTC-MCA-NEXT:      Total uOps: 1300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.58
// RUSTC-MCA-NEXT:      IPC: 2.58
// RUSTC-MCA-NEXT:      Block RThroughput: 2.3
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_lt:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1200
// RUSTC-MCA-NEXT:      Total Cycles: 604
// RUSTC-MCA-NEXT:      Total uOps: 1200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.99
// RUSTC-MCA-NEXT:      IPC: 1.99
// RUSTC-MCA-NEXT:      Block RThroughput: 2.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13subtle_select:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 700
// RUSTC-MCA-NEXT:      Total Cycles: 133
// RUSTC-MCA-NEXT:      Total uOps: 700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 5.26
// RUSTC-MCA-NEXT:      IPC: 5.26
// RUSTC-MCA-NEXT:      Block RThroughput: 1.2
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9subtle_eq:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 107
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 5.61
// RUSTC-MCA-NEXT:      IPC: 3.74
// RUSTC-MCA-NEXT:      Block RThroughput: 1.0
// FILECHECK-END RUSTC-MCA
