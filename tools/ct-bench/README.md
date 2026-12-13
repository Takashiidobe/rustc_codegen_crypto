# ct-bench

Measure whether changing register inputs affects the timing of a repeated x86-64
instruction or sequence. This standalone tool runs on Linux with stable Rust, `rdtscp`, and
`constant_tsc`. It needs no root privileges or rustc backend build. The test
suite uses iced-x86 to decode the assembled chains and check their instruction
codes against [the backend allowlist](../../src/forms.rs).

Read the [Ryzen 5 7600 findings](FINDINGS.md) for shifts, rotates, conditional
instructions, carry arithmetic, BMI2, bit scans, population counts, double
shifts, vector and crypto cases.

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
and 256 repetitions of the kernel body (32 with `short-chain`), bracketed by `RDTSCP` and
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

## Compare variable rotates

Use `--filter rotate.` for [32-bit and 64-bit ROL and ROR](src/kernels/rotate.rs).
The CL and BMI2 kernels use identical input pairs. For width W, the zero-data
cases compare 0 vs 1, 1 vs W−1 and W vs W+1. The data case rotates a nonzero
pattern by 0 vs 1. The count stays fixed while the result feeds the next step.

Each BMI2 repetition copies and negates the count, shifts the same value in
opposite directions by the count and its negation, then ORs the results.
The shifts mask both counts to the operand width. Each step includes all five
instructions. Compare the A−B differences within each sequence.

## Test bit scans

Use `--filter scan.` for [BSF, BSR, TZCNT and LZCNT](src/kernels/scan.rs).
TZCNT requires BMI1 and LZCNT requires its own feature. The source stays
fixed in ESI or RSI. The first input in the JSON pair is the initial destination,
and the second is the source.

- `reuse` writes the same destination on every scan. `reset` restores it with
  a MOV before every scan. Both compare zero vs one and low vs high one-hot bits.
- `reset.dest0` and `reset.dest1` compare previous destinations of zero and
  all ones while holding the source at zero or one respectively.

