pub struct Words {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub d: u64,
}

pub fn mix9(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64, i: u64) -> Words {
    Words {
        a: a ^ e,
        b: b ^ f,
        c: c ^ g,
        d: d.wrapping_add(h) ^ i,
    }
}

pub fn mix18(
    a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64, i: u64,
    j: u64, k: u64, l: u64, m: u64, n: u64, o: u64, p: u64, q: u64, r: u64,
) -> u64 {
    let x = a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ i ^ j ^ k ^ l ^ m ^ n ^ o ^ p ^ q ^ r;
    let y = a | b | c | d | e | f | g | h | i | j | k | l | m | n | o | p | q | r;
    x.wrapping_add(y)
}

pub fn mix30(
    a: u64, b: u64, c: u64, d: u64, e: u64, f: u64,
    g: u64, h: u64, i: u64, j: u64, k: u64, l: u64,
    m: u64, n: u64, o: u64, p: u64, q: u64, r: u64,
    s: u64, t: u64, u: u64, v: u64, w: u64, x: u64,
    y: u64, z: u64, aa: u64, ab: u64, ac: u64, ad: u64,
) -> u64 {
    let parity = a ^ b ^ c ^ d ^ e ^ f ^ g ^ h ^ i ^ j ^ k ^ l ^ m ^ n ^ o
        ^ p ^ q ^ r ^ s ^ t ^ u ^ v ^ w ^ x ^ y ^ z ^ aa ^ ab ^ ac ^ ad;
    let mask = a | b | c | d | e | f | g | h | i | j | k | l | m | n | o
        | p | q | r | s | t | u | v | w | x | y | z | aa | ab | ac | ad;
    parity.rotate_left(mask as u32).wrapping_add(mask)
}

#[cfg(all(ct_driver, target_arch = "aarch64"))]
fn check_frame() {
    let (a, b, c, result, delta): (u64, u64, u64, u64, u64);
    unsafe {
        core::arch::asm!(
            "sub sp, sp, #96",
            "str x19, [sp, #80]",
            "mov x19, #19",
            "stp x0, x1, [sp]",
            "stp x2, x3, [sp, #16]",
            "stp x4, x5, [sp, #32]",
            "stp x6, x7, [sp, #48]",
            "stp xzr, xzr, [sp, #64]",
            "mov x24, sp",
            "bl {mix}",
            "sub x2, sp, x24",
            "mov sp, x24",
            "mov x1, x19",
            "ldr x19, [sp, #80]",
            "add sp, sp, #96",
            mix = sym fixture::mix18,
            inout("x0") 1_u64 => result, inout("x1") 2_u64 => a,
            inout("x2") 4_u64 => delta, in("x3") 8_u64,
            in("x4") 16_u64, in("x5") 32_u64,
            in("x6") 64_u64, in("x7") 128_u64,
            out("x24") _,
            inout("x25") 25_u64 => b,
            inout("x27") 27_u64 => c,
            clobber_abi("C"),
        );
    }
    assert_eq!(delta, 0);
    assert_eq!((a, b, c, result), (19, 25, 27, 255));
}

#[cfg(ct_driver)]
fn main() {
    #[cfg(target_arch = "aarch64")]
    check_frame();
    println!("{}", fixture::mix18(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18));
    for seed in [0_u64, 1, 0xdead_beef, u64::MAX] {
        let r = |n| seed.rotate_left(n);
        println!("{}", fixture::mix30(
            r(0), r(1), r(2), r(3), r(4), r(5), r(6), r(7), r(8), r(9),
            r(10), r(11), r(12), r(13), r(14), r(15), r(16), r(17), r(18), r(19),
            r(20), r(21), r(22), r(23), r(24), r(25), r(26), r(27), r(28), r(29),
        ));
    }
    let w = fixture::mix9(1, 2, 4, 8, 16, 32, 64, 128, 256);
    println!("{:?}", [w.a, w.b, w.c, w.d]);
}

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// X86_64-NEXT:      xor rsi, r9
// X86_64-NEXT:      mov qword ptr [rdi], rsi
// X86_64-NEXT:      xor rdx, qword ptr [rsp+8]
// X86_64-NEXT:      mov qword ptr [rdi+8], rdx
// X86_64-NEXT:      xor rcx, qword ptr [rsp+0x10]
// X86_64-NEXT:      mov qword ptr [rdi+0x10], rcx
// X86_64-NEXT:      add r8, qword ptr [rsp+0x18]
// X86_64-NEXT:      xor r8, qword ptr [rsp+0x20]
// X86_64-NEXT:      mov qword ptr [rdi+0x18], r8
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      xor rdx, qword ptr [rsp + 8]
// RUSTC-ASM-NEXT:      xor rcx, qword ptr [rsp + 16]
// RUSTC-ASM-NEXT:      add r8, qword ptr [rsp + 24]
// RUSTC-ASM-NEXT:      xor rsi, r9
// RUSTC-ASM-NEXT:      xor r8, qword ptr [rsp + 32]
// RUSTC-ASM-NEXT:      mov qword ptr [rdi], rsi
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 8], rdx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 16], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 24], r8
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1000
// MCA-NEXT:      Total Cycles: 408
// MCA-NEXT:      Total uOps: 1400
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.43
// MCA-NEXT:      IPC: 2.45
// MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1000
// RUSTC-MCA-NEXT:      Total Cycles: 408
// RUSTC-MCA-NEXT:      Total uOps: 1400
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.43
// RUSTC-MCA-NEXT:      IPC: 2.45
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-MCA

