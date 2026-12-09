// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Scalar replacement: a record local the function never shares is split
//! into one local per field, so copying it, changing a field and reading
//! one are plain moves between locals — no allocation, no reference
//! count, and the registers C++ would use. A record of three integers
//! copied in a loop cost an allocation per round before this.
//!
//! Only records whose fields are all numbers, booleans or characters, or
//! records of them (a `Mat4` of four `Vec4`s), are split, and only
//! locals whose every use the pass understands: built (`Record`), copied
//! to or from another local, changed one field at a time (`SetField`),
//! read a field at a time (`GetField`), read from an item of a flat list
//! (each field read in the list's buffer), or chosen by `if` or `match`
//! between such values (each branch stores its own, field by field).
//! Copying a split local into anything kept whole rebuilds the record
//! there; a local used any other way — passed on, returned, stored
//! inside something — is kept whole. Unknown always means keep. A field
//! of a record made in place, `(a @ b).x`, is first given a local.
//!
//! A list local works the same when every store to it is a list literal
//! of one fixed length and every read is `xs[k]` with a constant `k` in
//! range: the short-lived list a loop builds and reads never exists.

use kavach_kir::ir::*;
use rewrite::{Split, rewrite_block};

mod rewrite;
mod scan;
#[cfg(test)]
mod tests;

/// How deep records of records are split, a level a round: a `Mat4` of
/// `Vec4`s of numbers takes two rounds.
pub(crate) const DEPTH: usize = 3;

pub fn scalarize(f: &mut Function, shapes: &[Shape], holders: &std::collections::HashSet<Type>) {
    // A record of records splits a level a round: its parts are records
    // themselves, split in the next round (`Mat4` → `Vec4`s → numbers),
    // so the operations on them are plain numbers LLVM can put side by
    // side in a vector register (`std.vec`, spec 14.28).
    rewrite::take_made_fields(f, |t| plain(t, shapes, holders, DEPTH));
    // The locals split in an earlier round: no longer used, but still
    // of their record type.
    let mut done = Vec::new();
    for _ in 0..DEPTH {
        if !scalarize_once(f, shapes, holders, &mut done) {
            break;
        }
    }
}

/// Whether a field of type `t` can be a split part: a number, boolean or
/// character, or (`depth` levels down at most) a record of such fields,
/// which is not a `Drop` value.
pub(crate) fn plain(
    t: Type,
    shapes: &[Shape],
    holders: &std::collections::HashSet<Type>,
    depth: usize,
) -> bool {
    match t {
        Type::Unit => false,
        Type::Ref(id) => {
            depth > 0
                && !holders.contains(&t)
                && matches!(shapes.get(id as usize), Some(Shape::Record { fields, .. })
                    if fields.iter().all(|x| plain(x.ty, shapes, holders, depth - 1)))
        }
        _ => !t.is_ref(),
    }
}

