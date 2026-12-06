// stock rustc rewrites this mask idiom into `test; cmove` (see RUSTC-ASM); we must emit it as written.
pub fn ct_select(choice: bool, a: u64, b: u64) -> u64 {
    let mask = (choice as u64).wrapping_neg();
    (a & mask) | (b & !mask)
}

#[cfg(ct_driver)]
fn main() {
    let values = [0, 1, 0xdead_beef, 0x1234_5678_9abc_def0, u64::MAX >> 1, u64::MAX];
    for choice in [false, true] {
        for a in values {
            for b in values {
                println!("{choice} {a:#x} {b:#x} -> {:#x}", fixture::ct_select(choice, a, b));
            }
        }
    }
}

// CT-LABEL: {{.*}}ct_select:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|set[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_select(_1: bool, _2: u64, _3: u64) -> u64 {
// MIR-NEXT:      debug choice => _1;
// MIR-NEXT:      debug a => _2;
// MIR-NEXT:      debug b => _3;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug mask => _4;
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::wrapping_neg) {
// MIR-NEXT:          scope 3 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _1 as u64 (IntToInt);
// MIR-NEXT:          _4 = Sub(const 0_u64, copy _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = BitAnd(copy _2, copy _4);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = Not(copy _4);
// MIR-NEXT:          _7 = BitAnd(copy _3, move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _0 = BitOr(move _6, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// ASM-NEXT:      push rbp
// ASM-NEXT:      mov rbp, rsp
// ASM-NEXT:      sub rsp, 0x50
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      mov qword ptr [rbp-0x10], rax
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      mov qword ptr [rbp-0x18], rax
// ASM-NEXT:      mov rax, rdx
// ASM-NEXT:      mov qword ptr [rbp-0x20], rax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x10]
// ASM-NEXT:      mov qword ptr [rbp-0x30], rax
// ASM-NEXT:      mov rax, 0
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x30]
// ASM-NEXT:      sub rax, rcx
// ASM-NEXT:      mov qword ptr [rbp-0x28], rax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x18]
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x28]
// ASM-NEXT:      and rax, rcx
// ASM-NEXT:      mov qword ptr [rbp-0x38], rax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x28]
// ASM-NEXT:      not rax
// ASM-NEXT:      mov qword ptr [rbp-0x48], rax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x20]
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x48]
// ASM-NEXT:      and rax, rcx
// ASM-NEXT:      mov qword ptr [rbp-0x40], rax
// ASM-NEXT:      mov rax, qword ptr [rbp-0x38]
// ASM-NEXT:      mov rcx, qword ptr [rbp-0x40]
// ASM-NEXT:      or rax, rcx
// ASM-NEXT:      mov qword ptr [rbp-8], rax
// ASM-NEXT:      mov rax, qword ptr [rbp-8]
// ASM-NEXT:      mov rsp, rbp
// ASM-NEXT:      pop rbp
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_select:
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      test edi, edi
// RUSTC-ASM-NEXT:      cmove rax, rdx
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM
