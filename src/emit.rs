use std::fmt::Write as _;
use std::path::Path;

use iced_x86::{Formatter, IntelFormatter, MemorySizeOptions};
use object::write::{Object, StandardSection, Symbol, SymbolSection};
use object::{Architecture, BinaryFormat, Endianness, SectionKind, SymbolFlags, SymbolKind, SymbolScope};

use crate::error::{CodegenError, Result};
use crate::lower::LoweredFn;

pub fn write_object(funcs: &[LoweredFn], path: &Path) -> Result<()> {
    let mut obj = Object::new(BinaryFormat::Elf, Architecture::X86_64, Endianness::Little);
    let text = obj.section_id(StandardSection::Text);
    for f in funcs {
        let offset = obj.append_section_data(text, &f.code, 16);
        obj.add_symbol(Symbol {
            name: f.symbol.as_bytes().to_vec(),
            value: offset,
            size: f.code.len() as u64,
            kind: SymbolKind::Text,
            scope: SymbolScope::Dynamic,
            weak: false,
            section: SymbolSection::Section(text),
            flags: SymbolFlags::None,
        });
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
        for inst in &f.insts {
            let mut line = String::new();
            formatter.format(inst, &mut line);
            writeln!(out, "\t{line}")?;
        }
        writeln!(out, "\t.size\t{sym}, .-{sym}")?;
    }
    out.push_str("\t.section\t.note.GNU-stack,\"\",@progbits\n");
    Ok(out)
}
