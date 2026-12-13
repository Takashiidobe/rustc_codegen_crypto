# Ryzen 5 7600 timing findings

On the AMD Ryzen 5 7600 we tested, shifts and rotates that read the count from
`CL` took longer for count 0 than for count 1. Keep the count public even when
the value you shift is public.

## Check variable shifts on your CPU

Run this from `tools/ct-bench` to test 64-bit left shifts.

```sh
cargo +stable run --release --locked -- --filter shl64
```

If you see `investigate`,
[repeat with reversed inputs](README.md#run-on-your-cpu). Discard the run if a
control fails.

## Interpret the shift results

In all four [Ryzen 5 7600 runs](results/), the value shifted by `shl rdi, cl`
stayed zero in the following comparisons. Only the count changed.

| Counts in `CL` | Effective counts | Result        |
| -------------- | ---------------- | ------------- |
| 0 vs 1         | 0 vs 1           | 0 was slower  |
| 1 vs 63        | 1 vs 63          | No signal     |
| 64 vs 65       | 0 vs 1           | 64 was slower |

A 64-bit shift uses the low six bits of the count. The results suggest that
`(count & 63) == 0` matters. We did not test every count. The fixed shift
control used `shl rdi, 1` and showed no signal when `CL` changed from 0 to 1.

Count 0 cost 61 to 89 extra TSC ticks per chain across two cores and chain
lengths of 32 and 256 instructions. The difference followed the count when we
reversed the inputs. It did not scale with chain length, so you cannot infer the
latency of a single shift from these measurements.

## Review constant-time code

Check for secret counts in the forms that showed the zero versus one difference
on this chip.

- `SHL`, `SHR` and `SAR` with 32-bit or 64-bit operands and a count in `CL`.
- `ROL` and `ROR` with 8-bit, 16-bit, 32-bit or 64-bit operands and a count in
  `CL`.

The [backend allowlist](../../src/forms.rs) rejects shifts and rotates
with counts in CL. The backend uses BMI2 shifts when available for variable
32-bit and 64-bit counts. The baseline uses immediate operations and
register-only conditional moves.

## Check conditional instructions and carry arithmetic

Run the [flag cases](README.md#test-conditions-and-carry-arithmetic) or compare
the saved reports from this directory.

```sh
python3 compare.py results/flags-*.json
```

All 47 cases stayed below the screening threshold of 4.5 in four runs on the
same chip. Each run used 200,000 pairs per case. We tested 32 and 256
repetitions on CPUs 3 and 5, reversing the input classes on CPU 5. All controls
passed.

| Instruction | Cases | Largest absolute t |
| ----------- | ----: | -----------------: |
| SETcc       |    10 |               2.57 |
| CMOVcc      |    20 |               3.45 |
| ADC         |     6 |               2.79 |
| SBB         |     7 |               2.47 |
| ADCX        |     2 |               1.71 |
| ADOX        |     2 |               2.51 |

The condition tests cover all ten predicates the backend allows, with register
destinations and register sources for conditional moves. The carry tests include
addition and subtraction with an immediate zero and the `sbb rdi, rdi` mask
idiom. These results apply to the tested register sequences on this chip. They
give no evidence about memory operands.

## Compare BMI2 shifts with CL shifts

On this Ryzen 5 7600 (microcode `0xa60120a`), the zero-count effect reproduced
for `shl rdi, cl`. None of the [BMI2 cases](README.md#test-bmi2-instructions)
crossed the screening threshold. With zero data, the difference for count 0
minus count 1 in TSC ticks per chain was as follows.

| Instruction | 256, CPU 3 | 256, CPU 5 | 32, CPU 3 | 32, CPU 5 |
| ----------- | ---------: | ---------: | --------: | --------: |
| SHL         | +69.143 | +60.080 | +80.767 | +54.410 |
| SHLX        | −0.047 | −0.359 | −0.026 | −0.064 |

The same distinction held for counts 64 vs 65. Neither instruction showed a
signal for 1 vs 63. These are within-kernel differences. The SHL kernel also
copies the count into RCX, and the tests do not isolate the cause of the effect.

## BMI2, vector and crypto results

Each group ran with 200,000 pairs per case on CPUs 3 and 5 at both chain
lengths, with classes reversed on CPU 5. All controls passed. The saved
reports are from a repeat after a busy first pass. Background compilation
was observed during the session, so small differences may be obscured.

| Instructions | Cases | Largest absolute t |
| ------------ | ----: | -----------------: |
| SHLX | 6 | 2.26 |
| SHRX | 6 | 3.23 |
| SARX | 6 | 2.06 |
| BZHI | 6 | 2.10 |
| PDEP | 8 | 3.11 |
| PEXT | 8 | 1.99 |
| VPSHUFB, VPTERNLOGD | 5 | 2.22 |
| VPCLMULQDQ, VAESENC, VAESDEC, SHA-256 | 6 | 1.94 |

Compare the saved reports from this directory.

```sh
for group in shl64 bmi2 vector crypto; do
    python3 compare.py results/"$group"-*.json
done
```

With BMI2 the backend uses SHLX, SHRX and SARX for variable shifts. The next
experiment would feed the result back as the count, since the current
chains exercise only the data dependency. These measurements do not
establish constant-time behavior on this or other processors.

## Variable rotates and bit scans

On the Ryzen 5 7600, every 32-bit and 64-bit CL rotate showed a zero-count
penalty. The [BMI2 expansions](README.md#compare-variable-rotates) showed
no signal. The table gives the range of count 0 minus count 1 in TSC ticks
per chain with zero data. Each row covers CPUs 3 and 5 at lengths 32 and 256.

| Rotate | CL | BMI2 |
| --- | ---: | ---: |
| ROL32 | +46.10 to +60.23 | −0.13 to +0.06 |
| ROR32 | +45.99 to +56.70 | −0.33 to +0.02 |
| ROL64 | +46.01 to +66.26 | −0.07 to +0.16 |
| ROR64 | +46.05 to +68.75 | −0.16 to +0.04 |

The effect also appeared for width vs width+1 and for 0 vs 1 on nonzero data.
Neither implementation crossed the threshold for 1 vs width−1. Across all
16 BMI2 cases the largest absolute t was 2.81. These results support testing
the expansion in codegen. They do not cover 8-bit or 16-bit expansions.

All 48 [bit-scan cases](README.md#test-bit-scans) stayed below the threshold
for both widths and both chain lengths.

| Instruction | Largest absolute t, 32-bit | Largest absolute t, 64-bit |
| --- | ---: | ---: |
| BSF | 2.29 | 2.33 |
| BSR | 3.05 | 2.20 |
| TZCNT | 2.56 | 2.17 |
| LZCNT | 1.86 | 2.85 |

Destination reuse affected overall timing. In the 256-step position tests,
64-bit BSF and BSR averaged 265–302 ticks per chain with reuse and 132–150
with a MOV before each scan. TZCNT and LZCNT took 115–119 with reuse and
132–137 with the MOV. These separate runs suggest a destination dependency
for BSF and BSR. The paired tests compare inputs within each kernel, so
they do not establish the cause of the difference between kernels.

Both groups used 200,000 pairs per case with reversed classes on CPU 5.
All controls passed. Background jobs ran during the session. The saved
reports are from a repeat after the busiest interval. Results apply to the
tested register sequences on this processor.

```sh
python3 compare.py results/rotate-*.json
python3 compare.py results/scan-*.json
```

## Population count and double shifts

The [POPCNT cases](README.md#test-population-counts-and-double-shifts)
showed no signal across 12 comparisons and four runs. The largest absolute
t was 2.72 for 32-bit inputs and 1.66 for 64-bit inputs. Register POPCNT
is a candidate for `count_ones()` when the target enables `popcnt`. These
measurements cover this Ryzen 5 7600 and the tested input classes only.

For SHLD and SHRD, avoid CL counts derived from secrets. All four register
forms showed a repeatable penalty for count 0 vs 1, including with both
limbs zero. Width vs width+1 reproduced the effect. Counts 1 vs width−1
stayed below the threshold. Immediate 1 showed no signal when varying
unused CL or changing both limbs from all zeros to all ones.

Reading carry after each shift amplified the effect even with CF initially
clear and zero data, where SETB produced zero in both classes. Inserting
TEST between the shift and SETB removed the detectable difference. This
implicates the flag dependency without identifying the processor mechanism.

| Count 0 minus 1 on zero data | 32 steps, TSC ticks | 256 steps, TSC ticks |
| --- | ---: | ---: |
| Shift alone | +45 to +46 | +46 to +52 |
| Shift then SETB, CF initially set | +838 to +880 | +6,721 to +7,532 |
| Shift then SETB, CF initially clear | +839 to +861 | +6,723 to +7,859 |
| Shift then TEST then SETB | −0.07 to +0.11 | −0.16 to +0.20 |

Ranges cover both widths and directions on CPUs 3 and 5. Each case used
200,000 pairs, with inputs reversed on CPU 5. All controls passed. The saved
double-shift measurements repeat a noisier pass during background compilation.
The timing results do not justify allowing arbitrary immediate counts or
assuming an intervening flag write will protect other sequences.

```sh
python3 compare.py results/popcnt-*.json
python3 compare.py results/double-*.json
```

## BMI1 and per-lane shifts and rotates

All 162 new register cases stayed below the screening threshold of 4.5 on
the Ryzen 5 7600. Each ran with 200,000 pairs per case on CPUs 3 and 5 at
chain lengths 32 and 256, reversing inputs on CPU 5. All controls passed.

| Instruction or sequence | Cases | Largest absolute t |
| --- | ---: | ---: |
| BEXTR | 16 | 2.44 |
| BLSI | 6 | 1.51 |
| BLSMSK | 6 | 1.83 |
| BLSR | 6 | 1.14 |
| VPSLLVQ | 24 | 3.10 |
| VPSRLVQ | 24 | 2.70 |
| VPSRAVD | 24 | 2.25 |
| VPROLVQ | 24 | 2.00 |
| VPRORVQ | 24 | 2.80 |
| Scalar via XMM, both directions | 8 | 2.99 |

The [BMI1 tests](README.md#test-bmi1-extraction-and-low-bit-operations)
support considering register forms for matching bit operations when BMI1
is enabled. BEXTR needs a control word, so include its construction cost
when deciding whether to replace a shift and mask.

The [packed tests](README.md#test-per-lane-shifts-and-rotates) covered
128-, 256- and 512-bit registers. Use packed shifts when their boundary
semantics match. For wrapping shifts, mask the counts to the lane width
minus one first. In the correctness tests an out-of-range logical shift
produced zero and an arithmetic right shift replicated the sign bit.

Prefer VPROLVQ and VPRORVQ when operands are already in vector registers.
For scalar 64-bit rotates, prefer the BMI2 expansion on this processor.
We ran the vector group and the earlier rotate group consecutively with
matching CPUs, seeds and input pairs. Averaging the two input means per
case gave these ranges in TSC ticks per dependent chain.

| Sequence | 32 steps | 256 steps |
| --- | ---: | ---: |
| BMI2 shifts and OR | 115–119 | 461–481 |
| Move both operands to XMM, rotate and move back | 264–276 | 1,644–1,797 |

These are separate runs. The comparison includes all register transfers
and timing overhead. It does not measure isolated instruction latency.
The timing screen excludes memory operands, masked operations and other
CPUs. It cannot establish constant-time behavior for all inputs.

```sh
python3 compare.py results/bmi1-*.json
python3 compare.py results/vshift-*.json
python3 compare.py results/vrot-*.json
python3 compare.py results/recheck-rotate-*.json
```

## Register permutations, compression, expansion and wide multiplication

None of the 138 [wide register cases](README.md#test-register-permutations-compression-expansion-and-wide-multiplication)
crossed the screening threshold of |t| ≥ 4.5 on the Ryzen 5 7600. Each case
ran with 200,000 pairs on CPUs 3 and 5 at chain lengths 32 and 256. CPU 5
used reversed inputs. All controls passed in all four runs.

| Instruction | Register bits | Cases | Largest absolute t |
| --- | ---: | ---: | ---: |
| VPERMB | 512 | 6 | 1.84 |
| VPERMD | 512 | 6 | 2.15 |
| VPERMQ | 512 | 6 | 2.42 |
| VPCOMPRESSB/W/D/Q | 512 | 48 | 2.70 |
| VPEXPANDB/W/D/Q | 512 | 48 | 3.83 |
| VPCLMULQDQ | 256, 512 | 12 | 2.74 |
| VPMADD52LUQ | 512 | 6 | 2.56 |
| VPMADD52HUQ | 512 | 6 | 1.86 |

The largest statistic came from zero-masked VPEXPANDQ with an empty mask
versus only bit 0 set. At 256 steps the empty mask was faster by 0.462 TSC
ticks per chain on CPU 5 and 0.046 on CPU 3. At 32 steps the differences
had opposite signs across CPUs. We saw no consistent effect of mask
population or layout across these runs.

The permutation cases varied indices while chaining data. The mask cases
kept K1 fixed within each chain. These results leave open the cost of
producing a new index or mask at every step. They also exclude masked
memory access. The multiplication results cover low-qword selection for
VPCLMULQDQ and accumulator dependencies for IFMA. This screen cannot
establish constant-time behavior for other inputs, forms or processors.

```sh
python3 compare.py results/wide-*.json
```

## Multiplication and carry propagation

All 28 [product cases](README.md#test-multiplication-and-carry-propagation)
stayed below the screening threshold of 4.5 on the Ryzen 5 7600. Each run
used 200,000 pairs per case. CPUs 3 and 5 ran chains of 32 and 256 steps,
with input classes reversed on CPU 5. Both CPUs repeated the 256-step
runs with fresh seeds. All controls passed in all six reports.

| Register sequence | Cases | Largest absolute t across all runs | Largest absolute t in the repeats |
| --- | ---: | ---: | ---: |
| MUL | 12 | 2.76 | 2.76 |
| MULX + ADC + ADC | 8 | 2.42 | 1.92 |
| MULX + ADCX + ADOX | 8 | 2.76 | 2.10 |

Background builds overlapped the initial long runs. The largest absolute
difference was 32.22 TSC ticks per 256 steps for `product.mul.high.bits`
on CPU 5. After CPU activity subsided, the difference for that case on
CPU 5 was 0.21 ticks. Every product case in the two repeats differed by
less than 0.29 ticks per chain.

These results support testing both carry strategies in a complete
multi-limb multiplication. The ADX kernel maintains independent sums for
the two product halves. It omits the final carry merge, register spills,
and memory accesses that a generated implementation may need. This screen
does not establish constant-time behavior for a complete implementation
or for other CPUs.

```sh
python3 compare.py results/product-*.json results/recheck-product-*.json
```

## Scalar backend sequences

None of the 140 [scalar comparisons](README.md#test-scalar-backend-sequences)
crossed the screening threshold of |t| ≥ 4.5 on the Ryzen 5 7600. All six
runs passed their controls. CPUs 3 and 5 each ran 32 and 256 repetitions
with 200,000 pairs per case. CPU 5 reversed the input classes. Both CPUs
repeated the 256-step runs with fresh seeds.

| Sequence | Cases | Largest absolute t across all six runs |
| --- | ---: | ---: |
| BT + CMOVB shift and rotate fallbacks | 70 | 3.46 |
| CarryingMul64 with MUL + ADD/ADC | 5 | 2.19 |
| CarryingMul64 with MULX + ADCX/ADOX | 5 | 2.26 |
| 32-bit MUL | 12 | 2.28 |
| 32-bit IMUL | 4 | 2.28 |
| 32-bit MULX | 8 | 1.88 |
| ANDN | 12 | 2.05 |
| RORX | 24 | 3.05 |

The largest absolute t occurred when varying the data for a 16-bit rotate
left by 15 using the fallback. For the ADX carry merge, swapping the two
addends kept the final product sum identical while switching which flag
carried into the high word. The initial 256-step difference on CPU 5 was
+31.97 TSC ticks per chain (|t| = 1.02). It changed to −0.36 ticks on the
repeat. CPU 3 measured −0.19 and +0.07 ticks for the same comparison.

Background builds made some long runs noisy. The CPU 5 repeat still had
a 26.75-tick difference for alternating counts in the 32-bit left rotate,
which measured −0.75 ticks in its first long run. The large differences
did not persist across runs. Noise limits sensitivity to small effects.

These results support retaining the tested register sequences on this
processor. They cover hand-written kernels with fixed register assignments.
Spills, surrounding instructions, and end-to-end timing of backend-generated
functions still need separate measurements.

```sh
python3 compare.py results/lower-*.json results/recheck-lower-*.json
```
