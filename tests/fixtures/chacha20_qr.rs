// ChaCha20 ARX quarter-round over four 32-bit state words.
pub fn chacha20_qr(mut a: u32, mut b: u32, mut c: u32, mut d: u32) -> u64 {
    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(16);
    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(12);
    a = a.wrapping_add(b);
    d ^= a;
    d = d.rotate_left(8);
    c = c.wrapping_add(d);
    b ^= c;
    b = b.rotate_left(7);
    (((a ^ c) as u64) << 32) | ((b ^ d) as u64)
}

#[cfg(ct_driver)]
fn main() {
    let cases = [
        (0x1111_1111, 0x0102_0304, 0x9b8d_6f43, 0x0123_4567),
        (0x6170_7865, 0x3320_646e, 0x7962_2d32, 0x6b20_6574),
        (0, 0, 0, 0),
        (u32::MAX, 1, u32::MAX >> 1, 0xdead_beef),
    ];
    for (a, b, c, d) in cases {
        println!("{a:#x} {b:#x} {c:#x} {d:#x} -> {:#x}", fixture::chacha20_qr(a, b, c, d));
    }
}

#[cfg(ct_timecop)]
#[path = "../support/timecop/annotations.rs"]
mod timecop;

#[cfg(ct_timecop)]
fn main() {
    use timecop::{observe, secret};
    let mut state = [0x0123_4567, u32::MAX, 2, 3];
    secret(&mut state);
    let [a, b, c, d] = state;
    observe(&mut fixture::chacha20_qr(a, b, c, d));
}

// CT-LABEL: {{.*}}chacha20_qr:
// CT-NOT: {{^[[:space:]]+(j[a-z]+|cmov[a-z]+|call|div|idiv)[[:space:]]}}
// CT: rol
// CT: ret

