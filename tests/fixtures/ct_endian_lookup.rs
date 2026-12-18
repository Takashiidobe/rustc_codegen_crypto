#![feature(register_tool)]
#![register_tool(crypto)]

pub fn bswap32(x: u32) -> u32 {
    x.swap_bytes()
}

pub fn bswap64(x: u64) -> u64 {
    x.swap_bytes()
}

pub fn load_be32(p: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*p)
}

pub fn load_be64(p: &[u8; 8]) -> u64 {
    u64::from_be_bytes(*p)
}

pub fn ct_lookup_16(table: *const u32, idx: u64) -> u32 {
    let mut acc = 0u32;
    let mut i = 0u64;
    while i < 16 {
        let mask = ((i == idx) as u32).wrapping_neg();
        let val = unsafe { *table.add(i as usize) };
        acc |= val & mask;
        i += 1;
    }
    acc
}

#[crypto::constant_time(unroll, no_branches)]
pub fn unrolled_rounds(mut x: u64) -> u64 {
    let mut i = 0u64;
    while i < 10 {
        x = x.wrapping_add(i).rotate_left(7);
        i += 1;
    }
    x
}

#[cfg(ct_driver)]
fn main() {
    println!("bswap32: {:#x}", fixture::bswap32(0x1234_5678));
    println!("bswap64: {:#x}", fixture::bswap64(0x0123_4567_89ab_cdef));
    println!("be32: {:#x}", fixture::load_be32(&[0xde, 0xad, 0xbe, 0xef]));
    println!("be64: {:#x}", fixture::load_be64(&[1, 2, 3, 4, 5, 6, 7, 8]));

    let table: [u32; 16] = [
        10, 21, 32, 43, 54, 65, 76, 87, 98, 109, 120, 131, 142, 153, 164, 175,
    ];
    for idx in 0..16u64 {
        println!("lookup[{idx}]={}", fixture::ct_lookup_16(table.as_ptr(), idx));
    }
    println!("unrolled={:#x}", fixture::unrolled_rounds(0xfeed_face_cafe_babe));
}

// X86_64_CT-LABEL: {{.*}}ct_lookup_16:
// X86_64_CT-NOT: {{^[[:space:]]+(cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: vpcmpeqd xmm
// X86_64_CT: vpand xmm
// X86_64_CT: vpor xmm
// X86_64_CT: ret

// X86_64_CT-LABEL: {{.*}}unrolled_rounds:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// X86_64_CT: ret

// X86_64_CT-LABEL: {{.*}}bswap32:
// X86_64_CT: bswap
// X86_64_CT: ret

