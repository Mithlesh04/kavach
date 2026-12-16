// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Loops on all cores (decision 0031): an eligible counted loop is
//! outlined into a chunk function the runtime fans out over threads
//! (`kv_par_for`). Eligible means the body only does arithmetic, reads
//! lists and writes `out[i]` — stores into lists this function made and
//! never shared — so chunks touch disjoint memory and never allocate,
//! retain or release. The chunk is `quiet`: a failing check returns 1
//! instead of panicking. `kv_par_for` also returns 1 when a chunk
//! failed, when the loop is small or when one core is all there is; the
//! caller then runs the plain loop, so a panic keeps its exact round,
//! message and line. Only the LLVM backend fans out; Cranelift always
//! takes the plain loop.

use crate::par::analyze::{eligible, reduction, unshare, unshare_stmt};
use crate::par::chunk::{call_site, fields_only, fixed_item, make_chunk};
use crate::par::reduce::{make_red_chunk, red_call_site, stmt_line};
use kavach_kir::RtOp;
use kavach_kir::inlined::written;
use kavach_kir::ir::{Block, Expr, ExprKind, FuncId, Function, Local, Shape, Stmt, Type};

mod analyze;
mod chunk;
mod exact;
mod reduce;
mod rows;
#[cfg(test)]
mod tests;

thread_local! {
    /// The lines of the loops written `on cores`, while `outline` runs.
    static ON_CORES: std::cell::RefCell<std::collections::HashSet<u32>> =
        std::cell::RefCell::new(std::collections::HashSet::new());
}

/// Loops with fewer rounds than this are left as they are; the runtime
/// checks the real bounds again.
const MIN_ROUNDS: i128 = 1 << 16;

/// Outlines eligible loops in every function; the functions appended
/// here (the chunks) are `quiet` from the returned index on.
pub fn outline(
    functions: &mut Vec<Function>,
    shapes: &mut Vec<Shape>,
    on_cores: &std::collections::HashSet<u32>,
) -> FuncId {
    // Only loops written `on cores` are spread (spec 4.9, decision 0126).
    if on_cores.is_empty() {
        return functions.len() as FuncId;
    }
    ON_CORES.with(|m| *m.borrow_mut() = on_cores.clone());
    let quiet_from = functions.len();
    for f in 0..quiet_from {
        let mut chunks = Vec::new();
        let next = functions.len();
        let func = &mut functions[f];
        let mut fresh = Vec::new();
        let mut scratch = None;
        rewrite(
            &mut func.body,
            &mut func.locals,
            &func.name,
            &mut fresh,
            next,
            &mut chunks,
            shapes,
            &mut scratch,
        );
        // A reduction's slot lists, made once at the top (`SLOTS` each,
        // zero; the runtime re-zeroes them before every loop).
        if let Some(slots) = scratch {
            let ty = func.locals[slots[0] as usize];
            let line = func.line;
            for (i, l) in slots.into_iter().enumerate().rev() {
                let zeros = vec![
                    Expr {
                        kind: ExprKind::Int(0),
                        ty: Type::I64,
                        line,
                    };
                    SLOTS
                ];
                let list = Expr {
                    kind: ExprKind::List(zeros),
                    ty,
                    line,
                };
                let _ = i;
                func.body.stmts.insert(0, Stmt::Let(l, list));
            }
        }
        functions.append(&mut chunks);
    }
    quiet_from as FuncId
}

/// The most cores the loop after `before` may use: the count of its
/// `cores(n)`, checked just before it (and before the list it walks,
/// `lower_stmt.rs`), or 0 for all the program may use (spec 4.9).
fn loop_cores(before: &[Stmt], line: u32) -> Expr {
    let count = before.iter().rev().take(2).find_map(|s| match s {
        Stmt::Expr(Expr {
            kind: ExprKind::Rt(RtOp::ParCores, args),
            ..
        }) => Some(args[0].clone()),
        _ => None,
    });
    count.unwrap_or(Expr {
        kind: ExprKind::Int(0),
        ty: Type::I64,
        line,
    })
}

/// How many partial-sum slots a reduction keeps: the runtime never
/// makes more grabs than this (`runtime/native/src/rt_par.rs`).
pub(super) const SLOTS: usize = 256;

