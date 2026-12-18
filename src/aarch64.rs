use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::error::{CodegenError::Aarch64, Result};
use crate::ir::{CmpCond, FuncIr, Inst, Op, Terminator, VReg};
use crate::lower::{OptimizedFn, ScalarAbi};

pub const ABI: ScalarAbi = ScalarAbi {
    arg_regs: 8,
    pair_align: 2,
    indirect_result: 8,
    returns_pointer: false,
};

pub fn emit(funcs: Vec<OptimizedFn>, path: &Path, want_asm: bool) -> Result<Option<String>> {
    let mut asm = String::from("\t.text\n");
    for f in funcs {
        let sym = f.symbol;
        if !sym
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.$".contains(&b))
        {
            return Err(Aarch64(format!("unsupported symbol {sym:?}")));
        }
        writeln!(asm, "\t.globl {sym}\n\t.type {sym}, %function\n{sym}:")?;
        emit_body(&mut asm, &f.ir)?;
        writeln!(asm, "\t.size {sym}, .-{sym}")?;
    }
    asm.push_str("\t.section .note.GNU-stack,\"\",%progbits\n");
    let mut child = Command::new("aarch64-linux-gnu-as")
        .arg("-o")
        .arg(path)
        .arg("-")
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Aarch64(format!("aarch64-linux-gnu-as: {e}")))?;
    let mut stdin = child.stdin.take().unwrap();
    let bytes = asm.as_bytes();
    let (written, output) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(bytes));
        let output = child.wait_with_output();
        (writer.join().unwrap(), output)
    });
    let output = output.map_err(|e| Aarch64(e.to_string()))?;
    if !output.status.success() {
        return Err(Aarch64(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    written.map_err(|e| Aarch64(e.to_string()))?;
    Ok(want_asm.then_some(asm))
}

fn emit_body(out: &mut String, ir: &FuncIr) -> Result<()> {
    let [block] = ir.blocks.as_slice() else {
        return Err(Aarch64("control flow is unsupported".into()));
    };
    let Terminator::Return { ret, ret2 } = block.term else {
        return Err(Aarch64("expected a leaf return".into()));
    };
    let mut last = vec![0; ir.next_vreg as usize];
    let mut immediates = vec![None; last.len()];
    let mut regs = vec![0; last.len()];
    let mut live = [None; 16];
    let mut used = [false; 17];
    for (i, inst) in block.insts.iter().enumerate() {
        let count = match inst.op {
            Op::Const(n) => {
                immediates[inst.dst.0 as usize] = Some(n);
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
            last[v.0 as usize] = i;
            if Some(v) != count {
                immediates[v.0 as usize] = None;
            }
        });
        if let Op::Arg { reg_idx } = inst.op {
            regs[inst.dst.0 as usize] = reg_idx;
            live[reg_idx] = Some(inst.dst);
            used[reg_idx] = true;
        }
    }
    block.term.visit_uses(|v| {
        last[v.0 as usize] = block.insts.len();
        immediates[v.0 as usize] = None;
    });
    for (i, inst) in block.insts.iter().enumerate() {
        if inst.kind.is_vec {
            return Err(Aarch64("vector operations are unsupported".into()));
        }
        if matches!(inst.op, Op::Arg { .. }) || immediates[inst.dst.0 as usize].is_some() {
            continue;
        }
        for v in std::iter::once(inst.dst).chain(inst.dst2) {
            let r = live
                .iter()
                .position(|slot| slot.is_none_or(|v| last[v.0 as usize] < i))
                .ok_or_else(|| Aarch64("register spilling is unsupported".into()))?;
            last[v.0 as usize] = last[v.0 as usize].max(i);
            live[r] = Some(v);
            used[r] = true;
            regs[v.0 as usize] = r;
        }
        used[16] |= matches!(inst.op, Op::Rol { rhs,.. } if immediates[rhs.0 as usize].is_none());
        select(out, inst, |v| regs[v.0 as usize], &immediates)?;
    }
    let returns = [ret, ret2].into_iter().flatten().count();
    if let Some(v) = ret {
        let r = regs[v.0 as usize];
        if let Some(second) = ret2 {
            used[16] = true;
            writeln!(out, "\tmov x16, x{r}")?;
            writeln!(out, "\tmov x1, x{}", regs[second.0 as usize])?;
            writeln!(out, "\tmov x0, x16")?;
        } else if r != 0 {
            writeln!(out, "\tmov x0, x{r}")?;
        }
    }
    for (r, &dirty) in used.iter().enumerate().skip(returns) {
        if dirty {
            writeln!(out, "\tmov x{r}, xzr\t// no-residue")?;
        }
    }
    writeln!(out, "\tcmp xzr, xzr\t// no-residue\n\tret")?;
    Ok(())
}

fn select(
    out: &mut String,
    inst: &Inst,
    r: impl Fn(VReg) -> usize,
    immediates: &[Option<u64>],
) -> Result<()> {
    use Op::*;
    let d = r(inst.dst);
    let hi = inst.dst2.map(&r);
    let width = |bits| if bits <= 32 { 'w' } else { 'x' };
    let kind = inst.kind;
    match inst.op {
        Const(n) => {
            writeln!(out, "\tmovz x{d}, #{}", n & 65535)?;
            for shift in [16, 32, 48] {
                let part = (n >> shift) & 65535;
                if part != 0 {
                    writeln!(out, "\tmovk x{d}, #{part}, lsl #{shift}")?;
                }
            }
        }
        Copy(v) => writeln!(out, "\tmov x{d}, x{}", r(v))?,
        Norm { src, kind } => {
            let s = r(src);
            match (kind.bits, kind.signed) {
                (64, _) => writeln!(out, "\tmov x{d}, x{s}")?,
                (32, false) => writeln!(out, "\tmov w{d}, w{s}")?,
                (32, true) => writeln!(out, "\tsxtw x{d}, w{s}")?,
                (16, false) => writeln!(out, "\tuxth w{d}, w{s}")?,
                (16, true) => writeln!(out, "\tsxth x{d}, w{s}")?,
                (8, false) => writeln!(out, "\tuxtb w{d}, w{s}")?,
                (8, true) => writeln!(out, "\tsxtb x{d}, w{s}")?,
                _ => return Err(Aarch64(format!("unsupported width {}", kind.bits))),
            }
        }
        Add(a, b) | Sub(a, b) | Mul(a, b) | And(a, b) | Or(a, b) | Xor(a, b) => {
            let op = match inst.op {
                Add(..) => "add",
                Sub(..) => "sub",
                Mul(..) => "mul",
                And(..) => "and",
                Or(..) => "orr",
                _ => "eor",
            };
            let w = width(kind.bits);
            writeln!(out, "\t{op} {w}{d}, {w}{}, {w}{}", r(a), r(b))?;
        }
        Neg(v) => {
            let w = width(kind.bits);
            writeln!(out, "\tneg {w}{d}, {w}{}", r(v))?;
        }
        Not { src, is_bool: true } => writeln!(out, "\teor x{d}, x{}, #1", r(src))?,
        Not {
            src,
            is_bool: false,
        } => {
            let w = width(kind.bits);
            writeln!(out, "\tmvn {w}{d}, {w}{}", r(src))?;
        }
        Bswap { src, bits: 16 } => writeln!(out, "\trev16 w{d}, w{}", r(src))?,
        Bswap { src, bits } => {
            let w = width(bits);
            writeln!(out, "\trev {w}{d}, {w}{}", r(src))?;
        }
        Shl { lhs, rhs, bits }
        | Shr { lhs, rhs, bits, .. }
        | Rol { lhs, rhs, bits }
        | Ror { lhs, rhs, bits }
            if matches!(bits, 32 | 64) || matches!(inst.op, Shl { .. } | Shr { .. }) =>
        {
            let w = width(bits);
            let op = match inst.op {
                Shl { .. } => "lsl",
                Shr { signed: true, .. } => "asr",
                Shr { .. } => "lsr",
                _ => "ror",
            };
            if let Some(n) = immediates[rhs.0 as usize] {
                let n = if matches!(inst.op, Rol { .. }) {
                    n.wrapping_neg()
                } else {
                    n
                };
                let amount = n % u64::from(bits);
                writeln!(out, "\t{op} {w}{d}, {w}{}, #{amount}", r(lhs))?;
                return Ok(());
            }
            let mut count = r(rhs);
            if matches!(inst.op, Rol { .. }) {
                writeln!(out, "\tneg {w}16, {w}{count}")?;
                count = 16;
            }
            writeln!(out, "\t{op} {w}{d}, {w}{}, {w}{count}", r(lhs))?;
        }
        Cmp {
            cond,
            signed,
            lhs,
            rhs,
        } => {
            let cc = match (cond, signed) {
                (CmpCond::Eq, _) => "eq",
                (CmpCond::Ne, _) => "ne",
                (CmpCond::Lt, true) => "lt",
                (CmpCond::Le, true) => "le",
                (CmpCond::Gt, true) => "gt",
                (CmpCond::Ge, true) => "ge",
                (CmpCond::Lt, false) => "lo",
                (CmpCond::Le, false) => "ls",
                (CmpCond::Gt, false) => "hi",
                (CmpCond::Ge, false) => "hs",
            };
            writeln!(out, "\tcmp x{}, x{}\n\tcset w{d}, {cc}", r(lhs), r(rhs))?;
        }
        Select {
            cond,
            true_val,
            false_val,
            ..
        } => {
            writeln!(
                out,
                "\tcmp x{}, #0\n\tcsel x{d}, x{}, x{}, ne",
                r(cond),
                r(true_val),
                r(false_val)
            )?;
        }
        LeaScale { base, scale } | IndexedAddr { base, scale, .. } => {
            let index = if let IndexedAddr { index, .. } = inst.op {
                index
            } else {
                base
            };
            let w = width(kind.bits);
            writeln!(
                out,
                "\tadd {w}{d}, {w}{}, {w}{}, lsl #{}",
                r(base),
                r(index),
                scale.trailing_zeros()
            )?;
        }
        StackArg { offset, .. } => writeln!(out, "\tldr x{d}, [sp, #{offset}]")?,
        Load { base, offset, kind }
        | Store {
            base, offset, kind, ..
        } => {
            let (op, reg) = if let Store { val, .. } = inst.op {
                ("str", r(val))
            } else {
                ("ldr", d)
            };
            let suffix = match kind.bits {
                8 => "b",
                16 => "h",
                32 | 64 => "",
                _ => return Err(Aarch64("invalid memory width".into())),
            };
            let w = if kind.bits == 64 { 'x' } else { 'w' };
            writeln!(out, "\t{op}{suffix} {w}{reg}, [x{}, #{offset}]", r(base))?;
            if op == "ldr" && kind.signed && kind.bits < 64 {
                writeln!(out, "\tsbfx x{d}, x{d}, #0, #{}", kind.bits)?;
            }
        }
        Adc64 { lhs, rhs, carry }
        | Sbb64 {
            lhs,
            rhs,
            borrow: carry,
        } => {
            let (op, cc) = if matches!(inst.op, Adc64 { .. }) {
                writeln!(out, "\tcmp x{}, #1", r(carry))?;
                ("adcs", "cs")
            } else {
                writeln!(out, "\tcmp xzr, x{}", r(carry))?;
                ("sbcs", "cc")
            };
            writeln!(out, "\t{op} x{d}, x{}, x{}", r(lhs), r(rhs))?;
            if let Some(h) = hi {
                writeln!(out, "\tcset w{h}, {cc}")?;
            }
        }
        CarryingMul64 { a, b, carry, add } => {
            let h = hi.ok_or_else(|| Aarch64("missing high product".into()))?;
            writeln!(out, "\tmul x{d}, x{}, x{}", r(a), r(b))?;
            writeln!(out, "\tumulh x{h}, x{}, x{}", r(a), r(b))?;
            for term in [carry, add] {
                writeln!(
                    out,
                    "\tadds x{d}, x{d}, x{}\n\tadc x{h}, x{h}, xzr",
                    r(term)
                )?;
            }
        }
        MulWide64(a, b) => {
            writeln!(out, "\tmul x{d}, x{}, x{}", r(a), r(b))?;
            if let Some(h) = hi {
                writeln!(out, "\tumulh x{h}, x{}, x{}", r(a), r(b))?;
            }
        }
        Add128 { lo1, hi1, lo2, hi2 } | Sub128 { lo1, hi1, lo2, hi2 } => {
            let (lo, high) = if matches!(inst.op, Add128 { .. }) {
                ("adds", "adc")
            } else {
                ("subs", "sbc")
            };
            writeln!(out, "\t{lo} x{d}, x{}, x{}", r(lo1), r(lo2))?;
            if let Some(h) = hi {
                writeln!(out, "\t{high} x{h}, x{}, x{}", r(hi1), r(hi2))?;
            }
        }
        Count { op, bits, src } if matches!(bits, 32 | 64) => {
            let w = width(bits);
            match op {
                crate::ir::Count::Leading => writeln!(out, "\tclz {w}{d}, {w}{}", r(src))?,
                crate::ir::Count::Trailing => {
                    writeln!(out, "\trbit {w}{d}, {w}{}\n\tclz {w}{d}, {w}{d}", r(src))?
                }
                _ => return Err(Aarch64("population count is unsupported".into())),
            }
        }
        _ => return Err(Aarch64(format!("unsupported operation {:?}", inst.op))),
    }
    Ok(())
}
