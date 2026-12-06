use std::path::Path;
use std::process::{Command, Output};

use libtest_mimic::Failed;

use crate::support::{Fixture, MANIFEST_DIR, RUSTC_FLAGS, TIMECOP_CFG, run};

const MEMCHECK_ERROR: i32 = 97;

fn memcheck(dir: &Path, mut driver: Command) -> Result<Output, Failed> {
    let hooks = dir.join("memcheck.o");
    let cc = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
    run(Command::new(cc)
        .args(["-c", "-g"])
        .arg(Path::new(MANIFEST_DIR).join("tests/support/timecop/memcheck.c"))
        .arg("-o")
        .arg(&hooks))?;

    let exe = dir.join("timecop");
    run(driver
        .arg("-Cdebuginfo=1")
        .arg(format!("-Clink-arg={}", hooks.display()))
        .arg("-o")
        .arg(&exe))?;

    let valgrind = std::env::var_os("VALGRIND").unwrap_or_else(|| "valgrind".into());
    Command::new(&valgrind)
        .args(["--tool=memcheck", "--leak-check=no", "--quiet"])
        .arg(format!("--error-exitcode={MEMCHECK_ERROR}"))
        .arg(&exe)
        .output()
        .map_err(|err| format!("running {valgrind:?}: {err}").into())
}

pub fn check_fixture(fixture: &Fixture, backend: &Path) -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let dir = tmp.path();
    fixture.compile_lib(dir, Some(backend), "link")?;
    let output = memcheck(dir, fixture.driver(dir, TIMECOP_CFG))?;
    if output.status.success() {
        return Ok(());
    }
    Err(format!("Memcheck returned {}\n{}", output.status, String::from_utf8_lossy(&output.stderr)).into())
}

pub fn check_control() -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let mut driver = Command::new("rustc");
    driver
        .args(RUSTC_FLAGS)
        .arg("--crate-name=timecop_control")
        .arg(Path::new(MANIFEST_DIR).join("tests/support/timecop/control.rs"));
    let output = memcheck(tmp.path(), driver)?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    if output.status.code() == Some(MEMCHECK_ERROR)
        && stderr.contains("Use of uninitialised value")
        && stderr.contains("timecop_control::main")
    {
        return Ok(());
    }
    Err(format!("expected Memcheck to flag the secret-dependent address, got {}\n{stderr}", output.status).into())
}
