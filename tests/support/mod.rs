#![allow(dead_code, reason = "each test binary uses a different subset")]

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

pub const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");
pub const CRATE_NAME: &str = "fixture";
pub const DRIVER_CFG: &str = "ct_driver";
pub const TIMECOP_CFG: &str = "ct_timecop";

pub const RUSTC_FLAGS: &[&str] = &[
    "--edition=2024",
    "-Copt-level=3",
    "-Ccodegen-units=1",
    "-Zcross-crate-inline-threshold=never",
    "--check-cfg=cfg(ct_driver,ct_timecop)",
];

#[derive(Clone)]
pub struct Fixture {
    pub name: String,
    pub path: PathBuf,
}

fn corpus_paths() -> &'static [PathBuf] {
    static PATHS: OnceLock<Vec<PathBuf>> = OnceLock::new();
    PATHS.get_or_init(|| {
        let output = run(Command::new("cargo")
            .current_dir(MANIFEST_DIR)
            .args(["build", "--release", "--locked", "--message-format=json"])
            .args(["--manifest-path", "tests/corpus/Cargo.toml", "--target-dir"])
            .arg(cache_root().join("corpus")))
            .expect("build corpus dependencies");
        let mut paths = Vec::new();
        for line in std::str::from_utf8(&output.stdout).unwrap().lines() {
            let message: serde_json::Value = serde_json::from_str(line).unwrap();
            if message["reason"] == "compiler-artifact" {
                let file = Path::new(message["filenames"][0].as_str().unwrap());
                paths.push(file.parent().unwrap().to_owned());
            }
        }
        paths.sort();
        paths.dedup();
        paths
    })
}

impl Fixture {
    pub fn source(&self) -> String {
        std::fs::read_to_string(&self.path).expect("read fixture")
    }

    pub fn supports_aarch64(&self) -> bool {
        matches!(self.name.as_str(),
            "argon2_blamka" | "ascon_perm_round" | "ascon_sbox" | "blake2b_g" | "blake2s_g"
            | "bmi2_shifts" | "chacha20_qr" | "ct_arith" | "ct_const_div" | "ct_multilimb"
            | "ct_scalar_opt" | "ct_select" | "ct_u128" | "scalar_abi" | "sha256_round" | "siphash_round" | "subtle_ct"
        )
    }

    pub fn compile_aarch64(&self, out: &Path, backend: &Path) -> Result<(), String> {
        run(self.rustc(out)
            .args(["--target=aarch64-unknown-linux-gnu", "--crate-type=rlib", "--emit=link,asm"])
            .arg(format!("-Zcodegen-backend={}", backend.display())))?;
        Ok(())
    }

    pub fn uses_corpus(&self) -> bool {
        self.name.starts_with("crate_")
    }

    pub fn has_driver(&self) -> bool {
        self.source().contains(&format!("#[cfg({DRIVER_CFG})]"))
    }

    pub fn has_timecop_driver(&self) -> bool {
        self.source().contains(&format!("#[cfg({TIMECOP_CFG})]"))
    }

    pub fn rustc(&self, out: &Path) -> Command {
        let mut cmd = Command::new("rustc");
        cmd.current_dir(MANIFEST_DIR)
            .args(RUSTC_FLAGS)
            .arg(format!("--crate-name={CRATE_NAME}"))
            .arg("--out-dir")
            .arg(out)
            .arg(&self.path);
        if self.uses_corpus() {
            cmd.args(["--extern", "corpus"]);
            for path in corpus_paths() {
                cmd.arg("-L").arg(path);
            }
        }
        cmd
    }

    /// `backend: None` compiles with stock rustc (LLVM).
    pub fn compile_lib(&self, out: &Path, backend: Option<&Path>, emit: &str) -> Result<(), String> {
        let mut cmd = self.rustc(out);
        cmd.args(["--crate-type=rlib", &format!("--emit={emit}")]);
        match self.name.as_str() {
            "ascon_sbox" | "ascon_perm_round" | "sha256_round" => {
                cmd.arg("-Ctarget-feature=+bmi1,+bmi2");
            }
            "indexed_address" | "ct_vec_loop" | "ct_endian_lookup" => {
                cmd.arg("-Ctarget-feature=+avx2");
            }
            "ct_u128" | "bmi2_shifts" => {
                cmd.arg("-Ctarget-feature=+bmi2");
            }
            _ => {}
        }
        match backend {
            Some(backend) => cmd.arg(format!("-Zcodegen-backend={}", backend.display())),
            None => cmd.arg("-Cllvm-args=-x86-asm-syntax=intel"),
        };
        run(&mut cmd).map(drop)
    }

