// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `on cores xs.sum(f)` of floats (spec 14.2, decision 0135), spread as
//! a reduction is (`reduce.rs`), but each grab adds its rounds into an
//! exact sum of its own (`ExactNew`, `ExactAdd`: ops a chunk may call,
//! `RtOp::in_chunks`) and keeps its address in its slot. After the loop
//! the caller merges every part into the loop's sum (`ExactMerge`). An
//! exact sum has the same bits in any order, so the result is the one-core
//! sum's. When a chunk gives up, or the loop runs on one core, the parts
//! are freed instead and the plain loop runs, as for every chunked loop:
//! the loop as written, which hands the sum its values a few thousand at
//! a time (`ExactAddList`), so one core runs as fast as a plain `sum(f)`.
//!
//! Captures travel as 64-bit slots, so the floats the lambda reads from
//! outside (`x => x * rate`) go in one list of their own, made at the call
//! site, which each chunk reads once. A record item is read field by
//! field in its list (`chunk::in_place`), so no thread counts references.

use crate::par::analyze::{RedPlan, value_ok};
use crate::par::chunk::{fields_only, fixed_item, in_place, remap_expr};
use crate::par::reduce::stmt_line;
use crate::par::{SLOTS, intern_list, loop_cores, scratch_lists};
use kavach_kir::RtOp;
use kavach_kir::ir::{BinOp, Block, Expr, ExprKind, Function, Local, Shape, Stmt, Type};

fn at(kind: ExprKind, ty: Type, line: u32) -> Expr {
    Expr { kind, ty, line }
}

fn read(l: Local, ty: Type, line: u32) -> Expr {
    at(ExprKind::Local(l), ty, line)
}

fn int(n: i128, line: u32) -> Expr {
    at(ExprKind::Int(n), Type::I64, line)
}

/// `if a != 0 { stmts }`.
fn if_set(a: Local, stmts: Vec<Stmt>, line: u32) -> Stmt {
    let cond = at(
        ExprKind::Binary(
            BinOp::Ne,
            Box::new(read(a, Type::I64, line)),
            Box::new(int(0, line)),
        ),
        Type::Bool,
        line,
    );
    let then = Block { stmts, value: None };
    Stmt::Expr(at(
        ExprKind::If(Box::new(cond), then, Block::default()),
        Type::Unit,
        line,
    ))
}

/// The local `e` reads or moves.
fn local_of(e: &Expr) -> Option<Local> {
    match e.kind {
        ExprKind::Local(l) | ExprKind::Move(l) => Some(l),
        _ => None,
    }
}

/// A round of an exact sum, as `exact_sums.rs` in `kavach-lower` writes
/// it: lets, then `batch = ListPush(batch, value)`, the count stepped,
/// and `if` the batch is full, `ExactAddList(sum, batch)` first. Gives
/// the lets, `value` and the sum's local.
fn round_of(body: &Block) -> Option<(&[Stmt], &Expr, Local)> {
    if body.value.is_some() {
        return None;
    }
    let (lets, [push, _step, hand]) = body.stmts.split_last_chunk::<3>()?;
    let Stmt::Expr(Expr {
        kind: ExprKind::Assign(batch, pushed),
        ..
    }) = push
    else {
        return None;
    };
    let ExprKind::Rt(RtOp::ListPush, args) = &pushed.kind else {
        return None;
    };
    let [onto, value] = args.as_slice() else {
        return None;
    };
    let Stmt::Expr(Expr {
        kind: ExprKind::If(_, then, _),
        ..
    }) = hand
    else {
        return None;
    };
    let Some(Stmt::Expr(Expr {
        kind: ExprKind::Rt(RtOp::ExactAddList, handed),
        ..
    })) = then.stmts.first()
    else {
        return None;
    };
    let [sum, given] = handed.as_slice() else {
        return None;
    };
    let same = local_of(onto) == Some(*batch) && local_of(given) == Some(*batch);
    same.then_some((lets, value, local_of(sum)?))
}

/// The rounds of an exact sum (`round_of`) whose lets are pure and whose
/// value is pure arithmetic. Gives the sum's local and the captures, and
/// the floats read from outside the loop (`outside_floats`).
fn plan(body: &Block, loop_vars: &[Local], locals: &[Type]) -> Option<(RedPlan, Vec<Local>)> {
    let (lets, value, acc) = round_of(body)?;
    let mut temps = loop_vars.to_vec();
    let mut caps = Vec::new();
    let mut floats = Vec::new();
    for s in lets {
        let Stmt::Let(l, e) = s else {
            return None;
        };
        outside_floats(e, &mut temps, &mut floats, locals);
        if e.ty.is_ref() || !value_ok(e, &temps, &[], &[], locals, &mut caps) {
            return None;
        }
        temps.push(*l);
    }
    outside_floats(value, &mut temps, &mut floats, locals);
    if !value_ok(value, &temps, &[], &[], locals, &mut caps)
        || caps.contains(&acc)
        || temps.contains(&acc)
    {
        return None;
    }
    let plan = RedPlan {
        acc,
        caps,
        modulus: None,
    };
    Some((plan, floats))
}

