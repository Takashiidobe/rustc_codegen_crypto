# rustc_codegen_crypto

A rustc backend for cryptographic kernels on x86-64 Linux with experimental
AArch64 Linux support. Both targets share MIR lowering, public-value analysis,
IR optimization, and egglog passes. Target-specific code generation consumes
the optimized IR and emits an rlib and optional assembly.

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

## Experimental AArch64 Linux support

Install GNU `aarch64-linux-gnu-as` (Debian package `binutils-aarch64-linux-gnu`).
The backend uses it to assemble the generated A64 instructions into ELF objects.

```sh
rustup target add aarch64-unknown-linux-gnu
cargo build
rustc --target=aarch64-unknown-linux-gnu --crate-type=rlib -Copt-level=3 \
    -Zcodegen-backend=target/debug/librustc_codegen_crypto.so \
    -Zcross-crate-inline-threshold=never \
    --emit=link,asm tests/fixtures/chacha20_qr.rs
```

The AArch64 backend handles straight-line scalar leaf functions, including
rotates, comparisons, branchless selects, loads and stores, multi-limb
arithmetic, and paired 128-bit values. It first allocates `x0` through `x15`
with `regalloc2`, reserving `x16` for move cycles and variable rotates.
If allocation would spill, it retries with `x19` through `x28` available
and preserves the ones it uses in a 16-byte-aligned stack frame.
It stores remaining spills in 8-byte slots and clears each slot before
releasing the frame. It rejects calls, multi-block control flow, and SIMD.
It clears used scratch registers and condition flags before returning.
**AArch64 has no final machine-code audit yet.** Do not rely on it for
constant-time guarantees.

## Supported x86-64 code

- Integer and boolean arithmetic, shifts, rotates, comparisons, and casts.
- Integer division and remainder by nonzero constants for widths up to 64 bits.
- `u128` operations lowered to pairs of 64-bit registers, including addition,
  subtraction, and widening multiplication.
- Fixed-offset loads and stores, constant array indices, aggregate returns
  through registers or a return pointer, and direct calls within a codegen unit.
- Straight-line kernels and supported loops with public branch conditions.
- Selected 128-bit SIMD, AVX2, and AVX-512 integer intrinsics. The backend uses
  a read-only constant pool for vector masks and broadcasts.
- Bit extraction, low-bit idioms, population counts, and leading and trailing
  zero counts. The backend selects register instructions when enabled and
  fixed sequences of integer operations otherwise.

