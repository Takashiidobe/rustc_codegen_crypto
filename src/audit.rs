use iced_x86::{Code, Formatter, Instruction, IntelFormatter, Mnemonic, OpKind, Register};

use crate::error::{CodegenError, Result};
use crate::regalloc::ConstantReloc;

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
            | Mnemonic::Sub
            | Mnemonic::Sbb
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
        let branch_ok = allow_branches && matches!(m, Mnemonic::Jmp | Mnemonic::Jne);
        let call_ok = m == Mnemonic::Call && allowed_call_indices.contains(&idx);
        if !is_ct_mnemonic(m) && !branch_ok && !call_ok {
            return Err(CodegenError::NonConstantTimeInstruction {
                symbol: symbol.to_string(),
                inst: format_inst(inst),
            });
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