    pub fn driver(&self, out: &Path, cfg: &str) -> Command {
        let mut cmd = self.rustc(out);
        let rlib = out.join(format!("lib{CRATE_NAME}.rlib"));
        cmd.args(["--crate-type=bin", "--cfg", cfg, "-Adead_code", "--extern"])
            .arg(format!("{CRATE_NAME}={}", rlib.display()));
        cmd
    }

    pub fn compile_driver(&self, out: &Path) -> Result<PathBuf, String> {
        let driver = out.join("driver");
        std::fs::create_dir_all(&driver).map_err(|e| e.to_string())?;
        let exe = driver.join(CRATE_NAME);
        run(self.driver(out, DRIVER_CFG).arg("-o").arg(&exe))?;
        Ok(exe)
    }
}

pub fn fixtures() -> Vec<Fixture> {
    let root = Path::new(MANIFEST_DIR).join("tests/fixtures");
    let mut fixtures: Vec<_> = std::fs::read_dir(&root)
        .expect("read tests/fixtures")
        .map(|entry| entry.expect("fixture entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| Fixture { name: path.file_stem().unwrap().to_string_lossy().into_owned(), path })
        .collect();
    fixtures.sort_by(|a, b| a.name.cmp(&b.name));
    fixtures
}

pub fn backend() -> PathBuf {
    let name = format!("{DLL_PREFIX}rustc_codegen_crypto{DLL_SUFFIX}");
    let exe = std::env::current_exe().expect("current test executable");
    exe.ancestors()
        .map(|dir| dir.join(&name))
        .find(|candidate| candidate.exists())
        .unwrap_or_else(|| panic!("{name} not found above {}", exe.display()))
}

pub fn run(cmd: &mut Command) -> Result<Output, String> {
    let out = cmd.output().map_err(|e| format!("spawning {cmd:?}: {e}"))?;
    if out.status.success() {
        return Ok(out);
    }
    Err(format!(
        "{cmd:?} failed with {}\n{}{}",
        out.status,
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

pub fn filecheck(checks: &Path, prefix: &str, input: &Path) -> Result<(), String> {
    let filecheck = std::env::var("FILECHECK").unwrap_or_else(|_| "FileCheck".into());
    run(Command::new(filecheck)
        .arg(checks)
        .arg(format!("--check-prefix={prefix}"))
        .arg("--input-file")
        .arg(input)
        .arg("--dump-input=fail"))
    .map(drop)
}

pub fn cache_root() -> PathBuf {
    std::env::var_os("CT_TEST_CACHE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_TARGET_TMPDIR")).join("test-cache"))
}

/// Hash of everything outside the fixture that can change compiled output.
pub fn toolchain_key() -> u64 {
    static KEY: OnceLock<u64> = OnceLock::new();
    *KEY.get_or_init(|| {
        let mut hasher = std::hash::DefaultHasher::new();
        Command::new("rustc")
            .current_dir(MANIFEST_DIR)
            .arg("-vV")
            .output()
            .map(|out| out.stdout)
            .unwrap_or_default()
            .hash(&mut hasher);
        RUSTC_FLAGS.hash(&mut hasher);
        let mut env: Vec<_> =
            std::env::vars().filter(|(k, _)| k.starts_with("RUST") && k != "RUST_BACKTRACE").collect();
        env.sort();
        env.hash(&mut hasher);
        hasher.finish()
    })
}

pub fn backend_key(backend: &Path) -> u64 {
    static KEY: OnceLock<u64> = OnceLock::new();
    *KEY.get_or_init(|| {
        let mut hasher = std::hash::DefaultHasher::new();
        std::fs::read(backend).expect("read backend dylib").hash(&mut hasher);
        hasher.finish()
    })
}

/// Reuses `dir` when its stamp matches `key`; otherwise rebuilds it in a temporary
/// sibling and renames it into place, so an interrupted build never looks fresh.
pub fn cached_dir(dir: &Path, key: &str, build: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let stamp = dir.join(".stamp");
    if std::fs::read_to_string(&stamp).is_ok_and(|stored| stored == key) {
        return Ok(());
    }
    let parent = dir.parent().expect("cache dir has a parent");
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(format!(
        ".{}.tmp-{}",
        dir.file_name().unwrap().to_string_lossy(),
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    if let Err(e) = build(&tmp) {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(e);
    }
    std::fs::write(tmp.join(".stamp"), key).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(dir);
    std::fs::rename(&tmp, dir).map_err(|e| format!("rename {} to {}: {e}", tmp.display(), dir.display()))
}
