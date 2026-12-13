use std::arch::global_asm;

pub const LENGTH: usize = if cfg!(feature = "short-chain") {
    32
} else {
    256
};
#[repr(C)]
pub struct Measurement {
    pub ticks: u64,
    pub destination: u64,
}

pub type Kernel = unsafe extern "C" fn(u64, u64) -> Measurement;

macro_rules! kernel {
    ($name:ident, $setup:expr, $body:expr) => {
        kernel!($name, $setup, $body, LENGTH);
    };
    ($name:ident, $setup:expr, $body:expr, $length:expr $(, $finish:expr)?) => {
        global_asm!(
            ".text", ".p2align 6",
            concat!(".globl ", stringify!($name)),
            concat!(".hidden ", stringify!($name)),
            concat!(".type ", stringify!($name), ",@function"),
            concat!(stringify!($name), ":"),
            "endbr64",
            "rdtscp", "lfence",
            "shl rdx, 32", "or rax, rdx", "mov r8, rax",
            $setup,
            ".rept {length}", $body, ".endr",
            $($finish,)?
            "2:",
            "rdtscp", "lfence",
            "shl rdx, 32", "or rax, rdx", "sub rax, r8", "mov rdx, rdi", "ret",
            concat!(".size ", stringify!($name), ", .-", stringify!($name)),
            length = const $length,
        );
        unsafe extern "C" {
            fn $name(lhs: u64, rhs: u64) -> Measurement;
        }
    };
}

kernel!(ct_positive, "test rsi, rsi; jz 2f", "imul rdi, rdi");
kernel!(ct_imul, "", "imul rdi, rsi");
kernel!(ct_mulx_low, "mov rdx, rdi", "mulx r9, rdx, rsi");
kernel!(ct_mulx_high, "mov rdx, rdi", "mulx rdx, r9, rsi");
kernel!(ct_shl32, "mov rcx, rsi", "shl edi, cl");
kernel!(ct_shr32, "mov rcx, rsi", "shr edi, cl");
kernel!(ct_sar32, "mov rcx, rsi", "sar edi, cl");
kernel!(ct_rol8, "mov rcx, rsi", "rol dil, cl");
kernel!(ct_rol16, "mov rcx, rsi", "rol di, cl");
kernel!(ct_rol32, "mov rcx, rsi", "rol edi, cl");
kernel!(ct_ror8, "mov rcx, rsi", "ror dil, cl");
kernel!(ct_ror16, "mov rcx, rsi", "ror di, cl");
kernel!(ct_ror32, "mov rcx, rsi", "ror edi, cl");
kernel!(ct_fixed, "mov rcx, rsi", "shl rdi, 1");
kernel!(ct_shl, "mov rcx, rsi", "shl rdi, cl");
kernel!(ct_shr, "mov rcx, rsi", "shr rdi, cl");
kernel!(ct_sar, "mov rcx, rsi", "sar rdi, cl");
kernel!(ct_rol, "mov rcx, rsi", "rol rdi, cl");
kernel!(ct_ror, "mov rcx, rsi", "ror rdi, cl");
kernel!(
    ct_cmovne,
    "mov r9, rdi; not r9; test rsi, rsi",
    "cmovne rdi, r9"
);
kernel!(ct_adcx, "mov rax, rsi; add rax, 1", "adcx rdi, rsi");
kernel!(
    ct_adox,
    "mov rax, rsi; shr rax, 1; add rax, 1",
    "adox rdi, rsi"
);

#[derive(Clone, Copy)]
pub struct Case {
    pub name: &'static str,
    pub code: &'static str,
    pub kernel: Kernel,
    #[cfg(test)]
    symbol: &'static str,
    pub a: (u64, u64),
    pub b: (u64, u64),
    pub feature: &'static str,
}

