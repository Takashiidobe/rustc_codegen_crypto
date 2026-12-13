| Done? | Instructions                | What to investigate                                                                 |
| ----- | --------------------------- | ----------------------------------------------------------------------------------- |
| Yes   | ROL, ROR vs BMI2 expansion  | Whether two BMI2 shifts and an OR eliminate the known variable-rotate timing signal |
| Yes   | BSF, BSR, TZCNT, LZCNT      | Zero inputs, bit position, and destination dependencies                             |
| Yes   | POPCNT                      | Hamming weight, zero, sparse and dense inputs                                       |
| Yes   | SHLD, SHRD                  | Zero-count flag preservation, particularly relevant to multi-limb arithmetic        |
| Yes   | BEXTR, BLSI, BLSMSK, BLSR   | Zero inputs, extraction boundaries and lengths                                      |
| Yes   | VPSLLVQ, VPSRLVQ, VPSRAVD   | Per-lane zero and out-of-range shift counts                                         |
| Yes   | VPROLVQ, VPRORVQ            | AVX-512 variable rotations as an alternative lowering                               |
| No    | VPERMB, VPERMD, VPERMQ      | Secret-dependent register permutation indices                                       |
| No    | VPCOMPRESS, VPEXPAND        | Register-only forms with varying mask populations                                   |
| No    | VPCLMULQDQ, VPMADD52LUQ/HUQ | Wider polynomial and multi-precision multiplication                                 |