// FILECHECK-BEGIN MIR
// MIR-LABEL: fn chacha20_qr(_1: u32, _2: u32, _3: u32, _4: u32) -> u64 {
// MIR-NEXT:      debug a => _1;
// MIR-NEXT:      debug b => _2;
// MIR-NEXT:      debug c => _3;
// MIR-NEXT:      debug d => _4;
// MIR-NEXT:      let mut _0: u64;
// MIR-NEXT:      let mut _5: u32;
// MIR-NEXT:      let mut _6: u32;
// MIR-NEXT:      let mut _7: u32;
// MIR-NEXT:      let mut _8: u32;
// MIR-NEXT:      let mut _9: u32;
// MIR-NEXT:      let mut _10: u32;
// MIR-NEXT:      let mut _11: u32;
// MIR-NEXT:      let mut _12: u32;
// MIR-NEXT:      let mut _13: u32;
// MIR-NEXT:      let mut _14: u32;
// MIR-NEXT:      let mut _15: u32;
// MIR-NEXT:      let mut _16: u32;
// MIR-NEXT:      let mut _17: u32;
// MIR-NEXT:      let mut _18: u32;
// MIR-NEXT:      let mut _19: u32;
// MIR-NEXT:      let mut _20: u32;
// MIR-NEXT:      let mut _21: u64;
// MIR-NEXT:      let mut _22: u64;
// MIR-NEXT:      let mut _23: u32;
// MIR-NEXT:      let mut _24: u64;
// MIR-NEXT:      let mut _25: u32;
// MIR-NEXT:      scope 1 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 2 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 3 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 4 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 5 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 6 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 7 (inlined core::num::<impl u32>::wrapping_add) {
// MIR-NEXT:      }
// MIR-NEXT:      scope 8 (inlined core::num::<impl u32>::rotate_left) {
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb0: {
// MIR-NEXT:          StorageLive(_5);
// MIR-NEXT:          StorageLive(_6);
// MIR-NEXT:          _6 = copy _2;
// MIR-NEXT:          _5 = Add(copy _1, copy _6);
// MIR-NEXT:          StorageDead(_6);
// MIR-NEXT:          _1 = move _5;
// MIR-NEXT:          StorageDead(_5);
// MIR-NEXT:          StorageLive(_7);
// MIR-NEXT:          _7 = copy _1;
// MIR-NEXT:          _4 = BitXor(copy _4, move _7);
// MIR-NEXT:          StorageDead(_7);
// MIR-NEXT:          StorageLive(_8);
// MIR-NEXT:          _8 = std::intrinsics::rotate_left::<u32>(move _4, const 16_u32) -> [return: bb1, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb1: {
// MIR-NEXT:          _4 = move _8;
// MIR-NEXT:          StorageDead(_8);
// MIR-NEXT:          StorageLive(_9);
// MIR-NEXT:          StorageLive(_10);
// MIR-NEXT:          _10 = copy _4;
// MIR-NEXT:          _9 = Add(copy _3, copy _10);
// MIR-NEXT:          StorageDead(_10);
// MIR-NEXT:          _3 = move _9;
// MIR-NEXT:          StorageDead(_9);
// MIR-NEXT:          StorageLive(_11);
// MIR-NEXT:          _11 = copy _3;
// MIR-NEXT:          _2 = BitXor(copy _2, move _11);
// MIR-NEXT:          StorageDead(_11);
// MIR-NEXT:          StorageLive(_12);
// MIR-NEXT:          _12 = std::intrinsics::rotate_left::<u32>(move _2, const 12_u32) -> [return: bb2, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb2: {
// MIR-NEXT:          _2 = move _12;
// MIR-NEXT:          StorageDead(_12);
// MIR-NEXT:          StorageLive(_13);
// MIR-NEXT:          StorageLive(_14);
// MIR-NEXT:          _14 = copy _2;
// MIR-NEXT:          _13 = Add(copy _1, copy _14);
// MIR-NEXT:          StorageDead(_14);
// MIR-NEXT:          _1 = move _13;
// MIR-NEXT:          StorageDead(_13);
// MIR-NEXT:          StorageLive(_15);
// MIR-NEXT:          _15 = copy _1;
// MIR-NEXT:          _4 = BitXor(copy _4, move _15);
// MIR-NEXT:          StorageDead(_15);
// MIR-NEXT:          StorageLive(_16);
// MIR-NEXT:          _16 = std::intrinsics::rotate_left::<u32>(move _4, const 8_u32) -> [return: bb3, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb3: {
// MIR-NEXT:          _4 = move _16;
// MIR-NEXT:          StorageDead(_16);
// MIR-NEXT:          StorageLive(_17);
// MIR-NEXT:          StorageLive(_18);
// MIR-NEXT:          _18 = copy _4;
// MIR-NEXT:          _17 = Add(copy _3, copy _18);
// MIR-NEXT:          StorageDead(_18);
// MIR-NEXT:          _3 = move _17;
// MIR-NEXT:          StorageDead(_17);
// MIR-NEXT:          StorageLive(_19);
// MIR-NEXT:          _19 = copy _3;
// MIR-NEXT:          _2 = BitXor(copy _2, move _19);
// MIR-NEXT:          StorageDead(_19);
// MIR-NEXT:          StorageLive(_20);
// MIR-NEXT:          _20 = std::intrinsics::rotate_left::<u32>(move _2, const 7_u32) -> [return: bb4, unwind unreachable];
// MIR-NEXT:      }
// MIR-EMPTY:
// MIR-NEXT:      bb4: {
// MIR-NEXT:          _2 = move _20;
// MIR-NEXT:          StorageDead(_20);
// MIR-NEXT:          StorageLive(_21);
// MIR-NEXT:          StorageLive(_22);
// MIR-NEXT:          StorageLive(_23);
// MIR-NEXT:          _23 = BitXor(move _1, move _3);
// MIR-NEXT:          _22 = move _23 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_23);
// MIR-NEXT:          _21 = Shl(move _22, const 32_i32);
// MIR-NEXT:          StorageDead(_22);
// MIR-NEXT:          StorageLive(_24);
// MIR-NEXT:          StorageLive(_25);
// MIR-NEXT:          _25 = BitXor(move _2, move _4);
// MIR-NEXT:          _24 = move _25 as u64 (IntToInt);
// MIR-NEXT:          StorageDead(_25);
// MIR-NEXT:          _0 = BitOr(move _21, move _24);
// MIR-NEXT:          StorageDead(_24);
// MIR-NEXT:          StorageDead(_21);
// MIR-NEXT:          return;
// MIR-NEXT:      }
// MIR-NEXT:  }
// FILECHECK-END MIR

// FILECHECK-BEGIN ASM
// ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// ASM-NEXT:      add edi, esi
// ASM-NEXT:      xor ecx, edi
// ASM-NEXT:      rol ecx, 0x10
// ASM-NEXT:      add edx, ecx
// ASM-NEXT:      xor esi, edx
// ASM-NEXT:      rol esi, 0xc
// ASM-NEXT:      add edi, esi
// ASM-NEXT:      xor ecx, edi
// ASM-NEXT:      rol ecx, 8
// ASM-NEXT:      add edx, ecx
// ASM-NEXT:      xor esi, edx
// ASM-NEXT:      xor edi, edx
// ASM-NEXT:      rol esi, 7
// ASM-NEXT:      xor ecx, esi
// ASM-NEXT:      shl rdi, 0x20
// ASM-NEXT:      mov rax, rcx
// ASM-NEXT:      or rax, rdi
// ASM-NEXT:      xor ecx, ecx
// ASM-NEXT:      xor edx, edx
// ASM-NEXT:      xor esi, esi
// ASM-NEXT:      xor edi, edi
// ASM-NEXT:      ret
// FILECHECK-END ASM

// FILECHECK-BEGIN RUSTC-ASM (advisory: stock rustc/LLVM output, not checked)
// RUSTC-ASM-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 16
// RUSTC-ASM-NEXT:      add edx, ecx
// RUSTC-ASM-NEXT:      xor esi, edx
// RUSTC-ASM-NEXT:      rol esi, 12
// RUSTC-ASM-NEXT:      add edi, esi
// RUSTC-ASM-NEXT:      xor ecx, edi
// RUSTC-ASM-NEXT:      rol ecx, 8
// RUSTC-ASM-NEXT:      add edx, ecx
// RUSTC-ASM-NEXT:      xor esi, edx
// RUSTC-ASM-NEXT:      rol esi, 7
// RUSTC-ASM-NEXT:      xor edx, edi
// RUSTC-ASM-NEXT:      shl rdx, 32
// RUSTC-ASM-NEXT:      xor esi, ecx
// RUSTC-ASM-NEXT:      lea rax, [rsi + rdx]
// RUSTC-ASM-NEXT:      ret
// FILECHECK-END RUSTC-ASM

// FILECHECK-BEGIN MCA (advisory: llvm-mca -mcpu=skylake, not checked)
// MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// MCA-NEXT:      Iterations: 100
// MCA-NEXT:      Instructions: 1700
// MCA-NEXT:      Total Cycles: 1206
// MCA-NEXT:      Total uOps: 1700
// MCA-NEXT:      Dispatch Width: 6
// MCA-NEXT:      uOps Per Cycle: 1.41
// MCA-NEXT:      IPC: 1.41
// MCA-NEXT:      Block RThroughput: 3.0
// FILECHECK-END MCA

// FILECHECK-BEGIN RUSTC-MCA (advisory: stock rustc/LLVM llvm-mca -mcpu=skylake, not checked)
// RUSTC-MCA-LABEL: _RNvCs{{[0-9A-Za-z]+}}_7fixture11chacha20_qr:
// RUSTC-MCA-NEXT:      Iterations: 100
// RUSTC-MCA-NEXT:      Instructions: 1600
// RUSTC-MCA-NEXT:      Total Cycles: 1304
// RUSTC-MCA-NEXT:      Total uOps: 1600
// RUSTC-MCA-NEXT:      Dispatch Width: 6
// RUSTC-MCA-NEXT:      uOps Per Cycle: 1.23
// RUSTC-MCA-NEXT:      IPC: 1.23
// RUSTC-MCA-NEXT:      Block RThroughput: 2.7
// FILECHECK-END RUSTC-MCA
