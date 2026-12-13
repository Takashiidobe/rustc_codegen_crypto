use iced_x86::Code;

pub(crate) enum Form {
    NoMemory,
    Memory,
    PoolLoad,
    Address,
    Branch,
    Call,
    Forbidden,
}

pub(crate) fn form(code: Code) -> Form {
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
        VEX_Vpsllvq_xmm_xmm_xmmm128
        | VEX_Vpsllvq_ymm_ymm_ymmm256
        | EVEX_Vpsllvq_zmm_k1z_zmm_zmmm512b64
        | VEX_Vpsrlvq_xmm_xmm_xmmm128
        | VEX_Vpsrlvq_ymm_ymm_ymmm256
        | EVEX_Vpsrlvq_zmm_k1z_zmm_zmmm512b64
        | VEX_Vpsravd_xmm_xmm_xmmm128
        | VEX_Vpsravd_ymm_ymm_ymmm256
        | EVEX_Vpsravd_zmm_k1z_zmm_zmmm512b32
        | EVEX_Vprolvq_xmm_k1z_xmm_xmmm128b64
        | EVEX_Vprolvq_ymm_k1z_ymm_ymmm256b64
        | EVEX_Vprolvq_zmm_k1z_zmm_zmmm512b64
        | EVEX_Vprorvq_xmm_k1z_xmm_xmmm128b64
        | EVEX_Vprorvq_ymm_k1z_ymm_ymmm256b64
        | EVEX_Vprorvq_zmm_k1z_zmm_zmmm512b64
        | VEX_Bextr_r32_rm32_r32
        | VEX_Bextr_r64_rm64_r64
        | VEX_Blsi_r32_rm32
        | VEX_Blsi_r64_rm64
        | VEX_Blsmsk_r32_rm32
        | VEX_Blsmsk_r64_rm64
        | VEX_Blsr_r32_rm32
        | VEX_Blsr_r64_rm64
        | Popcnt_r32_rm32
        | Popcnt_r64_rm64
        | Tzcnt_r32_rm32
        | Tzcnt_r64_rm64
        | Lzcnt_r32_rm32
        | Lzcnt_r64_rm64 => Form::NoMemory,
        Movdqa_xmm_xmmm128 => Form::PoolLoad,
        Movdqu_xmm_xmmm128 | Movdqu_xmmm128_xmm => Form::Memory,
        Paddd_xmm_xmmm128 | Psubd_xmm_xmmm128 | Pxor_xmm_xmmm128 | Pand_xmm_xmmm128
        | Pandn_xmm_xmmm128 | Por_xmm_xmmm128 | Pcmpeqd_xmm_xmmm128 | Pshufd_xmm_xmmm128_imm8
        | Pslld_xmm_imm8 | Psrld_xmm_imm8 | Psrad_xmm_imm8 | Psllq_xmm_imm8 | Psrlq_xmm_imm8
        | VEX_Vpsubq_xmm_xmm_xmmm128 | VEX_Vpsubq_ymm_ymm_ymmm256
        | VEX_Vpsllq_xmm_xmm_imm8 | VEX_Vpsllq_ymm_ymm_imm8
        | VEX_Vpsrlq_xmm_xmm_imm8 | VEX_Vpsrlq_ymm_ymm_imm8 => Form::NoMemory,
        VEX_Shlx_r32_rm32_r32
        | VEX_Shlx_r64_rm64_r64
        | VEX_Shrx_r32_rm32_r32
        | VEX_Shrx_r64_rm64_r64
        | VEX_Sarx_r32_rm32_r32
        | VEX_Sarx_r64_rm64_r64 => Form::NoMemory,
        Rol_rm16_1 | Rol_rm16_imm8 | Rol_rm32_1 | Rol_rm32_imm8
        | Rol_rm64_1 | Rol_rm64_imm8 | Rol_rm8_1 | Rol_rm8_imm8
        | Ror_rm16_1 | Ror_rm16_imm8 | Ror_rm32_1 | Ror_rm32_imm8
        | Ror_rm64_1 | Ror_rm64_imm8 | Ror_rm8_1 | Ror_rm8_imm8
        | Sar_rm32_1 | Sar_rm32_imm8 | Sar_rm64_1 | Sar_rm64_imm8 | Shl_rm32_1 | Shl_rm32_imm8
        | Shl_rm64_1 | Shl_rm64_imm8 | Shr_rm32_1 | Shr_rm32_imm8 | Shr_rm64_1 | Shr_rm64_imm8 => {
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
