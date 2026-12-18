mod support;
#[path = "support/timecop.rs"]
mod timecop;

use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;

use libtest_mimic::{Arguments, Failed, Trial};
use support::Fixture;

const CACHE_VERSION: u32 = 2;
const MAX_REPORTED_LINES: usize = 10;

struct Run {
    status: String,
    stdout: String,
    stderr: String,
}

/// Builds the fixture's lib with `backend` (or stock rustc for `None`), links the
/// LLVM-built driver against it and runs it; the build and the run are cached.
fn build_and_run(fixture: &Fixture, backend: Option<&Path>) -> Result<Run, String> {
    let variant = if backend.is_some() { "crypto" } else { "rustc" };
    let dir = support::cache_root().join("differential").join(&fixture.name).join(variant);

    let mut hasher = std::hash::DefaultHasher::new();
    fixture.source().hash(&mut hasher);
    if fixture.uses_corpus() {
        include_str!("corpus/Cargo.toml").hash(&mut hasher);
        include_str!("corpus/Cargo.lock").hash(&mut hasher);
        include_str!("corpus/lib.rs").hash(&mut hasher);
    }
    let key = format!(
        "v{CACHE_VERSION} toolchain={:016x} source={:016x} backend={}",
        support::toolchain_key(),
        hasher.finish(),
        backend.map_or("none".into(), |b| format!("{:016x}", support::backend_key(b))),
    );

    support::cached_dir(&dir, &key, |out| {
        fixture.compile_lib(out, backend, "link")?;
        let exe = fixture.compile_driver(out)?;
        let run = Command::new(&exe).output().map_err(|e| format!("running {}: {e}", exe.display()))?;
        let write = |name: &str, bytes: &[u8]| std::fs::write(out.join(name), bytes).map_err(|e| e.to_string());
        write("status", run.status.to_string().as_bytes())?;
        write("stdout", &run.stdout)?;
        write("stderr", &run.stderr)
    })?;

    let read = |name: &str| std::fs::read_to_string(dir.join(name)).map_err(|e| e.to_string());
    Ok(Run { status: read("status")?, stdout: read("stdout")?, stderr: read("stderr")? })
}

fn differential_aarch64(fixture: &Fixture, backend: &Path) -> Result<(), Failed> {
    let tmp = tempfile::tempdir()?;
    let out = tmp.path();
    let exe = out.join("driver");
    fixture.compile_aarch64(out, backend)?;
    support::run(fixture.driver(out, support::DRIVER_CFG)
        .args(["--target=aarch64-unknown-linux-gnu", "-Clinker=aarch64-linux-gnu-gcc"])
        .arg("-o").arg(&exe))?;
    let actual = support::run(Command::new("qemu-aarch64")
        .args(["-L", "/usr/aarch64-linux-gnu"]).arg(&exe))?;
    let oracle = build_and_run(fixture, None)?;
    if oracle.stdout.as_bytes() != actual.stdout {
        return Err("AArch64 output differs from native rustc".into());
    }
    Ok(())
}

fn differential(fixture: &Fixture, backend: &Path) -> Result<(), Failed> {
    let oracle = build_and_run(fixture, None)?;
    let ours = build_and_run(fixture, Some(backend))?;
    if oracle.status == ours.status && oracle.stdout == ours.stdout {
        return Ok(());
    }
    let mut report = format!(
        "rustc_codegen_crypto disagrees with stock rustc\n  rustc:  {}\n  crypto: {}\n",
        oracle.status, ours.status
    );
    let (expected, actual): (Vec<_>, Vec<_>) = (oracle.stdout.lines().collect(), ours.stdout.lines().collect());
    let differing = (0..expected.len().max(actual.len()))
        .filter(|&i| expected.get(i) != actual.get(i))
        .collect::<Vec<_>>();
    for &i in differing.iter().take(MAX_REPORTED_LINES) {
        let line = |lines: &[&str]| lines.get(i).copied().unwrap_or("<missing>").to_owned();
        report += &format!("stdout line {}:\n  rustc:  {}\n  crypto: {}\n", i + 1, line(&expected), line(&actual));
    }
    if differing.len() > MAX_REPORTED_LINES {
        report += &format!("... and {} more differing lines\n", differing.len() - MAX_REPORTED_LINES);
    }
    if !ours.stderr.is_empty() {
        report += &format!("crypto stderr:\n{}", ours.stderr);
    }
    Err(report.into())
}

fn main() {
    let args = Arguments::from_args();
    let backend: PathBuf = support::backend();
    let run_timecop = std::env::var_os("TIMECOP").is_some();
    let mut trials = Vec::new();
    if run_timecop {
        trials.push(Trial::test("timecop::secret_index_control", timecop::check_control));
    }
    for fixture in support::fixtures() {
        if std::env::var_os("CT_QEMU").is_some() && fixture.supports_aarch64() && fixture.has_driver() {
            let backend = backend.clone();
            let arm = fixture.clone();
            trials.push(Trial::test(format!("aarch64::{}", arm.name), move || differential_aarch64(&arm, &backend)));
        }
        let name = fixture.name.clone();
        let has_timecop = fixture.has_timecop_driver();
        let has_driver = fixture.has_driver();
        let backend = backend.clone();
        trials.push(
            Trial::test(name, move || {
                if run_timecop && has_timecop {
                    timecop::check_fixture(&fixture, &backend)?;
                }
                if has_driver {
                    differential(&fixture, &backend)?;
                }
                Ok(())
            })
            .with_ignored_flag(!has_driver && (!run_timecop || !has_timecop)),
        );
    }
    libtest_mimic::run(&args, trials).exit();
}
