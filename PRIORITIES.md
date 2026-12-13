# Backend priorities

Start with **1 and 6 together**. Use the same 256-by-256-bit multiplication
fixture for correctness, code generation, and timing. Compare the full
512-bit result against a Rust reference, including zero, single-bit inputs,
all-ones limbs, and carries that propagate across every limb.

| Priority | Work | First milestone |
| --- | --- | --- |
| 1 | Multi-limb multiplication and carry chains | Compare baseline `MUL` + `ADC`, BMI2 `MULX` + `ADC`, and BMI2 + ADX `MULX` + `ADCX` + `ADOX`. Check that scheduling preserves both carry flags until the chains merge. |
| 2 | Variable `u128` shifts and rotates | Lower to two 64-bit limbs with BMI2 and baseline paths. Test counts around 0, 64, and 128 and reject variable `CL` forms of `SHLD` and `SHRD`. |
| 3 | Register permutations | Use `VPERMB`, `VPERMD`, and `VPERMQ` for supported vector lookups. Verify feature gates by width and keep secret indices out of memory addresses. |
| 4 | Wider carryless multiplication | Build a GHASH fixture for 256- and 512-bit `VPCLMULQDQ`. Check lane selection, reduction, and the narrower fallback. |
| 5 | AVX-512 IFMA | Prototype radix-52 field multiplication using `VPMADD52LUQ` and `VPMADD52HUQ`. Check accumulator bounds and carry normalization against a scalar reference. |
| 6 | Timing tests for backend-generated code | Link emitted functions into [ct-bench](tools/ct-bench/README.md). Measure complete sequences including spills and register scrubbing. Record throughput and inspect register pressure separately from timing differences between input classes. |

The [measurement findings](tools/ct-bench/FINDINGS.md) cover hand-written
register sequences on a Ryzen 5 7600. Repeat the timing checks on generated
code and on each target CPU before drawing conclusions about a lowering.
