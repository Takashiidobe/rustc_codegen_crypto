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
fn variable_shift_falls_back_without_bmi2() {
    for flags in [
        &[][..],
        &["-Ctarget-feature=+bmi1"],
        &["-Ctarget-cpu=znver4", "-Ctarget-feature=-bmi2"],
    ] {
        let asm = compile(SHIFT, flags).unwrap();
        assert!(asm.contains("bt ") && asm.contains("cmovb "), "{asm}");
        assert!(!asm.contains("shlx ") && !asm.contains(", cl"), "{asm}");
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
    let native = compile(SHIFT, &["-Ctarget-cpu=native"]).unwrap();
    assert_eq!(
        native.contains("shlx "),
        is_x86_feature_detected!("bmi2"),
        "{native:?}"
    );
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

#[test]
fn bit_operations_across_targets() {
    let fixture = support::Fixture {
        name: "bit_ops".into(),
        path: "tests/support/bit_ops.rs".into(),
    };
    for cpu in ["x86-64", "x86-64-v3", "znver4", "native"] {
        let dir = tempfile::tempdir().unwrap();
        let mut cmd = fixture.rustc(dir.path());
        cmd.args(["--crate-type=rlib", "--emit=link,asm"])
            .arg(format!("-Zcodegen-backend={}", support::backend().display()))
            .arg(format!("-Ctarget-cpu={cpu}"));
        support::run(&mut cmd).unwrap();
        let asm = fs::read_to_string(dir.path().join("fixture.s")).unwrap();
        for line in asm.lines().filter(|l| l.ends_with(", cl")) {
            assert!(
                !matches!(
                    line.split_whitespace().next(),
                    Some("shl" | "shr" | "sar" | "rol" | "ror")
                ),
                "{line}"
            );
        }
        if cpu != "native" {
            for op in [
                "blsi", "blsr", "blsmsk", "bextr", "popcnt", "tzcnt", "lzcnt", "shlx", "shrx", "sarx",
                "vpsllvq", "vpsrlvq", "vpsravd",
            ] {
                assert_eq!(asm.contains(&format!("\t{op} ")), cpu != "x86-64", "{cpu} {op}");
            }
            for op in ["vprolvq", "vprorvq"] {
                assert_eq!(asm.contains(&format!("\t{op} ")), cpu == "znver4", "{cpu} {op}");
            }
        }
        if cpu == "x86-64"
            || cpu == "native"
            || (cpu == "x86-64-v3"
                && is_x86_feature_detected!("avx2")
                && is_x86_feature_detected!("bmi1")
                && is_x86_feature_detected!("bmi2")
                && is_x86_feature_detected!("lzcnt")
                && is_x86_feature_detected!("popcnt"))
        {
            let driver = fixture.compile_driver(dir.path()).unwrap();
            support::run(&mut std::process::Command::new(driver)).unwrap();
        }
    }
}

#[test]
fn independent_features_and_local_overrides() {
    let source = r#"
        pub fn a(x: u32) -> u32 { x.leading_zeros() }
        pub fn b(x: u32) -> u32 { x.trailing_zeros() }
        pub fn c(x: u32) -> u32 { x.count_ones() }
        pub fn d(x: u64) -> u64 { x & x.wrapping_neg() }
    "#;
    for (feature, expected) in [
        ("+bmi1", &["tzcnt", "blsi"][..]),
        ("+lzcnt", &["lzcnt"][..]),
        ("+popcnt", &["popcnt"][..]),
    ] {
        let asm = compile(source, &[&format!("-Ctarget-feature={feature}")]).unwrap();
        for op in ["tzcnt", "blsi", "lzcnt", "popcnt"] {
            assert_eq!(asm.contains(&format!("\t{op} ")), expected.contains(&op), "{asm}");
        }
    }
    let vectors = r#"
        use std::arch::x86_64::*;
        #[target_feature(enable = "avx512f")]
        pub fn wide(x: &mut __m512i, n: &__m512i) { *x = _mm512_rolv_epi64(*x, *n); }
        #[target_feature(enable = "avx512f")]
        pub fn narrow(x: &mut __m128i, n: &__m128i) { *x = unsafe { _mm_rolv_epi64(*x, *n) }; }
        #[target_feature(enable = "avx512f,avx512vl")]
        pub fn medium(x: &mut __m256i, n: &__m256i) { *x = _mm256_rolv_epi64(*x, *n); }
    "#;
    let asm = compile(vectors, &["-Ctarget-cpu=znver4", "-Ctarget-feature=-avx512vl"]).unwrap();
    assert!(
        asm.contains("vprolvq zmm") && asm.contains("vprolvq ymm"),
        "{asm}"
    );
    assert!(
        asm.contains("vpsllvq xmm") && !asm.contains("vprolvq xmm"),
        "{asm}"
    );
}

#[test]
fn generic_loops_do_not_require_avx() {
    for source in [
        include_str!("fixtures/ct_vec_loop.rs"),
        include_str!("fixtures/ct_endian_lookup.rs"),
    ] {
        let asm = compile(source, &["-Ctarget-cpu=x86-64"]).unwrap();
        assert!(!asm.lines().any(|line| line.starts_with("\tv")), "{asm}");
    }
}

#[test]
fn baseline_vector_rewrites_and_wrapping_counts() {
    let rotate = include_str!("fixtures/chacha20_avx2.rs").replace("#[target_feature(enable = \"avx2\")]", "");
    let asm = compile(&rotate, &["-Ctarget-cpu=x86-64"]).unwrap();
    assert!(asm.contains("pslld xmm") && asm.contains("psrld xmm"), "{asm}");
    assert!(!asm.contains("ymm") && !asm.contains("pshufb"), "{asm}");

    let source = r#"
        #![feature(core_intrinsics, repr_simd)]
        #[repr(simd)]
        #[derive(Clone, Copy)]
        pub struct Lanes([u64; 4]);
        pub fn shift(x: &mut Lanes, n: &Lanes) {
            *x = unsafe { core::intrinsics::simd::simd_shl(*x, *n) };
        }
    "#;
    let asm = compile(source, &["-Ctarget-feature=+avx2"]).unwrap();
    assert!(asm.contains("vpand ymm") && asm.contains("vpsllvq ymm"), "{asm}");
    let asm = compile(source, &["-Ctarget-cpu=x86-64"]).unwrap();
    assert!(asm.contains("psllq xmm") && !asm.contains("ymm"), "{asm}");
}
