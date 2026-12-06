use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

use iced_x86::{Formatter, IntelFormatter, MemorySizeOptions, Mnemonic};
use object::write::{Object, Relocation, StandardSection, Symbol, SymbolId, SymbolSection};
use object::{
    Architecture, BinaryFormat, Endianness, RelocationEncoding, RelocationFlags, RelocationKind,
    SectionKind, SymbolFlags, SymbolKind, SymbolScope,
};

use crate::error::{CodegenError, Result};
use crate::lower::LoweredFn;

pub fn write_object(funcs: &[LoweredFn], path: &Path) -> Result<()> {
    let mut obj = Object::new(BinaryFormat::Elf, Architecture::X86_64, Endianness::Little);
    let text = obj.section_id(StandardSection::Text);
    let mut sym_ids: HashMap<&str, SymbolId> = HashMap::new();
    let mut fn_offsets: Vec<u64> = Vec::with_capacity(funcs.len());
    for f in funcs {
        let offset = obj.append_section_data(text, &f.code, 16);
        fn_offsets.push(offset);
        let id = obj.add_symbol(Symbol {
            name: f.symbol.as_bytes().to_vec(),
            value: offset,
            size: f.code.len() as u64,
            kind: SymbolKind::Text,
            scope: SymbolScope::Dynamic,
            weak: false,
            section: SymbolSection::Section(text),
            flags: SymbolFlags::None,
        });
        sym_ids.insert(f.symbol.as_str(), id);
    }
    for (f, &fn_off) in funcs.iter().zip(&fn_offsets) {
        for reloc in &f.relocs {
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
    }
    obj.add_section(Vec::new(), b".note.GNU-stack".to_vec(), SectionKind::Linker);
    let bytes = obj.write()?;
    std::fs::write(path, bytes).map_err(|source| CodegenError::WriteFile {
        path: path.to_path_buf(),
        source,
    })
}

pub fn assembly_text(funcs: &[LoweredFn]) -> Result<String> {
    let mut formatter = IntelFormatter::new();
    let opts = formatter.options_mut();
    opts.set_space_after_operand_separator(true);
    opts.set_hex_prefix("0x");
    opts.set_hex_suffix("");
    opts.set_uppercase_hex(false);
    opts.set_memory_size_options(MemorySizeOptions::Always);
    let mut out = String::from("\t.intel_syntax noprefix\n\t.text\n");
    for f in funcs {
        let sym = &f.symbol;
        writeln!(out, "\t.globl\t{sym}\n\t.type\t{sym},@function\n{sym}:")?;
        for (idx, inst) in f.insts.iter().enumerate() {
            if inst.mnemonic() == Mnemonic::Call
                && let Some(reloc) = f.relocs.iter().find(|r| r.insn_idx == idx)
            {
                writeln!(out, "\tcall\t{}", reloc.target)?;
                continue;
            }
            let mut line = String::new();
            formatter.format(inst, &mut line);
            writeln!(out, "\t{line}")?;
        }
        writeln!(out, "\t.size\t{sym}, .-{sym}")?;
    }
    out.push_str("\t.section\t.note.GNU-stack,\"\",@progbits\n");
    Ok(out)
}
