use std::fmt::Write as _;

use regalloc2::{
    Allocation, Block, Edit, Function, Inst, InstOrEdit, InstRange, MachineEnv, Operand, PReg,
    PRegSet, RegClass, RegallocOptions, VReg,
};

use crate::error::{CodegenError::Aarch64, Result};
use crate::ir::{self, FuncIr, Op, Terminator};

pub(super) const SCRATCH: usize = 16;
const OFFSET_REG: usize = 17;
const SCALED_LIMIT: usize = 4096 * 8;
const CALLEE_SAVED: std::ops::Range<usize> = 19..29;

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
        .ok_or_else(|| Aarch64("expected a register operand".into()))
}

struct Frame {
    saved: Vec<usize>,
    spills: usize,
    size: usize,
}

impl Frame {
    fn new(output: &regalloc2::Output) -> Self {
        let mut used = PRegSet::empty();
        let moves = output.edits.iter().map(|(_, Edit::Move { to, .. })| to);
        for alloc in output.allocs.iter().chain(moves) {
            if let Some(reg) = alloc.as_reg() {
                used.add(reg);
            }
        }
        let saved: Vec<_> = CALLEE_SAVED.filter(|&r| used.contains(preg(r))).collect();
        let spills = output.num_spillslots;
        let size = ((saved.len() + spills) * 8).next_multiple_of(16);
        Self {
            saved,
            spills,
            size,
        }
    }

    fn adjust(&self, out: &mut String, op: &str) -> Result<()> {
        let mut bytes = self.size;
        while bytes >= 4096 {
            writeln!(out, "\t{op} sp, sp, #1, lsl #12")?;
            bytes -= 4096;
            if op == "sub" && bytes != 0 {
                writeln!(out, "\tstr xzr, [sp]")?;
            }
        }
        if bytes != 0 {
            writeln!(out, "\t{op} sp, sp, #{bytes}")?;
        }
        Ok(())
    }

    fn spill_access(
        &self,
        out: &mut String,
        op: &str,
        reg: impl std::fmt::Display,
        slot: usize,
    ) -> Result<()> {
        debug_assert!(slot < self.spills);
        let offset = (self.saved.len() + slot) * 8;
        if offset < SCALED_LIMIT {
            writeln!(out, "\t{op} {reg}, [sp, #{offset}]")?;
        } else {
            super::materialize(out, OFFSET_REG, offset as u64)?;
            writeln!(out, "\t{op} {reg}, [sp, x{OFFSET_REG}]")?;
        }
        Ok(())
    }

    fn emit_move(&self, out: &mut String, from: Allocation, to: Allocation) -> Result<()> {
        if let Some(slot) = from.as_stack() {
            self.spill_access(out, "ldr", format_args!("x{}", register(to)?), slot.index())
        } else if let Some(slot) = to.as_stack() {
            self.spill_access(
                out,
                "str",
                format_args!("x{}", register(from)?),
                slot.index(),
            )
        } else {
            writeln!(out, "\tmov x{}, x{}", register(to)?, register(from)?)?;
            Ok(())
        }
    }

    fn transfer(&self, out: &mut String, op: &str) -> Result<()> {
        for (i, pair) in self.saved.chunks(2).enumerate() {
            let offset = i * 16;
            if let [a, b] = pair {
                writeln!(out, "\t{op}p x{a}, x{b}, [sp, #{offset}]")?;
            } else {
                writeln!(out, "\t{op}r x{}, [sp, #{offset}]", pair[0])?;
            }
        }
        Ok(())
    }
}

