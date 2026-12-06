mod support;

use std::path::Path;
use std::process::Command;

use libtest_mimic::{Arguments, Failed, Trial};
use support::{CRATE_NAME, Fixture, filecheck, run};

fn check(fixture: &Fixture, backend: &Path) -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let out = tmp.path();
    fixture.compile_lib(out, Some(backend), "link,asm")?;
    let mir = out.join(format!("{CRATE_NAME}.mir"));
    let asm = out.join(format!("{CRATE_NAME}.s"));

    if let Some(dump) = std::env::var_os("CT_FILECHECK_DUMP") {
        let dump = Path::new(&dump);
        std::fs::copy(&mir, dump.join(format!("{}.mir", fixture.name)))?;
        std::fs::copy(&asm, dump.join(format!("{}.s", fixture.name)))?;
        let llvm = out.join("llvm");
        fixture.compile_lib(&llvm, None, "asm")?;
        let rustc_asm = llvm.join(format!("{CRATE_NAME}.s"));
        std::fs::copy(rustc_asm, dump.join(format!("{}.rustc.s", fixture.name)))?;
        return Ok(());
    }

    filecheck(&fixture.path, "MIR", &mir)?;
    filecheck(&fixture.path, "ASM", &asm)?;
    if fixture.source().lines().any(|l| l.trim_start().starts_with("// CT")) {
        filecheck(&fixture.path, "CT", &asm)?;
    }
    run(Command::new("as").arg(&asm).arg("-o").arg(out.join("reassembled.o")))?;
    Ok(())
}

fn main() {
    let args = Arguments::from_args();
    let backend = support::backend();
    let trials = support::fixtures()
        .into_iter()
        .map(|fixture| {
            let backend = backend.clone();
            Trial::test(fixture.name.clone(), move || check(&fixture, &backend))
        })
        .collect();
    libtest_mimic::run(&args, trials).exit();
}
