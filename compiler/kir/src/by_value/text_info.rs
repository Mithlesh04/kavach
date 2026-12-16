// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where the texts a board program holds live, and how long they can be
//! (`text.rs`, `text_held.rs`), worked out before the program is
//! rewritten. Each text in a value (a text variable's one, or each text
//! field of a record, union, tuple or optional) is literals only, which
//! live as long as the program; or text that lives as long as the
//! function's frame and never changes, as a parameter's; or text written
//! into a room, which needs a room of its own wherever it is kept, as
//! large as the most bytes it can have.

use super::layout::Layouts;
use super::lists::collect;
use crate::{Block, Expr, ExprKind as K, FuncId, Function, Local, Program, RtOp, Shape, Stmt};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Info {
    /// Only literals: it lives as long as the program.
    pub stays: bool,
    /// It lives as long as the function's frame and never changes.
    pub kept: bool,
    /// The most bytes it can have, when known when building.
    pub most: Option<i64>,
}

impl Info {
    /// No text: what a value nothing set holds.
    pub const EMPTY: Info = Info::literal(0);
    const UNKNOWN: Info = Info::room(None);
    const PARAM: Info = Info {
        stays: false,
        kept: true,
        most: None,
    };

    const fn literal(n: i64) -> Info {
        Info {
            stays: true,
            kept: true,
            most: Some(n),
        }
    }

    const fn room(most: Option<i64>) -> Info {
        Info {
            stays: false,
            kept: false,
            most,
        }
    }

    fn merge(self, o: Info) -> Info {
        Info {
            stays: self.stays && o.stays,
            kept: self.kept && o.kept,
            most: self.most.zip(o.most).map(|(a, b)| a.max(b)),
        }
    }
}

fn merge_all(a: &[Info], b: &[Info]) -> Vec<Info> {
    a.iter().zip(b).map(|(a, b)| a.merge(*b)).collect()
}

/// Each local's texts, of one function.
pub(super) type Locals = HashMap<Local, Vec<Info>>;

pub(super) struct TextInfo {
    /// Each function's locals' texts.
    pub locals: Vec<Locals>,
    /// Each function's result's texts, as its callers see them.
    pub results: Vec<Vec<Info>>,
}

/// Works out the texts of every function `main` reaches.
pub(super) fn analyse(
    program: &Program,
    layouts: &mut Layouts,
    reached: &HashSet<FuncId>,
) -> TextInfo {
    let n = program.functions.len();
    let mut out = TextInfo {
        locals: vec![Locals::new(); n],
        results: (program.functions.iter())
            .map(|f| vec![Info::EMPTY; layouts.pairs(f.ret).len()])
            .collect(),
    };
    for _ in 0..12 {
        let mut changed = false;
        for (i, f) in program.functions.iter().enumerate() {
            if f.external.is_some() || !reached.contains(&(i as FuncId)) {
                continue;
            }
            let (locals, result) = function(f, layouts, &out.results);
            changed |= result != out.results[i];
            out.locals[i] = locals;
            out.results[i] = result;
        }
        if !changed {
            break;
        }
    }
    out
}

/// One function's locals' texts, and its result's.
fn function(f: &Function, layouts: &mut Layouts, results: &[Vec<Info>]) -> (Locals, Vec<Info>) {
    let mut locals = Locals::new();
    for p in &f.params {
        let n = layouts.pairs(f.locals[*p as usize]).len();
        if n > 0 {
            locals.insert(*p, vec![Info::PARAM; n]);
        }
    }
    let mut given = Vec::new();
    collect(&f.body, &mut given);
    let mut ends = Vec::new();
    ends_of(&f.body, &mut given, &mut ends);
    for _ in 0..6 {
        let mut changed = false;
        for (l, e) in &given {
            if layouts.pairs(f.locals[*l as usize]).is_empty() {
                continue;
            }
            let new = info(layouts, results, &locals, e);
            let merged = match locals.get(l) {
                Some(old) if old.len() == new.len() => merge_all(old, &new),
                _ => new,
            };
            if locals.get(l) != Some(&merged) {
                locals.insert(*l, merged);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    let mut result = vec![Info::EMPTY; layouts.pairs(f.ret).len()];
    for e in &ends {
        let got = info(layouts, results, &locals, e);
        if got.len() == result.len() {
            result = merge_all(&result, &got);
        }
    }
    // A caller keeps a result only while it is literals.
    for r in &mut result {
        r.kept = r.stays;
    }
    (locals, result)
}

/// The values a function gives back (`return` and its body's value),
/// and the locals a call's result is given to, at any depth.
fn ends_of<'a>(body: &'a Block, given: &mut Vec<(Local, Expr)>, ends: &mut Vec<&'a Expr>) {
    fn block<'a>(b: &'a Block, given: &mut Vec<(Local, Expr)>, ends: &mut Vec<&'a Expr>) {
        for s in &b.stmts {
            let mut exprs: Vec<&Expr> = Vec::new();
            match s {
                Stmt::Return(Some(e)) => {
                    ends.push(e);
                    exprs.push(e);
                }
                Stmt::LetResult { value, call, .. } => {
                    given.push((*value, call.clone()));
                    exprs.push(call);
                }
                Stmt::Let(_, e) | Stmt::Expr(e) => exprs.push(e),
                Stmt::While { cond, body } => {
                    exprs.push(cond);
                    block(body, given, ends);
                }
                Stmt::ForRange {
                    start, end, body, ..
                } => {
                    exprs.extend([start, end]);
                    block(body, given, ends);
                }
                Stmt::ForEach { body, .. } => block(body, given, ends),
                Stmt::Check { cond, .. } => exprs.push(cond),
                Stmt::Print(parts) => exprs.extend(parts.iter().filter_map(|p| match p {
                    crate::PrintPart::Value(e) => Some(e),
                    crate::PrintPart::Text(_) => None,
                })),
                Stmt::Return(None) | Stmt::Break | Stmt::Continue => {}
            }
            for e in exprs {
                expr(e, given, ends);
            }
        }
        if let Some(v) = &b.value {
            expr(v, given, ends);
        }
    }
    fn expr<'a>(e: &'a Expr, given: &mut Vec<(Local, Expr)>, ends: &mut Vec<&'a Expr>) {
        let (exprs, blocks) = crate::walk::kids(e);
        for x in exprs {
            expr(x, given, ends);
        }
        for b in blocks {
            block(b, given, ends);
        }
    }
    block(body, given, ends);
    if let Some(v) = &body.value {
        ends.push(v);
    }
}

