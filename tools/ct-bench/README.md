# ct-bench

Measure whether changing register inputs affects the timing of a repeated x86-64
instruction. This standalone tool runs on Linux with stable Rust, `rdtscp`, and
`constant_tsc`. It needs no root privileges or rustc backend build. The test
suite uses iced-x86 to decode the assembled chains and check their instruction
codes against [the backend allowlist](../../src/forms.rs).

Read the [Ryzen 5 7600 findings](FINDINGS.md) for shifts, rotates, conditional
instructions, carry arithmetic, BMI2, vector and crypto cases.

## Run on your CPU

From the repository root, run

```sh
cd tools/ct-bench
cargo +stable test --release --locked
cargo +stable run --release --locked
```

The benchmark pins itself to the first CPU in your affinity mask. Use `--cpu N`
to select another logical CPU. Keep the machine quiet, especially the other
thread on the same core. On hybrid CPUs, run on each core type. The tool checks
BMI2 and ADX support before invoking those kernels.

To collect comparable results, run

```sh
cargo +stable run --release --locked -- --samples 200000 --seed 101 --json > first.json
cargo +stable run --release --locked -- --samples 200000 --seed 102 --swap --json > reversed.json
cargo +stable run --release --locked --features short-chain -- --seed 103 --json > short.json
python3 compare.py first.json reversed.json short.json results/ryzen7600-256-cpu3.json
```

Use `--filter shl` to run a subset. Controls always run. `--swap` reverses the
two input classes for experiments. The comparison script restores the original
sign and flags differences with `*`. It rejects failed controls and mismatched
inputs for the same case. Share the JSON reports with the source revision and
any unusual conditions such as virtualization or power limits.

## How to interpret results

Each case warms up its kernel with 2,000 calls, then measures 100,000 pairs by
default. A seeded generator randomizes which input runs first in each pair. The
same assembly function handles both inputs. Each timing includes register setup
and 256 repeated instructions (32 with `short-chain`), bracketed by `RDTSCP` and
`LFENCE`. The reported difference is A minus B in **TSC ticks per whole chain**.
Frequency changes, flag dependencies, interrupts, setup and timing overhead can
affect it. Dividing by the chain length does not establish single-instruction
latency.

Each block of 100 pairs drops the pair with the largest individual time to
reduce interrupt noise. The tool computes a paired t-statistic across the
remaining block differences. The threshold of |t| ≥ 4.5 is a screening rule. It
has no correction for multiple comparisons or correlated noise.

- `investigate` means repeat with another seed, reverse the classes and compare
  chain lengths. Look for an effect that follows the operand.
- `no-signal` means the tested inputs did not cross the threshold. Other inputs,
  dependency paths or CPUs may behave differently.
- `inconclusive` means the variance estimate was zero. `unsupported` means the
  required ISA extension was unavailable.
- A failed control invalidates the run and gives a nonzero exit status.
  Identical multiplies and a fixed shift with varying unused CL should show no
  signal. Skipping the multiplication chain should be measurably faster.

## Test conditions and carry arithmetic

Run all [flag cases](src/kernels/flags.rs) from this directory.

```sh
cargo +stable run --release --locked -- --filter flags.
```

Use `--filter flags.set` or `--filter flags.cmov` for the conditional
instructions. Each comparison sets the condition once, false for A and true for
B before `--swap`. Repeated SETcc instructions read the same flags. CMOVcc also
reuses the previous destination.

For ADC, SBB, ADCX and ADOX, a MOV restores the destination before every
operation while leaving the flags intact. Chain length counts arithmetic
operations. The reported time includes those MOVs.

- `.carry`, `.imm` and `.self` compare a clear flag with a set flag while
  holding the arithmetic inputs fixed. ADOX uses OF. The others use CF.
- `.data` changes the arithmetic inputs while the incoming flag stays clear and
  the result stays fixed.

The [original ADX cases](src/kernels.rs) change both the addend and incoming
carry. Use `--filter flags.ad` to separate these effects.

## Test vector and cryptographic instructions

Use `--filter vector.` for VPSHUFB and VPTERNLOGD, or `--filter crypto.` for
PCLMULQDQ, AES rounds, and SHA-256 instructions. Unsupported instruction sets
are skipped. The shuffle cases compare selecting bytes with zeroing all or some
bytes. The ternary logic cases use XOR, choose, and majority truth tables.
The crypto cases compare sparse and dense inputs or round operands.

These are dependent chains: the destination evolves on each instruction, so
initial input density does not describe every operation in the chain. In
particular, repeated zeroing shuffles can drive the destination to zero. The
SHA round instruction uses its implicit XMM0 input. Setup is included in the
timed interval. Results apply only to the tested CPU and inputs; a missing signal
is not proof of constant-time execution.

## Test BMI2 instructions

Run `--filter bmi2.` for the [32-bit and 64-bit register cases](src/kernels/bmi2.rs).
The backend permits register-only SHLX, SHRX and SARX. It rejects BZHI,
PDEP, PEXT and the legacy CL shifts. The decoder test checks the allowlist
and verifies that each BMI2 operation feeds its result back into the data
operand while the count, index or mask stays fixed.

- SHLX, SHRX and SARX shift zero. For width W, compare counts 0 vs 1,
  1 vs W−1 and W vs W+1. Use `--filter shl64.` to compare with legacy SHL.
- BZHI also uses zero data. Compare indices 0 vs 1, W−1 vs W and W vs 255.
- PDEP and PEXT compare empty vs full masks with data 0, one bit vs all bits
  with data 1, and contiguous vs alternating masks of equal population with
  data 1. Both layouts include bit zero. A separate case compares zero vs
  all ones under a full mask.

Each input keeps the data value unchanged across the entire chain. These cases
do not measure a dependency through the count, index or mask.