// X86_64_CT-LABEL: {{.*}}bswap64:
// X86_64_CT: bswap
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12ct_lookup_16:
// X86_64-NEXT:      vmovd xmm0, esi
// X86_64-NEXT:      vpbroadcastd xmm0, xmm0
// X86_64-NEXT:      vmovdqa xmm1, xmmword ptr [rip + .Lcrypto_const1]
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      vmovdqa xmm3, xmmword ptr [rip + .Lcrypto_const0]
// X86_64-NEXT:      cmp r8, 0x10
// X86_64-NEXT:      jae short 4
// X86_64-NEXT:      vpcmpeqd xmm8, xmm3, xmm0
// X86_64-NEXT:      vpaddd xmm3, xmm3, xmm1
// X86_64-NEXT:      vpand xmm11, xmm8, xmmword ptr [rdi]
// X86_64-NEXT:      vpor xmm2, xmm2, xmm11
// X86_64-NEXT:      lea r8, [r8+4]
// X86_64-NEXT:      add rdi, 0x10
// X86_64-NEXT:      jmp short 2
// X86_64-NEXT:      vmovq rax, xmm2
// X86_64-NEXT:      vpextrq rcx, xmm2, 1
// X86_64-NEXT:      or rax, rcx
// X86_64-NEXT:      mov rcx, rax
// X86_64-NEXT:      shr rcx, 0x20
// X86_64-NEXT:      or eax, ecx
// X86_64-NEXT:      vpxor xmm0, xmm0, xmm0
// X86_64-NEXT:      vpxor xmm1, xmm1, xmm1
// X86_64-NEXT:      vpxor xmm2, xmm2, xmm2
// X86_64-NEXT:      vpxor xmm3, xmm3, xmm3
// X86_64-NEXT:      vpxor xmm8, xmm8, xmm8
// X86_64-NEXT:      vpxor xmm11, xmm11, xmm11
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rdi, 1
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rdi, 2
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rdi, 3
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rdi, 4
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      mov rax, 5
// X86_64-NEXT:      add rdi, 5
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rax, 1
// X86_64-NEXT:      add rdi, rax
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rax, 1
// X86_64-NEXT:      add rdi, rax
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rax, 1
// X86_64-NEXT:      add rdi, rax
// X86_64-NEXT:      add rax, 1
// X86_64-NEXT:      rol rdi, 7
// X86_64-NEXT:      add rdi, rax
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      rol rax, 7
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// X86_64-NEXT:      mov eax, edi
// X86_64-NEXT:      bswap eax
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      bswap rax
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// X86_64-NEXT:      mov eax, dword ptr [rdi]
// X86_64-NEXT:      bswap eax
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// X86_64-NEXT:      mov rax, qword ptr [rdi]
// X86_64-NEXT:      bswap rax
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12ct_lookup_16:
// RUSTC-ASM-NEXT:      vmovq xmm0, rsi
// RUSTC-ASM-NEXT:      vpbroadcastq ymm0, xmm0
// RUSTC-ASM-NEXT:      vpcmpeqq ymm1, ymm0, ymmword ptr [rip + .LCPI0_0]
// RUSTC-ASM-NEXT:      vpcmpeqq ymm2, ymm0, ymmword ptr [rip + .LCPI0_1]
// RUSTC-ASM-NEXT:      vpackssdw ymm1, ymm2, ymm1
// RUSTC-ASM-NEXT:      vpermq ymm1, ymm1, 216
// RUSTC-ASM-NEXT:      vpcmpeqq ymm2, ymm0, ymmword ptr [rip + .LCPI0_2]
// RUSTC-ASM-NEXT:      vpcmpeqq ymm0, ymm0, ymmword ptr [rip + .LCPI0_3]
// RUSTC-ASM-NEXT:      vpackssdw ymm0, ymm0, ymm2
// RUSTC-ASM-NEXT:      vpermq ymm0, ymm0, 216
// RUSTC-ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// RUSTC-ASM-NEXT:      vblendvps ymm0, ymm2, ymmword ptr [rdi + 32], ymm0
// RUSTC-ASM-NEXT:      vblendvps ymm1, ymm2, ymmword ptr [rdi], ymm1
// RUSTC-ASM-NEXT:      vorps ymm0, ymm1, ymm0
// RUSTC-ASM-NEXT:      vextractf128 xmm1, ymm0, 1
// RUSTC-ASM-NEXT:      vorps xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vshufps xmm1, xmm0, xmm0, 238
// RUSTC-ASM-NEXT:      vorps xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vshufps xmm1, xmm0, xmm0, 85
// RUSTC-ASM-NEXT:      vorps xmm0, xmm0, xmm1
// RUSTC-ASM-NEXT:      vmovd eax, xmm0
// RUSTC-ASM-NEXT:      vzeroupper
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// RUSTC-ASM-NEXT:      rol rdi, 7
// RUSTC-ASM-NEXT:      lea rax, [rdi + 1]
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 2
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 3
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 4
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 5
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 6
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 7
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 8
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      add rax, 9
// RUSTC-ASM-NEXT:      rol rax, 7
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// RUSTC-ASM-NEXT:      mov eax, edi
// RUSTC-ASM-NEXT:      bswap eax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      bswap rax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// RUSTC-ASM-NEXT:      mov eax, dword ptr [rdi]
// RUSTC-ASM-NEXT:      bswap eax
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// RUSTC-ASM-NEXT:      mov rax, qword ptr [rdi]
// RUSTC-ASM-NEXT:      bswap rax
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 2500
// MCA-NEXT:      Total Cycles: 1805
// MCA-NEXT:      Total uOps: 2500
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.39
// MCA-NEXT:      IPC: 1.39
// MCA-NEXT:      Block RThroughput: 5.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 54
// MCA-NEXT:      Total uOps: 200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.70
// MCA-NEXT:      IPC: 3.70
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 80
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.75
// MCA-NEXT:      IPC: 2.50
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 58
// MCA-NEXT:      Total uOps: 200
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 3.45
// MCA-NEXT:      IPC: 3.45
// MCA-NEXT:      Block RThroughput: 0.5
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 200
// MCA-NEXT:      Total Cycles: 59
// MCA-NEXT:      Total uOps: 300
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 5.08
// MCA-NEXT:      IPC: 3.39
// MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture12ct_lookup_16:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 2200
// RUSTC-MCA-NEXT:      Total Cycles: 951
// RUSTC-MCA-NEXT:      Total uOps: 3300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.47
// RUSTC-MCA-NEXT:      IPC: 2.31
// RUSTC-MCA-NEXT:      Block RThroughput: 9.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture15unrolled_rounds:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1900
// RUSTC-MCA-NEXT:      Total Cycles: 511
// RUSTC-MCA-NEXT:      Total uOps: 1900
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.72
// RUSTC-MCA-NEXT:      IPC: 3.72
// RUSTC-MCA-NEXT:      Block RThroughput: 5.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 54
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.70
// RUSTC-MCA-NEXT:      IPC: 3.70
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture7bswap64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 80
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.75
// RUSTC-MCA-NEXT:      IPC: 2.50
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be32:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 58
// RUSTC-MCA-NEXT:      Total uOps: 200
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 3.45
// RUSTC-MCA-NEXT:      IPC: 3.45
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9load_be64:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 200
// RUSTC-MCA-NEXT:      Total Cycles: 59
// RUSTC-MCA-NEXT:      Total uOps: 300
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 5.08
// RUSTC-MCA-NEXT:      IPC: 3.39
// RUSTC-MCA-NEXT:      Block RThroughput: 0.5
// FILECHECK-END RUSTC-MCA
