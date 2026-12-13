use super::*;
use ir::LaneShift::{self, *};

pub(super) fn temporaries(op: LaneShift, bits: u32, f: TargetFeatures) -> usize {
    let rotate = matches!(op, Rol64 | Ror64);
    if bits == 512 || (rotate && f.avx512f && f.avx512vl) || (!rotate && f.avx2) {
        0
    } else if rotate && !f.avx2 {
        3
    } else {
        2
    }
}

pub(super) fn emit(
    a: &mut CodeAssembler,
    allocs: &[Allocation],
    op: LaneShift,
    bits: u32,
    f: TargetFeatures,
) -> Result<()> {
    let reg = |i: usize| allocs[i].as_reg().unwrap();
    macro_rules! native {
        ($r:ident) => {{
            let (d, x, n) = ($r(reg(0)), $r(reg(1)), $r(reg(2)));
            match op {
                Left64 => a.vpsllvq(d, x, n)?,
                Right64 => a.vpsrlvq(d, x, n)?,
                Signed32 => a.vpsravd(d, x, n)?,
                Rol64 => a.vprolvq(d, x, n)?,
                Ror64 => a.vprorvq(d, x, n)?,
            }
        }};
    }
    if allocs.len() == 3 {
        match bits {
            512 => native!(zmm),
            256 => native!(ymm),
            _ => native!(xmm),
        }
        return Ok(());
    }
    if f.avx2 {
        macro_rules! rotate {
            ($r:ident) => {{
                let (d, x, n, m, t) = ($r(reg(0)), $r(reg(1)), $r(reg(2)), $r(reg(3)), $r(reg(4)));
                a.vpsllq(m, n, 58)?;
                a.vpsrlq(m, m, 58)?;
                a.vpxor(t, t, t)?;
                a.vpsubq(t, t, m)?;
                a.vpsllq(t, t, 58)?;
                a.vpsrlq(t, t, 58)?;
                if op == Rol64 {
                    a.vpsllvq(d, x, m)?;
                    a.vpsrlvq(t, x, t)?;
                } else {
                    a.vpsrlvq(d, x, m)?;
                    a.vpsllvq(t, x, t)?;
                }
                a.vpor(d, d, t)?;
            }};
        }
        if bits == 256 {
            rotate!(ymm)
        } else {
            rotate!(xmm)
        }
        return Ok(());
    }
    let (d, x, n, m, t) = (xmm(reg(0)), xmm(reg(1)), xmm(reg(2)), xmm(reg(3)), xmm(reg(4)));
    let signed = op == Signed32;
    let rotate = matches!(op, Rol64 | Ror64);
    a.movdqa(d, x)?;
    for bit in 0..if signed { 5 } else { 6 } {
        let step = 1i32 << bit;
        a.movdqa(m, n)?;
        if signed {
            a.pslld(m, 31 - bit)?;
        } else {
            a.psllq(m, 63 - bit)?;
        }
        a.psrad(m, 31)?;
        if !signed {
            a.pshufd(m, m, 0xf5)?;
        }
        a.movdqa(t, d)?;
        match op {
            Left64 | Rol64 => a.psllq(t, step)?,
            Right64 | Ror64 => a.psrlq(t, step)?,
            Signed32 => a.psrad(t, step)?,
        }
        if rotate {
            let u = xmm(reg(5));
            a.movdqa(u, d)?;
            if op == Rol64 {
                a.psrlq(u, 64 - step)?;
            } else {
                a.psllq(u, 64 - step)?;
            }
            a.por(t, u)?;
        }
        a.pand(t, m)?;
        a.pandn(m, d)?;
        a.por(m, t)?;
        a.movdqa(d, m)?;
    }
    if !rotate {
        a.movdqa(m, n)?;
        if signed {
            a.psrld(m, 5)?;
        } else {
            a.psrlq(m, 6)?;
        }
        a.pxor(t, t)?;
        a.pcmpeqd(m, t)?;
        if !signed {
            a.pshufd(t, m, 0xb1)?;
            a.pand(m, t)?;
        }
        a.pand(d, m)?;
        if signed {
            a.movdqa(t, x)?;
            a.psrad(t, 31)?;
            a.pandn(m, t)?;
            a.por(d, m)?;
        }
    }
    Ok(())
}

pub(super) fn split_wide(func: &mut FuncIr, f: TargetFeatures) -> Result<()> {
    let width = if f.avx512f {
        return Ok(());
    } else if f.avx2 {
        256
    } else {
        128
    };
    let wide = |k: IntKind| k.is_vec && k.bits > width;
    if !func
        .blocks
        .iter()
        .any(|bb| bb.insts.iter().any(|i| wide(i.kind)) || bb.params.iter().any(|p| wide(p.1)))
    {
        return Ok(());
    }
    let unsupported = crate::error::CodegenError::UnsupportedWideVector { width };
    let mut maps: Vec<Vec<VReg>> = (1..512 / width)
        .map(|_| (0..func.next_vreg).map(VReg).collect())
        .collect();
    for bb in &func.blocks {
        if bb.params.iter().any(|p| wide(p.1)) {
            return Err(unsupported);
        }
        for inst in &bb.insts {
            if !wide(inst.kind) {
                continue;
            }
            match inst.op {
                Op::VLoad { .. }
                | Op::VStore { .. }
                | Op::VConst(_)
                | Op::LaneShift { .. }
                | Op::Copy(_)
                | Op::VAdd32(..)
                | Op::VSub32(..)
                | Op::VAnd(..)
                | Op::VAndNot(..)
                | Op::VOr(..)
                | Op::VXor(..)
                | Op::VShl32 { .. }
                | Op::VShr32 { .. }
                | Op::VRol32 { .. } => {}
                _ => return Err(unsupported),
            }
            for map in maps.iter_mut().take((inst.kind.bits / width - 1) as usize) {
                map[inst.dst.0 as usize] = VReg(func.next_vreg);
                func.next_vreg += 1;
            }
        }
    }
    for bb in &mut func.blocks {
        let mut escapes = false;
        let mut check = |v: VReg| escapes |= maps[0][v.0 as usize] != v;
        bb.term.visit_uses(&mut check);
        for mut inst in std::mem::take(&mut bb.insts) {
            if !wide(inst.kind) {
                inst.op.visit_uses(&mut check);
                bb.insts.push(inst);
                continue;
            }
            let parts = inst.kind.bits / width;
            inst.kind.bits = width;
            bb.insts.push(inst.clone());
            for (i, map) in maps.iter().take(parts as usize - 1).enumerate() {
                let mut part = inst.clone();
                part.dst = map[inst.dst.0 as usize];
                part.op.remap(map);
                if let Op::VLoad { offset, .. } | Op::VStore { offset, .. } = &mut part.op {
                    *offset = offset
                        .checked_add((i as i32 + 1) * (width as i32 / 8))
                        .ok_or(crate::error::CodegenError::UnsupportedWideVector { width })?;
                }
                bb.insts.push(part);
            }
        }
        if escapes {
            return Err(unsupported);
        }
    }
    Ok(())
}
