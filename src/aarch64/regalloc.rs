use std::fmt::Write as _;

use regalloc2::{
    Allocation, Block, Edit, Function, Inst, InstOrEdit, InstRange, MachineEnv, Operand, PReg,
    PRegSet, RegClass, RegallocOptions, VReg,
};

use crate::error::{CodegenError::Aarch64, Result};
use crate::ir::{self, FuncIr, Op, Terminator};

pub(super) const SCRATCH: usize = 16;

fn preg(index: usize) -> PReg {
    PReg::new(index, RegClass::Int)
}

fn vreg(v: ir::VReg) -> VReg {
    VReg::new(v.0 as usize, RegClass::Int)
}

fn machine_env() -> MachineEnv {
    let empty = PRegSet::empty();
    // concentrating short live ranges reduces the number of registers to scrub.
    MachineEnv {
        preferred_regs_by_class: [(0..4).map(preg).collect(), empty, empty],
        non_preferred_regs_by_class: [(4..SCRATCH).map(preg).collect(), empty, empty],
        scratch_by_class: [Some(preg(SCRATCH)), None, None],
        fixed_stack_slots: vec![],
    }
}

enum Kind<'a> {
    Entry,
    Body(&'a ir::Inst),
    Return,
}

struct Instruction<'a> {
    kind: Kind<'a>,
    operands: Vec<Operand>,
}

struct Leaf<'a> {
    insts: Vec<Instruction<'a>>,
    immediates: Vec<Option<u64>>,
}

impl Function for Leaf<'_> {
    fn num_insts(&self) -> usize {
        self.insts.len()
    }
    fn num_blocks(&self) -> usize {
        1
    }
    fn entry_block(&self) -> Block {
        Block::new(0)
    }
    fn block_insns(&self, _: Block) -> InstRange {
        InstRange::new(Inst::new(0), Inst::new(self.num_insts()))
    }
    fn block_succs(&self, _: Block) -> &[Block] {
        &[]
    }
    fn block_preds(&self, _: Block) -> &[Block] {
        &[]
    }
    fn block_params(&self, _: Block) -> &[VReg] {
        &[]
    }
    fn is_ret(&self, i: Inst) -> bool {
        matches!(self.insts[i.index()].kind, Kind::Return)
    }
    fn is_branch(&self, _: Inst) -> bool {
        false
    }
    fn branch_blockparams(&self, _: Block, _: Inst, _: usize) -> &[VReg] {
        &[]
    }
    fn inst_operands(&self, i: Inst) -> &[Operand] {
        &self.insts[i.index()].operands
    }
    fn inst_clobbers(&self, _: Inst) -> PRegSet {
        PRegSet::empty()
    }
    fn num_vregs(&self) -> usize {
        self.immediates.len()
    }
    fn spillslot_size(&self, _: RegClass) -> usize {
        1
    }
}

