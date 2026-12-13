| Done? | Instructions                | What to investigate                                                                 |
| ----- | --------------------------- | ----------------------------------------------------------------------------------- |
| Yes   | ROL, ROR vs BMI2 expansion  | Whether two BMI2 shifts and an OR eliminate the known variable-rotate timing signal |
| Yes   | BSF, BSR, TZCNT, LZCNT      | Zero inputs, bit position, and destination dependencies                             |
| Yes   | POPCNT                      | Hamming weight, zero, sparse and dense inputs                                       |
| Yes   | SHLD, SHRD                  | Zero-count flag preservation, particularly relevant to multi-limb arithmetic        |
| Yes   | BEXTR, BLSI, BLSMSK, BLSR   | Zero inputs, extraction boundaries and lengths                                      |
| Yes   | VPSLLVQ, VPSRLVQ, VPSRAVD   | Per-lane zero and out-of-range shift counts                                         |
| Yes   | VPROLVQ, VPRORVQ            | AVX-512 variable rotations as an alternative lowering                               |
| Yes   | VPERMB, VPERMD, VPERMQ      | Secret-dependent register permutation indices                                       |
| Yes   | VPCOMPRESS, VPEXPAND        | Register-only forms with varying mask populations                                   |
| Yes   | VPCLMULQDQ, VPMADD52LUQ/HUQ | Wider polynomial and multi-precision multiplication                                 |
| Yes   | MUL                         | Low and high result dependencies and fixed zero, sparse, dense and mixed inputs |
| Yes   | MULX + ADC                  | Propagation through successive low and high additions and across iterations |
| Yes   | MULX + ADCX + ADOX          | Independent CF and OF propagation with fixed products and varying data |
| Yes   | BT + CMOVB barrel shifts    | Zero, all-set, masked and alternating counts in scalar shift and rotate fallbacks |
| Yes   | CarryingMul64               | Shared low-word destinations and merging both carries on baseline and ADX paths |
| Yes   | MUL, IMUL, MULX (32-bit)    | Fixed operands and low- and high-word dependency chains |
| Yes   | ANDN, RORX                  | Both ANDN source dependencies and selected immediate rotates at both widths |