/// The three slot lists (partials, prefix maxes, prefix mins) of this
/// function's reductions, made on first use.
fn scratch_lists(
    locals: &mut Vec<Type>,
    shapes: &mut Vec<Shape>,
    scratch: &mut Option<[Local; 3]>,
) -> [Local; 3] {
    *scratch.get_or_insert_with(|| {
        let ty = Type::Ref(intern_list(shapes, Type::I64));
        let mut three = [0; 3];
        for slot in &mut three {
            *slot = locals.len() as Local;
            locals.push(ty);
        }
        three
    })
}

/// The heap type of a list of `item`s, found or added.
fn intern_list(shapes: &mut Vec<Shape>, item: Type) -> u32 {
    let want = Shape::List(item);
    if let Some(at) = shapes.iter().position(|s| *s == want) {
        return at as u32;
    }
    shapes.push(want);
    (shapes.len() - 1) as u32
}

/// Walks `b`, keeping `fresh` (lists this function made and still owns
/// alone), and replaces eligible loops. `next` is the number of this
/// function's first chunk, so a new chunk is `next + chunks.len()`.
#[expect(clippy::too_many_arguments)]
fn rewrite(
    b: &mut Block,
    locals: &mut Vec<Type>,
    name: &str,
    fresh: &mut Vec<Local>,
    next: usize,
    chunks: &mut Vec<Function>,
    shapes: &mut Vec<Shape>,
    scratch: &mut Option<[Local; 3]>,
) {
    let log = std::env::var_os("KAVACH_PAR_LOG").is_some();
    let stmts = std::mem::take(&mut b.stmts);
    for mut s in stmts {
        match &mut s {
            Stmt::Let(l, e) => {
                // A list literal, or `List.capacity(n)` with no first items.
                let made = match &e.kind {
                    ExprKind::List(_) => true,
                    ExprKind::Rt(RtOp::ListCapacity, args) => {
                        matches!(args.get(1).map(|a| &a.kind), Some(ExprKind::Int(0)))
                    }
                    _ => false,
                };
                if made && e.ty.is_ref() {
                    fresh.push(*l);
                } else {
                    nested(e, locals, name, fresh, next, chunks, shapes, scratch);
                    unshare(e, fresh);
                }
            }
            Stmt::ForRange { body, .. } | Stmt::While { body, .. } => {
                // What the loop shares stays shared; then try the loop
                // itself (the eligible one is often nested in a counted
                // outer loop).
                for inner in &body.stmts {
                    unshare_stmt(inner, fresh);
                }
                // The chunks' call and the plain loop both read the start:
                // one that isn't a constant or a local is worked out once,
                // before them.
                if let Stmt::ForRange { start, .. } = &mut s
                    && start.ty == Type::I64
                    && !matches!(start.kind, ExprKind::Int(_) | ExprKind::Local(_))
                    && ON_CORES.with(|m| m.borrow().contains(&start.line))
                {
                    nested(start, locals, name, fresh, next, chunks, shapes, scratch);
                    unshare(start, fresh);
                    let l = locals.len() as Local;
                    locals.push(Type::I64);
                    let read = Expr {
                        kind: ExprKind::Local(l),
                        ty: Type::I64,
                        line: start.line,
                    };
                    b.stmts.push(Stmt::Let(l, std::mem::replace(start, read)));
                }
                if let Stmt::ForRange {
                    var,
                    start,
                    end,
                    inclusive: false,
                    body,
                } = &s
                    && (big_enough(start, end) || rows_big_enough(start, end, body))
                    && ON_CORES.with(|m| m.borrow().contains(&written(start.line)))
                {
                    if let Some(plan) = eligible(body, *var, fresh, locals) {
                        let chunk = next + chunks.len();
                        let cores = loop_cores(&b.stmts, start.line);
                        let (flag_stmt, guard) =
                            call_site(&s, &plan, chunk, locals, start, end, cores);
                        chunks.push(make_chunk(&s, &plan, locals, name));
                        b.stmts.push(flag_stmt);
                        b.stmts.push(guard);
                        continue;
                    }
                    if let Some(plan) = reduction(body, &[*var], locals) {
                        let chunk = next + chunks.len();
                        let slots = scratch_lists(locals, shapes, scratch);
                        let cores = loop_cores(&b.stmts, start.line);
                        let stmts = red_call_site(
                            &s,
                            &plan,
                            chunk,
                            locals,
                            slots,
                            [start.clone(), end.clone(), cores],
                        );
                        chunks.push(make_red_chunk(
                            &s,
                            &plan,
                            locals,
                            locals[slots[0] as usize],
                            name,
                        ));
                        b.stmts.extend(stmts);
                        continue;
                    }
                    if log {
                        eprintln!("[par] {name}: loop over l{var} not eligible");
                    }
                }
                if let Stmt::ForRange { body, .. } | Stmt::While { body, .. } = &mut s {
                    rewrite(body, locals, name, fresh, next, chunks, shapes, scratch);
                }
            }
            Stmt::ForEach {
                var,
                index,
                list,
                body,
            } => {
                let (var, index, list) = (*var, *index, *list);
                fresh.retain(|x| *x != list);
                for inner in &body.stmts {
                    unshare_stmt(inner, fresh);
                }
                // The list walked was just stored, on the loop's own line:
                // only a loop written `on cores` is spread (spec 4.9).
                let on_cores = b.stmts.iter().rev().find_map(|s| match s {
                    Stmt::Let(l, e) if *l == list => Some(e.line),
                    _ => None,
                });
                let list_line = on_cores.unwrap_or(0);
                let on_cores = on_cores
                    .is_some_and(|line| ON_CORES.with(|m| m.borrow().contains(&written(line))));
                // Records are read field by field in their list, in place.
                let item_ok = locals[var as usize] == Type::I64
                    || (fixed_item(locals[var as usize], shapes) && fields_only(body, var));
                let plan = reduction(body, &[var, index], locals).filter(|p| {
                    on_cores &&
                    // The chunk reads `list[i]`: one more capture seat,
                    // and the items must be integers or records.
                    !p.caps.contains(&list) && p.caps.len() < 3 && item_ok
                });
                if let Some(mut plan) = plan {
                    plan.caps.insert(0, list);
                    let chunk = next + chunks.len();
                    let slots = scratch_lists(locals, shapes, scratch);
                    let line = body.stmts.first().map_or(0, stmt_line);
                    let start = Expr {
                        kind: ExprKind::Int(0),
                        ty: Type::I64,
                        line,
                    };
                    let end = Expr {
                        kind: ExprKind::Rt(
                            RtOp::ListLen,
                            vec![Expr {
                                kind: ExprKind::Local(list),
                                ty: locals[list as usize],
                                line,
                            }],
                        ),
                        ty: Type::I64,
                        line,
                    };
                    let cores = loop_cores(&b.stmts, line);
                    let stmts = red_call_site(&s, &plan, chunk, locals, slots, [start, end, cores]);
                    chunks.push(make_red_chunk(
                        &s,
                        &plan,
                        locals,
                        locals[slots[0] as usize],
                        name,
                    ));
                    if log {
                        eprintln!("[par] {name}: sum on line {list_line} spread over the cores");
                    }
                    b.stmts.extend(stmts);
                    continue;
                }
                // `on cores xs.sum(f)` of floats: an exact sum in each chunk.
                let at = next + chunks.len();
                if on_cores
                    && let Some((stmts, chunk)) = exact::spread(
                        [var, index, list],
                        body,
                        &b.stmts,
                        at,
                        name,
                        locals,
                        shapes,
                        scratch,
                    )
                {
                    chunks.push(chunk);
                    if log {
                        eprintln!("[par] {name}: sum on line {list_line} spread over the cores");
                    }
                    b.stmts.extend(stmts);
                    continue;
                }
                // `for (i, x) in xs.enumerate()` writing `out[i]`: the
                // counted loop it is, spread like one (spec 4.9).
                let as_range = (on_cores && !locals[var as usize].is_ref())
                    .then(|| counted(var, index, list, body, locals, list_line));
                if let Some(
                    as_range @ Stmt::ForRange {
                        body: counted_body,
                        start,
                        end,
                        ..
                    },
                ) = &as_range
                    && let Some(plan) = eligible(counted_body, index, fresh, locals)
                {
                    let chunk = next + chunks.len();
                    let cores = loop_cores(&b.stmts, list_line);
                    let (flag_stmt, guard) =
                        call_site(as_range, &plan, chunk, locals, start, end, cores);
                    chunks.push(make_chunk(as_range, &plan, locals, name));
                    b.stmts.push(flag_stmt);
                    b.stmts.push(guard);
                    continue;
                }
                if let Stmt::ForEach { body, .. } = &mut s {
                    rewrite(body, locals, name, fresh, next, chunks, shapes, scratch);
                }
            }
            Stmt::Expr(e) => {
                nested(e, locals, name, fresh, next, chunks, shapes, scratch);
                unshare(e, fresh);
            }
            other => {
                // `print`, `return`, a call's result, a check: the
                // blocks of their expressions are tried too.
                kavach_kir::walk::stmt_parts(other, &mut |part| {
                    if let kavach_kir::walk::Part::Expr(x) = part {
                        nested(x, locals, name, fresh, next, chunks, shapes, scratch);
                    }
                });
                unshare_stmt(other, fresh);
            }
        }
        b.stmts.push(s);
    }
    if let Some(v) = &mut b.value {
        nested(v, locals, name, fresh, next, chunks, shapes, scratch);
        unshare(v, fresh);
    }
}

