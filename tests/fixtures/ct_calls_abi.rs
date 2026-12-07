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

// CT-LABEL: {{.*}}call_vec10:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|div|idiv|vpgather)[[:space:]]}}
// CT: call
// CT: ret
//
// CT-LABEL: {{.*}}call_mix8:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|div|idiv|vpgather)[[:space:]]}}
// CT: call
// CT: ret
//
// CT-LABEL: {{.*}}make_quad:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|div|idiv|vpgather)[[:space:]]}}
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn call_vec10(_1: std::arch::x86_64::__m128i, _2: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug y => _2;
// MIR-NEXT:      let mut _0: std::arch::x86_64::__m128i;
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          _0 = vec10_xor(copy _1, copy _2, copy _1, copy _2, copy _1, copy _2, copy _1, copy _2, move _1, move _2) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn mix8(_1: u64, _2: u64, _3: u64, _4: u64, _5: u64, _6: u64, _7: u64, _8: u64) -> PairOut {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      debug e => _5;
// MIR-NEXT:      debug f => _6;
// MIR-NEXT:      debug g => _7;
// MIR-NEXT:      debug h => _8;
// MIR-NEXT:      let mut _0: PairOut;
// MIR-NEXT:      let _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      let mut _13: u64;
// MIR-NEXT:      let mut _14: u64;
// MIR-NEXT:      let mut _15: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug lo => _9;
// MIR-NEXT:          let _12: u64;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug hi => _12;
// MIR-NEXT:          }
// MIR-NEXT:          scope 6 (inlined core::num::<impl u64>::rotate_left) {
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 4 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = Add(copy _1, copy _3);
// MIR-NEXT:          _10 = Add(copy _5, copy _11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          _9 = Add(copy _7, copy _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = BitXor(copy _2, copy _4);
// MIR-NEXT:          _14 = BitXor(copy _6, move _15);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          _13 = BitXor(copy _8, move _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _12 = std::intrinsics::rotate_left::<u64>(move _13, const 13_u32) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          _0 = PairOut { lo: copy _9, hi: copy _12 };
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn call_mix8(_1: u64, _2: u64) -> u64 {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug y => _2;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let _3: PairOut;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      let mut _7: u64;
// MIR-NEXT:      let mut _8: u64;
// MIR-NEXT:      let mut _9: u64;
// MIR-NEXT:      let mut _10: u64;
// MIR-NEXT:      let mut _11: u64;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug p => _3;
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = BitXor(copy _1, const 1_u64);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = BitXor(copy _2, const 2_u64);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = Add(copy _1, const 3_u64);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = Add(copy _2, const 4_u64);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = BitXor(copy _1, const 5_u64);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          _9 = BitXor(copy _2, const 6_u64);
// MIR-NEXT:          _3 = mix8(move _1, move _2, move _4, move _5, move _6, move _7, move _8, move _9) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy (_3.0: u64);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = copy (_3.1: u64);
// MIR-NEXT:          _0 = BitXor(move _10, move _11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn make_quad(_1: u64, _2: u64) -> QuadOut {
// MIR-NEXT:      debug x => _1;
// MIR-NEXT:      debug y => _2;
// MIR-NEXT:      let mut _0: QuadOut;
// MIR-NEXT:      let mut _3: u64;
// MIR-NEXT:      let mut _4: u64;
// MIR-NEXT:      let mut _5: u64;
// MIR-NEXT:      let mut _6: u64;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u64>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u64>::rotate_left) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined core::num::<impl u64>::rotate_right) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_3);
// MIR-NEXT:          _3 = BitXor(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_4);
// MIR-NEXT:          _4 = Add(copy _1, copy _2);
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          _5 = std::intrinsics::rotate_left::<u64>(move _1, const 17_u32) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = std::intrinsics::rotate_right::<u64>(move _2, const 9_u32) -> [return: bb2, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _0 = QuadOut { a: move _3, b: move _4, c: move _5, d: move _6 };
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageDead(_4);
// MIR-NEXT:          StorageDead(_3);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// MIR-LABEL: fn vec10_xor(_1: std::arch::x86_64::__m128i, _2: std::arch::x86_64::__m128i, _3: std::arch::x86_64::__m128i, _4: std::arch::x86_64::__m128i, _5: std::arch::x86_64::__m128i, _6: std::arch::x86_64::__m128i, _7: std::arch::x86_64::__m128i, _8: std::arch::x86_64::__m128i, _9: std::arch::x86_64::__m128i, _10: std::arch::x86_64::__m128i) -> std::arch::x86_64::__m128i {
// MIR-NEXT:      debug v0 => _1;
// MIR-NEXT:      debug v1 => _2;
// MIR-NEXT:      debug v2 => _3;
// MIR-NEXT:      debug v3 => _4;
// MIR-NEXT:      debug v4 => _5;
// MIR-NEXT:      debug v5 => _6;
// MIR-NEXT:      debug v6 => _7;
// MIR-NEXT:      debug v7 => _8;
// MIR-NEXT:      debug v8 => _9;
// MIR-NEXT:      debug v9 => _10;
// MIR-NEXT:      let mut _0: std::arch::x86_64::__m128i;
// MIR-NEXT:      let _11: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _12: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _13: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _15: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _16: std::arch::x86_64::__m128i;
// MIR-NEXT:      let mut _18: std::arch::x86_64::__m128i;
// MIR-NEXT:      scope 1 {
// MIR-NEXT:          debug a => _11;
// MIR-NEXT:          let _14: std::arch::x86_64::__m128i;
// MIR-NEXT:          scope 2 {
// MIR-NEXT:              debug b => _14;
// MIR-NEXT:              let _17: std::arch::x86_64::__m128i;
// MIR-NEXT:              scope 3 {
// MIR-NEXT:                  debug c => _17;
// MIR-NEXT:              }
// MIR-NEXT:          }
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = std::arch::x86_64::_mm_xor_si128(move _1, move _2) -> [return: bb1, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          _13 = std::arch::x86_64::_mm_xor_si128(move _3, move _4) -> [return: bb2, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _11 = std::arch::x86_64::_mm_xor_si128(move _12, move _13) -> [return: bb3, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = std::arch::x86_64::_mm_xor_si128(move _5, move _6) -> [return: bb4, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = std::arch::x86_64::_mm_xor_si128(move _7, move _8) -> [return: bb5, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb5: {
// MIR-NEXT:          _14 = std::arch::x86_64::_mm_xor_si128(move _15, move _16) -> [return: bb6, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb6: {
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          _17 = std::arch::x86_64::_mm_add_epi32(move _9, move _10) -> [return: bb7, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb7: {
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = std::arch::x86_64::_mm_xor_si128(move _11, move _14) -> [return: bb8, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb8: {
// MIR-NEXT:          _0 = std::arch::x86_64::_mm_xor_si128(move _18, move _17) -> [return: bb9, unwind continue];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb9: {
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture10call_vec10:
// ASM-NEXT:      sub rsp, 0x28
// ASM-NEXT:      vmovdqu xmmword ptr [rsp], xmm0
// ASM-NEXT:      vmovdqu xmmword ptr [rsp+0x10], xmm1
// ASM-NEXT:      vmovdqa xmm2, xmm0
// ASM-NEXT:      vmovdqa xmm3, xmm1
// ASM-NEXT:      vmovdqa xmm4, xmm0
// ASM-NEXT:      vmovdqa xmm5, xmm1
// ASM-NEXT:      vmovdqa xmm6, xmm0
// ASM-NEXT:      vmovdqa xmm7, xmm1
// ASM-NEXT:      call _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      mov qword ptr [rsp], r11
// ASM-NEXT:      mov qword ptr [rsp+8], r11
// ASM-NEXT:      mov qword ptr [rsp+0x10], r11
// ASM-NEXT:      mov qword ptr [rsp+0x18], r11
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm4, xmm4, xmm4
// ASM-NEXT:      vpxor xmm5, xmm5, xmm5
// ASM-NEXT:      vpxor xmm6, xmm6, xmm6
// ASM-NEXT:      vpxor xmm7, xmm7, xmm7
// ASM-NEXT:      vpxor xmm8, xmm8, xmm8
// ASM-NEXT:      vpxor xmm9, xmm9, xmm9
// ASM-NEXT:      vpxor xmm10, xmm10, xmm10
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      vpxor xmm12, xmm12, xmm12
// ASM-NEXT:      vpxor xmm13, xmm13, xmm13
// ASM-NEXT:      vpxor xmm14, xmm14, xmm14
// ASM-NEXT:      vpxor xmm15, xmm15, xmm15
// ASM-NEXT:      add rsp, 0x28
// ASM-NEXT:      xor eax, eax
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8:
// ASM-NEXT:      xor rsi, rcx
// ASM-NEXT:      add rdi, rdx
// ASM-NEXT:      xor r9, rsi
// ASM-NEXT:      add r8, rdi
// ASM-NEXT:      xor r9, qword ptr [rsp+0x10]
// ASM-NEXT:      mov rax, r8
// ASM-NEXT:      add rax, qword ptr [rsp+8]
// ASM-NEXT:      mov rdx, r9
// ASM-NEXT:      rol rdx, 0xd
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9call_mix8:
// ASM-NEXT:      sub rsp, 0x18
// ASM-NEXT:      mov rdx, rdi
// ASM-NEXT:      xor rdx, 1
// ASM-NEXT:      mov rcx, rsi
// ASM-NEXT:      xor rcx, 2
// ASM-NEXT:      lea r8, [rdi+3]
// ASM-NEXT:      lea r9, [rsi+4]
// ASM-NEXT:      mov r10, rdi
// ASM-NEXT:      xor r10, 5
// ASM-NEXT:      mov rax, rsi
// ASM-NEXT:      xor rax, 6
// ASM-NEXT:      mov qword ptr [rsp], r10
// ASM-NEXT:      mov qword ptr [rsp+8], rax
// ASM-NEXT:      call _RNvCs{{[0-9A-Za-z]+}}_7fixture4mix8
// ASM-NEXT:      mov rcx, rdx
// ASM-NEXT:      xor rax, rcx
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      mov qword ptr [rsp], r11
// ASM-NEXT:      mov qword ptr [rsp+8], r11
// ASM-NEXT:      vpxor xmm0, xmm0, xmm0
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm4, xmm4, xmm4
// ASM-NEXT:      vpxor xmm5, xmm5, xmm5
// ASM-NEXT:      vpxor xmm6, xmm6, xmm6
// ASM-NEXT:      vpxor xmm7, xmm7, xmm7
// ASM-NEXT:      vpxor xmm8, xmm8, xmm8
// ASM-NEXT:      vpxor xmm9, xmm9, xmm9
// ASM-NEXT:      vpxor xmm10, xmm10, xmm10
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      vpxor xmm12, xmm12, xmm12
// ASM-NEXT:      vpxor xmm13, xmm13, xmm13
// ASM-NEXT:      vpxor xmm14, xmm14, xmm14
// ASM-NEXT:      vpxor xmm15, xmm15, xmm15
// ASM-NEXT:      add rsp, 0x18
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r8d, r8d
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      xor r10d, r10d
// ASM-NEXT:      xor r11d, r11d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9make_quad:
// ASM-NEXT:      mov r9, rsi
// ASM-NEXT:      xor r9, rdx
// ASM-NEXT:      mov qword ptr [rdi], r9
// ASM-NEXT:      lea rax, [rsi+rdx]
// ASM-NEXT:      mov qword ptr [rdi+8], rax
// ASM-NEXT:      rol rsi, 0x11
// ASM-NEXT:      mov qword ptr [rdi+0x10], rsi
// ASM-NEXT:      ror rdx, 9
// ASM-NEXT:      mov qword ptr [rdi+0x18], rdx
// ASM-NEXT:      mov rax, rdi
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      xor r9d, r9d
// ASM-NEXT:      ret
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture9vec10_xor:
// ASM-NEXT:      vmovdqu xmm9, xmmword ptr [rsp+8]
// ASM-NEXT:      vpxor xmm8, xmm0, xmm1
// ASM-NEXT:      vpxor xmm11, xmm2, xmm3
// ASM-NEXT:      vpxor xmm10, xmm4, xmm5
// ASM-NEXT:      vpxor xmm12, xmm6, xmm7
// ASM-NEXT:      vpxor xmm11, xmm8, xmm11
// ASM-NEXT:      vpxor xmm13, xmm10, xmm12
// ASM-NEXT:      vpxor xmm0, xmm11, xmm13
// ASM-NEXT:      vpaddd xmm1, xmm9, xmmword ptr [rsp+0x18]
// ASM-NEXT:      vpxor xmm0, xmm0, xmm1
// ASM-NEXT:      vpxor xmm1, xmm1, xmm1
// ASM-NEXT:      vpxor xmm2, xmm2, xmm2
// ASM-NEXT:      vpxor xmm3, xmm3, xmm3
// ASM-NEXT:      vpxor xmm4, xmm4, xmm4
// ASM-NEXT:      vpxor xmm5, xmm5, xmm5
// ASM-NEXT:      vpxor xmm6, xmm6, xmm6
// ASM-NEXT:      vpxor xmm7, xmm7, xmm7
// ASM-NEXT:      vpxor xmm8, xmm8, xmm8
// ASM-NEXT:      vpxor xmm9, xmm9, xmm9
// ASM-NEXT:      vpxor xmm10, xmm10, xmm10
// ASM-NEXT:      vpxor xmm11, xmm11, xmm11
// ASM-NEXT:      vpxor xmm12, xmm12, xmm12
// ASM-NEXT:      vpxor xmm13, xmm13, xmm13
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      ret
// FILECHECK-END ASM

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
// MCA-NEXT:      Instructions: 1000
// MCA-NEXT:      Total Cycles: 408
// MCA-NEXT:      Total uOps: 1100
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 2.70
// MCA-NEXT:      IPC: 2.45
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