The backend lowers MIR into an RVSDG and uses
[egglog](https://docs.rs/egglog) for equality saturation, public-value
analysis, loop-invariant code motion, and dead-code elimination. The x86-64 backend uses
[regalloc2](https://docs.rs/regalloc2) for register allocation, lowers
mask-based selects with arithmetic and bitwise instructions, and scrubs
caller-saved registers and stack slots before `ret`. Before writing the object, the backend decodes
each function's bytes and checks the instruction forms against the allowlist
in `src/forms.rs`. It permits register-only conditional moves, checks local
branch targets against instruction boundaries, and verifies call and constant
pool relocation offsets. The audit relies on earlier public-value analysis
for branch conditions and addresses. Its allowlist assumes data-independent
operand timing on the target processor.

### Integer division and remainder

The dividend may be secret in expressions such as `x / 3` and `x % 251`.
When the backend recognizes a nonzero constant divisor, it uses shifts for
powers of two and Granlund–Montgomery multiplication, shifts, and corrections
for other divisors. Neither path emits `div` or `idiv`.

Runtime divisors are unsupported even when both operands are public. The
backend also rejects any panic checks that remain in optimized MIR. For
example, signed `x / -1` and `x % -1` can require an overflow check when
`x` could be the minimum value of its type.

### Target features and variable counts

The default x86-64 target needs only baseline instructions, including SSE2.
The backend uses rustc's LLVM target configuration for CPU defaults and
feature overrides. Select a CPU with `-Ctarget-cpu=znver4`, query the build
host with `-Ctarget-cpu=native`, or set features explicitly with a flag like
`-Ctarget-feature=+bmi1,-bmi2`. A function can enable additional features
with `#[target_feature(enable = "bmi2")]`. The final audit checks each
encoded instruction against the function's features. Selection happens at
compile time. Callers must ensure the CPU supports the features they enable.

| Operation | Enabled instructions | Fallback |
| --- | --- | --- |
| Variable scalar shift | BMI2 `shlx`, `shrx`, `sarx` | Immediate shifts selected by `bt` and `cmovb` |
| Variable scalar rotate | BMI2 shifts and OR for 32/64 bits | Immediate rotates selected by `bt` and `cmovb` |
| Extraction and low-bit operations | BMI1 `bextr`, `blsi`, `blsmsk`, `blsr` | Integer shifts, masks and arithmetic |
| Bit counts | `popcnt`, BMI1 `tzcnt`, `lzcnt` gated separately | Fixed bitwise reductions |
| Packed variable shifts | AVX2 `vpsllvq`, `vpsrlvq`, `vpsravd` or AVX-512F for 512 bits | SSE2 shifts and masks |
| Packed variable rotates | AVX-512F `vprolvq`, `vprorvq` with VL required below 512 bits | AVX2 shifts and OR or SSE2 shifts and masks |

The backend splits supported lane-wise operations on wide loads and stores
into smaller vectors when necessary. Unsupported wide register ABIs and
operations that cannot be split produce a diagnostic. Packed logical shifts
zero out-of-range lanes and arithmetic right shifts sign-fill them. Wrapping
shifts mask the count first. Variable shifts of 128-bit integers remain
unsupported.

The [Ryzen 5 7600 measurements](tools/ct-bench/FINDINGS.md) showed a timing
difference for zero vs nonzero effective counts on legacy shifts and rotates.
The audit rejects these forms with counts in `CL`. Timing measurements on
one CPU do not establish constant-time behavior on other processors.

Indexed loads and stores require public base
pointers and indices. Use caller-bounded raw pointer offsets or array access
whose bounds check rustc has already removed. The backend rejects
secret-dependent addresses and branches.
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
- `filecheck` runs `X86_64` and `AARCH64` assembly checks. The full suite
  requires the AArch64 target and assembler above. Use
  `cargo test --test filecheck -- x86_64::` for just the x86-64 checks.
  Run `tools/update_filecheck.py` to refresh the generated blocks.
- `CT_QEMU=1 cargo test --test differential -- aarch64::` compares AArch64
  fixture output against native stock rustc. This requires `aarch64-linux-gnu-gcc`,
  `qemu-aarch64`, and a cross sysroot at `/usr/aarch64-linux-gnu`.
- `differential` compares the backend's linked fixture output with stock rustc.
  Set `TIMECOP=1` to run leakage checks under Valgrind Memcheck. These checks mark
  inputs as secret and detect secret-dependent branches or memory addresses on
  executed paths. A deliberately secret-indexed control checks that Memcheck
  reports the leak.
- The AVX-512 fixture runs through FileCheck and the native differential test.
  Memcheck on AMD64 supports instructions through AVX2.

## Test upstream kernels

`tests/fixtures/crate_kernels.rs` exercises `subtle` and `ctutils` through their
public APIs. Cargo builds the pinned dependencies in `tests/corpus` with stock
rustc. Each backend then compiles the inlined kernels. The shared
`X86_64_BOTH` checks reject calls, jumps,
integer division, shifts and rotates by CL, and memory-source conditional moves
in both assembly outputs.

The fixture enables `subtle`'s `core_hint_black_box` feature. This backend treats
integer `black_box` as an identity and retains the input's secrecy. The advisory
Skylake MCA estimates exclude register scrubbing and returns.

```sh
cargo test -- crate_kernels
tools/update_filecheck.py tests/fixtures/crate_kernels.rs
```

To add a dependency, pin it in `tests/corpus/Cargo.toml`, re-export it from
`tests/corpus/lib.rs`, and update the nested lockfile. Fixtures named
`crate_*.rs` can import these dependencies through `corpus`.

## Add or update a fixture

Add the Rust functions to `tests/fixtures/`. Put an optional differential driver
in `#[cfg(ct_driver)] fn main()` and call the compiled functions through
`fixture::`. For Memcheck coverage, add a `#[cfg(ct_timecop)] fn main()` using
`tests/support/timecop/annotations.rs`. Call `secret` on the data before passing
it to the kernel. Call `observe` on the result or mutated state to mark it
public after the call.

Add hand-written `X86_64_CT` checks for x86 instruction restrictions. For
AArch64 coverage, add the fixture name to `Fixture::supports_aarch64` in
`tests/support/mod.rs`. Regenerate the snapshot blocks with

```sh
tools/update_filecheck.py tests/fixtures/my_fn.rs
tools/update_filecheck.py --check
```

The updater preserves hand-written checks. The advisory `RUSTC-ASM` and
`RUSTC-AARCH64` blocks show stock rustc assembly. With `llvm-mca` installed,
the updater estimates throughput for both backends on each target, excluding
returns and register scrubbing. The x86-64 model defaults to Skylake
(`--mcpu`) and AArch64 defaults to Neoverse N1 (`--aarch64-mcpu`).
Compare `AARCH64-MCA` with `RUSTC-AARCH64-MCA` for the same function.
