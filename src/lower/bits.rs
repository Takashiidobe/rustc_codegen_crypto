use super::*;
use ir::Count;

impl<'a, 'tcx> Lowerer<'a, 'tcx> {
    pub(super) fn lower_bit_operation(
        &mut self,
        func: &Operand<'tcx>,
        args: &[rustc_span::Spanned<Operand<'tcx>>],
        destination: &Place<'tcx>,
        span: Span,
    ) -> Result<bool> {
        let Operand::Constant(c) = func else {
            return Ok(false);
        };
        let ty::FnDef(id, _) = *c.ty().kind() else {
            return Ok(false);
        };
        if self.tcx.crate_name(id.krate) != sym::core || args.is_empty() {
            return Ok(false);
        }
        let name = self.tcx.item_name(id);
        let name = name.as_str();
        let count = match name {
            "ctpop" | "count_ones" => Some(Count::Ones),
            "ctlz" | "leading_zeros" => Some(Count::Leading),
            "cttz" | "trailing_zeros" => Some(Count::Trailing),
            _ => None,
        };
        if count.is_none()
            && !matches!(
                name,
                "_blsi_u64"
                    | "_blsi_u32"
                    | "_blsr_u64"
                    | "_blsr_u32"
                    | "_blsmsk_u32"
                    | "_blsmsk_u64"
                    | "_bextr_u32"
                    | "_bextr_u64"
                    | "_bextr2_u32"
                    | "_bextr2_u64"
                    | "x86_bmi_bextr_32"
                    | "x86_bmi_bextr_64"
                    | "wrapping_neg"
                    | "wrapping_sub"
            )
        {
            return Ok(false);
        }
        let ty = args[0].node.ty(&self.body.local_decls, self.tcx);
        if !matches!(ty.kind(), ty::Uint(_) | ty::Int(_)) {
            return Ok(false);
        }
        let kind = self.int_kind(ty, span)?;
        if kind.bits > 64 {
            return Ok(false);
        }
        let dest = self.place_local(destination, span)?;
        let x = self.load_scalar(&args[0].node, span)?;
        let v = if let Some(op) = count {
            self.bit_count(x, kind.bits, op)
        } else if name.contains("bextr") {
            let mut control = self.load_scalar(&args[1].node, span)?;
            if args.len() == 3 {
                let len = self.load_scalar(&args[2].node, span)?;
                let byte = self.push(RAW_U64, Op::Const(255));
                let start = self.push(RAW_U64, Op::And(control, byte));
                let eight = self.push(RAW_U64, Op::Const(8));
                let len = self.push(
                    RAW_U64,
                    Op::Shl {
                        lhs: len,
                        rhs: eight,
                        bits: 64,
                    },
                );
                control = self.push(RAW_U64, Op::Or(start, len));
            }
            if self.features.bmi1 {
                self.push(kind, Op::Bextr { src: x, control })
            } else {
                self.extract_bits(x, control, kind)
            }
        } else if name == "wrapping_sub" || name == "wrapping_neg" {
            let op = if args.len() == 1 {
                Op::Neg(x)
            } else {
                Op::Sub(x, self.load_scalar(&args[1].node, span)?)
            };
            let src = self.push(kind, op);
            self.push(kind, Op::Norm { src, kind })
        } else {
            let t = if name.starts_with("_blsi") {
                self.push(kind, Op::Neg(x))
            } else {
                let one = self.push(kind, Op::Const(1));
                self.push(kind, Op::Sub(x, one))
            };
            self.push(
                kind,
                if name.starts_with("_blsmsk") {
                    Op::Xor(x, t)
                } else {
                    Op::And(x, t)
                },
            )
        };
        self.locals[dest.as_usize()] = Some(LocalVal::Scalar(v));
        Ok(true)
    }

    fn shr64(&mut self, lhs: VReg, n: u64) -> VReg {
        let rhs = self.push(RAW_U64, Op::Const(n));
        self.push(
            RAW_U64,
            Op::Shr {
                lhs,
                rhs,
                bits: 64,
                signed: false,
            },
        )
    }

    fn extract_bits(&mut self, x: VReg, control: VReg, kind: IntKind) -> VReg {
        let byte = self.push(RAW_U64, Op::Const(255));
        let start = self.push(RAW_U64, Op::And(control, byte));
        let high = self.shr64(control, 8);
        let len = self.push(RAW_U64, Op::And(high, byte));
        let one = self.push(RAW_U64, Op::Const(1));
        let limit = self.push(RAW_U64, Op::Const(63));
        let x = self.push(kind, Op::Norm { src: x, kind });
        let part = self.push(
            RAW_U64,
            Op::Shr {
                lhs: x,
                rhs: start,
                bits: 64,
                signed: false,
            },
        );
        let end = self.push(
            RAW_U64,
            Op::Shl {
                lhs: one,
                rhs: len,
                bits: 64,
            },
        );
        let mask = self.push(RAW_U64, Op::Sub(end, one));
        let diff = self.push(RAW_U64, Op::Sub(limit, len));
        let overflow = self.shr64(diff, 63);
        let full = self.push(RAW_U64, Op::Neg(overflow));
        let mask = self.push(RAW_U64, Op::Or(mask, full));
        let diff = self.push(RAW_U64, Op::Sub(limit, start));
        let overflow = self.shr64(diff, 63);
        let valid = self.push(RAW_U64, Op::Sub(overflow, one));
        let mask = self.push(RAW_U64, Op::And(valid, mask));
        self.push(kind, Op::And(part, mask))
    }

    fn bit_count(&mut self, mut x: VReg, bits: u32, op: Count) -> VReg {
        let result = IntKind { bits: 32, ..RAW_U64 };
        let native = match op {
            Count::Ones => self.features.popcnt,
            Count::Leading => self.tcx.sess.target.arch == Arch::AArch64 || self.features.lzcnt,
            Count::Trailing => self.tcx.sess.target.arch == Arch::AArch64 || self.features.bmi1,
        };
        if native && bits >= 32 {
            return self.push(result, Op::Count { op, bits, src: x });
        }
        let mask = self.push(RAW_U64, Op::Const(u64::MAX >> (64 - bits)));
        if op == Count::Leading {
            x = self.push(RAW_U64, Op::And(x, mask));
            for n in [1, 2, 4, 8, 16, 32] {
                if n >= bits {
                    break;
                }
                let y = self.shr64(x, n.into());
                x = self.push(RAW_U64, Op::Or(x, y));
            }
            x = self.push(
                RAW_U64,
                Op::Not {
                    src: x,
                    is_bool: false,
                },
            );
        } else if op == Count::Trailing {
            let one = self.push(RAW_U64, Op::Const(1));
            let prev = self.push(RAW_U64, Op::Sub(x, one));
            let inv = self.push(
                RAW_U64,
                Op::Not {
                    src: x,
                    is_bool: false,
                },
            );
            x = self.push(RAW_U64, Op::And(prev, inv));
        }
        x = self.push(RAW_U64, Op::And(x, mask));
        if self.features.popcnt {
            return self.push(
                result,
                Op::Count {
                    op: Count::Ones,
                    bits: 64,
                    src: x,
                },
            );
        }
        for (n, m) in [
            (1, 0x5555555555555555),
            (2, 0x3333333333333333),
            (4, 0x0f0f0f0f0f0f0f0f),
        ] {
            let mask = self.push(RAW_U64, Op::Const(m));
            let y = self.shr64(x, n);
            let lo = self.push(RAW_U64, Op::And(x, mask));
            let hi = self.push(RAW_U64, Op::And(y, mask));
            x = self.push(RAW_U64, Op::Add(lo, hi));
        }
        let factor = self.push(RAW_U64, Op::Const(0x0101010101010101));
        let sum = self.push(RAW_U64, Op::Mul(x, factor));
        self.shr64(sum, 56)
    }
}
