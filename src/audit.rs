use iced_x86::{
    Code, Decoder, DecoderOptions, Formatter, Instruction, IntelFormatter, OpKind, Register,
};

use crate::error::{CodegenError, Result};
use crate::features::TargetFeatures;
use crate::forms::{Form, form};
use crate::regalloc::EmittedCode;

fn format_inst(inst: &Instruction) -> String {
    let mut s = String::new();
    IntelFormatter::new().format(inst, &mut s);
    format!("{:#x}: {s} ({:?})", inst.ip(), inst.code())
}

pub fn verify_ct(symbol: &str, emitted: &EmittedCode, allow_branches: bool, features: TargetFeatures) -> Result<()> {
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
        if let Some(feature) = inst.cpuid_features().iter().find(|&&f| !features.supports(f)) {
            return Err(CodegenError::MissingFeature {
                feature: format!("{feature:?}"),
                inst: format_inst(&inst),
                symbol: symbol.into(),
            });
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

    fn verify_ct(symbol: &str, emitted: &EmittedCode, branches: bool) -> Result<()> {
        let features = TargetFeatures { avx: true, avx512f: true, avx512vl: true, ..Default::default() };
        super::verify_ct(symbol, emitted, branches, features)
    }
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
    fn count_instructions_require_the_feature_and_register_operands() {
        let features = TargetFeatures { popcnt: true, ..Default::default() };
        let popcnt = emitted(&[0xf3, 0x48, 0x0f, 0xb8, 0xc7]);
        assert!(matches!(
            super::verify_ct("test", &popcnt, false, TargetFeatures::default()),
            Err(CodegenError::MissingFeature { .. })
        ));
        super::verify_ct("test", &popcnt, false, features).unwrap();
        let memory = emitted(&[0xf3, 0x48, 0x0f, 0xb8, 0x07]);
        assert!(matches!(
            super::verify_ct("test", &memory, false, features),
            Err(CodegenError::UnsafeMemoryOperand { .. })
        ));
    }

    #[test]
    fn forbidden_forms_and_prefixes() {
        for (name, bytes) in [
            ("div", &[0x48, 0xf7, 0xf1][..]),
            ("rol rax, cl", &[0x48, 0xd3, 0xc0]),
            ("ror eax, cl", &[0xd3, 0xc8]),
            ("shl rax, cl", &[0x48, 0xd3, 0xe0]),
            ("shr eax, cl", &[0xd3, 0xe8]),
            ("sar rax, cl", &[0x48, 0xd3, 0xf8]),
            ("shlx rax, [rdi], rsi", &[0xc4, 0xe2, 0xc9, 0xf7, 0x07]),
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
