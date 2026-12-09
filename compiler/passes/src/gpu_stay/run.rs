// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu.run`'s lists (spec 15.7). Each list a `GpuRun` is given is a
//! local (`compiler/lower/src/lower_gpu_run.rs`), whose items the run may
//! leave only in GPU memory, as a `map`'s result: its other reads fetch
//! it first. The run reads its lists where they are, and so does the loop
//! that runs the kernel on the CPU instead, as the runtime brought them
//! back before leaving the work to the CPU.

use kavach_kir::RtOp;
use kavach_kir::ir::{Block, Expr, ExprKind as K, Function, Local, Stmt};
use kavach_kir::walk;
use std::collections::HashSet;

/// The locals the `GpuRun`s in `f` are given as lists.
pub(super) fn run_lists(f: &Function) -> HashSet<Local> {
    let mut lists = HashSet::new();
    walk::any_in_block(&f.body, &mut |e| {
        if let K::Rt(RtOp::GpuRun | RtOp::GpuRunStay, args) = &e.kind
            && let Some(K::Tuple(items)) = args.get(1).map(|a| &a.kind)
        {
            lists.extend(items.iter().filter_map(local));
        }
        false
    });
    lists
}

/// Each `gpu.run` leaves its lists in GPU memory (`GpuRunStay`), and
/// neither it nor its loop on the CPU fetches them.
pub(super) fn unfetch_runs(f: &mut Function) {
    walk::exprs_mut(&mut f.body, &mut |e| {
        let K::If(cond, _, cpu) = &mut e.kind else {
            return;
        };
        let K::Rt(op @ (RtOp::GpuRun | RtOp::GpuRunStay), args) = &mut cond.kind else {
            return;
        };
        *op = RtOp::GpuRunStay;
        let Some(K::Tuple(items)) = args.get_mut(1).map(|a| &mut a.kind) else {
            return;
        };
        items.iter_mut().for_each(unfetch);
        let lists: HashSet<Local> = items.iter().filter_map(local).collect();
        walk::exprs_mut(cpu, &mut |x| {
            if let K::Rt(RtOp::GpuFetch, inner) = &x.kind
                && inner
                    .first()
                    .and_then(local)
                    .is_some_and(|l| lists.contains(&l))
            {
                unfetch(x);
            }
        });
        // A fetch before the loop, `l = l` now, goes.
        drop_self_sets(cpu);
    });
}

/// `e` without the fetch around it, if it has one.
fn unfetch(e: &mut Expr) {
    if let K::Rt(RtOp::GpuFetch, args) = &mut e.kind
        && let Some(list) = args.pop()
    {
        *e = list;
    }
}

/// The local `e` reads, through a fetch too.
fn local(e: &Expr) -> Option<Local> {
    match &e.kind {
        K::Local(l) | K::Move(l) => Some(*l),
        K::Rt(RtOp::GpuFetch, inner) => inner.first().and_then(local),
        _ => None,
    }
}

/// Removes the statements of `b` that set a local to itself.
fn drop_self_sets(b: &mut Block) {
    b.stmts.retain(|s| {
        !matches!(s, Stmt::Expr(Expr { kind: K::Assign(l, v), .. })
            if matches!(v.kind, K::Local(x) | K::Move(x) if x == *l))
    });
}
