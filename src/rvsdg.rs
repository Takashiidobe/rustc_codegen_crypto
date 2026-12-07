use crate::ir::{BlockId, FuncIr, Inst, IntKind, Op, Terminator, VReg};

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
    pub deref_arg_bytes: [u32; 6],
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
