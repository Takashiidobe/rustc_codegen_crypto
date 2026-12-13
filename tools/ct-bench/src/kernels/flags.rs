use super::{Case, LENGTH, Measurement, X};
use std::arch::global_asm;

macro_rules! conditions {
    ($(($cc:literal, $a:literal, $b:literal, $set:ident, $short:ident, $long:ident,
        $set_code:ident, $short_code:ident, $long_code:ident)),+ $(,)?) => {
        $(
            kernel!($set, "cmp rsi, 1", concat!("set", $cc, " dil"));
            kernel!($short, "mov r9, rdi; not r9; cmp rsi, 1", concat!("cmov", $cc, " edi, r9d"));
            kernel!($long, "mov r9, rdi; not r9; cmp rsi, 1", concat!("cmov", $cc, " rdi, r9"));
        )+
        pub(super) const CONDITIONS: &[Case] = &[
            $(
                case!(concat!("flags.set", $cc), $set_code, $set, (X,$a), (X,$b), "baseline"),
                case!(concat!("flags.cmov", $cc, "32"), $short_code, $short, (X,$a), (X,$b), "baseline"),
                case!(concat!("flags.cmov", $cc, "64"), $long_code, $long, (X,$a), (X,$b), "baseline"),
            )+
        ];
    };
}

#[rustfmt::skip]
conditions!(
    ("e",  2, 1, ct_sete,  ct_cmove32,  ct_cmove64,  Sete_rm8,  Cmove_r32_rm32,  Cmove_r64_rm64),
    ("ne", 1, 2, ct_setne, ct_cmovne32, ct_cmovne64, Setne_rm8, Cmovne_r32_rm32, Cmovne_r64_rm64),
    ("a",  0, 2, ct_seta,  ct_cmova32,  ct_cmova64,  Seta_rm8,  Cmova_r32_rm32,  Cmova_r64_rm64),
    ("ae", 0, 2, ct_setae, ct_cmovae32, ct_cmovae64, Setae_rm8, Cmovae_r32_rm32, Cmovae_r64_rm64),
    ("b",  2, 0, ct_setb,  ct_cmovb32,  ct_cmovb64,  Setb_rm8,  Cmovb_r32_rm32,  Cmovb_r64_rm64),
    ("be", 2, 0, ct_setbe, ct_cmovbe32, ct_cmovbe64, Setbe_rm8, Cmovbe_r32_rm32, Cmovbe_r64_rm64),
    ("g",  0, 2, ct_setg,  ct_cmovg32,  ct_cmovg64,  Setg_rm8,  Cmovg_r32_rm32,  Cmovg_r64_rm64),
    ("ge", 0, 2, ct_setge, ct_cmovge32, ct_cmovge64, Setge_rm8, Cmovge_r32_rm32, Cmovge_r64_rm64),
    ("l",  2, 0, ct_setl,  ct_cmovl32,  ct_cmovl64,  Setl_rm8,  Cmovl_r32_rm32,  Cmovl_r64_rm64),
    ("le", 2, 0, ct_setle, ct_cmovle32, ct_cmovle64, Setle_rm8, Cmovle_r32_rm32, Cmovle_r64_rm64),
);

macro_rules! carry {
    ($kernel:ident, $setup:literal, $op:literal) => {
        kernel!(
            $kernel,
            concat!("mov r9, rdi; ", $setup),
            concat!("mov rdi, r9; ", $op)
        );
    };
}