/// Adds the float locals `e` reads that the loop doesn't set to `floats`,
/// and to `temps`, as the chunk sets them before its rounds.
fn outside_floats(e: &Expr, temps: &mut Vec<Local>, floats: &mut Vec<Local>, locals: &[Type]) {
    kavach_kir::walk::any_expr(e, &mut |x| {
        if let ExprKind::Local(l) = x.kind
            && locals[l as usize].is_float()
            && !temps.contains(&l)
        {
            temps.push(l);
            floats.push(l);
        }
        false
    });
}

/// The call site and chunk of `for var in list { body }` (`index` its
/// round), a walk over a list of numbers or records adding into an exact
/// sum, when it qualifies; `before` is the block so far and `chunk` the
/// new chunk's number.
#[expect(clippy::too_many_arguments)]
pub(super) fn spread(
    [var, index, list]: [Local; 3],
    body: &Block,
    before: &[Stmt],
    chunk: usize,
    name: &str,
    locals: &mut Vec<Type>,
    shapes: &mut Vec<Shape>,
    scratch: &mut Option<[Local; 3]>,
) -> Option<(Vec<Stmt>, Function)> {
    let item = locals[var as usize];
    let record = fixed_item(item, shapes) && fields_only(body, var);
    if !matches!(item, Type::I64 | Type::F64 | Type::F32) && !record {
        return None;
    }
    let (mut plan, floats) = plan(body, &[var, index], locals)?;
    // The list is one more capture seat, and the floats' list another;
    // three are the slot lists.
    let seats = plan.caps.len() + 1 + usize::from(!floats.is_empty());
    if plan.caps.contains(&list) || seats > 3 {
        return None;
    }
    plan.caps.insert(0, list);
    let line = body.stmts.first().map_or(0, stmt_line);
    // The floats from outside, in a list the chunks read: its last capture.
    let mut made = Vec::new();
    if !floats.is_empty() {
        let ty = Type::Ref(intern_list(shapes, Type::F64));
        locals.push(ty);
        let held = (locals.len() - 1) as Local;
        let items = floats.iter().map(|f| {
            let x = read(*f, locals[*f as usize], line);
            match x.ty {
                Type::F64 => x,
                _ => at(ExprKind::Convert(Box::new(x), false), Type::F64, line),
            }
        });
        made.push(Stmt::Let(
            held,
            at(ExprKind::List(items.collect()), ty, line),
        ));
        plan.caps.push(held);
    }
    let s = &Stmt::ForEach {
        var,
        index,
        list,
        body: body.clone(),
    };
    let slots = scratch_lists(locals, shapes, scratch);
    let list_ty = locals[list as usize];
    let len = at(
        ExprKind::Rt(RtOp::ListLen, vec![read(list, list_ty, line)]),
        Type::I64,
        line,
    );
    let cores = loop_cores(before, line);
    made.extend(call_site(
        s,
        &plan,
        chunk,
        locals,
        slots,
        [int(0, line), len, cores],
    ));
    let func = make_chunk(s, &plan, &floats, locals, locals[slots[0] as usize], name);
    Some((made, func))
}

/// Runs the chunks, then merges each grab's part into the loop's sum,
/// or, when a chunk gave up, frees the parts and runs the plain loop.
fn call_site(
    loop_stmt: &Stmt,
    plan: &RedPlan,
    chunk: usize,
    locals: &mut Vec<Type>,
    slots: [Local; 3],
    [start, end, cores]: [Expr; 3],
) -> Vec<Stmt> {
    let line = start.line;
    let i64t = Type::I64;
    let mut new = || {
        locals.push(i64t);
        (locals.len() - 1) as Local
    };
    let (flag, target, k, part) = (new(), new(), new(), new());
    let list_ty = locals[slots[0] as usize];
    let mut args = vec![start, end, int(chunk as i128, line), cores];
    args.extend(
        plan.caps
            .iter()
            .map(|c| read(*c, locals[*c as usize], line)),
    );
    args.extend(slots.iter().map(|s| read(*s, list_ty, line)));
    let part_at = at(
        ExprKind::Index(
            Box::new(read(slots[0], list_ty, line)),
            Box::new(read(k, i64t, line)),
        ),
        i64t,
        line,
    );
    let merge = at(
        ExprKind::Rt(
            RtOp::ExactMerge,
            vec![read(target, i64t, line), read(part, i64t, line)],
        ),
        Type::Unit,
        line,
    );
    let none = at(
        ExprKind::Assign(target, Box::new(int(0, line))),
        Type::Unit,
        line,
    );
    vec![
        Stmt::Let(flag, at(ExprKind::Rt(RtOp::ParForRed, args), i64t, line)),
        Stmt::Let(target, read(plan.acc, i64t, line)),
        if_set(flag, vec![Stmt::Expr(none)], line),
        Stmt::ForRange {
            var: k,
            start: int(0, line),
            end: int(SLOTS as i128, line),
            inclusive: false,
            body: Block {
                stmts: vec![
                    Stmt::Let(part, part_at),
                    if_set(part, vec![Stmt::Expr(merge)], line),
                ],
                value: None,
            },
        },
        if_set(flag, vec![loop_stmt.clone()], line),
    ]
}

