use iced_x86::{Code, Formatter, Instruction, IntelFormatter, Mnemonic, OpKind, Register};

use crate::error::{CodegenError, Result};
use crate::regalloc::ConstantReloc;

fn is_cmov_mnemonic(m: Mnemonic) -> bool {
    matches!(
        m,
        Mnemonic::Cmove
            | Mnemonic::Cmovne
            | Mnemonic::Cmovl
            | Mnemonic::Cmovle
            | Mnemonic::Cmovg
            | Mnemonic::Cmovge
            | Mnemonic::Cmovb
            | Mnemonic::Cmovbe
            | Mnemonic::Cmova
            | Mnemonic::Cmovae
            | Mnemonic::Cmovs
            | Mnemonic::Cmovns
            | Mnemonic::Cmovo
            | Mnemonic::Cmovno
            | Mnemonic::Cmovp
            | Mnemonic::Cmovnp
    )
}

fn is_ct_mnemonic(m: Mnemonic) -> bool {
    matches!(
        m,
        Mnemonic::Mov
            | Mnemonic::Movzx
            | Mnemonic::Movsx
            | Mnemonic::Movsxd
            | Mnemonic::Push
            | Mnemonic::Pop
            | Mnemonic::Ret
            | Mnemonic::Lea
            | Mnemonic::Add
            | Mnemonic::Adc
            | Mnemonic::Adcx
            | Mnemonic::Adox
            | Mnemonic::Sub
            | Mnemonic::Sbb
            | Mnemonic::Bt
            | Mnemonic::Imul
            | Mnemonic::Mul
            | Mnemonic::Mulx
            | Mnemonic::Neg
            | Mnemonic::Not
            | Mnemonic::And
            | Mnemonic::Andn
            | Mnemonic::Or
            | Mnemonic::Xor
            | Mnemonic::Shl
            | Mnemonic::Shr
            | Mnemonic::Sar
            | Mnemonic::Rol
            | Mnemonic::Ror
            | Mnemonic::Rorx
            | Mnemonic::Bswap
            | Mnemonic::Cmp
            | Mnemonic::Test
            | Mnemonic::Sete
            | Mnemonic::Setne
            | Mnemonic::Setl
            | Mnemonic::Setle
            | Mnemonic::Setg
            | Mnemonic::Setge
            | Mnemonic::Setb
            | Mnemonic::Setbe
            | Mnemonic::Seta
            | Mnemonic::Setae
            | Mnemonic::Vmovdqa
            | Mnemonic::Vmovdqa32
            | Mnemonic::Vmovdqu
            | Mnemonic::Vmovdqu32
            | Mnemonic::Vmovdqu64
            | Mnemonic::Vpbroadcastd
            | Mnemonic::Vpaddd
            | Mnemonic::Vpsubd
            | Mnemonic::Vpxor
            | Mnemonic::Vpxord
            | Mnemonic::Vpand
            | Mnemonic::Vpandd
            | Mnemonic::Vpandn
            | Mnemonic::Vpandnd
            | Mnemonic::Vpor
            | Mnemonic::Vpord
            | Mnemonic::Vpslld
            | Mnemonic::Vpsrld
            | Mnemonic::Vprold
            | Mnemonic::Vpternlogd
            | Mnemonic::Vpshufb
            | Mnemonic::Vzeroupper
            | Mnemonic::Vaesenc
            | Mnemonic::Vaesenclast
            | Mnemonic::Vaesdec
            | Mnemonic::Vaesdeclast
            | Mnemonic::Vaesimc
            | Mnemonic::Vaeskeygenassist
            | Mnemonic::Vpclmulqdq
            | Mnemonic::Sha256rnds2
            | Mnemonic::Sha256msg1
            | Mnemonic::Sha256msg2
            | Mnemonic::Vmovq
            | Mnemonic::Vmovd
            | Mnemonic::Vpcmpeqd
            | Mnemonic::Vpextrq
    )
}

fn format_inst(inst: &Instruction) -> String {
    let mut formatter = IntelFormatter::new();
    let mut s = String::new();
    formatter.format(inst, &mut s);
    s
}

/// Verifies that every emitted instruction is in the constant-time allowlist
/// and that memory operands use a register base, a pool relocation, or a verified public index.
pub fn verify_ct(
    symbol: &str,
    insts: &[Instruction],
    allow_branches: bool,
    allowed_call_indices: &[usize],
    constants: &[ConstantReloc],
    indexed_accesses: &[usize],
) -> Result<()> {
    for (idx, inst) in insts.iter().enumerate() {
        if inst.code() == Code::Zero_bytes {
            continue;
        }
        let m = inst.mnemonic();
        let branch_ok = allow_branches
            && matches!(
                m,
                Mnemonic::Jmp
                    | Mnemonic::Je
                    | Mnemonic::Jne
                    | Mnemonic::Jl
                    | Mnemonic::Jle
                    | Mnemonic::Jg
                    | Mnemonic::Jge
                    | Mnemonic::Jb
                    | Mnemonic::Jbe
                    | Mnemonic::Ja
                    | Mnemonic::Jae
            );
        let call_ok = m == Mnemonic::Call && allowed_call_indices.contains(&idx);
        let cmov_ok = is_cmov_mnemonic(m);
        if !is_ct_mnemonic(m) && !branch_ok && !call_ok && !cmov_ok {
            return Err(CodegenError::NonConstantTimeInstruction {
                symbol: symbol.to_string(),
                inst: format_inst(inst),
            });
        }

        if cmov_ok {
            for i in 0..inst.op_count() {
                if inst.op_kind(i) != OpKind::Register {
                    return Err(CodegenError::UnsafeMemoryOperand {
                        symbol: symbol.to_string(),
                        inst: format_inst(inst),
                    });
                }
            }
        }

        if inst.mnemonic() != Mnemonic::Lea {
            for i in 0..inst.op_count() {
                if inst.op_kind(i) == OpKind::Memory {
                    let index_ok = inst.memory_index() == Register::None || indexed_accesses.contains(&idx);
                    let base_ok = match inst.memory_base() {
                        Register::None => false,
                        Register::RIP | Register::EIP => constants.iter().any(|r| r.insn_idx == idx),
                        _ => true,
                    };
                    if !index_ok || !base_ok {
                        return Err(CodegenError::UnsafeMemoryOperand {
                            symbol: symbol.to_string(),
                            inst: format_inst(inst),
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_x86::MemoryOperand;

    #[test]
    fn cmov_rr_is_allowed() {
        let inst = Instruction::with2(Code::Cmovne_r64_rm64, Register::RAX, Register::RSI).unwrap();
        assert!(verify_ct("test_fn", &[inst], false, &[], &[], &[]).is_ok());
    }

    #[test]
    fn cmov_mem_is_rejected() {
        let mem = MemoryOperand::with_base(Register::RDI);
        let inst = Instruction::with2(Code::Cmovne_r64_rm64, Register::RAX, mem).unwrap();
        let err = verify_ct("test_fn", &[inst], false, &[], &[], &[]).unwrap_err();
        assert!(matches!(err, CodegenError::UnsafeMemoryOperand { .. }));
    }
}
