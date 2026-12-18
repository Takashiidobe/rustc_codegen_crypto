use std::arch::x86_64::*;

#[derive(Clone, Copy)]
pub struct PairOut {
    pub lo: u64,
    pub hi: u64,
}

#[derive(Clone, Copy)]
pub struct QuadOut {
    pub a: u64,
    pub b: u64,
    pub c: u64,
    pub d: u64,
}

#[inline(never)]
pub fn mix8(a: u64, b: u64, c: u64, d: u64, e: u64, f: u64, g: u64, h: u64) -> PairOut {
    let lo = a.wrapping_add(c).wrapping_add(e).wrapping_add(g);
    let hi = (b ^ d ^ f ^ h).rotate_left(13);
    PairOut { lo, hi }
}

pub fn call_mix8(x: u64, y: u64) -> u64 {
    let p = mix8(x, y, x ^ 1, y ^ 2, x.wrapping_add(3), y.wrapping_add(4), x ^ 5, y ^ 6);
    p.lo ^ p.hi
}

#[inline(never)]
pub unsafe fn vec10_xor(
    v0: __m128i,
    v1: __m128i,
    v2: __m128i,
    v3: __m128i,
    v4: __m128i,
    v5: __m128i,
    v6: __m128i,
    v7: __m128i,
    v8: __m128i,
    v9: __m128i,
) -> __m128i {
    unsafe {
        let a = _mm_xor_si128(_mm_xor_si128(v0, v1), _mm_xor_si128(v2, v3));
        let b = _mm_xor_si128(_mm_xor_si128(v4, v5), _mm_xor_si128(v6, v7));
        let c = _mm_add_epi32(v8, v9);
        _mm_xor_si128(_mm_xor_si128(a, b), c)
    }
}

pub unsafe fn call_vec10(x: __m128i, y: __m128i) -> __m128i {
    unsafe { vec10_xor(x, y, x, y, x, y, x, y, x, y) }
}

pub fn make_quad(x: u64, y: u64) -> QuadOut {
    QuadOut {
        a: x ^ y,
        b: x.wrapping_add(y),
        c: x.rotate_left(17),
        d: y.rotate_right(9),
    }
}

#[cfg(ct_driver)]
fn main() {
    let r = fixture::call_mix8(0x1111_2222_3333_4444, 0x5555_6666_7777_8888);
    println!("mix8={:#x}", r);

    unsafe {
        let x: __m128i = std::mem::transmute([1u32, 2, 3, 4]);
        let y: __m128i = std::mem::transmute([10u32, 20, 30, 40]);
        let v: [u32; 4] = std::mem::transmute(fixture::call_vec10(x, y));
        println!("vec10={:#x} {:#x} {:#x} {:#x}", v[0], v[1], v[2], v[3]);
    }

    let q = fixture::make_quad(0xdead_beef_cafe_babe, 0x0123_4567_89ab_cdef);
    println!("quad={:#x} {:#x} {:#x} {:#x}", q.a, q.b, q.c, q.d);
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut input = (0xfedc_ba98_7654_3210, 0x0123_4567_89ab_cdef);
    secret(&mut input);
    observe(&mut fixture::call_mix8(input.0, input.1));
    observe(&mut fixture::make_quad(input.0, input.1));
    let x = unsafe { std::mem::transmute::<[u64; 2], std::arch::x86_64::__m128i>([input.0, input.1]) };
    let y = unsafe { std::mem::transmute::<[u64; 2], std::arch::x86_64::__m128i>([input.1, input.0]) };
    observe(&mut unsafe { fixture::call_vec10(x, y) });
}

// X86_64_CT-LABEL: {{.*}}call_vec10:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: call
// X86_64_CT: ret
//
// X86_64_CT-LABEL: {{.*}}call_mix8:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: call
// X86_64_CT: ret
//
// X86_64_CT-LABEL: {{.*}}make_quad:
// X86_64_CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|div|idiv|vpgather)[[:space:]]}}
// X86_64_CT: ret

