use super::{Case, LENGTH, MAX, Measurement, X};
use std::arch::global_asm;

// bit zero seeds CF, the remaining bits encode a sign-extended middle limb
const fn middle(x: u64, cf: u64) -> u64 {
    (x << 1) | cf
}

macro_rules! chain {
    ($op:literal, $dst:literal, $src:literal) => {
        concat!("mov ", $dst, ", ", $src, "; ", $op, " ", $dst, ", r10; ")
    };
}

macro_rules! limb_code {
    ($code:ident, $dst:literal) => {
        concat!(" Mov_rm64_r64 ", stringify!($code))
    };
}

macro_rules! limbs {
    ($(($name:ident, $op:literal, $code:ident, $width:literal, $pass:expr, [$(($dst:literal,$src:literal)),+])),+ $(,)?) => {
        $(kernel!($name, "mov r9, rdi; mov r11, rsi; sar r11, 1; xor r10d, r10d",
            concat!("bt rsi, 0; ",$(chain!($op,$dst,$src),)+));)+
        pub(super) const CASES:&[Case]=[$({
            const CODE:&str=concat!("Bt_rm64_imm8",$(limb_code!($code,$dst),)+);
            const PASS:u64=$pass;
            const STOP:u64=!PASS;
            [
                case!(@code concat!("extended.",$op,$width,".propagate"),CODE,$name,(PASS,middle(PASS,0)),(PASS,middle(PASS,1)),"baseline"),
                case!(@code concat!("extended.",$op,$width,".stop"),CODE,$name,(PASS,middle(PASS,1)),(PASS,middle(STOP,1)),"baseline"),
                case!(@code concat!("extended.",$op,$width,".early"),CODE,$name,(PASS,middle(PASS,1)),(STOP,middle(PASS,1)),"baseline"),
                case!(@code concat!("extended.",$op,$width,".data"),CODE,$name,(0,0),(MAX,MAX-1),"baseline"),
                case!(@code concat!("extended.",$op,$width,".mixed"),CODE,$name,(X,middle(X,0)),(X,middle(X,1)),"baseline"),
            ]
        },)+].as_flattened();
    };
}

#[rustfmt::skip]
limbs!(
    (ct_adc2,"adc",Adc_rm64_r64,2,MAX,[("rax","r9"),("rdi","r11")]),
    (ct_adc4,"adc",Adc_rm64_r64,4,MAX,[("rax","r9"),("rcx","r9"),("rdx","r11"),("rdi","r9")]),
    (ct_adc8,"adc",Adc_rm64_r64,8,MAX,[("rax","r9"),("rcx","r9"),("rdx","r9"),("rdi","r9"),("rax","r11"),("rcx","r9"),("rdx","r9"),("rdi","r9")]),
    (ct_sbb2,"sbb",Sbb_rm64_r64,2,0,[("rax","r9"),("rdi","r11")]),
    (ct_sbb4,"sbb",Sbb_rm64_r64,4,0,[("rax","r9"),("rcx","r9"),("rdx","r11"),("rdi","r9")]),
    (ct_sbb8,"sbb",Sbb_rm64_r64,8,0,[("rax","r9"),("rcx","r9"),("rdx","r9"),("rdi","r9"),("rax","r11"),("rcx","r9"),("rdx","r9"),("rdi","r9")]),
);

#[test]
fn propagation_matches_rust() {
    if !super::has_rdtscp() {
        return;
    }
    for c in CASES {
        let n = c.code.split_whitespace().count() / 2;
        for (x, y) in [c.a, c.b, (1, MAX), (MAX, 3)] {
            let mut cf = y & 1 != 0;
            let mut top = 0;
            for i in 0..n {
                let a = if i == n / 2 {
                    ((y as i64) >> 1) as u64
                } else {
                    x
                };
                (top, cf) = if c.name.contains("adc") {
                    a.overflowing_add(cf as u64)
                } else {
                    a.overflowing_sub(cf as u64)
                };
            }
            assert_eq!(unsafe { (c.kernel)(x, y).destination }, top, "{}", c.name);
        }
    }
}