impl Case {
    pub fn supported(&self) -> bool {
        match self.feature {
            "popcnt" => is_x86_feature_detected!("popcnt"),
            "bmi1" => is_x86_feature_detected!("bmi1"),
            "lzcnt" => is_x86_feature_detected!("lzcnt"),
            "bmi2" => is_x86_feature_detected!("bmi2"),
            "bmi2-adx" => is_x86_feature_detected!("bmi2") && is_x86_feature_detected!("adx"),
            "adx" => is_x86_feature_detected!("adx"),
            "baseline" => true,
            "avx2" => is_x86_feature_detected!("avx2"),
            "avx512f" => is_x86_feature_detected!("avx512f"),
            "avx-ssse3" => is_x86_feature_detected!("avx") && is_x86_feature_detected!("ssse3"),
            "avx-pclmul" => {
                is_x86_feature_detected!("avx") && is_x86_feature_detected!("pclmulqdq")
            }
            "avx-aes" => is_x86_feature_detected!("avx") && is_x86_feature_detected!("aes"),
            "avx2-avx512vl" => {
                is_x86_feature_detected!("avx2")
                    && is_x86_feature_detected!("avx512f")
                    && is_x86_feature_detected!("avx512vl")
            }
            "avx512vl" => {
                is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512vl")
            }
            "avx512vbmi" => {
                is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512vbmi")
            }
            "avx512vbmi2-bw" => {
                is_x86_feature_detected!("avx512f")
                    && is_x86_feature_detected!("avx512vbmi2")
                    && is_x86_feature_detected!("avx512bw")
            }
            "avx512ifma" => {
                is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("avx512ifma")
            }
            "avx2-vpclmulqdq" => {
                is_x86_feature_detected!("avx2") && is_x86_feature_detected!("vpclmulqdq")
            }
            "avx512f-vpclmulqdq" => {
                is_x86_feature_detected!("avx512f") && is_x86_feature_detected!("vpclmulqdq")
            }
            "sha" => is_x86_feature_detected!("sha"),
            _ => unreachable!(),
        }
    }
}

const X: u64 = 0xd391_2b6f_a703_5d89;
const Y: u64 = 0x93c5_68df_e120_7ab3;
const MAX: u64 = u64::MAX;

macro_rules! case {
    ($name:expr, $($code:ident)+, $kernel:ident, $a:expr, $b:expr, $feature:literal) => {
        case!(@code $name, stringify!($($code)+), $kernel, $a, $b, $feature)
    };
    (@code $name:expr, $code:expr, $kernel:ident, $a:expr, $b:expr, $feature:literal) => {
        Case {
            name: $name,
            code: $code,
            kernel: $kernel,
            #[cfg(test)]
            symbol: stringify!($kernel),
            a: $a,
            b: $b,
            feature: $feature,
        }
    };
}