fn lower(ir: &FuncIr) -> Result<Leaf<'_>> {
    let [block] = ir.blocks.as_slice() else {
        return Err(Aarch64("control flow is unsupported".into()));
    };
    let Terminator::Return { ret, ret2 } = block.term else {
        return Err(Aarch64("expected a leaf return".into()));
    };
    let mut immediates = vec![None; ir.next_vreg as usize];
    let mut args = Vec::new();
    for inst in &block.insts {
        if inst.kind.is_vec {
            return Err(Aarch64("vector operations are unsupported".into()));
        }
        let count = match inst.op {
            Op::Const(n) => {
                immediates[inst.dst.0 as usize] = Some(n);
                None
            }
            Op::Arg { reg_idx } => {
                args.push(Operand::reg_fixed_def(vreg(inst.dst), preg(reg_idx)));
                None
            }
            Op::Rol { lhs, rhs, .. }
            | Op::Ror { lhs, rhs, .. }
            | Op::Shl { lhs, rhs, .. }
            | Op::Shr { lhs, rhs, .. }
                if lhs != rhs =>
            {
                Some(rhs)
            }
            Op::Call { .. } => return Err(Aarch64("calls are unsupported".into())),
            _ => None,
        };
        inst.op.visit_uses(|v| {
            if Some(v) != count {
                immediates[v.0 as usize] = None;
            }
        });
    }
    block.term.visit_uses(|v| immediates[v.0 as usize] = None);

    // incoming arguments are live together even when the optimizer reorders their definitions.
    let mut insts = vec![Instruction {
        kind: Kind::Entry,
        operands: args,
    }];
    for inst in &block.insts {
        if matches!(inst.op, Op::Arg { .. }) || immediates[inst.dst.0 as usize].is_some() {
            continue;
        }
        let mut operands = Vec::new();
        inst.op.visit_uses(|v| {
            if immediates[v.0 as usize].is_none() {
                operands.push(Operand::reg_use(vreg(v)));
            }
        });
        // the low half can be written before the high half reads its inputs.
        let early = matches!(
            inst.op,
            Op::Add128 { .. } | Op::Sub128 { .. } | Op::MulWide64(..) | Op::CarryingMul64 { .. }
        );
        if !matches!(inst.op, Op::Store { .. }) {
            let def = if early {
                Operand::reg_def_at_start
            } else {
                Operand::reg_def
            };
            operands.push(def(vreg(inst.dst)));
        }
        if let Some(hi) = inst.dst2 {
            let def = if matches!(inst.op, Op::CarryingMul64 { .. }) {
                Operand::reg_def_at_start
            } else {
                Operand::reg_def
            };
            operands.push(def(vreg(hi)));
        }
        insts.push(Instruction {
            kind: Kind::Body(inst),
            operands,
        });
    }
    let returns = [ret, ret2]
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, v)| Operand::reg_fixed_use(vreg(v), preg(i)))
        .collect();
    insts.push(Instruction {
        kind: Kind::Return,
        operands: returns,
    });
    Ok(Leaf { insts, immediates })
}

fn register(alloc: Allocation) -> Result<usize> {
    alloc
        .as_reg()
        .map(|r| r.hw_enc())
        .ok_or_else(|| Aarch64("register spilling is unsupported".into()))
}

