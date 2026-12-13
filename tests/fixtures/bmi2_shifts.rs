pub fn shl32(x: u32, count: u32) -> u32 {
    x << count
}
pub fn shr32(x: u32, count: u32) -> u32 {
    x >> count
}
pub fn sar32(x: i32, count: u32) -> i64 {
    (x >> count) as i64
}
pub fn shl64(x: u64, count: u32) -> u64 {
    x << count
}
pub fn shr64(x: u64, count: u32) -> u64 {
    x >> count
}
pub fn sar64(x: i64, count: u32) -> i64 {
    x >> count
}
pub fn shl8(x: u8, count: u32) -> u64 {
    (x << count) as u64
}
pub fn sar16(x: i16, count: u32) -> i64 {
    (x >> count) as i64
}

#[cfg(ct_driver)]
fn main() {
    if !is_x86_feature_detected!("bmi2") {
        return;
    }
    for x in [0, 1, 0x8000_0000_8000_8081, u64::MAX] {
        for c in [0, 1, 7, 8, 15, 16, 31, 32, 63, 64, 65, u32::MAX] {
            println!(
                "{:?}",
                (
                    fixture::shl32(x as u32, c),
                    fixture::shr32(x as u32, c),
                    fixture::sar32(x as i32, c),
                    fixture::shl64(x, c),
                    fixture::shr64(x, c),
                    fixture::sar64(x as i64, c),
                    fixture::shl8(x as u8, c),
                    fixture::sar16(x as i16, c),
                )
            );
        }
    }
}

// CT-NOT: {{(shl|shr|sar) [^,]+, cl}}
// CT-DAG: shlx
// CT-DAG: shrx
// CT-DAG: sarx
// CT-NOT: {{(shl|shr|sar) [^,]+, cl}}

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn shl8(_1: u8, _2: u32) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _3: u8;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = Shl(copy _1, copy _2);
// MIR-NEXT:          _0 = move _3 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sar16(_1: i16, _2: u32) -> i64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: i64;
// MIR-NEXT:      let mut _3: i16;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = Shr(copy _1, copy _2);
// MIR-NEXT:          _0 = move _3 as i64 (IntToInt);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sar32(_1: i32, _2: u32) -> i64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: i64;
// MIR-NEXT:      let mut _3: i32;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = Shr(copy _1, copy _2);
// MIR-NEXT:          _0 = move _3 as i64 (IntToInt);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn sar64(_1: i64, _2: u32) -> i64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: i64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Shr(copy _1, copy _2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn shl32(_1: u32, _2: u32) -> u32 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: u32;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Shl(copy _1, copy _2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn shl64(_1: u64, _2: u32) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Shl(copy _1, copy _2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn shr32(_1: u32, _2: u32) -> u32 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: u32;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Shr(copy _1, copy _2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn shr64(_1: u64, _2: u32) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug count => _2;
// MIR-NEXT:      let mut _0: u64;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = Shr(copy _1, copy _2);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// ASM-NEXT:      mov r9d, esi
// ASM-NEXT:      movzx r8, dil
// ASM-NEXT:      and r9, 7
// ASM-NEXT:      shlx eax, r8d, r9d
// ASM-NEXT:      movzx rax, al
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// ASM-NEXT:      mov r9d, esi
// ASM-NEXT:      movsx r8, di
// ASM-NEXT:      and r9, 0xf
// ASM-NEXT:      sarx eax, r8d, r9d
// ASM-NEXT:      movsx rax, ax
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// ASM-NEXT:      movsxd rdi, edi
// ASM-NEXT:      sarx r9d, edi, esi
// ASM-NEXT:      movsxd rax, r9d
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// ASM-NEXT:      sarx rax, rdi, rsi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// ASM-NEXT:      shlx eax, edi, esi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// ASM-NEXT:      shlx rax, rdi, rsi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// ASM-NEXT:      shrx eax, edi, esi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// ASM-NEXT:      shrx rax, rdi, rsi
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// RUSTC-ASM-NEXT:      mov ecx, esi
// RUSTC-ASM-NEXT:      and cl, 7
// RUSTC-ASM-NEXT:      shl dil, cl
// RUSTC-ASM-NEXT:      movzx eax, dil
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// RUSTC-ASM-NEXT:      movsx eax, di
// RUSTC-ASM-NEXT:      and sil, 15
// RUSTC-ASM-NEXT:      sarx eax, eax, esi
// RUSTC-ASM-NEXT:      cdqe
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// RUSTC-ASM-NEXT:      sarx eax, edi, esi
// RUSTC-ASM-NEXT:      cdqe
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// RUSTC-ASM-NEXT:      sarx rax, rdi, rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// RUSTC-ASM-NEXT:      shlx eax, edi, esi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// RUSTC-ASM-NEXT:      shlx rax, rdi, rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// RUSTC-ASM-NEXT:      shrx eax, edi, esi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// RUSTC-ASM-NEXT:      shrx rax, rdi, rsi
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 500
// MCA-NEXT:      Total Cycles: 130
// MCA-NEXT:      Total uOps: 500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.85
// MCA-NEXT:      IPC: 3.85
// MCA-NEXT:      Block RThroughput: 1.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 500
// MCA-NEXT:      Total Cycles: 130
// MCA-NEXT:      Total uOps: 500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.85
// MCA-NEXT:      IPC: 3.85
// MCA-NEXT:      Block RThroughput: 1.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 105
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.86
// MCA-NEXT:      IPC: 2.86
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 100
// MCA-NEXT:      Total Cycles: 53
// MCA-NEXT:      Total uOps: 100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.89
// MCA-NEXT:      IPC: 1.89
// MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4shl8:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 306
// RUSTC-MCA-NEXT:      Total uOps: 600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.96
// RUSTC-MCA-NEXT:      IPC: 1.31
// RUSTC-MCA-NEXT:      Block RThroughput: 1.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar16:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 400
// RUSTC-MCA-NEXT:      Total Cycles: 105
// RUSTC-MCA-NEXT:      Total uOps: 400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.81
// RUSTC-MCA-NEXT:      IPC: 3.81
// RUSTC-MCA-NEXT:      Block RThroughput: 0.8
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 54
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.70
// RUSTC-MCA-NEXT:      IPC: 3.70
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5sar64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shl64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5shr64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 100
// RUSTC-MCA-NEXT:      Total Cycles: 53
// RUSTC-MCA-NEXT:      Total uOps: 100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.89
// RUSTC-MCA-NEXT:      IPC: 1.89
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END RUSTC-MCA
