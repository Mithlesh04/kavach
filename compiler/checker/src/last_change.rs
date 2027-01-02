// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The function given to `Shared.update` when its last steps are changes
//! to the value: `all => { let more = all\n more.push(x)\n more }` or
//! `text => text + part`. The `Shared` lets go of the value for that
//! change, so it is made in place, and a loop of such updates copies only
//! what is added (spec 6.2). The change may be to a field of a record:
//! `m.names[k] = v`. Both engines read this one answer.

mod calls;
mod ends;
mod in_place;
mod names;
mod reads;

use crate::catalog::changes_in_place;
use crate::ty::{Prim, Ty};
use kavach_ast::{AssignOp, BinaryOp, Block, Expr, ExprKind, Ident, PatternKind, Span};
use kavach_ast::{Stmt, StmtKind, StrPart};
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

pub use ends::{ends, given_at_ends, lambda_ends, lambda_gives};
pub use in_place::{Known, grow_in_place};
use reads::{paths, reads};

/// The changes an update ends with. The first either leaves the value as it
/// was, with a panic, or is made whole, the others can't panic once `tried`
/// has been worked out, and nothing of the program runs after the first
/// starts: so nobody can tell that the value was changed in place.
pub struct LastChange<'a> {
    /// The parameter, where the function last reads it; `None` is `self`.
    pub param: Option<&'a Ident>,
    /// The variable changed, as the function gives it; `None` for
    /// `p + x` and `p with { f: x }`, which change the parameter's own
    /// value.
    pub var: Option<&'a Ident>,
    /// The first statement that changes it, or the whole of `p + x` or
    /// `p with { … }`.
    pub at: Span,
    /// Working out what the changes are given calls nothing.
    pub plain: bool,
    /// The changes to number fields that may overflow, in order: each new
    /// number is worked out once before the first change, so its panic
    /// comes while the value is as it was.
    pub tried: Vec<&'a Stmt>,
}

/// Code of the program's own that a change may run by itself.
pub struct OwnCode<'a> {
    /// Some type has a `drop`, which a change that takes a value out runs.
    pub drops: bool,
    /// The records whose `invariant` a change to a field checks.
    pub invariants: &'a HashSet<DefId>,
    /// The function is a method, which may end with a change to `self`.
    pub method: bool,
}

/// The changes that function `body` of one parameter ends with. `given`
/// says whether a name is that parameter.
pub fn last_change<'a>(
    body: &'a Expr,
    given: &dyn Fn(&Ident) -> bool,
    types: &HashMap<(u32, u32), Ty>,
    own: &OwnCode,
) -> Option<LastChange<'a>> {
    let ty = |e: &Expr| types.get(&e.type_key());
    if let ExprKind::Binary(BinaryOp::Add, l, r) = &body.kind {
        let ExprKind::Name(param) = &l.kind else {
            return None;
        };
        return (given(param) && grows(ty(l)?, r)).then_some(LastChange {
            param: Some(param),
            var: None,
            at: body.span,
            plain: plain(r, types),
            tried: Vec::new(),
        });
    }
    // `p with { f: x }`: made once `x` is worked out, or not at all. Only
    // one field, as they are changed one after another.
    if let ExprKind::With { base, fields } = &body.kind {
        let (ExprKind::Name(param), [(field, x)]) = (&base.kind, &fields[..]) else {
            return None;
        };
        let checked = match ty(base)? {
            Ty::Adt(d, _) => own.invariants.contains(d),
            _ => true,
        };
        let one = given(param) && !field.name.is_empty() && !checked && !own.drops;
        return one.then_some(LastChange {
            param: Some(param),
            var: None,
            at: body.span,
            plain: plain(x, types),
            tried: Vec::new(),
        });
    }
    match &body.kind {
        ExprKind::Block(Block { stmts, .. }) => last_change_of(stmts, given, types, own),
        _ => None,
    }
}

/// The changes that lambda `body` ends with in the branches of an `if` or
/// a `match`, when at least one does and the others give something that
/// calls nothing: so the value is whole whenever a panic may come.
pub fn last_changes<'a>(
    body: &'a Expr,
    given: &dyn Fn(&Ident) -> bool,
    types: &HashMap<(u32, u32), Ty>,
    own: &OwnCode,
) -> Option<Vec<LastChange<'a>>> {
    let mut found = Vec::new();
    for end in lambda_ends(body) {
        let change = match end {
            [
                Stmt {
                    kind: StmtKind::Expr(e),
                    ..
                },
            ] => match last_change(e, given, types, own) {
                None if plain(e, types) => continue,
                change => change,
            },
            _ => last_change_of(end, given, types, own),
        };
        found.push(change?);
    }
    (!found.is_empty()).then_some(found)
}