// FILECHECK-BEGIN X86_64
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10call_vec10:
// X86_64-NEXT:      sub rsp, 0x28
// X86_64-NEXT:      movdqu xmmword ptr [rsp], xmm0
// X86_64-NEXT:      movdqu xmmword ptr [rsp+0x10], xmm1
// X86_64-NEXT:      movdqa xmm2, xmm0
// X86_64-NEXT:      movdqa xmm3, xmm1
// X86_64-NEXT:      movdqa xmm4, xmm0
// X86_64-NEXT:      movdqa xmm5, xmm1
// X86_64-NEXT:      movdqa xmm6, xmm0
// X86_64-NEXT:      movdqa xmm7, xmm1
// X86_64-NEXT:      call _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      mov qword ptr [rsp], r11
// X86_64-NEXT:      mov qword ptr [rsp+8], r11
// X86_64-NEXT:      mov qword ptr [rsp+0x10], r11
// X86_64-NEXT:      mov qword ptr [rsp+0x18], r11
// X86_64-NEXT:      pxor xmm1, xmm1
// X86_64-NEXT:      pxor xmm2, xmm2
// X86_64-NEXT:      pxor xmm3, xmm3
// X86_64-NEXT:      pxor xmm4, xmm4
// X86_64-NEXT:      pxor xmm5, xmm5
// X86_64-NEXT:      pxor xmm6, xmm6
// X86_64-NEXT:      pxor xmm7, xmm7
// X86_64-NEXT:      pxor xmm8, xmm8
// X86_64-NEXT:      pxor xmm9, xmm9
// X86_64-NEXT:      pxor xmm10, xmm10
// X86_64-NEXT:      pxor xmm11, xmm11
// X86_64-NEXT:      pxor xmm12, xmm12
// X86_64-NEXT:      pxor xmm13, xmm13
// X86_64-NEXT:      pxor xmm14, xmm14
// X86_64-NEXT:      pxor xmm15, xmm15
// X86_64-NEXT:      add rsp, 0x28
// X86_64-NEXT:      xor eax, eax
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8:
// X86_64-NEXT:      xor rsi, rcx
// X86_64-NEXT:      add rdi, rdx
// X86_64-NEXT:      xor r9, rsi
// X86_64-NEXT:      add r8, rdi
// X86_64-NEXT:      xor r9, qword ptr [rsp+0x10]
// X86_64-NEXT:      mov rax, r8
// X86_64-NEXT:      add rax, qword ptr [rsp+8]
// X86_64-NEXT:      mov rdx, r9
// X86_64-NEXT:      rol rdx, 0xd
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9call_mix8:
// X86_64-NEXT:      sub rsp, 0x18
// X86_64-NEXT:      mov rdx, rdi
// X86_64-NEXT:      xor rdx, 1
// X86_64-NEXT:      mov rcx, rsi
// X86_64-NEXT:      xor rcx, 2
// X86_64-NEXT:      lea r8, [rdi+3]
// X86_64-NEXT:      lea r9, [rsi+4]
// X86_64-NEXT:      mov r10, rdi
// X86_64-NEXT:      xor r10, 5
// X86_64-NEXT:      mov rax, rsi
// X86_64-NEXT:      xor rax, 6
// X86_64-NEXT:      mov qword ptr [rsp], r10
// X86_64-NEXT:      mov qword ptr [rsp+8], rax
// X86_64-NEXT:      call _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8
// X86_64-NEXT:      mov rcx, rdx
// X86_64-NEXT:      xor rax, rcx
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      mov qword ptr [rsp], r11
// X86_64-NEXT:      mov qword ptr [rsp+8], r11
// X86_64-NEXT:      pxor xmm0, xmm0
// X86_64-NEXT:      pxor xmm1, xmm1
// X86_64-NEXT:      pxor xmm2, xmm2
// X86_64-NEXT:      pxor xmm3, xmm3
// X86_64-NEXT:      pxor xmm4, xmm4
// X86_64-NEXT:      pxor xmm5, xmm5
// X86_64-NEXT:      pxor xmm6, xmm6
// X86_64-NEXT:      pxor xmm7, xmm7
// X86_64-NEXT:      pxor xmm8, xmm8
// X86_64-NEXT:      pxor xmm9, xmm9
// X86_64-NEXT:      pxor xmm10, xmm10
// X86_64-NEXT:      pxor xmm11, xmm11
// X86_64-NEXT:      pxor xmm12, xmm12
// X86_64-NEXT:      pxor xmm13, xmm13
// X86_64-NEXT:      pxor xmm14, xmm14
// X86_64-NEXT:      pxor xmm15, xmm15
// X86_64-NEXT:      add rsp, 0x18
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r8d, r8d
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      xor r10d, r10d
// X86_64-NEXT:      xor r11d, r11d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9make_quad:
// X86_64-NEXT:      mov r9, rsi
// X86_64-NEXT:      xor r9, rdx
// X86_64-NEXT:      mov qword ptr [rdi], r9
// X86_64-NEXT:      lea rax, [rsi+rdx]
// X86_64-NEXT:      mov qword ptr [rdi+8], rax
// X86_64-NEXT:      rol rsi, 0x11
// X86_64-NEXT:      mov qword ptr [rdi+0x10], rsi
// X86_64-NEXT:      ror rdx, 9
// X86_64-NEXT:      mov qword ptr [rdi+0x18], rdx
// X86_64-NEXT:      mov rax, rdi
// X86_64-NEXT:      xor edx, edx
// X86_64-NEXT:      xor esi, esi
// X86_64-NEXT:      xor edi, edi
// X86_64-NEXT:      xor r9d, r9d
// X86_64-NEXT:      ret
// X86_64-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor:
// X86_64-NEXT:      movdqu xmm11, xmmword ptr [rsp+8]
// X86_64-NEXT:      movdqu xmm12, xmmword ptr [rsp+0x18]
// X86_64-NEXT:      pxor xmm0, xmm1
// X86_64-NEXT:      pxor xmm2, xmm3
// X86_64-NEXT:      pxor xmm4, xmm5
// X86_64-NEXT:      pxor xmm6, xmm7
// X86_64-NEXT:      pxor xmm0, xmm2
// X86_64-NEXT:      pxor xmm4, xmm6
// X86_64-NEXT:      pxor xmm0, xmm4
// X86_64-NEXT:      paddd xmm11, xmm12
// X86_64-NEXT:      pxor xmm0, xmm11
// X86_64-NEXT:      pxor xmm1, xmm1
// X86_64-NEXT:      pxor xmm2, xmm2
// X86_64-NEXT:      pxor xmm3, xmm3
// X86_64-NEXT:      pxor xmm4, xmm4
// X86_64-NEXT:      pxor xmm5, xmm5
// X86_64-NEXT:      pxor xmm6, xmm6
// X86_64-NEXT:      pxor xmm7, xmm7
// X86_64-NEXT:      pxor xmm11, xmm11
// X86_64-NEXT:      pxor xmm12, xmm12
// X86_64-NEXT:      xor ecx, ecx
// X86_64-NEXT:      ret
// FILECHECK-END X86_64

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10call_vec10:
// RUSTC-ASM-NEXT:      sub rsp, 40
// RUSTC-ASM-NEXT:      movaps xmmword ptr [rsp + 16], xmm1
// RUSTC-ASM-NEXT:      movaps xmmword ptr [rsp], xmm0
// RUSTC-ASM-NEXT:      movaps xmm2, xmm0
// RUSTC-ASM-NEXT:      movaps xmm3, xmm1
// RUSTC-ASM-NEXT:      movaps xmm4, xmm0
// RUSTC-ASM-NEXT:      movaps xmm5, xmm1
// RUSTC-ASM-NEXT:      movaps xmm6, xmm0
// RUSTC-ASM-NEXT:      movaps xmm7, xmm1
// RUSTC-ASM-NEXT:      call qword ptr [rip + _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor@GOTPCREL]
// RUSTC-ASM-NEXT:      add rsp, 40
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8:
// RUSTC-ASM-NEXT:      lea rax, [rdi + rdx]
// RUSTC-ASM-NEXT:      add rax, r8
// RUSTC-ASM-NEXT:      add rax, qword ptr [rsp + 8]
// RUSTC-ASM-NEXT:      xor rsi, rcx
// RUSTC-ASM-NEXT:      xor rsi, r9
// RUSTC-ASM-NEXT:      xor rsi, qword ptr [rsp + 16]
// RUSTC-ASM-NEXT:      rol rsi, 13
// RUSTC-ASM-NEXT:      mov rdx, rsi
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9call_mix8:
// RUSTC-ASM-NEXT:      push rax
// RUSTC-ASM-NEXT:      mov rdx, rdi
// RUSTC-ASM-NEXT:      xor rdx, 1
// RUSTC-ASM-NEXT:      mov rcx, rsi
// RUSTC-ASM-NEXT:      xor rcx, 2
// RUSTC-ASM-NEXT:      lea r8, [rdi + 3]
// RUSTC-ASM-NEXT:      lea r9, [rsi + 4]
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      xor rax, 5
// RUSTC-ASM-NEXT:      mov r10, rsi
// RUSTC-ASM-NEXT:      xor r10, 6
// RUSTC-ASM-NEXT:      push r10
// RUSTC-ASM-NEXT:      push rax
// RUSTC-ASM-NEXT:      call qword ptr [rip + _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8@GOTPCREL]
// RUSTC-ASM-NEXT:      add rsp, 16
// RUSTC-ASM-NEXT:      xor rax, rdx
// RUSTC-ASM-NEXT:      pop rcx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9make_quad:
// RUSTC-ASM-NEXT:      mov rcx, rdx
// RUSTC-ASM-NEXT:      xor rcx, rsi
// RUSTC-ASM-NEXT:      lea r8, [rdx + rsi]
// RUSTC-ASM-NEXT:      rol rsi, 17
// RUSTC-ASM-NEXT:      mov rax, rdi
// RUSTC-ASM-NEXT:      rol rdx, 55
// RUSTC-ASM-NEXT:      mov qword ptr [rdi], rcx
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 8], r8
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 16], rsi
// RUSTC-ASM-NEXT:      mov qword ptr [rdi + 24], rdx
// RUSTC-ASM-NEXT:      ret
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor:
// RUSTC-ASM-NEXT:      movdqa xmm8, xmmword ptr [rsp + 24]
// RUSTC-ASM-NEXT:      paddd xmm8, xmmword ptr [rsp + 8]
// RUSTC-ASM-NEXT:      pxor xmm0, xmm1
// RUSTC-ASM-NEXT:      pxor xmm2, xmm3
// RUSTC-ASM-NEXT:      pxor xmm0, xmm2
// RUSTC-ASM-NEXT:      pxor xmm4, xmm5
// RUSTC-ASM-NEXT:      pxor xmm4, xmm6
// RUSTC-ASM-NEXT:      pxor xmm0, xmm4
// RUSTC-ASM-NEXT:      pxor xmm0, xmm7
// RUSTC-ASM-NEXT:      pxor xmm0, xmm8
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10call_vec10:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1100
// MCA-NEXT:      Total Cycles: 824
// MCA-NEXT:      Total uOps: 1600
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.94
// MCA-NEXT:      IPC: 1.33
// MCA-NEXT:      Block RThroughput: 3.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 900
// MCA-NEXT:      Total Cycles: 608
// MCA-NEXT:      Total uOps: 1100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.81
// MCA-NEXT:      IPC: 1.48
// MCA-NEXT:      Block RThroughput: 2.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9call_mix8:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1700
// MCA-NEXT:      Total Cycles: 958
// MCA-NEXT:      Total uOps: 2000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.09
// MCA-NEXT:      IPC: 1.77
// MCA-NEXT:      Block RThroughput: 3.3
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9make_quad:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1000
// MCA-NEXT:      Total Cycles: 405
// MCA-NEXT:      Total uOps: 1000
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.47
// MCA-NEXT:      IPC: 2.47
// MCA-NEXT:      Block RThroughput: 4.0
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1100
// MCA-NEXT:      Total Cycles: 407
// MCA-NEXT:      Total uOps: 1100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.70
// MCA-NEXT:      IPC: 2.70
// MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10call_vec10:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1100
// RUSTC-MCA-NEXT:      Total Cycles: 851
// RUSTC-MCA-NEXT:      Total uOps: 1700
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.00
// RUSTC-MCA-NEXT:      IPC: 1.29
// RUSTC-MCA-NEXT:      Block RThroughput: 3.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 800
// RUSTC-MCA-NEXT:      Total Cycles: 804
// RUSTC-MCA-NEXT:      Total uOps: 1000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.24
// RUSTC-MCA-NEXT:      IPC: 1.00
// RUSTC-MCA-NEXT:      Block RThroughput: 1.7
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9call_mix8:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1700
// RUSTC-MCA-NEXT:      Total Cycles: 1354
// RUSTC-MCA-NEXT:      Total uOps: 2800
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.07
// RUSTC-MCA-NEXT:      IPC: 1.26
// RUSTC-MCA-NEXT:      Block RThroughput: 4.7
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9make_quad:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1000
// RUSTC-MCA-NEXT:      Total Cycles: 405
// RUSTC-MCA-NEXT:      Total uOps: 1000
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.47
// RUSTC-MCA-NEXT:      IPC: 2.47
// RUSTC-MCA-NEXT:      Block RThroughput: 4.0
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1000
// RUSTC-MCA-NEXT:      Total Cycles: 506
// RUSTC-MCA-NEXT:      Total uOps: 1100
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 2.17
// RUSTC-MCA-NEXT:      IPC: 1.98
// RUSTC-MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END RUSTC-MCA