pub(super) fn emit_body(out: &mut String, ir: &FuncIr) -> Result<()> {
    let leaf = lower(ir)?;
    let env = machine_env();
    let opts = RegallocOptions {
        validate_ssa: cfg!(debug_assertions),
        ..Default::default()
    };
    let output = regalloc2::run(&leaf, &env, &opts)?;
    if output.num_spillslots != 0 {
        return Err(Aarch64("register spilling is unsupported".into()));
    }
    #[cfg(debug_assertions)]
    {
        let mut checker = regalloc2::checker::Checker::new(&leaf, &env);
        checker.prepare(&output);
        checker
            .run()
            .map_err(|e| Aarch64(format!("invalid allocation: {e:?}")))?;
    }
    let mut dirty = [false; SCRATCH + 1];
    let mut regs = vec![0; leaf.num_vregs()];
    for item in output.block_insts_and_edits(&leaf, leaf.entry_block()) {
        match item {
            InstOrEdit::Edit(Edit::Move { from, to }) => {
                let (src, dst) = (register(*from)?, register(*to)?);
                dirty[dst] = true;
                writeln!(out, "\tmov x{dst}, x{src}")?;
            }
            InstOrEdit::Inst(i) => {
                let inst = &leaf.insts[i.index()];
                for (operand, &alloc) in inst.operands.iter().zip(output.inst_allocs(i)) {
                    let reg = register(alloc)?;
                    regs[operand.vreg().vreg()] = reg;
                    dirty[reg] = !matches!(inst.kind, Kind::Return);
                }
                if let Kind::Body(body) = inst.kind {
                    dirty[SCRATCH] |= matches!(body.op, Op::Rol { rhs, .. } if leaf.immediates[rhs.0 as usize].is_none());
                    super::select(out, body, |v| regs[v.0 as usize], &leaf.immediates)?;
                }
            }
        }
    }
    for (r, used) in dirty.into_iter().enumerate() {
        if used {
            writeln!(out, "\tmov x{r}, xzr\t// no-residue")?;
        }
    }
    writeln!(out, "\tcmp xzr, xzr\t// no-residue\n\tret")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const U64: ir::IntKind = ir::IntKind {
        bits: 64,
        signed: false,
        is_bool: false,
        is_vec: false,
    };

    fn arguments<const N: usize>(ir: &mut FuncIr) -> [ir::VReg; N] {
        std::array::from_fn(|reg_idx| ir.push(U64, Op::Arg { reg_idx }))
    }

    fn assemble(mut ir: FuncIr, lo: ir::VReg, hi: Option<ir::VReg>) -> String {
        ir.blocks[0].term = Terminator::Return {
            ret: Some(lo),
            ret2: hi,
        };
        let mut asm = String::new();
        emit_body(&mut asm, &ir).unwrap();
        asm
    }

    #[test]
    fn swapped_returns_preserve_both_values_and_scrub_scratch() {
        let mut ir = FuncIr::new();
        let [a, b] = arguments(&mut ir);
        let asm = assemble(ir, b, Some(a));
        let mut values = [0; SCRATCH + 1];
        values[0] = 10;
        values[1] = 11;
        for line in asm.lines().filter_map(|l| l.strip_prefix("\tmov x")) {
            let (dst, src) = line.split_once(", x").unwrap();
            let src = src.split_whitespace().next().unwrap();
            values[dst.parse::<usize>().unwrap()] = if src == "zr" {
                0
            } else {
                values[src.parse::<usize>().unwrap()]
            };
        }
        assert_eq!(&values[..2], &[11, 10], "{asm}");
        assert!(values[2..].iter().all(|&v| v == 0), "{asm}");
    }

    #[test]
    fn carrying_mul_keeps_inputs_until_both_outputs_are_written() {
        let mut ir = FuncIr::new();
        let [a, b, carry, add] = arguments(&mut ir);
        let (lo, hi) = ir.push2(U64, Op::CarryingMul64 { a, b, carry, add });
        ir.blocks[0].term = Terminator::Return {
            ret: Some(lo),
            ret2: Some(hi),
        };
        let leaf = lower(&ir).unwrap();
        let output = regalloc2::run(&leaf, &machine_env(), &RegallocOptions::default()).unwrap();
        let (inputs, outputs) = output.inst_allocs(Inst::new(1)).split_at(4);
        assert_ne!(outputs[0], outputs[1]);
        assert!(outputs.iter().all(|reg| !inputs.contains(reg)));
    }

    #[test]
    fn variable_rotate_scrubs_scratch_after_use() {
        let mut ir = FuncIr::new();
        let [lhs, rhs] = arguments(&mut ir);
        let result = ir.push(U64, Op::Rol { lhs, rhs, bits: 64 });
        let asm = assemble(ir, result, None);
        let (_, tail) = asm.split_once("\tror ").unwrap();
        assert!(tail.contains("\tmov x16, xzr"), "{asm}");
        assert!(!tail.contains("\tmov x0, xzr"), "{asm}");
    }

    #[test]
    fn excessive_pressure_rejects_spills_before_emission() {
        let mut ir = FuncIr::new();
        let values: Vec<_> = (0..=SCRATCH)
            .map(|i| ir.push(U64, Op::Const(i as u64)))
            .collect();
        let result = values
            .into_iter()
            .reduce(|a, b| ir.push(U64, Op::Add(a, b)))
            .unwrap();
        ir.blocks[0].term = Terminator::Return {
            ret: Some(result),
            ret2: None,
        };
        let mut asm = String::new();
        let error = emit_body(&mut asm, &ir).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("register spilling is unsupported"),
            "{error}"
        );
        assert!(asm.is_empty());
    }
}