/// The changes that a function with body `stmts` ends with, as
/// `last_change` finds them.
pub fn last_change_of<'a>(
    stmts: &'a [Stmt],
    given: &dyn Fn(&Ident) -> bool,
    types: &HashMap<(u32, u32), Ty>,
    own: &OwnCode,
) -> Option<LastChange<'a>> {
    let ty = |e: &Expr| types.get(&e.type_key());
    let [body @ .., last] = stmts else {
        return None;
    };
    // The changes are the statements after the last `let`.
    let copy = body
        .iter()
        .rposition(|s| matches!(s.kind, StmtKind::Let { .. }))?;
    let (before, changes) = (&body[..copy], &body[copy + 1..]);
    let (copy, first) = (&body[copy], changes.first()?);
    // `let m = p`, the one before the change.
    let StmtKind::Let { pattern, value, .. } = &copy.kind else {
        return None;
    };
    // Or `let m = p with { … }`: `m` shares what the other fields hold.
    let (from, again) = match &value.kind {
        ExprKind::With { base, .. } => (&base.kind, true),
        kind => (kind, false),
    };
    let PatternKind::Binding(m) = &pattern.kind else {
        return None;
    };
    let param = match from {
        ExprKind::Name(param) if given(param) => Some(param),
        ExprKind::SelfValue if own.method => None,
        _ => return None,
    };
    let is_m = |e: &Expr| matches!(&e.kind, ExprKind::Name(id) if id.name == m.name);
    let StmtKind::Expr(out) = &last.kind else {
        return None;
    };
    // `m`, or `(m, result)` for `update_with`.
    let var = match &out.kind {
        ExprKind::Name(id) if id.name == m.name => id,
        ExprKind::Tuple(pair) => match &pair[..] {
            [new, result] if is_m(new) && plain(result, types) => match &new.kind {
                ExprKind::Name(id) => id,
                _ => return None,
            },
            _ => return None,
        },
        _ => return None,
    };
    // The parameter's own value is gone by then.
    let mut after = vec![out];
    for change in changes {
        after.extend(change_exprs(&change.kind)?);
    }
    let name = param.map(|p| p.name.as_str());
    if name == Some(&m.name) || reads(after, name) {
        return None;
    }
    if before
        .iter()
        .any(|s| matches!(&s.kind, StmtKind::Expr(e) if leaves(e)))
    {
        return None;
    }
    let drops = own.drops;
    let t = ty(value)?;
    // `m.a.b`: a field of `m`, or of a record in it, whose change checks
    // no invariant.
    let in_m = |mut e: &Expr| loop {
        let ExprKind::Field {
            base,
            optional: false,
            ..
        } = &e.kind
        else {
            return false;
        };
        match ty(base) {
            Some(Ty::Adt(d, _)) if !own.invariants.contains(d) => {}
            Some(Ty::Anon(..)) => {}
            _ => return false,
        }
        if is_m(base) {
            return true;
        }
        e = base;
    };
    let holds = matches!(t, Ty::List(_) | Ty::Map(..) | Ty::Set(_));
    // Whether working out what `change` is given calls nothing; `None`
    // when it is no change that can be made in place.
    let plain_change = |change: &StmtKind| -> Option<bool> {
        Some(match change {
            StmtKind::Assign { target, op, value } => match (&target.kind, op) {
                (ExprKind::Name(_), AssignOp::Add) if is_m(target) && grows(t, value) => {
                    plain(value, types)
                }
                (ExprKind::Index { base, index }, AssignOp::Set)
                    if is_m(base)
                        && holds
                        && !drops
                        && !matches!(index.kind, ExprKind::Part { .. } | ExprKind::FromEnd(_)) =>
                {
                    plain(index, types) && plain(value, types)
                }
                // The field is empty while its collection changes, so only a
                // change that can't panic.
                (ExprKind::Index { base, index }, AssignOp::Set)
                    if in_m(base) && !drops && matches!(ty(base)?, Ty::Map(..)) =>
                {
                    plain(index, types) && plain(value, types)
                }
                (ExprKind::Field { .. }, AssignOp::Set) if in_m(target) && !drops => {
                    plain(value, types)
                }
                (ExprKind::Field { .. }, op)
                    if op.binary().is_some() && in_m(target) && fixed_number(ty(target)?) =>
                {
                    plain(value, types)
                }
                (ExprKind::Field { .. }, AssignOp::Add)
                    if in_m(target)
                        && (matches!(ty(target)?, Ty::Prim(_)) || grows(ty(target)?, value)) =>
                {
                    plain(value, types)
                }
                _ => return None,
            },
            StmtKind::Expr(e) => match &e.kind {
                ExprKind::Call { callee, args, .. } => match &callee.kind {
                    ExprKind::Field { base, name, .. }
                        if in_m(base)
                            && changes_in_place(ty(base)?, &name.name)
                            && match (ty(base)?, name.name.as_str()) {
                                (Ty::List(_), "push") => true,
                                (Ty::Map(..), "remove") => !drops,
                                (Ty::Set(_), "add" | "remove") => !drops,
                                _ => false,
                            } =>
                    {
                        args.iter().all(|a| plain(&a.value, types))
                    }
                    ExprKind::Field { base, name, .. }
                        if is_m(base)
                            && holds
                            && matches!(
                                name.name.as_str(),
                                "push" | "add" | "insert" | "remove" | "pop"
                            )
                            && (name.name == "push" || !drops)
                            && changes_in_place(t, &name.name) =>
                    {
                        args.iter().all(|a| plain(&a.value, types))
                    }
                    _ => return None,
                },
                _ => return None,
            },
            _ => return None,
        })
    };
    let mut still = true;
    let mut tried = Vec::new();
    // Whether the first change may panic in a way of its own.
    let mut refused = false;
    for (k, change) in changes.iter().enumerate() {
        let quiet = plain_change(&change.kind)?;
        // A panic would give back `m`, which isn't the value as it was.
        if again && !(quiet && never_refused(&change.kind, types)) {
            return None;
        }
        still &= quiet;
        if quiet && never_refused(&change.kind, types) {
            continue;
        }
        // A panic after the first change would leave the value half
        // changed: only the first may, or one that can be tried before it,
        // in the order they are written.
        if quiet && !refused && can_try(change, &changes[..k], &m.name, types) {
            tried.push(change);
        } else if k == 0 {
            refused = true;
        } else {
            return None;
        }
    }
    // The first change alone needs no trying.
    if matches!(&tried[..], [only] if std::ptr::eq(*only, first)) {
        tried.clear();
    }
    Some(LastChange {
        param,
        var: Some(var),
        at: first.span,
        plain: still,
        tried,
    })
}

