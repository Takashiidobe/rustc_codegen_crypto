use iced_x86::{
    Code, Decoder, DecoderOptions, Formatter, Instruction, IntelFormatter, OpKind, Register,
};

use crate::error::{CodegenError, Result};
use crate::regalloc::EmittedCode;

enum Form {
    NoMemory,
    Memory,
    PoolLoad,
    Address,
    Branch,
    Call,
    Forbidden,
}

fn form(code: Code) -> Form {
    use Code::*;
    match code {
        Retnq | Push_r64 | Pop_r64 | Bt_rm64_imm8 => Form::NoMemory,
        Lea_r32_m | Lea_r64_m => Form::Address,
        Call_rel32_64 => Form::Call,
        Ja_rel32_64 | Ja_rel8_64 | Jae_rel32_64 | Jae_rel8_64 | Jb_rel32_64 | Jb_rel8_64
        | Jbe_rel32_64 | Jbe_rel8_64 | Je_rel32_64 | Je_rel8_64 | Jg_rel32_64 | Jg_rel8_64
        | Jge_rel32_64 | Jge_rel8_64 | Jl_rel32_64 | Jl_rel8_64 | Jle_rel32_64 | Jle_rel8_64
        | Jmp_rel32_64 | Jmp_rel8_64 | Jne_rel32_64 | Jne_rel8_64 => Form::Branch,
        Cmova_r32_rm32 | Cmova_r64_rm64 | Cmovae_r32_rm32 | Cmovae_r64_rm64 | Cmovb_r32_rm32
        | Cmovb_r64_rm64 | Cmovbe_r32_rm32 | Cmovbe_r64_rm64 | Cmove_r32_rm32 | Cmove_r64_rm64
        | Cmovg_r32_rm32 | Cmovg_r64_rm64 | Cmovge_r32_rm32 | Cmovge_r64_rm64 | Cmovl_r32_rm32
        | Cmovl_r64_rm64 | Cmovle_r32_rm32 | Cmovle_r64_rm64 | Cmovne_r32_rm32
        | Cmovne_r64_rm64 | Seta_rm8 | Setae_rm8 | Setb_rm8 | Setbe_rm8 | Sete_rm8 | Setg_rm8
        | Setge_rm8 | Setl_rm8 | Setle_rm8 | Setne_rm8 => Form::NoMemory,
        Mov_r32_rm32 | Mov_r64_rm64 | Mov_rm16_r16 | Mov_rm32_r32 | Mov_rm64_r64 | Mov_rm8_r8
        | Movsx_r32_rm16 | Movsx_r32_rm8 | Movsx_r64_rm16 | Movsx_r64_rm8 | Movsxd_r64_rm32
        | Movzx_r32_rm16 | Movzx_r32_rm8 | Movzx_r64_rm16 | Movzx_r64_rm8 => Form::Memory,
        Bswap_r32 | Bswap_r64 | Mov_r32_imm32 | Mov_r64_imm64 | Mov_rm32_imm32 | Mov_rm64_imm32
        | Mul_rm32 | Mul_rm64 | Neg_rm32 | Neg_rm64 | Not_rm32 | Not_rm64 | Test_rm32_r32
        | Test_rm64_r64 | Test_rm8_r8 => Form::NoMemory,
        Add_r32_rm32
        | Add_r64_rm64
        | And_r32_rm32
        | And_r64_rm64
        | Imul_r32_rm32
        | Imul_r64_rm64
        | Or_r32_rm32
        | Or_r64_rm64
        | Sub_r32_rm32
        | Sub_r64_rm64
        | VEX_Rorx_r32_rm32_imm8
        | VEX_Rorx_r64_rm64_imm8
        | Xor_r32_rm32
        | Xor_r64_rm64 => Form::Memory,
        Adc_EAX_imm32
        | Adc_RAX_imm32
        | Adc_rm32_imm32
        | Adc_rm32_imm8
        | Adc_rm32_r32
        | Adc_rm64_imm32
        | Adc_rm64_imm8
        | Adc_rm64_r64
        | Adcx_r64_rm64
        | Add_EAX_imm32
        | Add_RAX_imm32
        | Add_rm32_imm32
        | Add_rm32_imm8
        | Add_rm32_r32
        | Add_rm64_imm32
        | Add_rm64_imm8
        | Add_rm64_r64
        | Adox_r64_rm64
        | And_EAX_imm32
        | And_RAX_imm32
        | And_rm32_imm32
        | And_rm32_imm8
        | And_rm32_r32
        | And_rm64_imm32
        | And_rm64_imm8
        | And_rm64_r64
        | Cmp_EAX_imm32
        | Cmp_RAX_imm32
        | Cmp_r32_rm32
        | Cmp_r64_rm64
        | Cmp_rm32_imm32
        | Cmp_rm32_imm8
        | Cmp_rm32_r32
        | Cmp_rm64_imm32
        | Cmp_rm64_imm8
        | Cmp_rm64_r64
        | Imul_r32_rm32_imm32
        | Imul_r32_rm32_imm8
        | Imul_r64_rm64_imm32
        | Imul_r64_rm64_imm8
        | Or_EAX_imm32
        | Or_RAX_imm32
        | Or_rm32_imm32
        | Or_rm32_imm8
        | Or_rm32_r32
        | Or_rm64_imm32
        | Or_rm64_imm8
        | Or_rm64_r64
        | Sbb_EAX_imm32
        | Sbb_RAX_imm32
        | Sbb_rm32_imm32
        | Sbb_rm32_imm8
        | Sbb_rm32_r32
        | Sbb_rm64_imm32
        | Sbb_rm64_imm8
        | Sbb_rm64_r64
        | Sub_EAX_imm32
        | Sub_RAX_imm32
        | Sub_rm32_imm32
        | Sub_rm32_imm8
        | Sub_rm32_r32
        | Sub_rm64_imm32
        | Sub_rm64_imm8
        | Sub_rm64_r64
        | VEX_Andn_r32_r32_rm32
        | VEX_Andn_r64_r64_rm64
        | VEX_Mulx_r32_r32_rm32
        | VEX_Mulx_r64_r64_rm64
        | Xor_EAX_imm32
        | Xor_RAX_imm32
        | Xor_rm32_imm32
        | Xor_rm32_imm8
        | Xor_rm32_r32
        | Xor_rm64_imm32
        | Xor_rm64_imm8
        | Xor_rm64_r64 => Form::NoMemory,
        Rol_rm16_1 | Rol_rm16_CL | Rol_rm16_imm8 | Rol_rm32_1 | Rol_rm32_CL | Rol_rm32_imm8
        | Rol_rm64_1 | Rol_rm64_CL | Rol_rm64_imm8 | Rol_rm8_1 | Rol_rm8_CL | Rol_rm8_imm8
        | Ror_rm16_1 | Ror_rm16_CL | Ror_rm16_imm8 | Ror_rm32_1 | Ror_rm32_CL | Ror_rm32_imm8
        | Ror_rm64_1 | Ror_rm64_CL | Ror_rm64_imm8 | Ror_rm8_1 | Ror_rm8_CL | Ror_rm8_imm8
        | Sar_rm32_1 | Sar_rm32_CL | Sar_rm32_imm8 | Sar_rm64_1 | Sar_rm64_CL | Sar_rm64_imm8
        | Shl_rm32_1 | Shl_rm32_CL | Shl_rm32_imm8 | Shl_rm64_1 | Shl_rm64_CL | Shl_rm64_imm8
        | Shr_rm32_1 | Shr_rm32_CL | Shr_rm32_imm8 | Shr_rm64_1 | Shr_rm64_CL | Shr_rm64_imm8 => {
            Form::NoMemory
        }
        EVEX_Vmovdqa32_xmm_k1z_xmmm128
        | EVEX_Vmovdqa32_ymm_k1z_ymmm256
        | EVEX_Vmovdqa32_zmm_k1z_zmmm512
        | EVEX_Vpbroadcastd_zmm_k1z_xmmm32
        | VEX_Vmovdqa_xmm_xmmm128
        | VEX_Vmovdqa_ymm_ymmm256 => Form::PoolLoad,
        EVEX_Vmovdqu32_xmm_k1z_xmmm128
        | EVEX_Vmovdqu32_xmmm128_k1z_xmm
        | EVEX_Vmovdqu32_ymm_k1z_ymmm256
        | EVEX_Vmovdqu32_ymmm256_k1z_ymm
        | EVEX_Vmovdqu32_zmm_k1z_zmmm512
        | EVEX_Vmovdqu32_zmmm512_k1z_zmm
        | EVEX_Vpaddd_xmm_k1z_xmm_xmmm128b32
        | EVEX_Vpaddd_ymm_k1z_ymm_ymmm256b32
        | EVEX_Vpaddd_zmm_k1z_zmm_zmmm512b32
        | EVEX_Vpandd_xmm_k1z_xmm_xmmm128b32
        | EVEX_Vpandd_ymm_k1z_ymm_ymmm256b32
        | EVEX_Vpandd_zmm_k1z_zmm_zmmm512b32
        | EVEX_Vpandnd_xmm_k1z_xmm_xmmm128b32
        | EVEX_Vpandnd_ymm_k1z_ymm_ymmm256b32
        | EVEX_Vpandnd_zmm_k1z_zmm_zmmm512b32
        | EVEX_Vpord_xmm_k1z_xmm_xmmm128b32
        | EVEX_Vpord_ymm_k1z_ymm_ymmm256b32
        | EVEX_Vpord_zmm_k1z_zmm_zmmm512b32
        | EVEX_Vpsubd_xmm_k1z_xmm_xmmm128b32
        | EVEX_Vpsubd_ymm_k1z_ymm_ymmm256b32
        | EVEX_Vpsubd_zmm_k1z_zmm_zmmm512b32
        | EVEX_Vpxord_xmm_k1z_xmm_xmmm128b32
        | EVEX_Vpxord_ymm_k1z_ymm_ymmm256b32
        | EVEX_Vpxord_zmm_k1z_zmm_zmmm512b32
        | VEX_Vmovdqu_xmm_xmmm128
        | VEX_Vmovdqu_xmmm128_xmm
        | VEX_Vmovdqu_ymm_ymmm256
        | VEX_Vmovdqu_ymmm256_ymm
        | VEX_Vpaddd_xmm_xmm_xmmm128
        | VEX_Vpaddd_ymm_ymm_ymmm256
        | VEX_Vpand_xmm_xmm_xmmm128
        | VEX_Vpand_ymm_ymm_ymmm256
        | VEX_Vpandn_xmm_xmm_xmmm128
        | VEX_Vpandn_ymm_ymm_ymmm256
        | VEX_Vpor_xmm_xmm_xmmm128
        | VEX_Vpor_ymm_ymm_ymmm256
        | VEX_Vpsubd_xmm_xmm_xmmm128
        | VEX_Vpsubd_ymm_ymm_ymmm256
        | VEX_Vpxor_xmm_xmm_xmmm128
        | VEX_Vpxor_ymm_ymm_ymmm256 => Form::Memory,
        EVEX_Vmovd_xmm_rm32
        | EVEX_Vmovq_rm64_xmm
        | EVEX_Vpextrq_rm64_xmm_imm8
        | EVEX_Vprold_xmm_k1z_xmmm128b32_imm8
        | EVEX_Vprold_ymm_k1z_ymmm256b32_imm8
        | EVEX_Vprold_zmm_k1z_zmmm512b32_imm8
        | EVEX_Vpslld_xmm_k1z_xmmm128b32_imm8
        | EVEX_Vpslld_ymm_k1z_ymmm256b32_imm8
        | EVEX_Vpslld_zmm_k1z_zmmm512b32_imm8
        | EVEX_Vpsrld_xmm_k1z_xmmm128b32_imm8
        | EVEX_Vpsrld_ymm_k1z_ymmm256b32_imm8
        | EVEX_Vpsrld_zmm_k1z_zmmm512b32_imm8
        | EVEX_Vpternlogd_xmm_k1z_xmm_xmmm128b32_imm8
        | EVEX_Vpternlogd_ymm_k1z_ymm_ymmm256b32_imm8
        | EVEX_Vpternlogd_zmm_k1z_zmm_zmmm512b32_imm8
        | Sha256msg1_xmm_xmmm128
        | Sha256msg2_xmm_xmmm128
        | Sha256rnds2_xmm_xmmm128
        | VEX_Vaesdec_xmm_xmm_xmmm128
        | VEX_Vaesdeclast_xmm_xmm_xmmm128
        | VEX_Vaesenc_xmm_xmm_xmmm128
        | VEX_Vaesenclast_xmm_xmm_xmmm128
        | VEX_Vaesimc_xmm_xmmm128
        | VEX_Vaeskeygenassist_xmm_xmmm128_imm8
        | VEX_Vmovd_xmm_rm32
        | VEX_Vmovq_rm64_xmm
        | VEX_Vpbroadcastd_xmm_xmmm32
        | VEX_Vpclmulqdq_xmm_xmm_xmmm128_imm8
        | VEX_Vpcmpeqd_xmm_xmm_xmmm128
        | VEX_Vpcmpeqd_ymm_ymm_ymmm256
        | VEX_Vpextrq_rm64_xmm_imm8
        | VEX_Vpshufb_xmm_xmm_xmmm128
        | VEX_Vpshufb_ymm_ymm_ymmm256
        | VEX_Vpslld_xmm_xmm_imm8
        | VEX_Vpslld_ymm_ymm_imm8
        | VEX_Vpsrld_xmm_xmm_imm8
        | VEX_Vpsrld_ymm_ymm_imm8
        | VEX_Vzeroupper => Form::NoMemory,
        _ => Form::Forbidden,
    }
}