/// One round of splitting; whether any local was split. `done` marks
/// the locals split before, and gets this round's.
fn scalarize_once(
    f: &mut Function,
    shapes: &[Shape],
    holders: &std::collections::HashSet<Type>,
    done: &mut Vec<bool>,
) -> bool {
    // Flat lists, whose items are read a field at a time.
    let flat: Vec<bool> = (f.locals.iter())
        .map(|t| kavach_kir::flat_width(shapes, *t) > 0)
        .collect();
    // A field set on an item of a list by columns stays one store into its
    // column (spec 2.26): the item isn't taken out and stored back whole.
    let rows: Vec<bool> = (f.locals.iter().zip(&flat))
        .map(|(t, flat)| *flat && !kavach_kir::columns(shapes, *t))
        .collect();
    rewrite::take_flat_items(f, &rows);
    let field_types = |l: Local| -> Option<Vec<Type>> {
        let Type::Ref(id) = f.locals[l as usize] else {
            return None;
        };
        // A `Drop` value must be an object, freed when its holder ends.
        if holders.contains(&Type::Ref(id)) {
            return None;
        }
        let Shape::Record { fields, .. } = &shapes[id as usize] else {
            return None;
        };
        fields
            .iter()
            .all(|x| plain(x.ty, shapes, holders, DEPTH - 1))
            .then(|| fields.iter().map(|x| x.ty).collect())
    };
    let mut candidates: Vec<Option<Vec<Type>>> = (0..f.locals.len())
        .map(|l| field_types(l as Local).filter(|_| !done.get(l).copied().unwrap_or(false)))
        .collect();
    let mut is_list = vec![false; f.locals.len()];
    let mut lens: Vec<Option<usize>> = vec![None; f.locals.len()];
    list_lens(&f.body, f, shapes, &mut lens);
    for (l, len) in lens.iter().enumerate() {
        if let (Some(n), Type::Ref(id)) = (len, f.locals[l])
            && let Shape::List(t) = &shapes[id as usize]
        {
            candidates[l] = Some(vec![*t; *n]);
            is_list[l] = true;
        }
    }
    if candidates.iter().all(Option::is_none) {
        return false;
    }
    // Keeping one local whole can keep another (a copy between them), so
    // scan until nothing more changes.
    let mut keep: Vec<bool> = candidates.iter().map(Option::is_none).collect();
    // A parameter is the signature's: callers fill it whole.
    for p in &f.params {
        keep[*p as usize] = true;
    }
    loop {
        let before = keep.clone();
        let mut found = Vec::new();
        let scan = scan::Scan {
            keep: &before,
            lens: &lens,
            flat: &flat,
        };
        scan.block(&f.body, &mut |l| found.push(l));
        let mut changed = false;
        for l in found {
            if !keep[l as usize] {
                keep[l as usize] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut locals = std::mem::take(&mut f.locals);
    let split: Split = candidates
        .iter()
        .enumerate()
        .filter(|(l, _)| !keep[*l])
        .map(|(l, c)| {
            let tys = c.as_ref().expect("a candidate");
            let news: Vec<Local> = tys
                .iter()
                .map(|t| {
                    locals.push(*t);
                    (locals.len() - 1) as Local
                })
                .collect();
            (
                l as Local,
                rewrite::Parts {
                    news,
                    list: is_list[l],
                },
            )
        })
        .collect();
    if split.is_empty() {
        f.locals = locals;
        return false;
    }
    if std::env::var_os("KAVACH_SROA_LOG").is_some() {
        eprintln!(
            "sroa: {} splits {:?}",
            f.name,
            split.keys().collect::<Vec<_>>()
        );
    }
    rewrite_block(&mut f.body, &split, &mut locals);
    done.resize(locals.len(), false);
    for l in split.keys() {
        done[*l as usize] = true;
    }
    if std::env::var_os("KAVACH_SROA_LOG").is_some() {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            let l = match e.kind {
                ExprKind::Local(l) | ExprKind::Move(l) => Some(l),
                ExprKind::Assign(l, _) => Some(l),
                ExprKind::GetField(ref b, _) => as_local(b),
                _ => None,
            };
            if let Some(l) = l
                && split.contains_key(&l)
            {
                eprintln!(
                    "sroa LEFTOVER in {}: local {l} in {:?} line {}",
                    f.name,
                    kind_name(&e.kind),
                    e.line
                );
            }
            false
        });
    }
    f.locals = locals;
    true
}

pub(super) fn kind_name(k: &ExprKind) -> &'static str {
    match k {
        ExprKind::Local(_) => "Local",
        ExprKind::Move(_) => "Move",
        ExprKind::Assign(..) => "Assign",
        ExprKind::GetField(..) => "GetField",
        _ => "other",
    }
}

/// Sizes every list local: `Some(n)` when every store to it is a list
/// literal of `n` scalar items (n at most 16); `None` otherwise.
fn list_lens(b: &Block, f: &Function, shapes: &[Shape], lens: &mut [Option<usize>]) {
    let mut disqualified = vec![false; f.locals.len()];
    size_block(b, &mut |l, value| {
        let scalar_list = matches!(f.locals[l as usize], Type::Ref(id)
            if matches!(&shapes[id as usize], Shape::List(t) if !t.is_ref() && *t != Type::Unit));
        if !scalar_list || disqualified[l as usize] {
            return;
        }
        let fits = match literal_len(value) {
            Some(n) if (1..=16).contains(&n) => match lens[l as usize] {
                Some(seen) => seen == n,
                None => {
                    lens[l as usize] = Some(n);
                    true
                }
            },
            _ => false,
        };
        if !fits {
            disqualified[l as usize] = true;
            lens[l as usize] = None;
        }
    });
    for p in &f.params {
        lens[*p as usize] = None;
    }
}