/// The loops in the blocks inside `e`, a statement's expression, at any
/// depth, tried as `rewrite` tries a block's: an inlined function's body
/// is a block, often an argument (`xs.push(work(s))`), and a loop
/// `version.rs` copied sits in an `if`. Each block is tried from what is
/// fresh before the statement; the caller then unshares `e` as a whole.
#[expect(clippy::too_many_arguments)]
fn nested(
    e: &mut Expr,
    locals: &mut Vec<Type>,
    name: &str,
    fresh: &[Local],
    next: usize,
    chunks: &mut Vec<Function>,
    shapes: &mut Vec<Shape>,
    scratch: &mut Option<[Local; 3]>,
) {
    kavach_kir::walk::parts(e, &mut |part| match part {
        kavach_kir::walk::Part::Expr(x) => {
            nested(x, locals, name, fresh, next, chunks, shapes, scratch)
        }
        kavach_kir::walk::Part::Block(b) => {
            let mut inside = fresh.to_vec();
            rewrite(b, locals, name, &mut inside, next, chunks, shapes, scratch);
        }
    });
}

/// `for (i, x) in xs.enumerate()` as the counted loop it is: `i` over
/// `0..xs.len()`, with `x = xs[i]` first. The runtime checks its size.
fn counted(
    var: Local,
    index: Local,
    list: Local,
    body: &Block,
    locals: &[Type],
    line: u32,
) -> Stmt {
    let at = |kind, ty| Expr { kind, ty, line };
    let xs = at(ExprKind::Local(list), locals[list as usize]);
    let i = at(ExprKind::Local(index), Type::I64);
    let item = at(
        ExprKind::Index(Box::new(xs.clone()), Box::new(i)),
        locals[var as usize],
    );
    let mut stmts = vec![Stmt::Let(var, item)];
    stmts.extend(body.stmts.iter().cloned());
    Stmt::ForRange {
        var: index,
        start: at(ExprKind::Int(0), Type::I64),
        end: at(ExprKind::Rt(RtOp::ListLen, vec![xs]), Type::I64),
        inclusive: false,
        body: Block {
            stmts,
            value: body.value.clone(),
        },
    }
}

