use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use iced_x86::{Code, Formatter, IntelFormatter, MemorySizeOptions, Mnemonic};
use object::write::{Object, Relocation, StandardSection, Symbol, SymbolId, SymbolSection};
use object::{
    Architecture, BinaryFormat, Endianness, RelocationEncoding, RelocationFlags, RelocationKind,
    SectionKind, SymbolFlags, SymbolKind, SymbolScope,
};

use crate::error::{CodegenError, Result};
use crate::lower::{OptimizedFn, ScalarAbi};
use crate::regalloc::VectorConstant;

struct LoweredFn {
    symbol: String,
    emitted: crate::regalloc::EmittedCode,
}

pub const ABI: ScalarAbi = ScalarAbi {
    arg_regs: 6,
    pair_align: 1,
    indirect_result: 0,
    returns_pointer: true,
};

pub fn emit(funcs: Vec<OptimizedFn>, path: &Path, want_asm: bool) -> Result<Option<String>> {
    let mut lowered = Vec::new();
    for OptimizedFn { symbol, ir, features } in funcs {
        let emitted = crate::regalloc::allocate_and_emit(&ir, features)?;
        crate::audit::verify_ct(&symbol, &emitted, !ir.is_single_block(), features)?;
        lowered.push(LoweredFn { symbol, emitted });
    }
    write_object(&lowered, path)?;
    want_asm.then(|| assembly_text(&lowered)).transpose()
}

fn constant_pool(funcs: &[LoweredFn]) -> Vec<VectorConstant> {
    let mut pool: Vec<_> = funcs.iter().flat_map(|f| f.emitted.constants.iter().map(|r| r.constant)).collect();
    pool.sort_unstable();
    pool.dedup();
    pool
}

fn write_object(funcs: &[LoweredFn], path: &Path) -> Result<()> {
    let mut obj = Object::new(BinaryFormat::Elf, Architecture::X86_64, Endianness::Little);
    let text = obj.section_id(StandardSection::Text);
    let mut sym_ids: HashMap<&str, SymbolId> = HashMap::new();
    let mut fn_offsets: Vec<u64> = Vec::with_capacity(funcs.len());
    for f in funcs {
        let offset = obj.append_section_data(text, &f.emitted.code, 16);
        fn_offsets.push(offset);
        let id = obj.add_symbol(Symbol {
            name: f.symbol.as_bytes().to_vec(),
            value: offset,
            size: f.emitted.code.len() as u64,
            kind: SymbolKind::Text,
            scope: SymbolScope::Dynamic,
            weak: false,
            section: SymbolSection::Section(text),
            flags: SymbolFlags::None,
        });
        sym_ids.insert(f.symbol.as_str(), id);
    }
    let pool = constant_pool(funcs);
    let mut data = None;
    let mut constant_offsets = Vec::new();
    if !pool.is_empty() {
        let section = obj.section_id(StandardSection::ReadOnlyData);
        for constant in &pool {
            let size = (constant.bits / 8) as usize;
            let bytes = constant.lanes.map(u64::to_le_bytes).concat().repeat(size.div_ceil(16));
            constant_offsets.push(obj.append_section_data(section, &bytes[..size], size as u64));
        }
        data = Some(obj.section_symbol(section));
    }
    for (f, &fn_off) in funcs.iter().zip(&fn_offsets) {
        for reloc in &f.emitted.relocs {
            let symbol = sym_ids[reloc.target.as_str()];
            obj.add_relocation(
                text,
                Relocation {
                    offset: fn_off + reloc.offset,
                    symbol,
                    addend: -4,
                    flags: RelocationFlags::Generic {
                        kind: RelocationKind::PltRelative,
                        encoding: RelocationEncoding::X86Branch,
                        size: 32,
                    },
                },
            )?;
        }
        for reloc in &f.emitted.constants {
            let idx = pool.binary_search(&reloc.constant).unwrap();
            obj.add_relocation(
                text,
                Relocation {
                    offset: fn_off + reloc.offset,
                    symbol: data.unwrap(),
                    addend: constant_offsets[idx] as i64 - 4,
                    flags: RelocationFlags::Generic {
                        kind: RelocationKind::Relative,
                        encoding: RelocationEncoding::Generic,
                        size: 32,
                    },
                },
            )?;
        }
    }
    obj.add_section(Vec::new(), b".note.GNU-stack".to_vec(), SectionKind::Linker);
    let bytes = obj.write()?;
    std::fs::write(path, bytes).map_err(|source| CodegenError::WriteFile {
        path: path.to_path_buf(),
        source,
    })
}

fn assembly_text(funcs: &[LoweredFn]) -> Result<String> {
    let mut formatter = IntelFormatter::new();
    let opts = formatter.options_mut();
    opts.set_space_after_operand_separator(true);
    opts.set_hex_prefix("0x");
    opts.set_hex_suffix("");
    opts.set_uppercase_hex(false);
    opts.set_rip_relative_addresses(true);
    opts.set_memory_size_options(MemorySizeOptions::Always);
    let mut out = String::from("\t.intel_syntax noprefix\n\t.text\n");
    let pool = constant_pool(funcs);
    for f in funcs {
        let sym = &f.symbol;
        writeln!(out, "\t.globl\t{sym}\n\t.type\t{sym},@function\n{sym}:")?;
        for (idx, inst) in f.emitted.insts.iter().enumerate() {
            if inst.code() == Code::Zero_bytes {
                continue;
            }
            if inst.mnemonic() == Mnemonic::Call
                && let Some(reloc) = f.emitted.relocs.iter().find(|r| r.insn_idx == idx)
            {
                writeln!(out, "\tcall\t{}", reloc.target)?;
                continue;
            }
            let mut line = String::new();
            formatter.format(inst, &mut line);
            if let Some(reloc) = f.emitted.constants.iter().find(|r| r.insn_idx == idx) {
                let pool_idx = pool.binary_search(&reloc.constant).unwrap();
                line = line.replace("[rip]", &format!("[rip + .Lcrypto_const{pool_idx}]"));
            }
            if f.emitted.scrub_indices.contains(&idx) {
                writeln!(out, "\t{line}\t# no-residue")?;
            } else {
                writeln!(out, "\t{line}")?;
            }
        }
        writeln!(out, "\t.size\t{sym}, .-{sym}")?;
    }
    if !pool.is_empty() {
        out.push_str("\t.section\t.rodata\n");
        for (idx, constant) in pool.iter().enumerate() {
            writeln!(out, "\t.balign\t{}\n.Lcrypto_const{idx}:", constant.bits / 8)?;
            let [lo, hi] = constant.lanes;
            if constant.bits == 32 {
                writeln!(out, "\t.long\t0x{:08x}", lo as u32)?;
            } else {
                for _ in 0..constant.bits / 128 {
                    writeln!(out, "\t.quad\t0x{lo:016x}, 0x{hi:016x}")?;
                }
            }
        }
    }
    out.push_str("\t.section\t.note.GNU-stack,\"\",@progbits\n");
    Ok(out)
}