#[rustfmt::skip]
const CASES: &[Case] = &[
    case!("control.same", Imul_r64_rm64, ct_imul, (X, Y), (X, Y), "baseline"),
    case!("control.fixed", Shl_rm64_1, ct_fixed, (0, 0), (0, 1), "baseline"),
    case!("control.skip", Imul_r64_rm64, ct_positive, (X, 0), (X, 1), "baseline"),
    case!("imul.zero", Imul_r64_rm64, ct_imul, (X, 0), (X, Y), "baseline"),
    case!("imul.one", Imul_r64_rm64, ct_imul, (X, 1), (X, Y), "baseline"),
    case!("imul.bits", Imul_r64_rm64, ct_imul, (1, 1), (MAX, 1), "baseline"),
    case!("mulx.low", VEX_Mulx_r64_r64_rm64, ct_mulx_low, (X, 1), (X, Y), "bmi2"),
    case!("mulx.high", VEX_Mulx_r64_r64_rm64, ct_mulx_high, (X, 0), (X, MAX), "bmi2"),
    case!("shl64.zero", Shl_rm64_CL, ct_shl, (0, 0), (0, 1), "baseline"),
    case!("shl64.nonzero", Shl_rm64_CL, ct_shl, (0, 1), (0, 63), "baseline"),
    case!("shl64.masked", Shl_rm64_CL, ct_shl, (0, 64), (0, 65), "baseline"),
    case!("shl32.zero", Shl_rm32_CL, ct_shl32, (0, 0), (0, 1), "baseline"),
    case!("shl32.nonzero", Shl_rm32_CL, ct_shl32, (0, 1), (0, 31), "baseline"),
    case!("shr64.zero", Shr_rm64_CL, ct_shr, (0, 0), (0, 1), "baseline"),
    case!("shr64.nonzero", Shr_rm64_CL, ct_shr, (0, 1), (0, 63), "baseline"),
    case!("shr64.masked", Shr_rm64_CL, ct_shr, (0, 64), (0, 65), "baseline"),
    case!("shr32.zero", Shr_rm32_CL, ct_shr32, (0, 0), (0, 1), "baseline"),
    case!("shr32.nonzero", Shr_rm32_CL, ct_shr32, (0, 1), (0, 31), "baseline"),
    case!("sar64.zero", Sar_rm64_CL, ct_sar, (0, 0), (0, 1), "baseline"),
    case!("sar64.nonzero", Sar_rm64_CL, ct_sar, (0, 1), (0, 63), "baseline"),
    case!("sar64.masked", Sar_rm64_CL, ct_sar, (0, 64), (0, 65), "baseline"),
    case!("sar32.zero", Sar_rm32_CL, ct_sar32, (0, 0), (0, 1), "baseline"),
    case!("sar32.nonzero", Sar_rm32_CL, ct_sar32, (0, 1), (0, 31), "baseline"),
    case!("rol8.zero", Rol_rm8_CL, ct_rol8, (0, 0), (0, 1), "baseline"),
    case!("rol8.nonzero", Rol_rm8_CL, ct_rol8, (0, 1), (0, 7), "baseline"),
    case!("rol8.width", Rol_rm8_CL, ct_rol8, (0, 8), (0, 1), "baseline"),
    case!("rol16.zero", Rol_rm16_CL, ct_rol16, (0, 0), (0, 1), "baseline"),
    case!("rol16.nonzero", Rol_rm16_CL, ct_rol16, (0, 1), (0, 15), "baseline"),
    case!("rol16.width", Rol_rm16_CL, ct_rol16, (0, 16), (0, 1), "baseline"),
    case!("rol64.zero", Rol_rm64_CL, ct_rol, (0, 0), (0, 1), "baseline"),
    case!("rol64.nonzero", Rol_rm64_CL, ct_rol, (0, 1), (0, 63), "baseline"),
    case!("rol64.masked", Rol_rm64_CL, ct_rol, (0, 64), (0, 65), "baseline"),
    case!("rol32.zero", Rol_rm32_CL, ct_rol32, (0, 0), (0, 1), "baseline"),
    case!("rol32.nonzero", Rol_rm32_CL, ct_rol32, (0, 1), (0, 31), "baseline"),
    case!("ror8.zero", Ror_rm8_CL, ct_ror8, (0, 0), (0, 1), "baseline"),
    case!("ror8.nonzero", Ror_rm8_CL, ct_ror8, (0, 1), (0, 7), "baseline"),
    case!("ror8.width", Ror_rm8_CL, ct_ror8, (0, 8), (0, 1), "baseline"),
    case!("ror16.zero", Ror_rm16_CL, ct_ror16, (0, 0), (0, 1), "baseline"),
    case!("ror16.nonzero", Ror_rm16_CL, ct_ror16, (0, 1), (0, 15), "baseline"),
    case!("ror16.width", Ror_rm16_CL, ct_ror16, (0, 16), (0, 1), "baseline"),
    case!("ror64.zero", Ror_rm64_CL, ct_ror, (0, 0), (0, 1), "baseline"),
    case!("ror64.nonzero", Ror_rm64_CL, ct_ror, (0, 1), (0, 63), "baseline"),
    case!("ror64.masked", Ror_rm64_CL, ct_ror, (0, 64), (0, 65), "baseline"),
    case!("ror32.zero", Ror_rm32_CL, ct_ror32, (0, 0), (0, 1), "baseline"),
    case!("ror32.nonzero", Ror_rm32_CL, ct_ror32, (0, 1), (0, 31), "baseline"),
    case!("shl64.data", Shl_rm64_CL, ct_shl, (X, 0), (X, 1), "baseline"),
    case!("cmovne.condition", Cmovne_r64_rm64, ct_cmovne, (X, 0), (X, 1), "baseline"),
    case!("adcx.carry", Adcx_r64_rm64, ct_adcx, (X, 0), (X, MAX), "adx"),
    case!("adox.carry", Adox_r64_rm64, ct_adox, (X, 0), (X, MAX), "adx"),
];

