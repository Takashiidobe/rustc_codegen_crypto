use super::{Case, LENGTH, MAX, Measurement, X};
use std::arch::global_asm;

macro_rules! stage_code {
    ($next:ident, $bit:literal) => {
        concat!(
            " Mov_rm64_r64 ",
            stringify!($next),
            " Bt_rm64_imm8 Cmovb_r64_rm64"
        )
    };
}

macro_rules! barrel {
    ($name:ident, $op:literal, $reg:literal, $width:literal, $first:ident, $next:ident, $($bit:literal => $step:literal),+) => {
        mod $name {
            use super::*;
            kernel!($name, "mov r9, rdi", concat!(
                "mov rdi, r9; mov r11, rdi; ", $op, " ", $reg, ", 1; bt rsi, 0; cmovb rdi, r11; ",
                $("mov r11, rdi; ", $op, " ", $reg, ", ", $step, "; bt rsi, ", $bit, "; cmovb rdi, r11; ",)+
            ));
            const CODE: &str = concat!(
                "Mov_rm64_r64 Mov_rm64_r64 ", stringify!($first), " Bt_rm64_imm8 Cmovb_r64_rm64",
                $(stage_code!($next,$bit),)+
            );
            const W: u64 = $width;
            const DATA: u64 = X & (MAX >> (64-W));
            pub(super) const INPUTS: [Case;5] = [
                case!(@code concat!("lower.barrel.",$op,$width,".zero"), CODE, $name, (0,0), (0,1), "baseline"),
                case!(@code concat!("lower.barrel.",$op,$width,".all"), CODE, $name, (DATA,0), (DATA,MAX), "baseline"),
                case!(@code concat!("lower.barrel.",$op,$width,".masked"), CODE, $name, (DATA,0), (DATA,W), "baseline"),
                case!(@code concat!("lower.barrel.",$op,$width,".pattern"), CODE, $name, (DATA,0x15), (DATA,0x2a), "baseline"),
                case!(@code concat!("lower.barrel.",$op,$width,".data"), CODE, $name, (0,W-1), (DATA,W-1), "baseline"),
            ];
        }
    };
}

macro_rules! widths {
    (8, $($args:tt)*) => {barrel!($($args)*, 1=>2, 2=>4);};
    (16, $($args:tt)*) => {barrel!($($args)*, 1=>2, 2=>4, 3=>8);};
    (32, $($args:tt)*) => {barrel!($($args)*, 1=>2, 2=>4, 3=>8, 4=>16);};
    (64, $($args:tt)*) => {barrel!($($args)*, 1=>2, 2=>4, 3=>8, 4=>16, 5=>32);};
}

macro_rules! kernels {
    ($(($w:tt, $name:ident, $op:literal, $reg:literal, $first:ident, $next:ident)),+ $(,)?) => {
        $(widths!($w, $name, $op, $reg, $w, $first, $next);)+
        pub(super) const CASES: &[Case] = [$($name::INPUTS,)+].as_flattened();
    };
}

#[rustfmt::skip]
kernels!(
    (32, ct_barrel_shl32, "shl", "r11d", Shl_rm32_1, Shl_rm32_imm8),
    (64, ct_barrel_shl64, "shl", "r11", Shl_rm64_1, Shl_rm64_imm8),
    (32, ct_barrel_shr32, "shr", "r11d", Shr_rm32_1, Shr_rm32_imm8),
    (64, ct_barrel_shr64, "shr", "r11", Shr_rm64_1, Shr_rm64_imm8),
    (32, ct_barrel_sar32, "sar", "r11d", Sar_rm32_1, Sar_rm32_imm8),
    (64, ct_barrel_sar64, "sar", "r11", Sar_rm64_1, Sar_rm64_imm8),
    (8, ct_barrel_rol8, "rol", "r11b", Rol_rm8_1, Rol_rm8_imm8),
    (16, ct_barrel_rol16, "rol", "r11w", Rol_rm16_1, Rol_rm16_imm8),
    (32, ct_barrel_rol32, "rol", "r11d", Rol_rm32_1, Rol_rm32_imm8),
    (64, ct_barrel_rol64, "rol", "r11", Rol_rm64_1, Rol_rm64_imm8),
    (8, ct_barrel_ror8, "ror", "r11b", Ror_rm8_1, Ror_rm8_imm8),
    (16, ct_barrel_ror16, "ror", "r11w", Ror_rm16_1, Ror_rm16_imm8),
    (32, ct_barrel_ror32, "ror", "r11d", Ror_rm32_1, Ror_rm32_imm8),
    (64, ct_barrel_ror64, "ror", "r11", Ror_rm64_1, Ror_rm64_imm8),
);

#[test]
fn all_effective_counts_match_rust() {
    if !super::has_rdtscp() {
        return;
    }
    for case in CASES.chunks_exact(5).map(|c| c[0]) {
        let op = case.name.split('.').nth(2).unwrap();
        let bits = op[3..].parse::<u32>().unwrap();
        let mask = MAX >> (64 - bits);
        for x in [0, 1, X & mask, mask, 1 << (bits - 1)] {
            for n in (0..2 * bits).chain([u32::MAX]) {
                let k = n % bits;
                let other = k.wrapping_neg() % bits;
                let expected = match &op[..3] {
                    "shl" => x << k,
                    "shr" => x >> k,
                    "sar" => (((x << (64 - bits)) as i64) >> (64 - bits + k)) as u64,
                    "rol" => (x << k) | (x >> other),
                    "ror" => (x >> k) | (x << other),
                    _ => unreachable!(),
                };
                let actual = unsafe { (case.kernel)(x, n.into()).destination };
                assert_eq!(actual & mask, expected & mask, "{op} {x:x} {n}");
            }
        }
    }
}
