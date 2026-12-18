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

// X86_64_BOTH: .text
// X86_64_BOTH-NOT: {{^[[:space:]]+(j[a-z]+|loop[a-z]*|call|i?div)[[:space:]]}}
// X86_64_BOTH-NOT: {{^[[:space:]]+(sh[lr]|sar|ro[lr])[[:space:]].*,[[:space:]]*cl}}
// X86_64_BOTH-NOT: {{cmov[a-z]+ .*\[}}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_le:
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      sub rax, rdi
// X86_64-NEXT:      not rax
// X86_64-NEXT:      mov r9, rdi
// X86_64-NEXT:      not r9
// X86_64-NEXT:      xor rdi, rsi
// X86_64-NEXT:      or rsi, r9
// X86_64-NEXT:      or rdi, rax
// X86_64-NEXT:      and rsi, rdi
// X86_64-NEXT:      shr rsi, 0x3f
// X86_64-NEXT:      and rsi, 1
// X86_64-NEXT:      movzx rax, sil
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10ctutils_lt:
// X86_64-NEXT:      mov r8, rdi
// X86_64-NEXT:      not r8
// X86_64-NEXT:      sub rdi, rsi
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      or rax, r8
// X86_64-NEXT:      and rsi, r8
// X86_64-NEXT:      and rax, rdi
// X86_64-NEXT:      or rsi, rax
// X86_64-NEXT:      shr rsi, 0x3f
// X86_64-NEXT:      and rsi, 1
// X86_64-NEXT:      movzx rax, sil
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture13subtle_select:
// X86_64-NEXT:      movzx r9, dl
// X86_64-NEXT:      movzx rcx, r9b
// X86_64-NEXT:      neg rcx
// X86_64-NEXT:      xor rsi, rdi
// X86_64-NEXT:      and rcx, rsi
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9subtle_eq:
// X86_64-NEXT:      xor rdi, rsi
// X86_64-NEXT:      mov r9, rdi
// X86_64-NEXT:      neg r9
// X86_64-NEXT:      or rdi, r9
// X86_64-NEXT:      shr rdi, 0x3f
// X86_64-NEXT:      xor rdi, 1
// X86_64-NEXT:      movzx rax, dil
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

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