mod aes;
mod barrel;
mod bmi1;
mod bmi2;
mod double;
mod flags;
mod lanes;
mod limbs;
mod lowering;
mod popcnt;
mod product;
mod rotate;
mod scan;
mod sse2;
mod ternary;
mod vector;
mod wide;

pub fn cases() -> impl Iterator<Item = Case> {
    CASES
        .iter()
        .chain(flags::CONDITIONS)
        .chain(flags::CARRY)
        .chain(vector::CASES)
        .chain(bmi1::EXTRACT)
        .chain(bmi1::LOW_BIT)
        .chain(bmi2::CASES)
        .chain(rotate::CASES)
        .chain(scan::CASES)
        .chain(popcnt::CASES)
        .chain(product::CASES)
        .chain(double::CASES)
        .chain(lanes::CASES)
        .chain(lanes::SCALAR)
        .chain(wide::CASES)
        .chain(barrel::CASES)
        .chain(lowering::CARRY)
        .chain(lowering::MUL32)
        .chain(lowering::BITS)
        .chain(sse2::CASES)
        .chain(limbs::CASES)
        .chain(ternary::cases())
        .chain(aes::CASES)
        .chain(aes::KEYS)
        .copied()
}

#[cfg(test)]
fn has_rdtscp() -> bool {
    std::fs::read_to_string("/proc/cpuinfo")
        .unwrap()
        .split_whitespace()
        .any(|f| f == "rdtscp")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::{Form, form};
    use iced_x86::{Code, Decoder, DecoderOptions, OpKind, Register};
    use object::{Object, ObjectSection, ObjectSymbol};

    #[test]
    fn linked_chains_match_allowlist() {
        let bytes = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let file = object::File::parse(&*bytes).unwrap();
        for case in cases() {
            std::hint::black_box(case.kernel);
            let symbol = file.symbol_by_name(case.symbol).unwrap();
            let address = symbol.address();
            let data = file
                .section_by_index(symbol.section_index().unwrap())
                .unwrap()
                .data_range(address, symbol.size())
                .unwrap()
                .unwrap();
            let insts: Vec<_> = Decoder::new(64, data, DecoderOptions::NONE)
                .into_iter()
                .collect();
            let end = insts
                .iter()
                .rposition(|i| i.code() == Code::Rdtscp)
                .unwrap();
            let mut expected: Vec<_> = case.code.split_whitespace().collect();
            if flags::CARRY.iter().any(|c| c.symbol == case.symbol) {
                expected.insert(0, "Mov_rm64_r64");
            }
            let end = if case.name.starts_with("lower.mul32.mul") {
                let last = &insts[end - 1];
                assert_eq!(last.code(), Code::Mov_rm32_r32);
                assert_eq!(last.op0_register(), Register::EDI);
                end - 1
            } else if case.name.starts_with("product.") || case.name.starts_with("lower.carry.") {
                let last = &insts[end - 1];
                assert_eq!(last.op0_register(), Register::RDI);
                assert!(matches!(last.code(), Code::Mov_rm64_r64 | Code::Lea_r64_m));
                end - 1
            } else {
                end
            };
            let stride = expected.len();
            let body = &insts[end - LENGTH * stride..end];
            let bmi2 = bmi2::CASES.iter().any(|c| c.symbol == case.symbol);
            for (op, expected) in body.iter().zip(expected.iter().cycle()) {
                let code = op.code();
                assert_eq!(format!("{code:?}"), *expected, "{}", case.name);
                if matches!(
                    code,
                    Code::VEX_Vmovq_xmm_rm64
                        | Code::EVEX_Vpermb_zmm_k1z_zmm_zmmm512
                        | Code::EVEX_Vpermd_zmm_k1z_zmm_zmmm512b32
                        | Code::EVEX_Vpermq_zmm_k1z_zmm_zmmm512b64
                        | Code::EVEX_Vpcompressb_zmmm512_k1z_zmm
                        | Code::EVEX_Vpcompressw_zmmm512_k1z_zmm
                        | Code::EVEX_Vpcompressd_zmmm512_k1z_zmm
                        | Code::EVEX_Vpcompressq_zmmm512_k1z_zmm
                        | Code::EVEX_Vpexpandb_zmm_k1z_zmmm512
                        | Code::EVEX_Vpexpandw_zmm_k1z_zmmm512
                        | Code::EVEX_Vpexpandd_zmm_k1z_zmmm512
                        | Code::EVEX_Vpexpandq_zmm_k1z_zmmm512
                        | Code::VEX_Vpclmulqdq_ymm_ymm_ymmm256_imm8
                        | Code::EVEX_Vpclmulqdq_zmm_zmm_zmmm512_imm8
                        | Code::EVEX_Vpmadd52luq_zmm_k1z_zmm_zmmm512b64
                        | Code::EVEX_Vpmadd52huq_zmm_k1z_zmm_zmmm512b64
                        | Code::Shld_rm32_r32_CL
                        | Code::Shld_rm64_r64_CL
                        | Code::Shrd_rm32_r32_CL
                        | Code::Shrd_rm64_r64_CL
                        | Code::Shld_rm32_r32_imm8
                        | Code::Shld_rm64_r64_imm8
                        | Code::Shrd_rm32_r32_imm8
                        | Code::Shrd_rm64_r64_imm8
                        | Code::Bsf_r32_rm32
                        | Code::Bsf_r64_rm64
                        | Code::Bsr_r32_rm32
                        | Code::Bsr_r64_rm64
                        | Code::Rol_rm8_CL
                        | Code::Rol_rm16_CL
                        | Code::Rol_rm32_CL
                        | Code::Rol_rm64_CL
                        | Code::Ror_rm8_CL
                        | Code::Ror_rm16_CL
                        | Code::Ror_rm32_CL
                        | Code::Ror_rm64_CL
                        | Code::Shl_rm32_CL
                        | Code::Shl_rm64_CL
                        | Code::Shr_rm32_CL
                        | Code::Shr_rm64_CL
                        | Code::Sar_rm32_CL
                        | Code::Sar_rm64_CL
                        | Code::VEX_Bzhi_r32_rm32_r32
                        | Code::VEX_Bzhi_r64_rm64_r64
                        | Code::VEX_Pdep_r32_r32_rm32
                        | Code::VEX_Pdep_r64_r64_rm64
                        | Code::VEX_Pext_r32_r32_rm32
                        | Code::VEX_Pext_r64_r64_rm64
                ) {
                    assert!(matches!(form(code), Form::Forbidden));
                } else if code == Code::Movdqa_xmm_xmmm128 {
                    assert!(matches!(form(code), Form::PoolLoad));
                    assert_eq!(op.op1_kind(), OpKind::Register);
                } else {
                    assert!(matches!(form(code), Form::NoMemory | Form::Memory));
                }
                if case.name.starts_with("lower.rorx.") {
                    let count = case.name.split('.').nth(3).unwrap().parse::<u8>().unwrap();
                    assert_eq!(op.immediate8(), count);
                    assert_eq!(op.op0_register(), op.op1_register());
                }
                if case.name.starts_with("lower.andn.") {
                    let feedback = if case.name.contains(".left.") { 1 } else { 2 };
                    assert_eq!(op.op0_register(), op.op_register(feedback));
                }
                if case.name.starts_with("wide.") {
                    let masked = case.name.contains(".merge.") || case.name.contains(".zero.");
                    assert_eq!(
                        op.op_mask(),
                        if masked { Register::K1 } else { Register::None }
                    );
                    assert_eq!(op.zeroing_masking(), case.name.contains(".zero."));
                }
                if bmi2 {
                    let (data, count) = if case.code.contains("32") {
                        (Register::EDI, Register::ESI)
                    } else {
                        (Register::RDI, Register::RSI)
                    };
                    assert_eq!(op.op0_register(), data);
                    assert_eq!(op.op1_register(), data);
                    assert_eq!(op.op2_register(), count);
                }
                assert!(op.op_kinds().all(|kind| matches!(
                    kind,
                    OpKind::Register
                        | OpKind::Immediate8
                        | OpKind::Immediate8to32
                        | OpKind::Immediate8to64
                )));
            }
        }
    }
}