For zero input, the [BSF](https://www.felixcloutier.com/x86/bsf) and
[BSR](https://www.felixcloutier.com/x86/bsr) destinations are undefined.
The tests measure timing but skip result assertions for those inputs.

## Test population counts and double shifts

Use `--filter popcnt.` for [32-bit and 64-bit POPCNT](src/kernels/popcnt.rs).
A fixed source keeps the input population unchanged. Compare zero vs one,
zero vs all ones, one bit vs all but one, low vs high bits, and contiguous
vs alternating half-full masks. The self cases feed the output back into
the source with 0 and 1, which stay unchanged.

Use `--filter double.` for [32-bit and 64-bit SHLD and SHRD](src/kernels/double.rs).
Both limbs start equal. The source stays fixed and the destination feeds
the next shift. For width W the CL tests compare 0 vs 1, 1 vs W−1 and
W vs W+1 on zero data, then 0 vs 1 on a nonzero pattern.

- `carry` and `clear` start with CF set or clear once and read CF with SETB
  after each shift of zero by 0 vs 1. `carry_nonzero` compares 1 vs W−1.
- `overwrite` starts with CF clear and inserts TEST between each shift and
  SETB, so SETB reads flags from TEST.
- `fixed` uses immediate 1 with unused CL set to 0 vs 1. `density` uses
  immediate 1 with both limbs zero vs both limbs full.

Chain length counts shifts. The timing includes all intervening instructions.

## Test BMI1 extraction and low-bit operations

Use `--filter bmi1.` for [32-bit and 64-bit register forms](src/kernels/bmi1.rs).
The source remains fixed across repetitions. BEXTR takes the source and a
control word with the start in the low byte and length in the next byte.
Cases include zero length, full width, an extraction crossing the high bit,
starts outside the operand and lengths up to 255. BLSI, BLSMSK and BLSR
compare zero vs one, low vs high one-hot bits and one vs all ones.

## Test per-lane shifts and rotates

Use `--filter vshift.` for VPSLLVQ, VPSRLVQ and VPSRAVD, or `--filter vrot.`
for VPROLVQ and VPRORVQ. The [packed kernels](src/kernels/lanes.rs) cover
128-, 256- and 512-bit vectors without memory operands or mask registers.
The first input repeats across 64-bit chunks. Bytes of the second input,
least significant first, expand to lane counts. The pattern repeats after
eight lanes. Counts stay fixed while each result feeds the next operation.

For lane width W, compare uniform counts 0 vs 1, 1 vs W−1, W−1 vs W and W
vs W+1. Mixed cases alternate zero or W with one. The nonzero data cases
include both positive and negative 32-bit lanes. The tests check every lane
of one operation against Rust, including the out-of-range cases.

The `vrot.*.scalar` cases use the second input directly as a 64-bit count.
Each repetition moves both inputs from general-purpose registers to XMM,
rotates, and moves the result back. Compare the same count pairs with the
64-bit BMI2 expansion under `--filter rotate.`.

## Test register permutations, compression, expansion and wide multiplication

Run the [wide cases](src/kernels/wide.rs) from this directory.

```sh
cargo +stable run --release --locked -- --filter wide. --samples 200000
```

Use `--filter wide.vperm`, `wide.vpcompress`, `wide.vpexpand`,
`wide.vpclmulqdq` or `wide.vpmadd52` to select a family. All use 512-bit
registers, with an additional 256-bit VPCLMULQDQ chain.

- VPERMB, VPERMD and VPERMQ feed the result back as data while holding the
  index vector fixed. Each input word supplies eight bytes, repeated as needed
  and zero-extended to the element width. Cases compare broadcasts from the
  first and last elements, ascending and descending groups of eight, mixed
  indices, repeated indices and changes to ignored bits. The `.fixed_data`
  case keeps every data element zero.
- VPCOMPRESS and VPEXPAND operate in place on bytes, words, dwords and
  qwords with a fixed K1 mask per call. Each has merge and zero forms.
  Cases cover empty, single-bit, half-full, all-but-one and full masks.
  The `.layout` pair compares contiguous and alternating bits at half
  population. No load or store uses the mask.
- VPCLMULQDQ selects the low qword of each input in each 128-bit lane
  (immediate 0). The product feeds the next step. VPMADD52LUQ and
  VPMADD52HUQ accumulate the low or high 52 bits of a product starting
  from zero, with both factors held fixed. Cases vary either or both
  factors and include zero, sparse, dense and top-bit changes.

## Test multiplication and carry propagation

Use `--filter product.` for the [64-bit register kernels](src/kernels/product.rs).
The 28 comparisons cover three instruction sequences.

| Filter | Repeated work |
| --- | --- |
| `product.mul.` | Feed the low or high half of `MUL` into the next multiply, or reload the original multiplicand at every step. |
| `product.adc.` | Multiply with `MULX`, then add the low and high halves to two accumulators using two successive `ADC` instructions. CF carries from high to low across iterations. |
| `product.adx.` | Multiply with `MULX`, then accumulate the low half with `ADCX` and the high half with `ADOX`. CF and OF propagate independently. |

The data cases compare zero against a mixed value, one set bit against all
ones, a multiplier of one against all ones, and mixed inputs against all
ones. In a high-half chain some inputs converge to zero. The fixed-input
cases reload the operands so the chosen values persist.

The carry cases set CF and OF once with an addition, then use the same
product in both classes. Two moves restore the complements of its halves
at each step. Adding a word to its complement propagates the incoming
carry. The `.cf`, `.of` and `.both` cases compare clear flags against the
named flags set. The `.opposite` case compares CF alone against OF alone.
The OF-only change serves as a control for `ADC`, which reads CF.

One final move or `LEA` inside the timed region returns a product half or
a checksum of the two accumulators for the Rust reference tests. The two
accumulation kernels have different carry semantics. Their absolute times
cannot rank implementations of a complete multiplication.

## Test scalar backend sequences

Use `--filter lower.` for all 140 comparisons, or select a group below.
The assembly is hand-written to match register operations in
[the backend](../../src/regalloc.rs). The measurements include setup and
any final result move or checksum. They exclude spills and function cleanup.

| Filter | Cases | What changes |
| --- | ---: | --- |
| `lower.barrel.` | 70 | Count zero vs one on zero data, zero vs all ones, zero vs the width, alternating count bits, and varying data at width minus one |
| `lower.carry.` | 10 | Carry from the first addition, second addition, either one with equal totals, both additions, and the boundary between one and two carries |
| `lower.mul32.` | 24 | Zero, sparse, dense and mixed 32-bit operands and a multiplier of one vs all ones |
| `lower.andn.` | 12 | Zero, sparse and dense data and masks with feedback through either source |
| `lower.rorx.` | 24 | Zero, sparse, dense and mixed data at fixed counts of 0, 1, 13 and width minus one |

[Barrel shifts](src/kernels/barrel.rs) copy the original input into the
destination on each repetition. Each stage shifts or rotates a temporary
by a power of two, tests one count bit with `BT`, then selects with `CMOVB`.
The stages depend on one another within each operation. Shifts cover
32 and 64 bits, and rotates also cover 8 and 16 bits.

The [carry kernels](src/kernels/lowering.rs) model both `CarryingMul64`
expansions. The baseline uses `MUL` and two `ADD` / `ADC` pairs. The ADX
version uses `MULX`, clears CF and OF, updates the same low word with
`ADCX` and `ADOX`, then adds both carries to the high word. Each repetition
starts a fresh product. The `.swap` case exchanges the two addends so the
same result takes different carry paths. A final `LEA` combines both words
for comparison with Rust widening arithmetic.

The 32-bit `MUL` and `MULX` cases separately feed back the low and high
halves. `MUL` also has a fixed-input variant because repeated high halves can
converge to zero. Two-operand `IMUL` feeds back the low word. `ANDN` and
`RORX` use 32- and 64-bit registers. Each `RORX` comparison keeps the
immediate constant across input classes.
