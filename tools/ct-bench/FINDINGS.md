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

The [backend allowlist](../../src/forms.rs) still permits these forms. If the
algorithm uses a fixed count, check that the generated code uses an immediate.
If the count varies, verify that it is public. A branchless instruction alone
gives you no guarantee that its timing is independent of the count.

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