/// The texts of `e`, one for each text in a value of its type.
pub(super) fn info(
    layouts: &mut Layouts,
    results: &[Vec<Info>],
    locals: &Locals,
    e: &Expr,
) -> Vec<Info> {
    let pairs = layouts.pairs(e.ty);
    let n = pairs.len();
    if n == 0 {
        return Vec::new();
    }
    let union = matches!(layouts.shape(e.ty), Some(Shape::Union { .. }));
    let mut of = |x: &Expr| info(layouts, results, locals, x);
    let got = match &e.kind {
        K::Str(t) => vec![Info::literal(t.len() as i64)],
        K::Local(m) | K::Move(m) => locals.get(m).cloned().unwrap_or(vec![Info::EMPTY; n]),
        K::Rt(RtOp::StrFit, args) => match (&args[0].kind, &args[1].kind) {
            (K::Str(_) | K::Local(_) | K::Move(_), K::Int(k)) => (of(&args[0]).into_iter())
                .map(|i| Info {
                    most: Some(i.most.map_or(*k as i64, |m| m.min(*k as i64))),
                    ..i
                })
                .collect(),
            (_, K::Int(k)) => vec![Info::room(Some(*k as i64))],
            _ => vec![Info::UNKNOWN],
        },
        K::Rt(RtOp::StrSliceRange, args) => of(&args[0]),
        // A `Char` given to a text method: four bytes at most.
        K::Format(items) if items.len() == 1 && items[0].ty == crate::Type::Char => {
            vec![Info::room(Some(4))]
        }
        K::Record { fields, .. } if union => {
            let mut out = vec![Info::EMPTY; n];
            for (i, f) in fields.iter().enumerate() {
                let inner = info(layouts, results, locals, f);
                let Some((at, _)) = layouts.field(e.ty, i as u32, f.ty) else {
                    continue;
                };
                for (k, p) in layouts.pairs(f.ty).into_iter().enumerate() {
                    if let (Some(idx), Some(i)) =
                        (pairs.iter().position(|q| *q == at + p), inner.get(k))
                    {
                        out[idx] = *i;
                    }
                }
            }
            out
        }
        K::Record { fields: xs, .. } | K::Tuple(xs) => xs.iter().flat_map(&mut of).collect(),
        K::GetField(x, i) => within(layouts, results, locals, x, *i, e.ty, None),
        K::Index(x, i) => match i.kind {
            K::Int(k) => within(layouts, results, locals, x, k as u32, e.ty, None),
            _ => vec![Info::UNKNOWN; n],
        },
        K::SetField(x, i, v) => {
            let set = info(layouts, results, locals, v);
            within(layouts, results, locals, x, *i, v.ty, Some(set))
        }
        K::Some(x) | K::Unwrap(x) => of(x),
        K::None | K::Panic(_) | K::Fail(_) => vec![Info::EMPTY; n],
        K::Call(f, _) => results[*f as usize].clone(),
        K::If(_, a, b) => {
            let (a, b) = (
                value(layouts, results, locals, a, n),
                value(layouts, results, locals, b, n),
            );
            merge_all(&a, &b)
        }
        K::Block(b) => value(layouts, results, locals, b, n),
        _ => vec![Info::UNKNOWN; n],
    };
    match got.len() == n {
        true => got,
        false => vec![Info::UNKNOWN; n],
    }
}

/// A block's value's texts; a block that gives none, as one that
/// returns, has none.
fn value(
    layouts: &mut Layouts,
    results: &[Vec<Info>],
    locals: &Locals,
    b: &Block,
    n: usize,
) -> Vec<Info> {
    match &b.value {
        Some(v) => info(layouts, results, locals, v),
        None => vec![Info::EMPTY; n],
    }
}

/// The texts of field `i` (of type `ty`) of `x`; or, with `set`, all of
/// `x`'s, that field's replaced by `set`.
fn within(
    layouts: &mut Layouts,
    results: &[Vec<Info>],
    locals: &Locals,
    x: &Expr,
    i: u32,
    ty: crate::Type,
    set: Option<Vec<Info>>,
) -> Vec<Info> {
    let mut all = info(layouts, results, locals, x);
    let pairs = layouts.pairs(x.ty);
    let Some((at, len)) = layouts.field(x.ty, i, ty) else {
        return vec![Info::UNKNOWN; layouts.pairs(ty).len()];
    };
    let inside: Vec<usize> = (0..pairs.len())
        .filter(|k| (at..at + len).contains(&pairs[*k]))
        .collect();
    match set {
        Some(new) => {
            for (k, v) in inside.into_iter().zip(new) {
                all[k] = v;
            }
            all
        }
        None => inside
            .into_iter()
            .filter_map(|k| all.get(k).copied())
            .collect(),
    }
}
