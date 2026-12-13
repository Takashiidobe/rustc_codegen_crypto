use super::{Case, LENGTH, MAX, Measurement, X, Y};
use std::arch::global_asm;

const CROSS: u64 = X.wrapping_mul(Y).wrapping_neg();
const W: u64 = u32::MAX as u64;
const SIGN: u64 = 1 << 31;

// keep the product fixed while selecting which low-word additions overflow
kernel!(
    ct_carry_base,
    "mov r9, 0xd3912b6fa7035d89; mov r10, 0x93c568dfe1207ab3",
    "mov rax, r9; mul r10; add rax, rdi; adc rdx, 0; add rax, rsi; adc rdx, 0",
    LENGTH,
    "lea rdi, [rax + 2*rdx]"
);
kernel!(
    ct_carry_adx,
    "mov rdx, 0xd3912b6fa7035d89; mov r10, 0x93c568dfe1207ab3",
    "mulx rcx, rax, r10; xor r11d, r11d; adcx rax, rdi; adox rax, rsi; adcx rcx, r11; adox rcx, r11",
    LENGTH,
    "lea rdi, [rax + 2*rcx]"
);

macro_rules! carries {
    ($label:literal, $kernel:ident, $feature:literal, $($code:ident)+) => {[
        case!(concat!("lower.carry.",$label,".first"), $($code)+, $kernel, (CROSS-1,0), (CROSS,0), $feature),
        case!(concat!("lower.carry.",$label,".second"), $($code)+, $kernel, (0,CROSS-1), (0,CROSS), $feature),
        case!(concat!("lower.carry.",$label,".swap"), $($code)+, $kernel, (CROSS,0), (0,CROSS), $feature),
        case!(concat!("lower.carry.",$label,".twice"), $($code)+, $kernel, (0,0), (MAX,MAX), $feature),
        case!(concat!("lower.carry.",$label,".merge"), $($code)+, $kernel, (MAX,CROSS), (MAX,CROSS+1), $feature),
    ]};
}

#[rustfmt::skip]
pub(super) const CARRY: &[Case] = [
    carries!("base", ct_carry_base, "baseline", Mov_rm64_r64 Mul_rm64 Add_rm64_r64 Adc_rm64_imm8 Add_rm64_r64 Adc_rm64_imm8),
    carries!("adx", ct_carry_adx, "bmi2-adx", VEX_Mulx_r64_r64_rm64 Xor_rm32_r32 Adcx_r64_rm64 Adox_r64_rm64 Adcx_r64_rm64 Adox_r64_rm64),
].as_flattened();

kernel!(
    ct_mul32_low,
    "mov eax, edi",
    "mul esi",
    LENGTH,
    "mov edi, eax"
);
kernel!(
    ct_mul32_high,
    "mov eax, edi",
    "mul esi; mov eax, edx",
    LENGTH,
    "mov edi, edx"
);
kernel!(
    ct_mul32_fixed,
    "",
    "mov eax, edi; mul esi",
    LENGTH,
    "mov edi, edx"
);
kernel!(ct_imul32, "", "imul edi, esi");
kernel!(
    ct_mulx32_low,
    "mov edx, edi",
    "mulx r9d, edx, esi",
    LENGTH,
    "mov edi, edx"
);
kernel!(
    ct_mulx32_high,
    "mov edx, edi",
    "mulx edx, r9d, esi",
    LENGTH,
    "mov edi, edx"
);

macro_rules! mul32 {
    ($label:literal, $kernel:ident, $feature:literal, $($code:ident)+) => {[
        case!(concat!("lower.mul32.",$label,".zero"), $($code)+, $kernel, (0,W), (X & W,W), $feature),
        case!(concat!("lower.mul32.",$label,".bits"), $($code)+, $kernel, (SIGN,W), (W,W), $feature),
        case!(concat!("lower.mul32.",$label,".rhs"), $($code)+, $kernel, (X & W,1), (X & W,W), $feature),
        case!(concat!("lower.mul32.",$label,".mixed"), $($code)+, $kernel, (X & W,Y & W), (W,W), $feature),
    ]};
}

#[rustfmt::skip]
pub(super) const MUL32: &[Case] = [
    mul32!("mul.low", ct_mul32_low, "baseline", Mul_rm32),
    mul32!("mul.high", ct_mul32_high, "baseline", Mul_rm32 Mov_rm32_r32),
    mul32!("mul.fixed", ct_mul32_fixed, "baseline", Mov_rm32_r32 Mul_rm32),
    mul32!("imul", ct_imul32, "baseline", Imul_r32_rm32),
    mul32!("mulx.low", ct_mulx32_low, "bmi2", VEX_Mulx_r32_r32_rm32),
    mul32!("mulx.high", ct_mulx32_high, "bmi2", VEX_Mulx_r32_r32_rm32),
].as_flattened();

macro_rules! andn {
    ($name:ident,$label:literal,$code:ident,$mask:expr,$fixed:expr) => {{
        [
            case!(
                concat!("lower.andn.", $label, ".zero"),
                $code,
                $name,
                (0, $fixed),
                (X & $mask, $fixed),
                "bmi1"
            ),
            case!(
                concat!("lower.andn.", $label, ".bits"),
                $code,
                $name,
                (1, $fixed),
                ($mask, $fixed),
                "bmi1"
            ),
            case!(
                concat!("lower.andn.", $label, ".mask"),
                $code,
                $name,
                (X & $mask, 0),
                (X & $mask, $mask),
                "bmi1"
            ),
        ]
    }};
}

