use crate::ir::{BlockId, CmpCond, FuncIr, Inst, IntKind, Op, Terminator, VReg};

#[derive(Clone, Debug)]
pub enum RegionTerm {
    Return { ret: Option<VReg>, ret2: Option<VReg> },
    Yield { outputs: Vec<VReg> },
    CondYield { cond: VReg, outputs: Vec<VReg>, cond_inverted: bool, exit_outputs: Vec<VReg> },
}

#[derive(Clone, Debug)]
pub struct Region {
    pub params: Vec<(VReg, IntKind)>,
    pub nodes: Vec<RvsdgNode>,
    pub term: RegionTerm,
}

#[derive(Clone, Debug)]
pub enum RvsdgNode {
    Simple(Inst),
    Gamma {
        cond: VReg,
        then_region: Region,
        else_region: Region,
        outputs: Vec<(VReg, IntKind)>,
    },
    Loop {
        params: Vec<(VReg, IntKind)>,
        init_args: Vec<VReg>,
        cond_region: Region,
        body_region: Region,
        outputs: Vec<(VReg, IntKind)>,
    },
    Theta {
        params: Vec<(VReg, IntKind)>,
        init_args: Vec<VReg>,
        body_region: Region,
        outputs: Vec<(VReg, IntKind)>,
    },
}

#[derive(Clone)]
pub struct RvsdgFunc {
    pub root: Region,
    pub next_vreg: u32,
    pub call_syms: Vec<String>,
    pub noalias_arg_regs: u32,
    pub deref_arg_bytes: [u32; crate::ir::ARG_SLOTS],
}

