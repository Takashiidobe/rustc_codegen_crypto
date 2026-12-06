// Constant-time comparison, min/max, and absolute value primitives.
pub fn ct_eq_u64(a: u64, b: u64) -> bool {
    let diff = a ^ b;
    let nz = (diff | diff.wrapping_neg()) >> 63;
    nz == 0
}

pub fn ct_lt_u64(a: u64, b: u64) -> bool {
    let borrow = (a ^ ((a ^ b) | (a.wrapping_sub(b) ^ b))) >> 63;
    borrow != 0
}

pub fn ct_min_u64(a: u64, b: u64) -> u64 {
    let lt = ((a ^ ((a ^ b) | (a.wrapping_sub(b) ^ b))) >> 63) as u64;
    let mask = lt.wrapping_neg();
    (a & mask) | (b & !mask)
}

pub fn ct_abs_i64(x: i64) -> u64 {
    let mask = (x >> 63) as u64;
    ((x as u64) ^ mask).wrapping_sub(mask)
}

#[cfg(ct_driver)]
fn main() {
    let uvals = [0, 1, 2, 0x7fff_ffff_ffff_ffff, 0x8000_0000_0000_0000, u64::MAX];
    for a in uvals {
        for b in uvals {
            println!(
                "u {a:#x} {b:#x} -> eq={} lt={} min={:#x}",
                fixture::ct_eq_u64(a, b),
                fixture::ct_lt_u64(a, b),
                fixture::ct_min_u64(a, b),
            );
        }
    }
    for x in [i64::MIN, -1_000_000_000_000, -1, 0, 1, 1_000_000_000_000, i64::MAX] {
        println!("abs {x} -> {}", fixture::ct_abs_i64(x));
    }
}