/// Whether the new number of `change`, a plain one to a number field of
/// variable `m`, is the same worked out before the changes `earlier`: they
/// change none of the fields it reads.
fn can_try(change: &Stmt, earlier: &[Stmt], m: &str, types: &HashMap<(u32, u32), Ty>) -> bool {
    let StmtKind::Assign { target, value, .. } = &change.kind else {
        return false;
    };
    let number = |e: &Expr| types.get(&e.type_key()).is_some_and(fixed_number);
    if !matches!(target.kind, ExprKind::Field { .. }) || !number(target) || !number(value) {
        return false;
    }
    let mut read = Vec::new();
    paths(target, Some(m), &mut read);
    paths(value, Some(m), &mut read);
    let apart = |a: &[String], b: &[String]| a.iter().zip(b).any(|(x, y)| x != y);
    earlier.iter().all(|c| {
        let place = match &c.kind {
            StmtKind::Assign { target, .. } => match &target.kind {
                ExprKind::Index { base, .. } => base,
                _ => target,
            },
            StmtKind::Expr(e) => match &e.kind {
                ExprKind::Call { callee, .. } => match &callee.kind {
                    ExprKind::Field { base, .. } => base,
                    _ => return false,
                },
                _ => return false,
            },
            _ => return false,
        };
        let mut changed = Vec::new();
        paths(place, Some(m), &mut changed);
        matches!(&changed[..], [c] if read.iter().all(|r| apart(r, c)))
    })
}

/// Whether `t` is a number type whose arithmetic is the machine's, with no
/// limits of its own to check.
fn fixed_number(t: &Ty) -> bool {
    use Prim::*;
    matches!(
        t,
        Ty::Prim(Int | Int8 | Int16 | Int32 | UInt8 | UInt16 | UInt32 | UInt64 | Float | Float32)
    )
}