pub fn func_ir_to_rvsdg(func: &FuncIr) -> RvsdgFunc {
    if func.is_single_block() {
        let bb = &func.blocks[0];
        let term = match bb.term {
            Terminator::Return { ret, ret2 } => RegionTerm::Return { ret, ret2 },
            _ => unreachable!("single-block FuncIr must end in Return"),
        };
        return RvsdgFunc {
            root: Region {
                params: bb.params.clone(),
                nodes: bb.insts.iter().cloned().map(RvsdgNode::Simple).collect(),
                term,
            },
            next_vreg: func.next_vreg,
            call_syms: func.call_syms.clone(),
            noalias_arg_regs: func.noalias_arg_regs,
            deref_arg_bytes: func.deref_arg_bytes,
        };
    }

    let n = func.blocks.len();
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (bi, bb) in func.blocks.iter().enumerate() {
        match bb.term {
            Terminator::Goto { target, .. } => preds[target.0 as usize].push(bi),
            Terminator::Branch { then_bb, else_bb, .. } => {
                preds[then_bb.0 as usize].push(bi);
                preds[else_bb.0 as usize].push(bi);
            }
            Terminator::Return { .. } => {}
        }
    }

    // Dominators: dom[b][d] == true iff d dominates b.
    let mut dom = vec![vec![true; n]; n];
    for d in 1..n {
        dom[0][d] = false;
    }
    loop {
        let mut changed = false;
        for b in 1..n {
            if preds[b].is_empty() {
                continue;
            }
            for d in 0..n {
                let new_val = if d == b {
                    true
                } else {
                    preds[b].iter().all(|&p| dom[p][d])
                };
                if dom[b][d] != new_val {
                    dom[b][d] = new_val;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Natural loops keyed by header block index.
    let mut loop_nodes: Vec<Option<Vec<bool>>> = vec![None; n];
    for (u, bb) in func.blocks.iter().enumerate() {
        let mut add_backedge = |h: usize| {
            let entry = loop_nodes[h].get_or_insert_with(|| vec![false; n]);
            entry[h] = true;
            let mut stack = vec![u];
            while let Some(b) = stack.pop() {
                if !entry[b] {
                    entry[b] = true;
                    for &p in &preds[b] {
                        if !entry[p] {
                            stack.push(p);
                        }
                    }
                }
            }
        };
        match bb.term {
            Terminator::Goto { target, .. } if dom[u][target.0 as usize] => {
                add_backedge(target.0 as usize);
            }
            Terminator::Branch { then_bb, else_bb, .. } => {
                if dom[u][then_bb.0 as usize] {
                    add_backedge(then_bb.0 as usize);
                }
                if dom[u][else_bb.0 as usize] {
                    add_backedge(else_bb.0 as usize);
                }
            }
            _ => {}
        }
    }

    let mut ctx = Structurer {
        func,
        loop_nodes: &loop_nodes,
        next_vreg: func.next_vreg,
    };
    let root = ctx.structure_region(0, &[], None, Vec::new());
    RvsdgFunc {
        root,
        next_vreg: ctx.next_vreg,
        call_syms: func.call_syms.clone(),
        noalias_arg_regs: func.noalias_arg_regs,
        deref_arg_bytes: func.deref_arg_bytes,
    }
}

struct Structurer<'a> {
    func: &'a FuncIr,
    loop_nodes: &'a [Option<Vec<bool>>],
    next_vreg: u32,
}

impl<'a> Structurer<'a> {
    fn fresh(&mut self) -> VReg {
        let v = VReg(self.next_vreg);
        self.next_vreg += 1;
        v
    }

    fn emit_param_copies(&self, nodes: &mut Vec<RvsdgNode>, target: usize, args: &[VReg]) {
        for (&(param, kind), &arg) in self.func.blocks[target].params.iter().zip(args) {
            if param != arg {
                nodes.push(RvsdgNode::Simple(Inst {
                    dst: param,
                    dst2: None,
                    kind,
                    op: Op::Copy(arg),
                }));
            }
        }
    }

    fn find_merge_block(&self, a: usize, b: usize, stop_blocks: &[usize]) -> Option<usize> {
        let mut ra = vec![false; self.func.blocks.len()];
        let mut stack = vec![a];
        while let Some(x) = stack.pop() {
            if ra[x] || stop_blocks.contains(&x) {
                continue;
            }
            ra[x] = true;
            match self.func.blocks[x].term {
                Terminator::Goto { target, .. } => stack.push(target.0 as usize),
                Terminator::Branch { then_bb, else_bb, .. } => {
                    stack.push(then_bb.0 as usize);
                    stack.push(else_bb.0 as usize);
                }
                Terminator::Return { .. } => {}
            }
        }

        let mut visited = vec![false; self.func.blocks.len()];
        let mut queue = std::collections::VecDeque::new();
        queue.push_back(b);
        while let Some(x) = queue.pop_front() {
            if visited[x] || stop_blocks.contains(&x) {
                continue;
            }
            visited[x] = true;
            if ra[x] {
                return Some(x);
            }
            match self.func.blocks[x].term {
                Terminator::Goto { target, .. } => queue.push_back(target.0 as usize),
                Terminator::Branch { then_bb, else_bb, .. } => {
                    queue.push_back(then_bb.0 as usize);
                    queue.push_back(else_bb.0 as usize);
                }
                Terminator::Return { .. } => {}
            }
        }
        None
    }

    fn structure_region(
        &mut self,
        start: usize,
        stop_blocks: &[usize],
        active_loop: Option<usize>,
        init_args: Vec<VReg>,
    ) -> Region {
        let mut nodes = Vec::new();
        let params = if active_loop == Some(start) {
            self.func.blocks[start].params.clone()
        } else {
            Vec::new()
        };
        let mut pending_init_args: Option<(usize, Vec<VReg>)> = None;
        if active_loop != Some(start) && !init_args.is_empty() {
            if self.loop_nodes[start].is_some() {
                pending_init_args = Some((start, init_args));
            } else {
                self.emit_param_copies(&mut nodes, start, &init_args);
            }
        }

        let mut curr = start;
        loop {
            if active_loop != Some(curr)
                && let Some(in_loop) = &self.loop_nodes[curr]
            {
                // Head-controlled loop: `curr` is header with `Branch` to inside/outside loop.
                if let Terminator::Branch {
                    cond,
                    then_bb,
                    ref then_args,
                    else_bb,
                    ref else_args,
                } = self.func.blocks[curr].term
                {
                    let t_in = in_loop[then_bb.0 as usize];
                    let e_in = in_loop[else_bb.0 as usize];
                    if t_in != e_in {
                        let (body_start, body_args, exit_bb, exit_args, inverted) = if t_in {
                            (then_bb.0 as usize, then_args.clone(), else_bb.0 as usize, else_args.clone(), false)
                        } else {
                            (else_bb.0 as usize, else_args.clone(), then_bb.0 as usize, then_args.clone(), true)
                        };
                        let cond_region = Region {
                            params: self.func.blocks[curr].params.clone(),
                            nodes: self.func.blocks[curr]
                                .insts
                                .iter()
                                .cloned()
                                .map(RvsdgNode::Simple)
                                .collect(),
                            term: RegionTerm::CondYield {
                                cond,
                                outputs: body_args,
                                cond_inverted: inverted,
                                exit_outputs: exit_args,
                            },
                        };
                        let mut body_stops = stop_blocks.to_vec();
                        body_stops.push(curr);
                        let mut body_region = self.structure_region(body_start, &body_stops, Some(curr), Vec::new());
                        body_region.params = self.func.blocks[body_start].params.clone();
                        let loop_params = self.func.blocks[curr].params.clone();
                        let loop_init = if let Some((h, args)) = pending_init_args.take()
                            && h == curr
                        {
                            args
                        } else {
                            loop_params.iter().map(|&(v, _)| v).collect()
                        };
                        let exit_params = self.func.blocks[exit_bb].params.clone();
                        nodes.push(RvsdgNode::Loop {
                            params: loop_params,
                            init_args: loop_init,
                            cond_region,
                            body_region,
                            outputs: exit_params,
                        });
                        curr = exit_bb;
                        if stop_blocks.contains(&curr) {
                            return Region {
                                params,
                                nodes,
                                term: RegionTerm::Yield { outputs: Vec::new() },
                            };
                        }
                        continue;
                    }
                }

                // Tail-controlled loop (`Theta`): body starts at `curr`, back-edge has `Branch`.
                let mut body_stops = stop_blocks.to_vec();
                body_stops.push(curr);
                let body_region = self.structure_region(curr, &body_stops, Some(curr), Vec::new());
                let loop_params = self.func.blocks[curr].params.clone();
                let loop_init = if let Some((h, args)) = pending_init_args.take()
                    && h == curr
                {
                    args
                } else {
                    loop_params.iter().map(|&(v, _)| v).collect()
                };
                // Find the exit block from the back-edge branch inside the loop.
                let mut exit_bb = None;
                for (bi, &in_l) in in_loop.iter().enumerate() {
                    if !in_l {
                        continue;
                    }
                    if let Terminator::Branch { then_bb, else_bb, .. } = self.func.blocks[bi].term {
                        if !in_loop[then_bb.0 as usize] {
                            exit_bb = Some(then_bb.0 as usize);
                            break;
                        }
                        if !in_loop[else_bb.0 as usize] {
                            exit_bb = Some(else_bb.0 as usize);
                            break;
                        }
                    }
                }
                let exit_idx = exit_bb.expect("loop must have an exit block");
                let exit_params = self.func.blocks[exit_idx].params.clone();
                nodes.push(RvsdgNode::Theta {
                    params: loop_params,
                    init_args: loop_init,
                    body_region,
                    outputs: exit_params,
                });
                curr = exit_idx;
                if stop_blocks.contains(&curr) {
                    return Region {
                        params,
                        nodes,
                        term: RegionTerm::Yield { outputs: Vec::new() },
                    };
                }
                continue;
            }

            let bb = &self.func.blocks[curr];
            for inst in &bb.insts {
                nodes.push(RvsdgNode::Simple(inst.clone()));
            }

            match &bb.term {
                Terminator::Return { ret, ret2 } => {
                    return Region {
                        params,
                        nodes,
                        term: RegionTerm::Return { ret: *ret, ret2: *ret2 },
                    };
                }
                Terminator::Goto { target, args } => {
                    let t = target.0 as usize;
                    if stop_blocks.contains(&t) {
                        return Region {
                            params,
                            nodes,
                            term: RegionTerm::Yield { outputs: args.clone() },
                        };
                    }
                    if self.loop_nodes[t].is_some() && active_loop != Some(t) {
                        pending_init_args = Some((t, args.clone()));
                    } else {
                        self.emit_param_copies(&mut nodes, t, args);
                    }
                    curr = t;
                }
                Terminator::Branch {
                    cond,
                    then_bb,
                    then_args,
                    else_bb,
                    else_args,
                } => {
                    let t = then_bb.0 as usize;
                    let e = else_bb.0 as usize;
                    if active_loop.is_some() && (stop_blocks.contains(&t) || stop_blocks.contains(&e)) {
                        let inverted = stop_blocks.contains(&e) && !stop_blocks.contains(&t);
                        let (outputs, exit_outputs) = if inverted {
                            (else_args.clone(), then_args.clone())
                        } else {
                            (then_args.clone(), else_args.clone())
                        };
                        return Region {
                            params,
                            nodes,
                            term: RegionTerm::CondYield {
                                cond: *cond,
                                outputs,
                                cond_inverted: inverted,
                                exit_outputs,
                            },
                        };
                    }

                    let merge = self.find_merge_block(t, e, stop_blocks);
                    let mut child_stops = stop_blocks.to_vec();
                    if let Some(m) = merge {
                        child_stops.push(m);
                    }
                    let then_region = if Some(t) == merge || stop_blocks.contains(&t) {
                        Region {
                            params: Vec::new(),
                            nodes: Vec::new(),
                            term: RegionTerm::Yield { outputs: then_args.clone() },
                        }
                    } else {
                        self.structure_region(t, &child_stops, None, then_args.clone())
                    };
                    let else_region = if Some(e) == merge || stop_blocks.contains(&e) {
                        Region {
                            params: Vec::new(),
                            nodes: Vec::new(),
                            term: RegionTerm::Yield { outputs: else_args.clone() },
                        }
                    } else {
                        self.structure_region(e, &child_stops, None, else_args.clone())
                    };

                    let outputs = if let Some(m) = merge {
                        let orig = &self.func.blocks[m].params;
                        orig.iter().map(|&(_, k)| (self.fresh(), k)).collect()
                    } else {
                        Vec::new()
                    };

                    nodes.push(RvsdgNode::Gamma {
                        cond: *cond,
                        then_region,
                        else_region,
                        outputs: outputs.clone(),
                    });

                    if let Some(m) = merge {
                        for (&(orig_p, kind), &(fresh_p, _)) in
                            self.func.blocks[m].params.iter().zip(&outputs)
                        {
                            nodes.push(RvsdgNode::Simple(Inst {
                                dst: orig_p,
                                dst2: None,
                                kind,
                                op: Op::Copy(fresh_p),
                            }));
                        }
                        curr = m;
                        if stop_blocks.contains(&curr) {
                            return Region {
                                params,
                                nodes,
                                term: RegionTerm::Yield { outputs: Vec::new() },
                            };
                        }
                    } else {
                        return Region {
                            params,
                            nodes,
                            term: RegionTerm::Return { ret: None, ret2: None },
                        };
                    }
                }
            }
        }
    }
}

pub fn rvsdg_to_func_ir(rvsdg: &RvsdgFunc) -> FuncIr {
    let mut func = FuncIr {
        blocks: Vec::new(),
        next_vreg: rvsdg.next_vreg,
        call_syms: rvsdg.call_syms.clone(),
        noalias_arg_regs: rvsdg.noalias_arg_regs,
        deref_arg_bytes: rvsdg.deref_arg_bytes,
    };
    let entry = func.new_block();
    func.blocks[entry.0 as usize].params = rvsdg.root.params.clone();
    emit_region(&mut func, entry, &rvsdg.root, None);
    func
}

fn emit_region(func: &mut FuncIr, mut cur_bb: BlockId, region: &Region, cont: Option<BlockId>) {
    for node in &region.nodes {
        match node {
            RvsdgNode::Simple(inst) => {
                func.blocks[cur_bb.0 as usize].insts.push(inst.clone());
            }
            RvsdgNode::Gamma {
                cond,
                then_region,
                else_region,
                outputs,
            } => {
                let then_bb = func.new_block();
                let else_bb = func.new_block();
                let merge_bb = if outputs.is_empty() && cont.is_none() {
                    None
                } else {
                    let m = func.new_block();
                    func.blocks[m.0 as usize].params = outputs.clone();
                    Some(m)
                };
                func.blocks[cur_bb.0 as usize].term = Terminator::Branch {
                    cond: *cond,
                    then_bb,
                    then_args: Vec::new(),
                    else_bb,
                    else_args: Vec::new(),
                };
                emit_region(func, then_bb, then_region, merge_bb);
                emit_region(func, else_bb, else_region, merge_bb);
                if let Some(m) = merge_bb {
                    cur_bb = m;
                } else {
                    return;
                }
            }
            RvsdgNode::Loop {
                params,
                init_args,
                cond_region,
                body_region,
                outputs,
            } => {
                let cond_bb = func.new_block();
                func.blocks[cond_bb.0 as usize].params = params.clone();
                func.blocks[cur_bb.0 as usize].term = Terminator::Goto {
                    target: cond_bb,
                    args: init_args.clone(),
                };

                let body_bb = func.new_block();
                func.blocks[body_bb.0 as usize].params = body_region.params.clone();
                let after_bb = func.new_block();
                func.blocks[after_bb.0 as usize].params = outputs.clone();

                // Emit cond_region inside cond_bb.
                for n in &cond_region.nodes {
                    if let RvsdgNode::Simple(inst) = n {
                        func.blocks[cond_bb.0 as usize].insts.push(inst.clone());
                    }
                }
                match &cond_region.term {
                    RegionTerm::CondYield {
                        cond,
                        outputs: body_args,
                        cond_inverted,
                        exit_outputs,
                    } => {
                        if *cond_inverted {
                            func.blocks[cond_bb.0 as usize].term = Terminator::Branch {
                                cond: *cond,
                                then_bb: after_bb,
                                then_args: exit_outputs.clone(),
                                else_bb: body_bb,
                                else_args: body_args.clone(),
                            };
                        } else {
                            func.blocks[cond_bb.0 as usize].term = Terminator::Branch {
                                cond: *cond,
                                then_bb: body_bb,
                                then_args: body_args.clone(),
                                else_bb: after_bb,
                                else_args: exit_outputs.clone(),
                            };
                        }
                    }
                    _ => unreachable!("Loop cond_region must end in CondYield"),
                }

                emit_region(func, body_bb, body_region, Some(cond_bb));
                cur_bb = after_bb;
            }
            RvsdgNode::Theta {
                params,
                init_args,
                body_region,
                outputs,
            } => {
                let body_bb = func.new_block();
                func.blocks[body_bb.0 as usize].params = params.clone();
                func.blocks[cur_bb.0 as usize].term = Terminator::Goto {
                    target: body_bb,
                    args: init_args.clone(),
                };
                let after_bb = func.new_block();
                func.blocks[after_bb.0 as usize].params = outputs.clone();
                emit_theta_body(func, body_bb, body_region, body_bb, after_bb);
                cur_bb = after_bb;
            }
        }
    }

    match &region.term {
        RegionTerm::Return { ret, ret2 } => {
            func.blocks[cur_bb.0 as usize].term = Terminator::Return { ret: *ret, ret2: *ret2 };
        }
        RegionTerm::Yield { outputs } => {
            let target = cont.expect("Yield region requires continuation block");
            func.blocks[cur_bb.0 as usize].term = Terminator::Goto {
                target,
                args: outputs.clone(),
            };
        }
        RegionTerm::CondYield { .. } => {}
    }
}

fn emit_theta_body(
    func: &mut FuncIr,
    mut cur_bb: BlockId,
    region: &Region,
    loop_bb: BlockId,
    after_bb: BlockId,
) {
    for node in &region.nodes {
        match node {
            RvsdgNode::Simple(inst) => func.blocks[cur_bb.0 as usize].insts.push(inst.clone()),
            RvsdgNode::Gamma {
                cond,
                then_region,
                else_region,
                outputs,
            } => {
                let then_bb = func.new_block();
                let else_bb = func.new_block();
                let merge_bb = func.new_block();
                func.blocks[merge_bb.0 as usize].params = outputs.clone();
                func.blocks[cur_bb.0 as usize].term = Terminator::Branch {
                    cond: *cond,
                    then_bb,
                    then_args: Vec::new(),
                    else_bb,
                    else_args: Vec::new(),
                };
                emit_region(func, then_bb, then_region, Some(merge_bb));
                emit_region(func, else_bb, else_region, Some(merge_bb));
                cur_bb = merge_bb;
            }
            _ => unreachable!("nested loop inside Theta not expected without Loop wrapper"),
        }
    }
    if let RegionTerm::CondYield {
        cond,
        outputs,
        cond_inverted,
        exit_outputs,
    } = &region.term
    {
        if *cond_inverted {
            func.blocks[cur_bb.0 as usize].term = Terminator::Branch {
                cond: *cond,
                then_bb: after_bb,
                then_args: exit_outputs.clone(),
                else_bb: loop_bb,
                else_args: outputs.clone(),
            };
        } else {
            func.blocks[cur_bb.0 as usize].term = Terminator::Branch {
                cond: *cond,
                then_bb: loop_bb,
                then_args: outputs.clone(),
                else_bb: after_bb,
                else_args: exit_outputs.clone(),
            };
        }
    }
}

pub fn unroll_constant_loops(rvsdg: &mut RvsdgFunc, max_trips: usize) {
    if max_trips == 0 {
        return;
    }
    let mut consts = std::collections::HashMap::new();
    unroll_region(&mut rvsdg.root, &mut rvsdg.next_vreg, max_trips, &mut consts);
}

fn collect_region_consts(region: &Region, consts: &mut std::collections::HashMap<VReg, u64>) {
    for node in &region.nodes {
        if let RvsdgNode::Simple(inst) = node {
            match inst.op {
                Op::Const(c) => {
                    consts.insert(inst.dst, c);
                }
                Op::Copy(s) | Op::Norm { src: s, .. } => {
                    if let Some(&c) = consts.get(&s) {
                        consts.insert(inst.dst, c);
                    }
                }
                _ => {}
            }
        }
    }
}

fn clone_region_nodes(
    region: &Region,
    map: &mut std::collections::HashMap<VReg, VReg>,
    next_vreg: &mut u32,
    out: &mut Vec<RvsdgNode>,
) {
    let alloc = |v: VReg, map: &mut std::collections::HashMap<VReg, VReg>, next: &mut u32| -> VReg {
        let nv = VReg(*next);
        *next += 1;
        map.insert(v, nv);
        nv
    };
    let remap_vreg = |v: VReg, map: &std::collections::HashMap<VReg, VReg>| -> VReg {
        *map.get(&v).unwrap_or(&v)
    };
    for node in &region.nodes {
        match node {
            RvsdgNode::Simple(inst) => {
                let mut cloned = inst.clone();
                let r_fn = |v: &mut VReg| *v = remap_vreg(*v, map);
                match &mut cloned.op {
                    Op::Arg { .. } | Op::StackArg { .. } | Op::Const(_) | Op::VArg { .. } | Op::VConst(_) => {}
                    Op::Copy(v)
                    | Op::Count { src: v, .. }
                    | Op::Norm { src: v, .. }
                    | Op::Neg(v)
                    | Op::Not { src: v, .. }
                    | Op::Bswap { src: v, .. }
                    | Op::LeaScale { base: v, .. }
                    | Op::Load { base: v, .. }
                    | Op::VShl32 { lhs: v, .. }
                    | Op::VShr32 { lhs: v, .. }
                    | Op::VRol32 { lhs: v, .. }
                    | Op::VLoad { base: v, .. }
                    | Op::VAesImc(v)
                    | Op::VAesKeygenAssist { src: v, .. }
                    | Op::VBroadcast32(v)
                    | Op::VExtract64 { src: v, .. } => r_fn(v),
                    Op::Store { base: a, val: b, .. }
                    | Op::Bextr { src: a, control: b }
                    | Op::LaneShift { src: a, count: b, .. }
                    | Op::MulWide64(a, b)
                    | Op::VStore { base: a, val: b, .. }
                    | Op::IndexedAddr { base: a, index: b, .. }
                    | Op::Add(a, b)
                    | Op::Sub(a, b)
                    | Op::Mul(a, b)
                    | Op::And(a, b)
                    | Op::Or(a, b)
                    | Op::Xor(a, b)
                    | Op::Shl { lhs: a, rhs: b, .. }
                    | Op::Shr { lhs: a, rhs: b, .. }
                    | Op::Rol { lhs: a, rhs: b, .. }
                    | Op::Ror { lhs: a, rhs: b, .. }
                    | Op::Cmp { lhs: a, rhs: b, .. }
                    | Op::VAdd32(a, b)
                    | Op::VSub32(a, b)
                    | Op::VCmpEq32(a, b)
                    | Op::VXor(a, b)
                    | Op::VAnd(a, b)
                    | Op::VAndNot(a, b)
                    | Op::VOr(a, b)
                    | Op::VPshufb { lhs: a, mask: b }
                    | Op::VAesEnc(a, b)
                    | Op::VAesEncLast(a, b)
                    | Op::VAesDec(a, b)
                    | Op::VAesDecLast(a, b)
                    | Op::VPclmulqdq { lhs: a, rhs: b, .. }
                    | Op::VSha256Msg1(a, b)
                    | Op::VSha256Msg2(a, b) => {
                        r_fn(a);
                        r_fn(b);
                    }
                    Op::Add128 { lo1, hi1, lo2, hi2 }
                    | Op::Sub128 { lo1, hi1, lo2, hi2 }
                    | Op::CarryingMul64 { a: lo1, b: hi1, carry: lo2, add: hi2 } => {
                        r_fn(lo1);
                        r_fn(hi1);
                        r_fn(lo2);
                        r_fn(hi2);
                    }
                    Op::VTernlog32 { a, b, c, .. }
                    | Op::Select { cond: a, true_val: b, false_val: c, .. }
                    | Op::Adc64 { lhs: a, rhs: b, carry: c }
                    | Op::Sbb64 { lhs: a, rhs: b, borrow: c }
                    | Op::VSha256Rnds2 { a, b, k: c } => {
                        r_fn(a);
                        r_fn(b);
                        r_fn(c);
                    }
                    Op::Call { args, .. } => {
                        for a in args {
                            r_fn(&mut a.val);
                        }
                    }
                }
                cloned.dst = alloc(inst.dst, map, next_vreg);
                if let Some(d2) = inst.dst2 {
                    cloned.dst2 = Some(alloc(d2, map, next_vreg));
                }
                out.push(RvsdgNode::Simple(cloned));
            }
            RvsdgNode::Gamma { cond, then_region, else_region, outputs } => {
                let ncond = remap_vreg(*cond, map);
                let mut t_reg = then_region.clone();
                let mut e_reg = else_region.clone();
                let mut t_nodes = Vec::new();
                clone_region_nodes(then_region, map, next_vreg, &mut t_nodes);
                t_reg.nodes = t_nodes;
                if let RegionTerm::Yield { outputs: ref mut yo } = t_reg.term {
                    for v in yo {
                        *v = remap_vreg(*v, map);
                    }
                }
                let mut e_nodes = Vec::new();
                clone_region_nodes(else_region, map, next_vreg, &mut e_nodes);
                e_reg.nodes = e_nodes;
                if let RegionTerm::Yield { outputs: ref mut yo } = e_reg.term {
                    for v in yo {
                        *v = remap_vreg(*v, map);
                    }
                }
                let mut new_outputs = Vec::with_capacity(outputs.len());
                for &(ov, ok) in outputs {
                    new_outputs.push((alloc(ov, map, next_vreg), ok));
                }
                out.push(RvsdgNode::Gamma {
                    cond: ncond,
                    then_region: t_reg,
                    else_region: e_reg,
                    outputs: new_outputs,
                });
            }
            RvsdgNode::Loop { .. } | RvsdgNode::Theta { .. } => {
                unreachable!("nested loops are not cloned during unrolling");
            }
        }
    }
}

fn try_unroll_loop(
    params: &[(VReg, IntKind)],
    init_args: &[VReg],
    cond_region: &Region,
    body_region: &Region,
    outputs: &[(VReg, IntKind)],
    consts: &std::collections::HashMap<VReg, u64>,
    next_vreg: &mut u32,
    max_trips: usize,
) -> Option<Vec<RvsdgNode>> {
    if !cond_region.nodes.iter().all(|n| matches!(n, RvsdgNode::Simple(_))) {
        return None;
    }
    if body_region.nodes.iter().any(|n| matches!(n, RvsdgNode::Loop { .. } | RvsdgNode::Theta { .. })) {
        return None;
    }
    let RegionTerm::CondYield {
        cond,
        outputs: cond_outs,
        cond_inverted,
        exit_outputs,
    } = &cond_region.term
    else {
        return None;
    };
    let RegionTerm::Yield { outputs: body_outs } = &body_region.term else {
        return None;
    };
    if body_outs.len() != params.len()
        || body_region.params.len() != params.len()
        || cond_outs.len() != params.len()
        || exit_outputs.len() != outputs.len()
    {
        return None;
    }

    let mut local_consts = consts.clone();
    collect_region_consts(cond_region, &mut local_consts);
    collect_region_consts(body_region, &mut local_consts);

    let mut unwrap_cond: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new();
    let mut cmp_op = None;
    for node in &cond_region.nodes {
        if let RvsdgNode::Simple(inst) = node {
            match inst.op {
                Op::Copy(s) | Op::Norm { src: s, .. } => {
                    unwrap_cond.insert(inst.dst, s);
                }
                Op::Cmp { cond: c, signed: false, lhs, rhs } => {
                    if inst.dst == *cond || unwrap_cond.values().any(|&v| v == inst.dst) {
                        cmp_op = Some((inst.dst, c, lhs, rhs));
                    } else {
                        cmp_op = Some((inst.dst, c, lhs, rhs));
                    }
                }
                _ => {}
            }
        }
    }
    let (cmp_dst, cmp_c, lhs, rhs) = cmp_op?;
    let mut cur_cond = *cond;
    for _ in 0..4 {
        if cur_cond == cmp_dst {
            break;
        }
        if let Some(&prev) = unwrap_cond.get(&cur_cond) {
            cur_cond = prev;
        } else {
            break;
        }
    }
    if cur_cond != cmp_dst {
        return None;
    }
    let is_lt = (!cond_inverted && cmp_c == CmpCond::Lt) || (*cond_inverted && cmp_c == CmpCond::Ge);
    if !is_lt {
        return None;
    }

    let i_param = *unwrap_cond.get(&lhs).unwrap_or(&lhs);
    let i_slot = params.iter().position(|&(v, _)| v == i_param)?;
    let start = *local_consts.get(&init_args[i_slot])?;
    let end = *local_consts.get(&rhs)?;
    if end < start {
        return None;
    }

    // Verify induction variable updates by a constant step > 0 in body_region.
    let mut body_unwrap: std::collections::HashMap<VReg, VReg> = std::collections::HashMap::new();
    let mut step_val = None;
    let body_i_param = body_region.params[i_slot].0;
    let cond_i_out = cond_outs[i_slot];
    let mut i_aliases = std::collections::HashSet::from([body_i_param, i_param, cond_i_out]);
    for node in &body_region.nodes {
        if let RvsdgNode::Simple(inst) = node {
            match inst.op {
                Op::Copy(s) | Op::Norm { src: s, .. } => {
                    body_unwrap.insert(inst.dst, s);
                    if i_aliases.contains(&s) {
                        i_aliases.insert(inst.dst);
                    }
                }
                Op::Add(a, b) => {
                    let ra = *body_unwrap.get(&a).unwrap_or(&a);
                    let rb = *body_unwrap.get(&b).unwrap_or(&b);
                    if i_aliases.contains(&ra)
                        && let Some(&st) = local_consts.get(&rb)
                        && (inst.dst == body_outs[i_slot]
                            || body_unwrap.get(&body_outs[i_slot]) == Some(&inst.dst))
                    {
                        step_val = Some(st);
                    }
                }
                _ => {}
            }
        }
    }
    let step = step_val?;
    if step == 0 {
        return None;
    }
    let trips = ((end - start) + step - 1) / step;
    if trips == 0 || trips as usize > max_trips {
        return None;
    }
    let trips = trips as usize;
    if body_region.nodes.len() * trips > 1024 {
        return None;
    }

    let mut out_nodes = Vec::new();
    let mut cur_args = init_args.to_vec();
    for _ in 0..trips {
        let mut map = std::collections::HashMap::new();
        for (j, &(pv, _)) in params.iter().enumerate() {
            map.insert(pv, cur_args[j]);
        }
        clone_region_nodes(cond_region, &mut map, next_vreg, &mut out_nodes);
        for (j, &(bp, _)) in body_region.params.iter().enumerate() {
            let co = *map.get(&cond_outs[j]).unwrap_or(&cond_outs[j]);
            map.insert(bp, co);
        }
        clone_region_nodes(body_region, &mut map, next_vreg, &mut out_nodes);
        cur_args = body_outs
            .iter()
            .map(|&v| *map.get(&v).unwrap_or(&v))
            .collect();
    }

    // Final condition evaluation to bind exit outputs.
    let mut exit_map = std::collections::HashMap::new();
    for (j, &(pv, _)) in params.iter().enumerate() {
        exit_map.insert(pv, cur_args[j]);
    }
    clone_region_nodes(cond_region, &mut exit_map, next_vreg, &mut out_nodes);
    for (j, &(ov, ok)) in outputs.iter().enumerate() {
        let ev = *exit_map.get(&exit_outputs[j]).unwrap_or(&exit_outputs[j]);
        out_nodes.push(RvsdgNode::Simple(Inst {
            dst: ov,
            dst2: None,
            kind: ok,
            op: Op::Copy(ev),
        }));
    }
    Some(out_nodes)
}

fn unroll_region(
    region: &mut Region,
    next_vreg: &mut u32,
    max_trips: usize,
    consts: &mut std::collections::HashMap<VReg, u64>,
) {
    collect_region_consts(region, consts);
    let mut new_nodes = Vec::with_capacity(region.nodes.len());
    for mut node in std::mem::take(&mut region.nodes) {
        match &mut node {
            RvsdgNode::Simple(_) => {
                new_nodes.push(node);
            }
            RvsdgNode::Gamma { then_region, else_region, .. } => {
                unroll_region(then_region, next_vreg, max_trips, &mut consts.clone());
                unroll_region(else_region, next_vreg, max_trips, &mut consts.clone());
                new_nodes.push(node);
            }
            RvsdgNode::Loop {
                params,
                init_args,
                cond_region,
                body_region,
                outputs,
            } => {
                unroll_region(body_region, next_vreg, max_trips, &mut consts.clone());
                if let Some(unrolled) = try_unroll_loop(
                    params,
                    init_args,
                    cond_region,
                    body_region,
                    outputs,
                    consts,
                    next_vreg,
                    max_trips,
                ) {
                    new_nodes.extend(unrolled);
                } else {
                    new_nodes.push(node);
                }
            }
            RvsdgNode::Theta { body_region, .. } => {
                unroll_region(body_region, next_vreg, max_trips, &mut consts.clone());
                new_nodes.push(node);
            }
        }
    }
    region.nodes = new_nodes;
}
