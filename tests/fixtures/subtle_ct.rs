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

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    for mut pair in [(0, 0), (u64::MAX, 0), (1, u64::MAX)] {
        secret(&mut pair);
        let (a, b) = pair;
        observe(&mut fixture::ct_eq_u64(a, b));
        observe(&mut fixture::ct_lt_u64(a, b));
        observe(&mut fixture::ct_min_u64(a, b));
        observe(&mut fixture::ct_abs_i64(a as i64));
    }
}

// X86_64_CT-LABEL: {{.*}}ct_abs_i64:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: cmov
// X86_64_CT: ret
// X86_64_CT-LABEL: {{.*}}ct_min_u64:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: cmovb
// X86_64_CT: ret
// X86_64_CT-LABEL: {{.*}}ct_eq_u64:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: ret
// X86_64_CT-LABEL: {{.*}}ct_lt_u64:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// X86_64-NEXT:      mov rdx, rdi
// X86_64-NEXT:      neg rdx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      cmp rdi, 0
// X86_64-NEXT:      cmovl rax, rdx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      cmp rdi, rsi
// X86_64-NEXT:      cmovb rax, rdi
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// X86_64-NEXT:      cmp rsi, rdi
// X86_64-NEXT:      sete al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// X86_64-NEXT:      cmp rdi, rsi
// X86_64-NEXT:      setb al
// X86_64-NEXT:      movzx rax, al
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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
// MCA-NEXT:      Total Cycles: 129
// MCA-NEXT:      Total uOps: 500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.88
// MCA-NEXT:      IPC: 3.88
// MCA-NEXT:      Block RThroughput: 1.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 79
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.80
// MCA-NEXT:      IPC: 3.80
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 80
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.75
// MCA-NEXT:      IPC: 3.75
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 300
// MCA-NEXT:      Total Cycles: 80
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.75
// MCA-NEXT:      IPC: 3.75
// MCA-NEXT:      Block RThroughput: 0.5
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

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// AARCH64-NEXT:      movz x1, #0
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, lt
// AARCH64-NEXT:      neg x1, x0
// AARCH64-NEXT:      cmp x2, #0
// AARCH64-NEXT:      csel x3, x1, x0, ne
// AARCH64-NEXT:      mov x0, x3
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, lo
// AARCH64-NEXT:      cmp x2, #0
// AARCH64-NEXT:      csel x3, x0, x1, ne
// AARCH64-NEXT:      mov x0, x3
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// AARCH64-NEXT:      cmp x1, x0
// AARCH64-NEXT:      cset w2, eq
// AARCH64-NEXT:      mov x0, x2
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// AARCH64-NEXT:      cmp x0, x1
// AARCH64-NEXT:      cset w2, lo
// AARCH64-NEXT:      mov x0, x2
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// RUSTC-AARCH64-NEXT:      cmp x0, #0
// RUSTC-AARCH64-NEXT:      cneg x0, x0, mi
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// RUSTC-AARCH64-NEXT:      sub x8, x0, x1
// RUSTC-AARCH64-NEXT:      eor x9, x1, x0
// RUSTC-AARCH64-NEXT:      eor x8, x8, x1
// RUSTC-AARCH64-NEXT:      orr x8, x8, x9
// RUSTC-AARCH64-NEXT:      eor x8, x8, x0
// RUSTC-AARCH64-NEXT:      cmp x8, #0
// RUSTC-AARCH64-NEXT:      csel x0, x0, x1, mi
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// RUSTC-AARCH64-NEXT:      cmp x0, x1
// RUSTC-AARCH64-NEXT:      cset w0, eq
// RUSTC-AARCH64-NEXT:      ret
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// RUSTC-AARCH64-NEXT:      sub x8, x0, x1
// RUSTC-AARCH64-NEXT:      eor x9, x1, x0
// RUSTC-AARCH64-NEXT:      eor x8, x8, x1
// RUSTC-AARCH64-NEXT:      orr x8, x8, x9
// RUSTC-AARCH64-NEXT:      eor x8, x8, x0
// RUSTC-AARCH64-NEXT:      lsr x0, x8, #63
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 700
// AARCH64-MCA-NEXT:      Total Cycles: 504
// AARCH64-MCA-NEXT:      Total uOps: 700
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 1.39
// AARCH64-MCA-NEXT:      IPC: 1.39
// AARCH64-MCA-NEXT:      Block RThroughput: 2.3
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 500
// AARCH64-MCA-NEXT:      Total Cycles: 503
// AARCH64-MCA-NEXT:      Total uOps: 500
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// AARCH64-MCA-NEXT:      IPC: 0.99
// AARCH64-MCA-NEXT:      Block RThroughput: 1.7
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 300
// AARCH64-MCA-NEXT:      Total Cycles: 303
// AARCH64-MCA-NEXT:      Total uOps: 300
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// AARCH64-MCA-NEXT:      IPC: 0.99
// AARCH64-MCA-NEXT:      Block RThroughput: 1.0
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 300
// AARCH64-MCA-NEXT:      Total Cycles: 303
// AARCH64-MCA-NEXT:      Total uOps: 300
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// AARCH64-MCA-NEXT:      IPC: 0.99
// AARCH64-MCA-NEXT:      Block RThroughput: 1.0
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_abs_i64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 200
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 203
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.7
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ct_min_u64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 700
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 603
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 700
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.16
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.16
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 2.3
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_eq_u64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 200
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 203
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 0.99
// RUSTC-AARCH64-MCA-NEXT:      IPC: 0.99
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 0.7
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9ct_lt_u64:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 600
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 503
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 600
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 1.19
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.19
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 2.0
// FILECHECK-END RUSTC-AARCH64-MCA
