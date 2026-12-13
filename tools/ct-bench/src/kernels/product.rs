use super::{Case, LENGTH, MAX, Measurement, X, Y};
use std::arch::global_asm;

const TOP: u64 = 1 << 63;

kernel!(
    ct_mul_low,
    "mov rax, rdi",
    "mul rsi",
    LENGTH,
    "mov rdi, rax"
);
kernel!(
    ct_mul_high,
    "mov rax, rdi",
    "mul rsi; mov rax, rdx",
    LENGTH,
    "mov rdi, rdx"
);
kernel!(
    ct_mul_fixed,
    "",
    "mov rax, rdi; mul rsi",
    LENGTH,
    "mov rdi, rdx"
);

macro_rules! accumulate {
    ($name:ident, $setup:expr, $body:literal) => {
        kernel!($name, $setup, $body, LENGTH, "lea rdi, [rdi + 2*rcx]");
    };
}

accumulate!(
    ct_product_adc,
    "mov rdx, rdi; xor edi, edi; xor ecx, ecx",
    "mulx r10, r9, rsi; adc rdi, r9; adc rcx, r10"
);
accumulate!(
    ct_product_adx,
    "mov rdx, rdi; xor edi, edi; xor ecx, ecx",
    "mulx r10, r9, rsi; adcx rdi, r9; adox rcx, r10"
);

// complementary addends propagate each incoming carry unchanged
macro_rules! propagate {
    ($name:ident, $body:literal) => {
        accumulate!(
            $name,
            concat!(
                "add rdi, rsi; mov rdx, 0xd3912b6fa7035d89; mov rsi, 0x93c568dfe1207ab3; ",
                "mulx r11, rax, rsi; not rax; not r11"
            ),
            $body
        );
    };
}

propagate!(
    ct_product_adc_flags,
    "mov rdi, rax; mov rcx, r11; mulx r10, r9, rsi; adc rdi, r9; adc rcx, r10"
);
propagate!(
    ct_product_adx_flags,
    "mov rdi, rax; mov rcx, r11; mulx r10, r9, rsi; adcx rdi, r9; adox rcx, r10"
);

macro_rules! data {
    ($label:literal, $kernel:ident, $feature:literal, $($code:ident)+) => {
        [
            case!(concat!("product.",$label,".zero"), $($code)+, $kernel, (0,MAX), (X,MAX), $feature),
            case!(concat!("product.",$label,".bits"), $($code)+, $kernel, (TOP,MAX), (MAX,MAX), $feature),
            case!(concat!("product.",$label,".rhs"), $($code)+, $kernel, (X,1), (X,MAX), $feature),
            case!(concat!("product.",$label,".mixed"), $($code)+, $kernel, (X,Y), (MAX,MAX), $feature),
        ]
    };
}

macro_rules! flags {
    ($label:literal, $kernel:ident, $feature:literal, $lo:ident, $hi:ident) => {
        [
            case!(concat!("product.",$label,".cf"), Mov_rm64_r64 Mov_rm64_r64 VEX_Mulx_r64_r64_rm64 $lo $hi, $kernel, (0,0), (MAX,1), $feature),
            case!(concat!("product.",$label,".of"), Mov_rm64_r64 Mov_rm64_r64 VEX_Mulx_r64_r64_rm64 $lo $hi, $kernel, (0,0), (TOP-1,1), $feature),
            case!(concat!("product.",$label,".both"), Mov_rm64_r64 Mov_rm64_r64 VEX_Mulx_r64_r64_rm64 $lo $hi, $kernel, (0,0), (TOP,TOP), $feature),
            case!(concat!("product.",$label,".opposite"), Mov_rm64_r64 Mov_rm64_r64 VEX_Mulx_r64_r64_rm64 $lo $hi, $kernel, (MAX,1), (TOP-1,1), $feature),
        ]
    };
}

#[rustfmt::skip]
pub(super) const CASES: &[Case] = [
    data!("mul.low", ct_mul_low, "baseline", Mul_rm64),
    data!("mul.high", ct_mul_high, "baseline", Mul_rm64 Mov_rm64_r64),
    data!("mul.fixed", ct_mul_fixed, "baseline", Mov_rm64_r64 Mul_rm64),
    data!("adc", ct_product_adc, "bmi2", VEX_Mulx_r64_r64_rm64 Adc_rm64_r64 Adc_rm64_r64),
    data!("adx", ct_product_adx, "bmi2-adx", VEX_Mulx_r64_r64_rm64 Adcx_r64_rm64 Adox_r64_rm64),
    flags!("adc", ct_product_adc_flags, "bmi2", Adc_rm64_r64, Adc_rm64_r64),
    flags!("adx", ct_product_adx_flags, "bmi2-adx", Adcx_r64_rm64, Adox_r64_rm64),
].as_flattened();

#[test]
fn products_and_carries_match_rust() {
    if !super::has_rdtscp() {
        return;
    }
    for case in CASES.iter().filter(|c| c.supported()) {
        for (x, y) in [case.a, case.b, (X, Y)] {
            let actual = unsafe { (case.kernel)(x, y).destination };
            let expected = match case.symbol {
                "ct_mul_low" => x.wrapping_mul(y.wrapping_pow(LENGTH as u32)),
                "ct_mul_high" => (0..LENGTH).fold(x, |a, _| ((a as u128 * y as u128) >> 64) as u64),
                "ct_mul_fixed" => ((x as u128 * y as u128) >> 64) as u64,
                name => {
                    let fixed = name.ends_with("_flags");
                    let dual = name.contains("adx");
                    let product = if fixed {
                        X as u128 * Y as u128
                    } else {
                        x as u128 * y as u128
                    };
                    let (l, h) = (product as u64, (product >> 64) as u64);
                    let (mut lo, mut hi) = (0, 0);
                    let mut cf = fixed && x.overflowing_add(y).1;
                    let mut of = fixed && (x as i64).overflowing_add(y as i64).1;
                    for _ in 0..LENGTH {
                        if fixed {
                            (lo, hi) = (!l, !h);
                        }
                        let a = lo as u128 + l as u128 + cf as u128;
                        cf = a >> 64 != 0;
                        let b = hi as u128 + h as u128 + (if dual { of } else { cf }) as u128;
                        if dual {
                            of = b >> 64 != 0;
                        } else {
                            cf = b >> 64 != 0;
                        }
                        (lo, hi) = (a as u64, b as u64);
                    }
                    lo.wrapping_add(hi.wrapping_mul(2))
                }
            };
            assert_eq!(actual, expected, "{} {x:x} {y:x}", case.name);
        }
    }
}
