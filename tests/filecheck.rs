mod support;

use std::path::Path;
use std::process::Command;

use libtest_mimic::{Arguments, Failed, Trial};
use support::{CRATE_NAME, MANIFEST_DIR, Fixture, filecheck, run};

fn check(fixture: &Fixture, backend: &Path) -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let out = tmp.path();
    fixture.compile_lib(out, Some(backend), "link,asm")?;
    let asm = out.join(format!("{CRATE_NAME}.s"));

    if let Some(dump) = std::env::var_os("CT_FILECHECK_DUMP") {
        let dump = Path::new(&dump);
        std::fs::copy(&asm, dump.join(format!("{}.s", fixture.name)))?;
        let llvm = out.join("llvm");
        fixture.compile_lib(&llvm, None, "asm")?;
        let rustc_asm = llvm.join(format!("{CRATE_NAME}.s"));
        std::fs::copy(rustc_asm, dump.join(format!("{}.rustc.s", fixture.name)))?;
        return Ok(());
    }

    filecheck(&fixture.path, "X86_64", &asm)?;
    let source = fixture.source();
    if source.lines().any(|l| l.trim_start().starts_with("// X86_64_BOTH:")) {
        let llvm = out.join("llvm");
        fixture.compile_lib(&llvm, None, "asm")?;
        filecheck(&fixture.path, "X86_64_BOTH", &asm)?;
        filecheck(&fixture.path, "X86_64_BOTH", &llvm.join(format!("{CRATE_NAME}.s")))?;
    }
    if source.lines().any(|l| l.trim_start().starts_with("// X86_64_CT")) {
        filecheck(&fixture.path, "X86_64_CT", &asm)?;
    }
    run(Command::new("as").arg(&asm).arg("-o").arg(out.join("reassembled.o")))?;
    Ok(())
}

fn check_aarch64(fixture: &Fixture, backend: &Path) -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let out = tmp.path();
    fixture.compile_aarch64(out, backend)?;
    let asm = out.join(format!("{CRATE_NAME}.s"));
    if let Some(dump) = std::env::var_os("CT_FILECHECK_DUMP") {
        let dump = Path::new(&dump);
        std::fs::copy(&asm, dump.join(format!("{}.aarch64.s", fixture.name)))?;
        let llvm = out.join("llvm");
        run(fixture.rustc(&llvm)
            .args(["--target=aarch64-unknown-linux-gnu", "--crate-type=rlib", "--emit=asm"]))?;
        std::fs::copy(llvm.join(format!("{CRATE_NAME}.s")), dump.join(format!("{}.aarch64.rustc.s", fixture.name)))?;
        return Ok(());
    }
    filecheck(&fixture.path, "AARCH64", &asm)?;
    Ok(())
}

fn check_reject(name: &str, expected_err: &str, backend: &Path, arm: bool) -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let path = Path::new(MANIFEST_DIR).join("tests/fixtures/reject").join(format!("{name}.rs"));
    let fixture = Fixture { name: name.into(), path };
    let result = if arm {
        fixture.compile_aarch64(tmp.path(), backend)
    } else {
        fixture.compile_lib(tmp.path(), Some(backend), "link")
    };
    match result {
        Err(err) if err.contains(expected_err) => Ok(()),
        Err(err) => Err(err.into()),
        Ok(()) => Err(format!("backend accepted rejected fixture `{name}`").into()),
    }
}

fn main() {
    let args = Arguments::from_args();
    let backend = support::backend();
    let mut trials = Vec::new();
    for fixture in support::fixtures() {
        if fixture.supports_aarch64() {
            let backend = backend.clone();
            let arm = fixture.clone();
            trials.push(Trial::test(format!("aarch64::{}", arm.name), move || check_aarch64(&arm, &backend)));
        }
        let backend = backend.clone();
        trials.push(Trial::test(format!("x86_64::{}", fixture.name), move || check(&fixture, &backend)));
    }
    let secret_address = "memory address or pointer argument depends on secret data";
    for (name, expected_err) in [
        ("secret_index", secret_address),
        ("secret_base", secret_address),
        ("secret_base_after_index", secret_address),
        ("secret_indirect_load", secret_address),
        ("secret_indirect_store", secret_address),
        ("secret_indirect_vector_load", secret_address),
        ("secret_indirect_vector_store", secret_address),
        ("non_ct_callee", "without `#[crypto::constant_time]`"),
        ("no_branches", "branches are forbidden"),
        ("black_box_branch", "secret-dependent branch violates constant-time execution"),
        ("secret_branch_attr", "secret-dependent branch violates constant-time execution"),
        ("runtime_div", "division is not lowered"),
    ] {
        for arch in ["x86_64", "aarch64"] {
            if arch == "aarch64" && name.contains("vector") {
                continue;
            }
            let backend = backend.clone();
            trials.push(Trial::test(format!("{arch}::reject::{name}"), move || {
                check_reject(name, expected_err, &backend, arch == "aarch64")
            }));
        }
    }
    libtest_mimic::run(&args, trials).exit();
}