/// A loop of rows (`for j in 0..w` inside) with enough items in all to be
/// worth chunking; a width not written in the code is checked when it runs.
fn rows_big_enough(start: &Expr, end: &Expr, body: &Block) -> bool {
    let width = body.stmts.iter().find_map(|s| match s {
        Stmt::ForRange { end, .. } => Some(end),
        Stmt::Expr(Expr {
            kind: ExprKind::If(_, a, _),
            ..
        }) => a.stmts.iter().find_map(|s| match s {
            Stmt::ForRange { end, .. } => Some(end),
            _ => None,
        }),
        _ => None,
    });
    match (width.map(|w| &w.kind), &start.kind, &end.kind) {
        (Some(ExprKind::Int(w)), ExprKind::Int(a), ExprKind::Int(b)) => {
            (b - a).saturating_mul(*w) >= MIN_ROUNDS
        }
        (Some(_), _, _) => true,
        (None, _, _) => false,
    }
}

/// Both bounds constant and far enough apart to be worth chunking?
/// Non-constant bounds are fine too: the runtime checks again.
fn big_enough(start: &Expr, end: &Expr) -> bool {
    match (&start.kind, &end.kind) {
        (ExprKind::Int(a), ExprKind::Int(b)) => b - a >= MIN_ROUNDS,
        (_, ExprKind::Int(b)) => *b >= MIN_ROUNDS,
        _ => matches!(end.kind, ExprKind::Local(_)),
    }
}