fn format_inst(inst: &Instruction) -> String {
    let mut s = String::new();
    IntelFormatter::new().format(inst, &mut s);
    format!("{:#x}: {s} ({:?})", inst.ip(), inst.code())
}

pub fn verify_ct(symbol: &str, emitted: &EmittedCode, allow_branches: bool) -> Result<()> {
    let reject = |inst: String| CodegenError::NonConstantTimeInstruction {
        symbol: symbol.to_owned(),
        inst,
    };
    let mut decoder = Decoder::new(64, &emitted.code, DecoderOptions::NONE);
    let mut calls = emitted.relocs.iter();
    let mut constants = emitted.constants.iter();
    let mut indexed = emitted.indexed_accesses.iter();
    if emitted.offsets.len() != emitted.insts.len() || emitted.code.is_empty() {
        return Err(reject("invalid instruction layout".into()));
    }
    for (idx, original) in emitted.insts.iter().enumerate() {
        if decoder.ip() != u64::from(emitted.offsets[idx]) {
            return Err(reject(format!(
                "invalid instruction boundary at {:#x}",
                decoder.ip()
            )));
        }
        if original.code() == Code::Zero_bytes {
            continue;
        }
        let inst = decoder.decode();
        if inst.mnemonic() != original.mnemonic()
            || inst.has_lock_prefix()
            || inst.has_rep_prefix()
            || inst.has_repne_prefix()
            || inst.has_segment_prefix()
            || inst.has_op_mask()
            || inst.is_broadcast()
        {
            return Err(reject(format_inst(&inst)));
        }
        let memory = inst.op_kinds().any(|kind| kind == OpKind::Memory);
        let safe = match form(inst.code()) {
            Form::Forbidden => return Err(reject(format_inst(&inst))),
            Form::Call => {
                let field = decoder.get_constant_offsets(&inst);
                if !calls.next().is_some_and(|r| {
                    r.insn_idx == idx && r.offset == inst.ip() + field.immediate_offset() as u64
                }) {
                    return Err(reject(format_inst(&inst)));
                }
                true
            }
            Form::Branch => {
                let target = inst.near_branch_target();
                if !allow_branches
                    || target >= emitted.code.len() as u64
                    || emitted.offsets.binary_search(&(target as u32)).is_err()
                {
                    return Err(reject(format_inst(&inst)));
                }
                true
            }
            Form::Address => true,
            Form::NoMemory => !memory,
            Form::PoolLoad if memory => {
                let field = decoder.get_constant_offsets(&inst);
                inst.memory_base() == Register::RIP
                    && field.displacement_size() == 4
                    && constants.next().is_some_and(|r| {
                        r.insn_idx == idx
                            && r.offset == inst.ip() + field.displacement_offset() as u64
                    })
            }
            Form::PoolLoad => true,
            Form::Memory => {
                !memory
                    || (inst.memory_base().is_gpr64()
                        && inst.memory_base() == original.memory_base()
                        && inst.memory_index() == original.memory_index()
                        && inst.memory_index_scale() == original.memory_index_scale()
                        && (inst.memory_index() == Register::None || indexed.next() == Some(&idx)))
            }
        };
        if !safe {
            return Err(CodegenError::UnsafeMemoryOperand {
                symbol: symbol.to_owned(),
                inst: format_inst(&inst),
            });
        }
    }
    if decoder.can_decode()
        || calls.next().is_some()
        || constants.next().is_some()
        || indexed.next().is_some()
    {
        return Err(reject("unmatched bytes or instruction metadata".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regalloc::{CallReloc, ConstantReloc, VectorConstant};

    fn emitted(code: &[u8]) -> EmittedCode {
        let insts: Vec<_> = Decoder::new(64, code, DecoderOptions::NONE)
            .into_iter()
            .collect();
        EmittedCode {
            code: code.to_vec(),
            offsets: insts.iter().map(|i| i.ip() as u32).collect(),
            insts,
            relocs: vec![],
            constants: vec![],
            indexed_accesses: vec![],
            scrub_indices: vec![],
        }
    }

    fn check(code: &[u8]) -> Result<()> {
        verify_ct("test", &emitted(code), false)
    }

    #[test]
    fn cmov_and_bt_require_registers() {
        check(&[0x48, 0x0f, 0x45, 0xc6]).unwrap();
        check(&[0x48, 0x0f, 0xba, 0xe0, 0]).unwrap();
        for code in [&[0x48, 0x0f, 0x45, 0x07][..], &[0x48, 0x0f, 0xba, 0x27, 0]] {
            assert!(matches!(
                check(code),
                Err(CodegenError::UnsafeMemoryOperand { .. })
            ));
        }
        assert!(check(&[0x48, 0x0f, 0xa3, 0x0f]).is_err());
    }

    #[test]
    fn forbidden_forms_and_prefixes() {
        for (name, bytes) in [
            ("div", &[0x48, 0xf7, 0xf1][..]),
            ("idiv", &[0x48, 0xf7, 0xf9]),
            ("mov cr0", &[0x0f, 0x20, 0xc0]),
            ("ret imm16", &[0xc2, 0, 0]),
            ("rep ret", &[0xf3, 0xc3]),
            ("fs load", &[0x64, 0x48, 0x8b, 0x07]),
            ("32-bit address", &[0x67, 0x48, 0x8b, 0x07]),
            ("masked vpxord", &[0x62, 0xf1, 0x7d, 0x49, 0xef, 0xc0]),
            ("truncated", &[0x0f]),
        ] {
            assert!(check(bytes).is_err(), "{name}");
        }
        check(&[0x62, 0xf1, 0x7d, 0x48, 0xef, 0xc0]).unwrap();
    }

    #[test]
    fn audit_uses_final_bytes_and_boundaries() {
        let mut f = emitted(&[0x48, 0x0f, 0x45, 0xc6]);
        f.code[3] = 0x07;
        assert!(matches!(
            verify_ct("test", &f, false),
            Err(CodegenError::UnsafeMemoryOperand { .. })
        ));
        let mut f = emitted(&[0x31, 0xc0, 0xc3]);
        f.offsets[1] = 1;
        assert!(verify_ct("test", &f, false).is_err());
        f.offsets[1] = 2;
        f.code.push(0xc3);
        assert!(verify_ct("test", &f, false).is_err());
    }

    #[test]
    fn branches_require_local_instruction_targets() {
        let mut f = emitted(&[0x75, 0, 0x31, 0xc0, 0xc3]);
        assert!(verify_ct("test", &f, false).is_err());
        verify_ct("test", &f, true).unwrap();
        for disp in [1, 3, 0xfd] {
            f.code[1] = disp;
            assert!(verify_ct("test", &f, true).is_err());
        }
        assert!(verify_ct("test", &emitted(&[0xff, 0xe0]), true).is_err());
    }

    #[test]
    fn calls_require_matching_rel32() {
        let mut f = emitted(&[0xe8, 0, 0, 0, 0]);
        assert!(verify_ct("test", &f, false).is_err());
        f.relocs.push(CallReloc {
            offset: 1,
            insn_idx: 0,
            target: "callee".into(),
        });
        verify_ct("test", &f, false).unwrap();
        f.relocs[0].offset = 2;
        assert!(verify_ct("test", &f, false).is_err());
        let mut indirect = emitted(&[0xff, 0xd0]);
        indirect.relocs = f.relocs;
        indirect.relocs[0].offset = 1;
        assert!(verify_ct("test", &indirect, true).is_err());
    }

    #[test]
    fn pool_load_requires_matching_displacement() {
        let mut f = emitted(&[0xc5, 0xf9, 0x6f, 0x05, 0, 0, 0, 0]);
        assert!(verify_ct("test", &f, false).is_err());
        f.constants.push(ConstantReloc {
            offset: 4,
            insn_idx: 0,
            constant: VectorConstant {
                bits: 128,
                lanes: [0; 2],
            },
        });
        verify_ct("test", &f, false).unwrap();
        f.constants[0].offset = 3;
        assert!(verify_ct("test", &f, false).is_err());
    }

    #[test]
    fn indexed_access_approval_is_site_specific() {
        let mut f = emitted(&[0x31, 0xc0, 0x48, 0x8b, 0x04, 0xcf]);
        assert!(verify_ct("test", &f, false).is_err());
        f.indexed_accesses.push(1);
        verify_ct("test", &f, false).unwrap();
        f.code[5] = 0xd7;
        assert!(verify_ct("test", &f, false).is_err());
        f.code[5] = 0xcf;
        f.indexed_accesses[0] = 0;
        assert!(verify_ct("test", &f, false).is_err());
    }
}
