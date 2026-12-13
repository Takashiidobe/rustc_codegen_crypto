# rustc_codegen_crypto

A rustc backend for constant-time cryptographic kernels on x86-64 Linux. It
lowers optimized rustc MIR to native code and emits an rlib and optional Intel
assembly.

## Compile a crate

Build with the nightly toolchain pinned in `rust-toolchain.toml`. Then pass the
backend to rustc:

```sh
cargo build
rustc --crate-type=rlib -Copt-level=3 \
    -Zcodegen-backend=target/debug/librustc_codegen_crypto.so \
    -Zcross-crate-inline-threshold=never \
    --emit=link,asm src/lib.rs
```

Use `-Zcross-crate-inline-threshold=never` to keep downstream crates from
inlining and recompiling the kernels with their own backend. Add
`-Cllvm-args=dump-mir=path` to save the MIR that this backend compiled.

## Supported code

- Integer and boolean arithmetic, shifts, rotates, comparisons, and casts.
- `u128` operations lowered to pairs of 64-bit registers, including addition,
  subtraction, and widening multiplication.
- Fixed-offset loads and stores, constant array indices, aggregate returns
  through registers or a return pointer, and direct calls within a codegen unit.
- Straight-line kernels and supported loops with public branch conditions.
- Selected 128-bit SIMD, AVX2, and AVX-512 integer intrinsics. The backend uses
  a read-only constant pool for vector masks and broadcasts.
- BMI1 `andn` and BMI2 `rorx` and `mulx` when the corresponding features are
  enabled. Use `-Ctarget-feature=+bmi1,+bmi2` to enable both explicitly.

The backend lowers MIR into an RVSDG and uses
[egglog](https://docs.rs/egglog) for equality saturation, public-value
analysis, loop-invariant code motion, and dead-code elimination. It uses
[regalloc2](https://docs.rs/regalloc2) for register allocation, lowers
mask-based selects with arithmetic and bitwise instructions, and scrubs
caller-saved registers and stack slots before `ret`. Before writing the object, the backend decodes
each function's bytes and checks the instruction forms against the allowlist
in `src/audit.rs`. It permits register-only conditional moves, checks local
branch targets against instruction boundaries, and verifies call and constant
pool relocation offsets. The audit relies on earlier public-value analysis
for branch conditions and addresses. Its allowlist assumes data-independent
operand timing on the target processor.

**Variable shift and rotate counts:** the [instruction benchmarks](tools/ct-bench/README.md)
found a repeatable timing difference between counts zero and one for register
shifts and rotates using `CL` on a Ryzen 5 7600. Treat these counts as public
on that processor. The backend still permits these forms and does not
enforce this restriction.

Indexed loads and stores require public base
pointers and indices. Use caller-bounded raw pointer offsets or array access
whose bounds check rustc has already removed. Unsupported MIR, including
secret-dependent addresses, secret-dependent branches, and division, produces
a compiler error.
Statically allocated Rust items, executable crate types, and incremental builds
are outside the supported scope.

## Run the tests

Install LLVM's `FileCheck`, GNU `as`, a C compiler, and Valgrind with its
development headers. Use `FILECHECK`, `CC`, or `VALGRIND` to override tool
paths. If Memcheck reports a missing dynamic-linker redirection at startup,
install your distribution's matching glibc debug symbols.

```sh
cargo test
cargo test -- ct_select
```

- `cargo test --lib` exercises the verifier directly with valid and invalid machine code.
- `filecheck` checks the emitted MIR and assembly and reassembles the output
  with GNU `as`.
- `differential` compares the backend's linked fixture output with stock rustc.
  Set `TIMECOP=1` to run leakage checks under Valgrind Memcheck. These checks mark
  inputs as secret and detect secret-dependent branches or memory addresses on
  executed paths. A deliberately secret-indexed control checks that Memcheck
  reports the leak.
- The AVX-512 fixture runs through FileCheck and the native differential test.
  Memcheck on AMD64 supports instructions through AVX2.

## Add or update a fixture

Add the Rust functions to `tests/fixtures/`. Put an optional differential driver
in `#[cfg(ct_driver)] fn main()` and call the compiled functions through
`fixture::`. For Memcheck coverage, add a `#[cfg(ct_timecop)] fn main()` using
`tests/support/timecop/annotations.rs`. Call `secret` on the data before passing
it to the kernel. Call `observe` on the result or mutated state to mark it
public after the call.

Add hand-written `CT` checks for instruction restrictions, then regenerate the
snapshot blocks:

```sh
tools/update_filecheck.py tests/fixtures/my_fn.rs
tools/update_filecheck.py --check
```

The updater preserves hand-written checks. Stock rustc assembly and the
`llvm-mca` summaries are advisory fixture output.