macro_rules! rorx {
    ($name:ident,$width:literal,$reg:literal,$code:ident,$count:literal) => {{
        const MASK: u64 = MAX >> (64 - $width);
        [
            case!(
                concat!("lower.rorx.", $width, ".", $count, ".zero"),
                $code,
                $name,
                (0, 0),
                (X & MASK, 0),
                "bmi2"
            ),
            case!(
                concat!("lower.rorx.", $width, ".", $count, ".bits"),
                $code,
                $name,
                (1, 0),
                (MASK, 0),
                "bmi2"
            ),
            case!(
                concat!("lower.rorx.", $width, ".", $count, ".mixed"),
                $code,
                $name,
                (X & MASK, 0),
                (Y & MASK, 0),
                "bmi2"
            ),
        ]
    }};
}

macro_rules! bit_kernels {
    (andn: $(($a:ident,$label:literal,$ac:ident,$mask:expr,$fixed:expr,$body:literal)),+;
     rorx: $(($r:ident,$width:literal,$reg:literal,$rc:ident,$count:literal)),+ $(,)?) => {
        $(kernel!($a,"",$body);)+
        $(kernel!($r,"",concat!("rorx ",$reg,", ",$reg,", ",$count));)+
        pub(super) const BITS: &[Case] = [
            $(andn!($a,$label,$ac,$mask,$fixed),)+
            $(rorx!($r,$width,$reg,$rc,$count),)+
        ].as_flattened();
    };
}

#[rustfmt::skip]
bit_kernels!(
    andn:
    (ct_andn32_l,"32.left",VEX_Andn_r32_r32_rm32,W,W,"andn edi, edi, esi"),
    (ct_andn32_r,"32.right",VEX_Andn_r32_r32_rm32,W,0,"andn edi, esi, edi"),
    (ct_andn64_l,"64.left",VEX_Andn_r64_r64_rm64,MAX,MAX,"andn rdi, rdi, rsi"),
    (ct_andn64_r,"64.right",VEX_Andn_r64_r64_rm64,MAX,0,"andn rdi, rsi, rdi");
    rorx:
    (ct_rorx32_0,32,"edi",VEX_Rorx_r32_rm32_imm8,0),
    (ct_rorx32_1,32,"edi",VEX_Rorx_r32_rm32_imm8,1),
    (ct_rorx32_13,32,"edi",VEX_Rorx_r32_rm32_imm8,13),
    (ct_rorx32_31,32,"edi",VEX_Rorx_r32_rm32_imm8,31),
    (ct_rorx64_0,64,"rdi",VEX_Rorx_r64_rm64_imm8,0),
    (ct_rorx64_1,64,"rdi",VEX_Rorx_r64_rm64_imm8,1),
    (ct_rorx64_13,64,"rdi",VEX_Rorx_r64_rm64_imm8,13),
    (ct_rorx64_63,64,"rdi",VEX_Rorx_r64_rm64_imm8,63),
);

#[test]
fn both_carry_paths_match_widening_arithmetic() {
    if !super::has_rdtscp() {
        return;
    }
    for case in CARRY.iter().filter(|c| c.supported()) {
        for (carry, add) in [case.a, case.b, (X, Y)] {
            let product = X as u128 * Y as u128;
            let result = product + carry as u128 + add as u128;
            let expected = (result as u64).wrapping_add(2u64.wrapping_mul((result >> 64) as u64));
            let actual = unsafe { (case.kernel)(carry, add).destination };
            assert_eq!(actual, expected, "{}", case.name);
        }
    }
}

#[test]
fn multiply32_matches_rust() {
    if !super::has_rdtscp() {
        return;
    }
    for case in MUL32.iter().filter(|c| c.supported()) {
        for (x, y) in [case.a, case.b, (W, SIGN), (SIGN, 2)] {
            let expected = match case.symbol {
                "ct_mul32_fixed" => x * y >> 32,
                "ct_mul32_high" | "ct_mulx32_high" => (0..LENGTH).fold(x, |a, _| a * y >> 32),
                "ct_mul32_low" | "ct_mulx32_low" | "ct_imul32" => {
                    (x as u32).wrapping_mul((y as u32).wrapping_pow(LENGTH as u32)) as u64
                }
                _ => unreachable!(),
            };
            assert_eq!(
                unsafe { (case.kernel)(x, y).destination },
                expected,
                "{}",
                case.name
            );
        }
    }
}

#[test]
fn bmi_chains_match_rust() {
    if !super::has_rdtscp() {
        return;
    }
    for case in BITS.iter().filter(|c| c.supported()) {
        let mut parts = case.name.split('.').skip(1);
        let op = parts.next().unwrap();
        let width = parts.next().unwrap();
        let mode = parts.next().unwrap();
        let mask = if width == "32" { W } else { MAX };
        for (x, y) in [case.a, case.b, (X & mask, Y & mask)] {
            let expected = (0..LENGTH).fold(x, |a, _| match (op, mode, width) {
                ("andn", "left", _) => !a & y,
                ("andn", "right", _) => !y & a,
                ("rorx", n, "32") => (a as u32).rotate_right(n.parse().unwrap()) as u64,
                ("rorx", n, "64") => a.rotate_right(n.parse().unwrap()),
                _ => unreachable!(),
            });
            assert_eq!(
                unsafe { (case.kernel)(x, y).destination },
                expected,
                "{}",
                case.name
            );
        }
    }
}
