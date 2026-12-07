# Codegen Improvements Roadmap

Tracked general codegen improvements compared to stock `rustc` / LLVM output in `tests/fixtures/`.

## 1. Register Allocation & Frame Setup (`src/regalloc.rs`)
- [x] **Avoid unnecessary `MOp::Copy` wrappers in `Op::Call`** (pass `Operand::reg_fixed_use` directly for unique register arguments so `regalloc2` allocates directly into ABI registers; `regalloc2::Function` has no `is_move` trait method).
- [x] **Omit unnecessary frame pointers (`push rbp; mov rbp, rsp`) & unlock `RBP`** as a 14th allocatable GP register using `rsp`-relative addressing for spill slots, stack args, and outgoing call arguments.

## 2. Branch & Control-Flow Lowering (`src/regalloc.rs`)
- [x] **Fuse `Cmp` / `Test` into `MOp::CondJump`** when flags are live and un-clobbered at the terminator, eliminating `setcc -> movzx -> test -> jne`.
- [x] **Elide fallthrough `jmp`s** when `target == bi + 1` (and invert `CondJump` when `then_bb == bi + 1`).

## 3. Instruction Selection & Memory Folding (`src/regalloc.rs`, `src/egraph.rs`)
- [x] **Fold `Op::StackArg` and indexed loads** into `MOp::BinMem` / `MOp::VBinMem`.
- [x] **Use 3-address `lea` for `Add(reg, imm32)`** when flags are not needed and the source register remains live.
- [x] **Eliminate residual `and 1` redundancies** on comparison results (`(& (<cmp> ?a ?b) 1) => (<cmp> ?a ?b)` in `egraph.rs`).

## 4. Middle-End & E-Graph Optimization (`src/ir.rs`, `src/egraph.rs`)
- [ ] **Multi-term XOR cancellation & boolean absorption** (e.g. AC-normalization / linear XOR cancellation and `x ^ (!x & y) => x | y`) to handle cases like `ascon_sbox_diffuse` and `sipround`.
- [ ] **Loop-Invariant Code Motion (LICM) & cross-block optimization** for invariant loads/constants and blocks containing `Op::Call` / `dst2`.
