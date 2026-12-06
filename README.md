# rustc_codegen_crypto

A rustc backend for x86_64 that lowers MIR to machine code without adding
branches, conditional moves, or variable-time instructions. Use it to compile
constant-time crypto code so it stays constant time once compiled.

## How it differs from rustc

Constant-time Rust code often selects between values with a mask instead of an
`if`:

```rust
pub fn ct_select(choice: bool, a: u64, b: u64) -> u64 {
    let mask = (choice as u64).wrapping_neg();
    (a & mask) | (b & !mask)
}
```

Stock rustc recognizes the idiom and compiles it to a conditional select:

```asm
mov   rax, rsi
test  edi, edi
cmove rax, rdx
ret
```

This backend lowers the MIR as written, so the mask arithmetic survives:

```asm
...
mov rax, 0
mov rcx, qword ptr [rbp-0x30]
sub rax, rcx                    ; mask = 0 - choice
...
and rax, rcx                    ; a & mask
...
not rax                         ; !mask
...
or  rax, rcx                    ; (a & mask) | (b & !mask)
...
ret
```

When a function needs something the backend can't lower, it fails to compile and
points at the source. Branches, division, and unsupported types all fail this
way for now:

```
error: rustc_codegen_crypto: unsupported terminator `SwitchInt`: control flow is not lowered yet
 --> branchy.rs:1:60
  |
1 | pub fn ct_select(choice: bool, a: u64, b: u64) -> u64 { if choice { a } else { b } }
  |                                                            ^^^^^^
```

## Scope

The backend currently compiles:

- rlibs for x86_64 Linux
- straight-line functions (one basic block)
- `bool` and integer types up to 64 bits, passed and returned in registers
- `+`, `-`, `*`, `&`, `|`, `^`, `!`, shifts, comparisons, and integer casts

It rejects everything else, including executables, statics, calls, loops,
division, and incremental builds.

## Requirements

- the nightly toolchain pinned in `rust-toolchain.toml`, with `rustc-dev`;
  rustup installs it on first build
- LLVM's `FileCheck` on `PATH`, or set `FILECHECK` to its path
- GNU `as`

## Compile a crate with the backend

Build the backend, then pass it to rustc:

```sh
cargo build
rustc --crate-type=rlib -Copt-level=3 \
    -Zcodegen-backend=target/debug/librustc_codegen_crypto.so \
    -Zcross-crate-inline-threshold=never \
    --emit=link,asm src/lib.rs
```

Pass `-Zcross-crate-inline-threshold=never`. Without it, rustc lets downstream
crates inline small functions, and those crates compile their own copies with
LLVM instead of linking yours.

Backend options go through `-Cllvm-args`:

- `dump-mir=<path>`: write the MIR of every function the backend compiled to
  `<path>`. Default: off.

## Run the tests

```sh
cargo test
```

This runs two suites over every file in `tests/fixtures/`:

- `filecheck` compiles the fixture with the backend and checks its MIR and
  assembly against the `MIR`, `ASM`, and `CT` lines in the file.
- `differential` builds the fixture's driver twice, once against this backend
  and once against stock rustc, and fails if their output differs.

Run one fixture with `cargo test -- ct_select`.

## Add a fixture

A fixture is one `.rs` file. Put the functions under test at the top level, and
put a driver that prints their results in `#[cfg(ct_driver)] fn main()`. Call
the functions through `fixture::`, so the driver runs this backend's code:

```rust
#[cfg(ct_driver)]
fn main() {
    for a in [0, 1, u64::MAX] {
        println!("{a:#x} -> {:#x}", fixture::my_fn(a));
    }
}
```

The driver is optional; without it the differential test is skipped.

Add any hand-written checks, such as `CT-NOT` lines that forbid branches, then
generate the rest:

```sh
tools/update_filecheck.py tests/fixtures/my_fn.rs
```

## Update checks

After changing the backend, regenerate the checks in place:

```sh
tools/update_filecheck.py            # all fixtures
tools/update_filecheck.py --check    # print a diff and exit 1 if out of date
```

The updater rewrites the `FILECHECK-BEGIN`/`FILECHECK-END` blocks and leaves
hand-written checks alone. The `RUSTC-ASM` block shows stock rustc's assembly
for comparison and is never checked.