/// The chunk: makes its part, keeps the part's address in its slot first
/// (so a chunk that gives up still has it freed), then adds its rounds.
fn make_chunk(
    loop_stmt: &Stmt,
    plan: &RedPlan,
    floats: &[Local],
    locals: &[Type],
    scratch_ty: Type,
    name: &str,
) -> Function {
    let Stmt::ForEach {
        var,
        index,
        list,
        body,
    } = loop_stmt
    else {
        unreachable!("a walk over a list")
    };
    let line = body.stmts.first().map_or(0, stmt_line);
    let i64t = Type::I64;
    let mut chunk_locals = vec![i64t; 3];
    let mut map: Vec<(Local, Local)> = Vec::new();
    for (k, c) in plan.caps.iter().enumerate() {
        map.push((*c, (k + 3) as Local));
        chunk_locals.push(locals[*c as usize]);
    }
    let p_part = chunk_locals.len() as Local;
    chunk_locals.extend([scratch_ty; 3]);
    let params: Vec<Local> = (0..chunk_locals.len() as Local).collect();
    let mut new = |ty: Type| {
        chunk_locals.push(ty);
        (chunk_locals.len() - 1) as Local
    };
    let (part, iv) = (new(i64t), new(i64t));
    // The floats from outside, read once from their list, the last capture.
    let mut start = Vec::new();
    let held = (plan.caps.len() + 2) as Local;
    for (k, f) in floats.iter().enumerate() {
        let list_ty = locals[*plan.caps.last().expect("the floats' list") as usize];
        let ty = locals[*f as usize];
        let at_k = at(
            ExprKind::Index(
                Box::new(read(held, list_ty, line)),
                Box::new(int(k as i128, line)),
            ),
            Type::F64,
            line,
        );
        let value = match ty {
            Type::F64 => at_k,
            _ => at(ExprKind::Convert(Box::new(at_k), false), ty, line),
        };
        let l = new(ty);
        start.push(Stmt::Let(l, value));
        map.push((*f, l));
    }
    // The list is the first capture. A record item is read field by
    // field in it instead (`in_place`).
    let list_ty = locals[plan.caps[0] as usize];
    let item_ty = locals[*var as usize];
    let mut round = Vec::new();
    if !item_ty.is_ref() {
        let item = new(item_ty);
        round.push(Stmt::Let(
            item,
            at(
                ExprKind::Index(
                    Box::new(read(3, list_ty, line)),
                    Box::new(read(iv, i64t, line)),
                ),
                item_ty,
                line,
            ),
        ));
        map.push((*var, item));
    }
    map.push((*index, iv));
    let (whole, i) = (read(*list, list_ty, line), read(*index, i64t, line));
    let (lets, value, _) = round_of(body).expect("an eligible sum");
    for s in lets {
        let Stmt::Let(l, e) = s else {
            unreachable!("an eligible sum")
        };
        let mut e = e.clone();
        in_place(&mut e, *var, &whole, &i);
        remap_expr(&mut e, &mut map);
        let new_l = chunk_locals.len() as Local;
        chunk_locals.push(locals[*l as usize]);
        map.push((*l, new_l));
        round.push(Stmt::Let(new_l, e));
    }
    let mut value = value.clone();
    in_place(&mut value, *var, &whole, &i);
    remap_expr(&mut value, &mut map);
    let add = vec![read(part, i64t, line), value];
    round.push(Stmt::Expr(at(
        ExprKind::Rt(RtOp::ExactAdd, add),
        Type::Unit,
        line,
    )));
    let keep = at(
        ExprKind::Rt(
            RtOp::ListSet,
            vec![
                at(ExprKind::Move(p_part), scratch_ty, line),
                read(2, i64t, line),
                read(part, i64t, line),
            ],
        ),
        scratch_ty,
        line,
    );
    let mut stmts = vec![
        Stmt::Let(
            part,
            at(ExprKind::Rt(RtOp::ExactNew, Vec::new()), i64t, line),
        ),
        Stmt::Expr(at(
            ExprKind::Assign(p_part, Box::new(keep)),
            Type::Unit,
            line,
        )),
    ];
    stmts.extend(start);
    stmts.push(Stmt::ForRange {
        var: iv,
        start: read(0, i64t, line),
        end: read(1, i64t, line),
        inclusive: false,
        body: Block {
            stmts: round,
            value: None,
        },
    });
    Function {
        name: format!("{name} exact sum chunk"),
        params,
        ret: i64t,
        locals: chunk_locals,
        names: Vec::new(),
        body: Block {
            stmts,
            value: Some(Box::new(int(0, line))),
        },
        line,
        fails: false,
        external: None,
        variadic: false,
    }
}