// CT-LABEL: {{.*}}ct_abs_i64:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret
// CT-LABEL: {{.*}}ct_min_u64:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret
// CT-LABEL: {{.*}}ct_eq_u64:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret
// CT-LABEL: {{.*}}ct_lt_u64:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn ct_abs_i64(_1: i64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _2: u64;
// MIR-NEXT:      let mut _3: i64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug mask => _2;
// MIR-NEXT:          scope 2 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_2);
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = Shr(copy _1, const 63_i32);
// MIR-NEXT:          _2 = move _3 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = copy _1 as u64 (IntToInt);
// MIR-NEXT:          _4 = BitXor(copy _2, move _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _0 = Sub(copy _4, copy _2);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn ct_min_u64(_1: u64, _2: u64) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _3: u64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      let mut _12: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug lt => _3;
// MIR-NEXT:          let _9: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug mask => _9;
// MIR-NEXT:          }
// MIR-NEXT:          scope 4 (inlined core::num::<impl u64>::wrapping_neg) {
// MIR-NEXT:              scope 5 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = BitXor(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = Sub(copy _1, copy _2);
// MIR-NEXT:          _7 = BitXor(copy _2, move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _5 = BitOr(move _6, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _4 = BitXor(copy _1, move _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _3 = Shr(move _4, const 63_i32);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = Sub(const 0_u64, copy _3);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = BitAnd(copy _1, copy _9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = Not(copy _9);
// MIR-NEXT:          _11 = BitAnd(copy _2, move _12);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          _0 = BitOr(move _10, move _11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn ct_eq_u64(_1: u64, _2: u64) -> bool {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let _3: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug diff => _3;
// MIR-NEXT:          let _4: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug nz => _4;
// MIR-NEXT:          }
// MIR-NEXT:          scope 3 (inlined core::num::<impl u64>::wrapping_neg) {
// MIR-NEXT:              scope 4 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:              }
// MIR-NEXT:          }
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
// MIR-NEXT:          _0 = Eq(copy _4, const 0_u64);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn ct_lt_u64(_1: u64, _2: u64) -> bool {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      let mut _0: bool;
// MIR-NEXT:      let _3: u64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug borrow => _3;
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::wrapping_sub) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = BitXor(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = Sub(copy _1, copy _2);
// MIR-NEXT:          _7 = BitXor(copy _2, move _8);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          _5 = BitOr(move _6, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _4 = BitXor(copy _1, move _5);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          _3 = Shr(move _4, const 63_i32);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          _0 = Ne(copy _3, const 0_u64);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// ASM-NEXT:      mov rdx, rdi
// ASM-NEXT:      sar rdx, 0x3f
// ASM-NEXT:      xor rdi, rdx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      sub rax, rdx
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// ASM-NEXT:      mov r8, rdi
// ASM-NEXT:      sub r8, rsi
// ASM-NEXT:      mov r9, rsi
// ASM-NEXT:      xor r9, r8
// ASM-NEXT:      mov rcx, rdi
// ASM-NEXT:      xor rcx, rsi
// ASM-NEXT:      or rcx, r9
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      shr rax, 0x3f
// ASM-NEXT:      neg rax
// ASM-NEXT:      mov rcx, rax
// ASM-NEXT:      not rcx
// ASM-NEXT:      and rsi, rcx
// ASM-NEXT:      and rdi, rax
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      or rax, rsi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// ASM-NEXT:      xor rdi, rsi
// ASM-NEXT:      mov r9, rdi
// ASM-NEXT:      neg r9
// ASM-NEXT:      or rdi, r9
// ASM-NEXT:      shr rdi, 0x3f
// ASM-NEXT:      test rdi, rdi
// ASM-NEXT:      sete al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// ASM-NEXT:      mov r8, rdi
// ASM-NEXT:      sub r8, rsi
// ASM-NEXT:      mov r9, rsi
// ASM-NEXT:      xor r9, r8
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      xor rax, rsi
// ASM-NEXT:      or rax, r9
// ASM-NEXT:      xor rdi, rax
// ASM-NEXT:      shr rdi, 0x3f
// ASM-NEXT:      test rdi, rdi
// ASM-NEXT:      setne al
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      neg rax
// RUSTC-ASM-NEXT:      cmovs rax, rdi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// RUSTC-ASM-NEXT:      mov rax, rsi
// RUSTC-ASM-NEXT:      mov rcx, rsi
// RUSTC-ASM-NEXT:      xor rcx, rdi
// RUSTC-ASM-NEXT:      mov rdx, rdi
// RUSTC-ASM-NEXT:      sub rdx, rsi
// RUSTC-ASM-NEXT:      xor rdx, rsi
// RUSTC-ASM-NEXT:      or rdx, rcx
// RUSTC-ASM-NEXT:      xor rdx, rdi
// RUSTC-ASM-NEXT:      cmovs rax, rdi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// RUSTC-ASM-NEXT:      cmp rdi, rsi
// RUSTC-ASM-NEXT:      sete al
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      sub rax, rsi
// RUSTC-ASM-NEXT:      xor rax, rsi
// RUSTC-ASM-NEXT:      xor rsi, rdi
// RUSTC-ASM-NEXT:      or rax, rsi
// RUSTC-ASM-NEXT:      xor rax, rdi
// RUSTC-ASM-NEXT:      shr rax, 63
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 500
// MCA-NEXT:      Total Cycles: 305
// MCA-NEXT:      Total uOps: 500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.64
// MCA-NEXT:      IPC: 1.64
// MCA-NEXT:      Block RThroughput: 1.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1700
// MCA-NEXT:      Total Cycles: 905
// MCA-NEXT:      Total uOps: 1700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.88
// MCA-NEXT:      IPC: 1.88
// MCA-NEXT:      Block RThroughput: 4.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 800
// MCA-NEXT:      Total Cycles: 506
// MCA-NEXT:      Total uOps: 800
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.58
// MCA-NEXT:      IPC: 1.58
// MCA-NEXT:      Block RThroughput: 1.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1200
// MCA-NEXT:      Total Cycles: 606
// MCA-NEXT:      Total uOps: 1200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.98
// MCA-NEXT:      IPC: 1.98
// MCA-NEXT:      Block RThroughput: 2.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 300
// RUSTC-MCA-NEXT:      Total Cycles: 79
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.80
// RUSTC-MCA-NEXT:      IPC: 3.80
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 900
// RUSTC-MCA-NEXT:      Total Cycles: 231
// RUSTC-MCA-NEXT:      Total uOps: 900
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.90
// RUSTC-MCA-NEXT:      IPC: 3.90
// RUSTC-MCA-NEXT:      Block RThroughput: 2.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 54
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.70
// RUSTC-MCA-NEXT:      IPC: 3.70
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 700
// RUSTC-MCA-NEXT:      Total Cycles: 181
// RUSTC-MCA-NEXT:      Total uOps: 700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.87
// RUSTC-MCA-NEXT:      IPC: 3.87
// RUSTC-MCA-NEXT:      Block RThroughput: 1.5
// FILECHECK-END RUSTC-MCA