/// The length of a list-literal store, looking through an inlined
/// call's block to its value.
fn literal_len(value: &Expr) -> Option<usize> {
    match &value.kind {
        ExprKind::List(items) => Some(items.len()),
        ExprKind::Block(b) => literal_len(b.value.as_deref()?),
        _ => None,
    }
}

/// Calls `f` on every store, at any depth, each exactly once.
fn size_block(b: &Block, f: &mut impl FnMut(Local, &Expr)) {
    for s in &b.stmts {
        if let Some((l, value)) = as_store(s) {
            f(l, value);
        }
        match s {
            Stmt::Let(_, e) | Stmt::Expr(e) | Stmt::Return(Some(e)) => size_expr(e, f),
            Stmt::LetResult { call, .. } => size_expr(call, f),
            Stmt::While { cond, body } => {
                size_expr(cond, f);
                size_block(body, f);
            }
            Stmt::ForRange {
                start, end, body, ..
            } => {
                size_expr(start, f);
                size_expr(end, f);
                size_block(body, f);
            }
            Stmt::ForEach { body, .. } => size_block(body, f),
            Stmt::Check { cond, .. } => size_expr(cond, f),
            Stmt::Print(parts) => {
                for p in parts {
                    if let PrintPart::Value(e) = p {
                        size_expr(e, f);
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(v) = &b.value {
        size_expr(v, f);
    }
}

fn size_expr(e: &Expr, f: &mut impl FnMut(Local, &Expr)) {
    match &e.kind {
        ExprKind::Assign(l, v) => {
            f(*l, v);
            size_expr(v, f);
        }
        ExprKind::If(c, a, b) => {
            size_expr(c, f);
            size_block(a, f);
            size_block(b, f);
        }
        ExprKind::Fallback(a, b) => {
            size_block(a, f);
            size_block(b, f);
        }
        ExprKind::Block(b) => size_block(b, f),
        _ => each_child(e, &mut |x| size_expr(x, f)),
    }
}

/// A store's target and value, in either spelling.
pub(super) fn as_store(s: &Stmt) -> Option<(Local, &Expr)> {
    match s {
        Stmt::Let(l, v) => Some((*l, v)),
        Stmt::Expr(Expr {
            kind: ExprKind::Assign(l, v),
            ..
        }) => Some((*l, v)),
        _ => None,
    }
}

pub(super) fn as_local(e: &Expr) -> Option<Local> {
    match e.kind {
        ExprKind::Local(l) | ExprKind::Move(l) => Some(l),
        _ => None,
    }
}

/// Calls `f` on every direct child expression of `e`.
pub(super) fn each_child<'e>(e: &'e Expr, f: &mut impl FnMut(&'e Expr)) {
    match &e.kind {
        ExprKind::Call(_, xs)
        | ExprKind::Rt(_, xs)
        | ExprKind::List(xs)
        | ExprKind::Tuple(xs)
        | ExprKind::Record { fields: xs, .. }
        | ExprKind::Format(xs) => xs.iter().for_each(f),
        ExprKind::CallValue(x, xs) => {
            f(x);
            xs.iter().for_each(f);
        }
        ExprKind::Closure { captures, .. } => captures.iter().for_each(f),
        ExprKind::Map(pairs) => pairs.iter().for_each(|(k, v)| {
            f(k);
            f(v);
        }),
        ExprKind::Assign(_, x)
        | ExprKind::Unary(_, x)
        | ExprKind::Some(x)
        | ExprKind::IsSome(x)
        | ExprKind::Unwrap(x)
        | ExprKind::Convert(x, _)
        | ExprKind::Fail(x)
        | ExprKind::GetField(x, _)
        | ExprKind::Parse(x)
        | ExprKind::HasVariant(x, _) => f(x),
        ExprKind::Binary(_, a, b)
        | ExprKind::Fast(_, a, b)
        | ExprKind::And(a, b)
        | ExprKind::Or(a, b)
        | ExprKind::Index(a, b)
        | ExprKind::InRange(a, b)
        | ExprKind::Context(a, b) => {
            f(a);
            f(b);
        }
        ExprKind::SetField(a, _, b) => {
            f(a);
            f(b);
        }
        ExprKind::If(c, _, _) => f(c),
        _ => {}
    }
}
