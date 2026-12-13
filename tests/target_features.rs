mod support;

use std::fs;

fn compile(source: &str, flags: &[&str]) -> Result<String, String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shift.rs");
    fs::write(&path, source).unwrap();
    let fixture = support::Fixture {
        name: "shift".into(),
        path,
    };
    let mut cmd = fixture.rustc(dir.path());
    cmd.args(["--crate-type=rlib", "--emit=asm"])
        .arg(format!("-Zcodegen-backend={}", support::backend().display()))
        .args(flags);
    support::run(&mut cmd)?;
    Ok(fs::read_to_string(dir.path().join("fixture.s")).unwrap())
}

const SHIFT: &str = "pub fn shift(x: u64, count: u32) -> u64 { x << count }";

#[test]
fn variable_shift_requires_bmi2() {
    for flags in [
        &[][..],
        &["-Ctarget-feature=+bmi1"],
        &["-Ctarget-cpu=znver4", "-Ctarget-feature=-bmi2"],
    ] {
        let err = compile(SHIFT, flags).unwrap_err();
        assert!(err.contains("variable shifts require BMI2"), "{err}");
        assert!(err.contains("-Ctarget-feature=+bmi2"), "{err}");
    }
}

#[test]
fn cpu_and_feature_selection() {
    for flag in [
        "-Ctarget-feature=+bmi2",
        "-Ctarget-cpu=znver4",
        "-Ctarget-cpu=x86-64-v3",
    ] {
        let asm = compile(SHIFT, &[flag]).unwrap();
        assert!(asm.contains("shlx rax, rdi, rsi"), "{asm}");
        assert!(!asm.contains("and "), "{asm}");
    }
    let native = compile(SHIFT, &["-Ctarget-cpu=native"]);
    assert_eq!(native.is_ok(), is_x86_feature_detected!("bmi2"), "{native:?}");
}

#[test]
fn local_feature_and_immediate_shift() {
    let source = format!(
        "#[target_feature(enable = \"bmi2\")] {SHIFT}
         pub fn fixed(x: u64) -> u64 {{ x >> 7 }}"
    );
    let asm = compile(&source, &["-Ctarget-feature=-bmi2"]).unwrap();
    assert!(asm.contains("shlx "), "{asm}");
    assert!(asm.contains("shr rax, 7"), "{asm}");
}