pub(super) fn emit_body(out: &mut String, ir: &FuncIr) -> Result<()> {
    let leaf = lower(ir)?;
    let mut env = machine_env();
    let opts = RegallocOptions {
        validate_ssa: cfg!(debug_assertions),
        ..Default::default()
    };
    let mut output = regalloc2::run(&leaf, &env, &opts)?;
    // regalloc2 rotates within each preference set, so mixing in callee saves forces needless frames.
    if output.num_spillslots != 0 {
        env.preferred_regs_by_class[0] = (0..SCRATCH).map(preg).collect();
        env.non_preferred_regs_by_class[0] = CALLEE_SAVED.map(preg).collect();
        output = regalloc2::run(&leaf, &env, &opts)?;
    }
    #[cfg(debug_assertions)]
    {
        let mut checker = regalloc2::checker::Checker::new(&leaf, &env);
        checker.prepare(&output);
        checker
            .run()
            .map_err(|e| Aarch64(format!("invalid allocation: {e:?}")))?;
    }
    let frame = Frame::new(&output);
    if frame.size != 0 {
        frame.adjust(out, "sub")?;
        frame.transfer(out, "st")?;
    }
    let mut dirty = [false; CALLEE_SAVED.end];
    let mut regs = vec![0; leaf.num_vregs()];
    for item in output.block_insts_and_edits(&leaf, leaf.entry_block()) {
        match item {
            InstOrEdit::Edit(Edit::Move { from, to }) => {
                if let Some(dst) = to.as_reg() {
                    dirty[dst.hw_enc()] = true;
                }
                frame.emit_move(out, *from, *to)?;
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
                    super::select(
                        out,
                        body,
                        |v| regs[v.0 as usize],
                        &leaf.immediates,
                        frame.size,
                    )?;
                }
            }
        }
    }
    for slot in 0..frame.spills {
        frame.spill_access(out, "str", "xzr", slot)?;
    }
    dirty[OFFSET_REG] = frame.size > SCALED_LIMIT;
    for (r, used) in dirty[..=OFFSET_REG].iter().copied().enumerate() {
        if used {
            writeln!(out, "\tmov x{r}, xzr\t// no-residue")?;
        }
    }
    if frame.size != 0 {
        frame.transfer(out, "ld")?;
        frame.adjust(out, "add")?;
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
    fn stack_arguments_cross_scaled_load_limit_after_framing() {
        let load = |offset, frame_size| -> Result<String> {
            let mut ir = FuncIr::new();
            ir.push(U64, Op::StackArg { offset, kind: U64 });
            let mut asm = String::new();
            super::super::select(&mut asm, &ir.blocks[0].insts[0], |_| 3, &[], frame_size)?;
            Ok(asm)
        };
        assert_eq!(load(32760, 0).unwrap(), "\tldr x3, [sp, #32760]\n");
        assert_eq!(
            load(32760, 16).unwrap(),
            "\tmovz x3, #32776\n\tldr x3, [sp, x3]\n"
        );
        assert_eq!(
            load(i32::MAX - 7, 16).unwrap(),
            "\tmovz x3, #8\n\tmovk x3, #32768, lsl #16\n\tldr x3, [sp, x3]\n"
        );
        assert!(load(-8, 16).is_err());
    }

    #[test]
    fn large_spill_offsets_leave_cycle_scratch_intact() {
        let frame = Frame {
            saved: vec![],
            spills: 4097,
            size: 32784,
        };
        let mut asm = String::new();
        frame.adjust(&mut asm, "sub").unwrap();
        assert_eq!(asm.matches("sub sp, sp, #1, lsl #12").count(), 8);
        assert_eq!(asm.matches("str xzr, [sp]").count(), 8);
        assert!(asm.ends_with("sub sp, sp, #16\n"));
        asm.clear();
        let scratch = Allocation::reg(preg(SCRATCH));
        let slot = Allocation::stack(regalloc2::SpillSlot::new(4096));
        frame.emit_move(&mut asm, scratch, slot).unwrap();
        frame.emit_move(&mut asm, slot, scratch).unwrap();
        frame.spill_access(&mut asm, "str", "xzr", 4096).unwrap();
        assert_eq!(
            asm,
            concat!(
                "\tmovz x17, #32768\n\tstr x16, [sp, x17]\n",
                "\tmovz x17, #32768\n\tldr x16, [sp, x17]\n",
                "\tmovz x17, #32768\n\tstr xzr, [sp, x17]\n",
            )
        );
    }

    #[test]
    fn pressure_spills_and_scrubs_before_restoring_registers() {
        let mut ir = FuncIr::new();
        let values: Vec<_> = (0..=SCRATCH + CALLEE_SAVED.len())
            .map(|i| ir.push(U64, Op::Const(i as u64)))
            .collect();
        let result = values
            .into_iter()
            .reduce(|a, b| ir.push(U64, Op::Add(a, b)))
            .unwrap();
        let asm = assemble(ir, result, None);
        let (body, _) = asm.split_once("\tldp ").unwrap();
        assert!(body.contains("\tstr x"), "{asm}");
        assert!(body.contains("\tldr x"), "{asm}");
        assert!(body.contains("\tstr xzr, [sp, #80]"), "{asm}");
    }
}