/// Whether `change`, one `last_change` takes whose parts are plain, can't
/// panic: no index that may be out of range, and no arithmetic on numbers.
fn never_refused(change: &StmtKind, types: &HashMap<(u32, u32), Ty>) -> bool {
    let ty = |e: &Expr| types.get(&e.type_key());
    let steady = |e: &Expr| !works_out_a_number(e, types);
    match change {
        StmtKind::Assign { target, op, value } => {
            let fits = match (&target.kind, op) {
                (ExprKind::Index { base, index }, _) => {
                    matches!(ty(base), Some(Ty::Map(..))) && steady(index)
                }
                (_, AssignOp::Set) => ty(target).is_some() && ty(target) == ty(value),
                _ => ty(target).is_some_and(|t| grows(t, value)),
            };
            fits && steady(value)
        }
        StmtKind::Expr(e) => match &e.kind {
            ExprKind::Call { callee, args, .. } => match &callee.kind {
                ExprKind::Field { base, name, .. } => {
                    let list = matches!(ty(base), Some(Ty::List(_)));
                    (!list || name.name == "push") && args.iter().all(|a| steady(&a.value))
                }
                _ => false,
            },
            _ => false,
        },
        _ => false,
    }
}

/// Whether plain expression `e` works a number out, which may overflow.
pub(crate) fn works_out_a_number(e: &Expr, types: &HashMap<(u32, u32), Ty>) -> bool {
    let within = |e: &Expr| works_out_a_number(e, types);
    match &e.kind {
        ExprKind::Binary(_, a, b) => {
            !matches!(types.get(&e.type_key()), Some(Ty::Prim(Prim::String)))
                || within(a)
                || within(b)
        }
        ExprKind::Str(parts) => (parts.iter()).any(|p| match p {
            StrPart::Text(_) => false,
            StrPart::Expr(e) => within(e),
        }),
        ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => within(base),
        ExprKind::Tuple(xs) | ExprKind::List(xs) => xs.iter().any(within),
        _ => false,
    }
}

/// The `x` of `v = v + x` (`value` the right side), with `v` text, bytes
/// or a list: when working `x` out calls nothing and doesn't read `v`, the
/// assignment may grow `v` where it is, as `v += x` does.
pub fn grows_itself<'a>(
    v: &Ident,
    value: &'a Expr,
    types: &HashMap<(u32, u32), Ty>,
) -> Option<&'a Expr> {
    let ExprKind::Binary(BinaryOp::Add, l, x) = &value.kind else {
        return None;
    };
    let grown = match types.get(&l.type_key())? {
        Ty::Prim(p) => matches!(p, Prim::String | Prim::Bytes),
        t => matches!(t, Ty::List(_)) && types.get(&x.type_key()) == Some(t),
    };
    let same = matches!(&l.kind, ExprKind::Name(id) if id.name == v.name);
    (same && grown && plain(x, types) && !reads(vec![x], Some(&v.name))).then_some(x)
}

/// Whether `v + x`, with `v` of type `t`, adds `x` in one step: text,
/// bytes, or a list and one item written.
fn grows(t: &Ty, x: &Expr) -> bool {
    match t {
        Ty::Prim(p) => matches!(p, Prim::String | Prim::Bytes),
        Ty::List(_) => matches!(&x.kind, ExprKind::List(xs) if xs.len() <= 1),
        _ => false,
    }
}

/// Whether working `e` out only reads names, fields and literals, and
/// works with numbers and text.
pub(crate) fn plain(e: &Expr, types: &HashMap<(u32, u32), Ty>) -> bool {
    let simple = |e: &Expr| matches!(types.get(&e.type_key()), Some(Ty::Prim(_)));
    match &e.kind {
        ExprKind::Int(_)
        | ExprKind::Float(_)
        | ExprKind::Char(_)
        | ExprKind::Bool(_)
        | ExprKind::None
        | ExprKind::Name(_)
        | ExprKind::SelfValue => true,
        ExprKind::Str(parts) => parts.iter().all(|p| match p {
            StrPart::Text(_) => true,
            StrPart::Expr(e) => simple(e) && plain(e, types),
        }),
        ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => plain(base, types),
        ExprKind::Tuple(xs) | ExprKind::List(xs) => xs.iter().all(|x| plain(x, types)),
        ExprKind::Binary(_, a, b) => simple(a) && simple(b) && plain(a, types) && plain(b, types),
        _ => false,
    }
}

/// The expressions of a change, `None` for another statement.
fn change_exprs(s: &StmtKind) -> Option<Vec<&Expr>> {
    match s {
        StmtKind::Assign { target, value, .. } => Some(vec![target, value]),
        StmtKind::Expr(e) => Some(vec![e]),
        _ => None,
    }
}

/// Whether statement `e` is a `return` of its own.
fn leaves(e: &Expr) -> bool {
    matches!(e.kind, ExprKind::Return(_))
}