// FILECHECK-BEGIN AARCH64
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// AARCH64-NEXT:      eor x0, x0, x4
// AARCH64-NEXT:      str x0, [x8, #0]
// AARCH64-NEXT:      eor x0, x1, x5
// AARCH64-NEXT:      str x0, [x8, #8]
// AARCH64-NEXT:      eor x0, x2, x6
// AARCH64-NEXT:      str x0, [x8, #16]
// AARCH64-NEXT:      ldr x0, [sp, #0]
// AARCH64-NEXT:      add x1, x3, x7
// AARCH64-NEXT:      eor x0, x0, x1
// AARCH64-NEXT:      str x0, [x8, #24]
// AARCH64-NEXT:      mov x0, xzr
// AARCH64-NEXT:      mov x1, xzr
// AARCH64-NEXT:      mov x2, xzr
// AARCH64-NEXT:      mov x3, xzr
// AARCH64-NEXT:      mov x4, xzr
// AARCH64-NEXT:      mov x5, xzr
// AARCH64-NEXT:      mov x6, xzr
// AARCH64-NEXT:      mov x7, xzr
// AARCH64-NEXT:      mov x8, xzr
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5mix18:
// AARCH64-NEXT:      sub sp, sp, #32
// AARCH64-NEXT:      stp x19, x25, [sp, #0]
// AARCH64-NEXT:      str x27, [sp, #16]
// AARCH64-NEXT:      ldr x9, [sp, #104]
// AARCH64:           ldr x27, [sp, #32]
// AARCH64:           ldp x19, x25, [sp, #0]
// AARCH64-NEXT:      ldr x27, [sp, #16]
// AARCH64-NEXT:      add sp, sp, #32
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture5mix30:
// AARCH64-NEXT:      sub sp, sp, #192
// AARCH64:           ldr x11, [sp, #360]
// AARCH64-NEXT:      str x11, [sp, #120]
// AARCH64:           str x3, [sp, #80]
// AARCH64:           ldr x14, [sp, #120]
// AARCH64:           ldr x1, [sp, #80]
// AARCH64:           ror x0, x0, x16
// AARCH64:           str xzr, [sp, #80]
// AARCH64-NEXT:      str xzr, [sp, #88]
// AARCH64-NEXT:      str xzr, [sp, #96]
// AARCH64-NEXT:      str xzr, [sp, #104]
// AARCH64-NEXT:      str xzr, [sp, #112]
// AARCH64-NEXT:      str xzr, [sp, #120]
// AARCH64-NEXT:      str xzr, [sp, #128]
// AARCH64-NEXT:      str xzr, [sp, #136]
// AARCH64-NEXT:      str xzr, [sp, #144]
// AARCH64-NEXT:      str xzr, [sp, #152]
// AARCH64-NEXT:      str xzr, [sp, #160]
// AARCH64-NEXT:      str xzr, [sp, #168]
// AARCH64-NEXT:      str xzr, [sp, #176]
// AARCH64:           mov x16, xzr
// AARCH64-NEXT:      ldp x19, x20, [sp, #0]
// AARCH64-NEXT:      ldp x21, x22, [sp, #16]
// AARCH64-NEXT:      ldp x23, x24, [sp, #32]
// AARCH64-NEXT:      ldp x25, x26, [sp, #48]
// AARCH64-NEXT:      ldp x27, x28, [sp, #64]
// AARCH64-NEXT:      add sp, sp, #192
// AARCH64-NEXT:      cmp xzr, xzr
// AARCH64-NEXT:      ret
// FILECHECK-END AARCH64

// FILECHECK-BEGIN RUSTC-AARCH64 (advisory: stock rustc/LLVM output, not checked)
// RUSTC-AARCH64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-AARCH64-NEXT:      ldr x10, [sp]
// RUSTC-AARCH64-NEXT:      eor x9, x4, x0
// RUSTC-AARCH64-NEXT:      eor x11, x5, x1
// RUSTC-AARCH64-NEXT:      add x12, x7, x3
// RUSTC-AARCH64-NEXT:      stp x9, x11, [x8]
// RUSTC-AARCH64-NEXT:      eor x9, x6, x2
// RUSTC-AARCH64-NEXT:      eor x10, x10, x12
// RUSTC-AARCH64-NEXT:      stp x9, x10, [x8, #16]
// RUSTC-AARCH64-NEXT:      ret
// FILECHECK-END RUSTC-AARCH64

// FILECHECK-BEGIN AARCH64-MCA (advisory: llvm-mca -mcpu=neoverse-n1, not checked)
// AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// AARCH64-MCA-NEXT:      Iterations: 100
// AARCH64-MCA-NEXT:      Instructions: 1000
// AARCH64-MCA-NEXT:      Total Cycles: 506
// AARCH64-MCA-NEXT:      Total uOps: 1400
// AARCH64-MCA-NEXT:      Dispatch Width: 3
// AARCH64-MCA-NEXT:      uOps Per Cycle: 2.77
// AARCH64-MCA-NEXT:      IPC: 1.98
// AARCH64-MCA-NEXT:      Block RThroughput: 4.7
// FILECHECK-END AARCH64-MCA

// FILECHECK-BEGIN RUSTC-AARCH64-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=neoverse-n1, not checked)
// RUSTC-AARCH64-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix9:
// RUSTC-AARCH64-MCA-NEXT:      Iterations: 100
// RUSTC-AARCH64-MCA-NEXT:      Instructions: 800
// RUSTC-AARCH64-MCA-NEXT:      Total Cycles: 504
// RUSTC-AARCH64-MCA-NEXT:      Total uOps: 1200
// RUSTC-AARCH64-MCA-NEXT:      Dispatch Width: 3
// RUSTC-AARCH64-MCA-NEXT:      uOps Per Cycle: 2.38
// RUSTC-AARCH64-MCA-NEXT:      IPC: 1.59
// RUSTC-AARCH64-MCA-NEXT:      Block RThroughput: 4.0
// FILECHECK-END RUSTC-AARCH64-MCA