// complementary addends and equal subtraction operands propagate the incoming flag
carry!(
    ct_adc32,
    "mov r10, rdi; not r10; bt rsi, 0",
    "adc edi, r10d"
);
carry!(ct_adc64, "mov r10, rdi; not r10; bt rsi, 0", "adc rdi, r10");
carry!(ct_sbb32, "mov r10, rdi; bt rsi, 0", "sbb edi, r10d");
carry!(ct_sbb64, "mov r10, rdi; bt rsi, 0", "sbb rdi, r10");
carry!(
    ct_adcx64,
    "mov r10, rdi; not r10; bt rsi, 0",
    "adcx rdi, r10"
);
carry!(
    ct_adox64,
    "mov r10, rdi; not r10; mov rax, 0x7fffffffffffffff; add rax, rsi",
    "adox rdi, r10"
);
carry!(ct_sbb_self, "bt rsi, 0", "sbb rdi, rdi");
carry!(ct_adc32_imm, "bt rsi, 0", "adc edi, 0");
carry!(ct_adc64_imm, "bt rsi, 0", "adc rdi, 0");
carry!(ct_sbb32_imm, "bt rsi, 0", "sbb edi, 0");
carry!(ct_sbb64_imm, "bt rsi, 0", "sbb rdi, 0");

#[rustfmt::skip]
pub(super) const CARRY: &[Case] = &[
    case!("flags.adc32.carry", Adc_rm32_r32, ct_adc32, (X,0), (X,1), "baseline"),
    case!("flags.adc64.carry", Adc_rm64_r64, ct_adc64, (X,0), (X,1), "baseline"),
    case!("flags.sbb32.carry", Sbb_rm32_r32, ct_sbb32, (X,0), (X,1), "baseline"),
    case!("flags.sbb64.carry", Sbb_rm64_r64, ct_sbb64, (X,0), (X,1), "baseline"),
    case!("flags.adcx64.carry", Adcx_r64_rm64, ct_adcx64, (X,0), (X,1), "adx"),
    case!("flags.adox64.carry", Adox_r64_rm64, ct_adox64, (X,0), (X,1), "adx"),
    case!("flags.sbb64.self", Sbb_rm64_r64, ct_sbb_self, (X,0), (X,1), "baseline"),
    case!("flags.adc32.imm", Adc_rm32_imm8, ct_adc32_imm, (u32::MAX as u64,0), (u32::MAX as u64,1), "baseline"),
    case!("flags.adc64.imm", Adc_rm64_imm8, ct_adc64_imm, (u64::MAX,0), (u64::MAX,1), "baseline"),
    case!("flags.sbb32.imm", Sbb_rm32_imm8, ct_sbb32_imm, (0,0), (0,1), "baseline"),
    case!("flags.sbb64.imm", Sbb_rm64_imm8, ct_sbb64_imm, (0,0), (0,1), "baseline"),
    case!("flags.adc32.data", Adc_rm32_r32, ct_adc32, (0,0), (X,0), "baseline"),
    case!("flags.adc64.data", Adc_rm64_r64, ct_adc64, (0,0), (X,0), "baseline"),
    case!("flags.sbb32.data", Sbb_rm32_r32, ct_sbb32, (0,0), (X,0), "baseline"),
    case!("flags.sbb64.data", Sbb_rm64_r64, ct_sbb64, (0,0), (X,0), "baseline"),
    case!("flags.adcx64.data", Adcx_r64_rm64, ct_adcx64, (0,0), (X,0), "adx"),
    case!("flags.adox64.data", Adox_r64_rm64, ct_adox64, (0,0), (X,0), "adx"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_classes_produce_expected_destinations() {
        if !std::fs::read_to_string("/proc/cpuinfo")
            .unwrap()
            .split_whitespace()
            .any(|f| f == "rdtscp")
        {
            return;
        }
        for case in CONDITIONS
            .iter()
            .chain(CARRY)
            .filter(|case| case.supported())
        {
            let read = |(x, y)| unsafe { (case.kernel)(x, y).destination };
            let mask = if case.code.contains("32") {
                u32::MAX as u64
            } else {
                u64::MAX
            };
            let expected = if case.code.starts_with("Set") {
                (X & !255, (X & !255) | 1)
            } else if case.code.starts_with("Cmov") {
                (X & mask, !X & mask)
            } else {
                let out = |flag| {
                    if case.code.starts_with("Sbb") == (flag == 1) {
                        mask
                    } else {
                        0
                    }
                };
                (out(case.a.1), out(case.b.1))
            };
            assert_eq!((read(case.a), read(case.b)), expected, "{}", case.name);
        }
    }
}
