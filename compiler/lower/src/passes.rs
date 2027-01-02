// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The passes after lowering, in order. Files and tasks first (they add
//! code), then inlining and dropping what no root reaches, then the
//! passes on each function, which make it faster without changing what
//! it does.

use crate::lower::Lowerer;
use kavach_driver::Compiled;
use kavach_kir::RtOp;
use kavach_kir::ir::{Expr, ExprKind, FuncId, Function, Shape};
use kavach_passes::pass_set::PassSet;

/// The first line of the program that is the standard library's.
pub(crate) fn std_from(c: &Compiled) -> u32 {
    (c.files.iter().find(|f| c.in_std(f.start))).map_or(u32::MAX, |f| f.first_line as u32)
}

/// Runs the passes on `functions`. `roots` are what the program starts
/// from: its entry first, then a library's exports. Gives the functions
/// kept, and the roots' new numbers. Of the passes that only make the
/// program faster, only those `passes` has on run.
pub(crate) fn finish(
    l: &mut Lowerer<'_>,
    c: &Compiled,
    mut functions: Vec<Function>,
    roots: &[FuncId],
    passes: &PassSet,
) -> (
    Vec<Function>,
    Vec<FuncId>,
    FuncId,
    kavach_passes::gpu_later::Notes,
) {
    // First, as the passes below keep what a program does.
    functions
        .iter_mut()
        .for_each(kavach_passes::no_result::stop_without_result);
    let error_ty = l.error_type();
    let mut scoped: Vec<(usize, RtOp, String)> = Vec::new();
    for (i, (f, _)) in l.fns.iter().enumerate() {
        let Some(f) = f else { continue };
        if let Some(folder) = &f.fs_scope {
            scoped.push((i, RtOp::FsScopeEnter, folder.clone()));
        }
        if let Some(program) = &f.process_scope {
            scoped.push((i, RtOp::ScopeProgram, program.clone()));
        }
        if let Some(n) = &f.net_scope {
            let port = n.port.map_or(String::new(), |p| p.to_string());
            let text = format!("{}:{port}", n.host.as_deref().unwrap_or(""));
            scoped.push((i, RtOp::ScopeNet, text));
        }
    }
    let text_ty = l.str_type();
    crate::lower_tasks::scope_files(&mut functions, &scoped, error_ty, text_ty);
    crate::lower_tasks::scope_blocks(&mut functions, error_ty);
    let bodies = crate::lower_tasks::join_tasks(&mut functions, error_ty);
    // A panic in the standard library points at the program's call (5.6).
    let std_from = std_from(c);
    if c.contract_values {
        kavach_passes::contract_values::none_on_the_gpu(&mut functions);
    }
    kavach_passes::caller_lines::mark_calls(&mut functions, std_from);
    // The NaN watch (spec 5.9), before inlining and the loop passes, and
    // never in a `gpu fn`, which the GPU runs as it is.
    if c.watch_nan {
        for (f, (decl, _)) in functions.iter_mut().zip(&l.fns) {
            if !matches!(decl, Some(d) if d.is_gpu) {
                kavach_passes::nan_watch::watch_nan(f, std_from);
            }
        }
    }
    if passes.on("unrecurse") {
        for (i, f) in functions.iter_mut().enumerate() {
            kavach_passes::unrecurse::unrecurse(i as kavach_kir::ir::FuncId, f);
        }
    }
    if passes.on("inline") {
        let gpu: Vec<bool> = (l.fns.iter())
            .map(|(decl, _)| matches!(decl, Some(d) if d.is_gpu))
            .collect();
        // A function that spawns lets go of what its body held before its
        // tasks end (spec 6.1, 9.2), even when it is cancelled and returns
        // in the middle of the body: with `drop`s to see it, the body stays
        // a call (`cancel.rs`).
        let apart: &[FuncId] = if l.drop_records.is_empty() {
            &[]
        } else {
            &bodies
        };
        kavach_passes::inline::inline_calls(&mut functions, &l.shapes.list, &gpu, apart);
    }
    // Functions with `inout` parameters that can't fail, and how many.
    let inout = (l.fns.iter().enumerate())
        .filter_map(|(i, (f, _))| {
            let f = (*f)?;
            let n = Lowerer::inout_params(f).len() + usize::from(f.self_inout());
            (n > 0 && f.errors.is_none()).then_some((i as FuncId, n))
        })
        .collect();
    if passes.on("inout_stash") {
        kavach_passes::inout_stash::stash_inout_tuples(
            &mut functions,
            &l.shapes.list,
            roots,
            &inout,
        );
    }
    let roots = kavach_passes::prune::keep_reachable(&mut functions, roots);
    // Tensors go to the GPU only in a program that uses it (spec 15.10).
    kavach_passes::gpu_tensors::tensors_on_gpu(&mut functions, &l.shapes.list);
    // Before the passes that would free a `Drop` value at its last use.
    // A `Weak` can tell when its `Shared` is freed, so in a program that
    // makes one, a `Shared` too lives to the end of its block (spec 6.2).
    let mut kept = l.drop_records.clone();
    let weak = |e: &Expr| matches!(e.kind, ExprKind::Rt(RtOp::WeakMake, _));
    if functions
        .iter()
        .any(|f| kavach_kir::walk::any_in_block(&f.body, &mut { weak }))
    {
        let shared = |i: &u32| matches!(l.shapes.list[*i as usize], Shape::Shared(_));
        kept.extend((0..l.shapes.list.len() as u32).filter(shared));
    }
    // A sender can tell when every receiver is gone (spec 9.4), so in a
    // program that makes a channel, its ends live to the end of their
    // blocks too.
    let chan = |e: &Expr| matches!(e.kind, ExprKind::Rt(RtOp::ChanNew, _));
    if functions
        .iter()
        .any(|f| kavach_kir::walk::any_in_block(&f.body, &mut { chan }))
    {
        let ends = |i: &u32| matches!(l.shapes.list[*i as usize], Shape::Channel(_));
        kept.extend((0..l.shapes.list.len() as u32).filter(ends));
    }
    // A socket closes, and so does a file read as a stream, when its last
    // holder ends: the other side, or the system, can tell (spec 14.10).
    let closes = |i: &u32| matches!(l.shapes.list[*i as usize], Shape::Socket | Shape::Reader(_));
    kept.extend((0..l.shapes.list.len() as u32).filter(closes));
    let holders = kavach_passes::drop_scopes::holders(&l.shapes.list, &kept);
    // A function may have locals that keep temporaries too
    // (`lower_drops.rs`), whatever their types.
    let runs = !l.drop_records.is_empty();
    for f in &mut functions {
        if !holders.is_empty() || kavach_passes::drop_scopes::has_temps(f) {
            kavach_passes::drop_scopes::scope_drops(f, &holders, runs);
        }
    }
    crate::lower_log::configure_log(c, &mut functions, roots[0], text_ty);
    kavach_passes::stop_points::add_stop_points(&mut functions);
    kavach_passes::cancel::cancel_checks(&mut functions);
    let mut notes = kavach_passes::gpu_later::Notes::new();
    let shapes = &l.shapes.list;
    let on = |name| passes.on(name);
    // A `gpu fn` keeps its records whole: the WGSL backend writes them as
    // structs, and reads no record split into locals.
    let gpu: Vec<bool> = (l.fns.iter())
        .map(|(decl, _)| matches!(decl, Some(d) if d.is_gpu))
        .collect();
    for (i, f) in functions.iter_mut().enumerate() {
        if on("checked_fits") {
            kavach_passes::checked_fits::checked_fits(f, shapes);
        }
        if on("gpu_stay") {
            kavach_passes::gpu_stay::keep_on_gpu(f);
        }
        if on("gpu_later") {
            kavach_passes::gpu_later::overlap_sums(f, &mut notes);
        }
        if on("devirt") {
            kavach_passes::devirt::devirt(f);
        }
        if on("unused") {
            kavach_passes::unused::drop_unused(f);
        }
        if on("tuple_lets") {
            kavach_passes::tuple_lets::split_tuple_lets(f, shapes);
        }
        if on("loop_fields") {
            kavach_passes::loop_fields::keep_fields_in_locals(f, shapes);
        }
        if passes.sroa_in(&f.name) && !gpu.get(i).copied().unwrap_or(false) {
            kavach_passes::sroa::scalarize(f, shapes, &holders);
        }
        if on("coalesce") {
            kavach_passes::coalesce::coalesce(f);
        }
        if on("loop_lens") {
            kavach_passes::loop_lens::hoist_loop_lens(f);
        }
        if on("text_consts") {
            kavach_passes::text_consts::hoist_text_consts(f);
        }
        if on("jam") {
            kavach_passes::jam::jam_loops(f);
        }
        // The pairs of an `enumerate` are taken apart once its loop is
        // fused with the one that reads them.
        if on("fuse") && kavach_passes::fuse::fuse_loops(f, shapes, &l.on_cores) && on("tuple_lets")
        {
            kavach_passes::tuple_lets::split_tuple_lets(f, shapes);
        }
        if on("version") {
            kavach_passes::version::version_loops(f);
        }
        if on("ranges") {
            kavach_passes::ranges::prove_ranges(f);
        }
        if on("prefetch") {
            kavach_passes::prefetch::prefetch_loops(f, shapes);
        }
        // After `coalesce`, which would merge its locals away again.
        kavach_passes::exits::keep_before_exits(f);
        if on("moves") {
            kavach_passes::moves::mark_moves(f, &holders);
        }
    }
    let quiet_from = if passes.on("par") {
        kavach_passes::par::outline(&mut functions, &mut l.shapes.list, &l.on_cores)
    } else {
        functions.len() as FuncId
    };
    if passes.on("ranges") {
        for f in functions.iter_mut().skip(quiet_from as usize) {
            kavach_passes::ranges::prove_ranges(f);
        }
    }
    if passes.on("counters") {
        for f in &mut functions {
            kavach_passes::counters::count_remainders(f);
        }
    }
    // Last, so no op the passes add at the entry's start comes before it.
    let check = l.version_check();
    functions[roots[0] as usize].body.stmts.insert(0, check);
    (functions, roots, quiet_from, notes)
}

#[cfg(test)]
mod tests;
