// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a message about two number types says to write (spec 2.1,
//! decision 0268). Whoever follows it word for word must get the right
//! number, so a conversion never goes around a division: the fraction of
//! `total / people` is gone before `Float(…)` sees it. The numbers that
//! are divided are converted, wherever the division is.

use crate::always_panics::help::code;
use crate::number_made::{Divided, DividedAt};
use crate::ty::Prim;
use kavach_ast::*;

/// Why a `Decimal` and a float never mix.
pub(crate) const INEXACT: &str = "a float holds most fractions only nearly, so the two never mix";

/// `e` as code, or `…` when it is long.
pub(crate) fn text(e: &Expr) -> String {
    short(e).unwrap_or_else(|| "…".to_string())
}

/// `e` as code, when it isn't too long for a message.
pub(crate) fn short(e: &Expr) -> Option<String> {
    code(e).filter(|t| t.chars().count() <= 80)
}

/// `e`, or a `…` in its place when it is too long to write out.
fn piece(e: &Expr) -> Expr {
    match short(e) {
        Some(_) => e.clone(),
        None => name("…", e.span),
    }
}

fn name(name: &str, span: Span) -> Expr {
    let name = name.to_string();
    Expr {
        kind: ExprKind::Name(Ident { name, span }),
        span,
    }
}

/// `l op r` as code, with the brackets it needs.
pub(crate) fn operation(l: &Expr, op: BinaryOp, r: &Expr) -> String {
    let (l, r) = (piece(l), piece(r));
    let whole = Expr {
        span: l.span,
        kind: ExprKind::Binary(op, Box::new(l.clone()), Box::new(r.clone())),
    };
    // A comparison binds looser than any arithmetic.
    code(&whole).unwrap_or_else(|| format!("{} {} {}", text(&l), op.as_str(), text(&r)))
}

/// `to(e)`.
pub(crate) fn cast(e: &Expr, to: &str) -> Expr {
    let value = piece(e);
    let args = vec![Arg { name: None, value }];
    Expr {
        span: e.span,
        kind: ExprKind::Call {
            callee: Box::new(name(to, e.span)),
            generics: Vec::new(),
            args,
        },
    }
}

/// The first division of whole numbers in `e`, a whole number: through
/// operators, a minus, the methods called on one, and what a block, an
/// `if` or a `match` gives.
pub(crate) fn division(e: &Expr) -> Option<&Expr> {
    match &e.kind {
        ExprKind::Binary(BinaryOp::Div, ..) => Some(e),
        ExprKind::Binary(_, l, r) => division(l).or_else(|| division(r)),
        ExprKind::Unary(UnaryOp::Neg, x) => division(x),
        ExprKind::Call { callee, .. } => match &callee.kind {
            ExprKind::Field { base, .. } => division(base),
            _ => None,
        },
        ExprKind::If {
            then, otherwise, ..
        } => divided_last(then).or_else(|| division(otherwise.as_deref()?)),
        ExprKind::Match { arms, .. } => arms.iter().find_map(|a| division(&a.body)),
        ExprKind::Block(b) => divided_last(b),
        _ => None,
    }
}

/// The division in what block `b` gives.
fn divided_last(b: &Block) -> Option<&Expr> {
    match &b.stmts.last()?.kind {
        StmtKind::Expr(e) => division(e),
        _ => None,
    }
}

/// `e`, a whole number, worked out in `to`s instead: the numbers that are
/// divided are converted, not what dividing them gave. `None` when the
/// division is inside something other than arithmetic.
fn worked_in(e: &Expr, to: &str) -> Option<Expr> {
    if division(e).is_none() {
        return Some(cast(e, to));
    }
    let side = |x: &Expr| match written_number(x) {
        Some(_) => Some(x.clone()),
        None => worked_in(x, to),
    };
    let kind = match &e.kind {
        ExprKind::Binary(op, l, r) => {
            // `7 / 2`: one side converted is enough (spec 2.1).
            let both = written_number(l).is_some() && written_number(r).is_some();
            let l = if both { cast(l, to) } else { side(l)? };
            ExprKind::Binary(*op, Box::new(l), Box::new(side(r)?))
        }
        ExprKind::Unary(UnaryOp::Neg, x) => ExprKind::Unary(UnaryOp::Neg, Box::new(side(x)?)),
        _ => return None,
    };
    Some(Expr { kind, span: e.span })
}

/// What to write for the whole number `x` beside a float written in the
/// source, as `cents * 0.29`: nothing there says it isn't money, which a
/// float holds only nearly, so the exact type comes first.
pub(crate) fn whole_or_exact(x: &Expr, float: &str, put: impl Fn(&Expr) -> String) -> String {
    let (Some(exact), Some(near)) = (worked_in(x, "Decimal"), worked_in(x, float)) else {
        return whole_as(x, float, false, put);
    };
    let why = match division(x) {
        Some(_) => {
            "whole numbers divide to a whole number, so its fraction is gone already. Divide as `Decimal`s or floats"
        }
        None => "a value keeps its number type. Convert it",
    };
    format!(
        "{why}: `{}` for money and other exact amounts, or `{}` where the nearest float will do",
        put(&exact),
        put(&near)
    )
}

/// What to write for the whole number `x` where an `other` is needed:
/// `put` puts the new expression in the one around it. `known` says that
/// `x` comes from no division of whole numbers.
pub(crate) fn whole_as(
    x: &Expr,
    other: &str,
    known: bool,
    put: impl Fn(&Expr) -> String,
) -> String {
    if let Some(d) = division(x) {
        let gone = "whole numbers divide to a whole number, so";
        return match worked_in(x, other) {
            Some(new) => format!(
                "{gone} its fraction is gone already. Divide as `{other}`s: `{}`",
                put(&new)
            ),
            None => format!(
                "{gone} the fraction of `{}` is gone already. Divide as `{other}`s there: `{}`",
                text(d),
                text(&worked_in(d, other).unwrap_or_else(|| cast(d, other)))
            ),
        };
    }
    if written_number(x).is_some() {
        let pointed = Expr {
            kind: ExprKind::Float(format!("{}.0", text(x))),
            span: x.span,
        };
        return format!(
            "a whole number is taken as a float only where a `Float` or a `Float32` itself is expected, or beside one: write it with a point, `{}`",
            put(&pointed)
        );
    }
    let why = match (&x.kind, other) {
        (ExprKind::Binary(..), _) => {
            "only a number written alone takes another type, not what arithmetic gives. Convert it"
        }
        (_, "Float" | "Float32") => {
            "a value keeps its number type, or an exact total could turn into an inexact float unseen. Convert it where that is meant"
        }
        _ => "a value keeps its number type. Convert the whole number",
    };
    // Where it was made isn't seen here: a parameter, a field, a call.
    let made = match known {
        true => "",
        false => " (a fraction that dividing whole numbers lost before doesn't come back)",
    };
    format!("{why}{made}: `{}`", put(&cast(x, other)))
}

/// What to write for `name`, whose value comes `from` a division of whole
/// numbers: the fraction was lost there, and what `name` was worked out
/// from it is wrong already.
pub(crate) fn divided_before(name: &str, from: &Divided, other: &str) -> String {
    let Divided {
        name: origin,
        value,
        at,
    } = from;
    let it = match name == origin {
        true => format!("`{name}` is what"),
        false => format!("`{name}` comes from `{origin}`, which is what"),
    };
    let divided = division(value).unwrap_or(value);
    let whole = worked_in(value, other).and_then(|e| short(&e));
    let (gave, instead) = match (at, whole) {
        (DividedAt::Assigned, _) => (
            divided,
            format!("Make `{origin}` a `{other}` where it is first made"),
        ),
        (DividedAt::Line(word), Some(new)) => (
            value,
            format!("Divide as `{other}`s: `{word} {origin} = {new}`"),
        ),
        // `if vip { off / 100 } else { 0 }`: only the division is shown.
        _ => {
            let new = worked_in(divided, other).map_or("…".to_string(), |e| text(&e));
            (divided, format!("Divide as `{other}`s there: `{new}`"))
        }
    };
    format!(
        "{it} `{}` gave, and whole numbers divide to a whole number, so its fraction was lost there. {instead}",
        text(gave)
    )
}

/// What to write for a call of `f`, whose result is the division `value`
/// of whole numbers: the fraction is lost inside it.
pub(crate) fn divided_inside(f: &str, value: &Expr, other: &str) -> String {
    let new = worked_in(value, other).map_or("…".to_string(), |e| text(&e));
    format!(
        "`{f}` gives what `{}` gives, and whole numbers divide to a whole number, so its fraction is lost inside `{f}`. Make it give a `{}`: `{new}`",
        text(value),
        other
    )
}

/// What to write for `e`, a float or a `Decimal`, where a whole number
/// goes. Cutting the fraction off is named, never advised: 1.15 * 100 is
/// held as a little less than 115, and `Int(…)` makes it 114.
pub(crate) fn rounded(e: &Expr, from: Prim, to: Prim) -> String {
    if let Some(number) = written_number(e)
        && let Some(whole) = no_fraction(&number)
    {
        return format!("write it without a point, `{whole}`");
    }
    let to = to.name();
    let value = piece(e);
    // `price * 100` makes cents of it; a `price` alone loses its own.
    let keep = match value.kind {
        ExprKind::Binary(..) => "Round it".to_string(),
        _ => format!(
            "Take {} there instead to keep it, or, where a whole number is meant, round it",
            crate::op_impls::a_shown(from.name())
        ),
    };
    if matches!(from, Prim::Float | Prim::Float32) {
        return format!(
            "`{to}(…)` cuts the fraction off, and a float is often held as a little less than the number meant: 1.15 * 100 is 114.99999999999999. {keep}, with `use std.math`: `{to}(math.round({}))`",
            text(&value)
        );
    }
    let base = match value.kind {
        ExprKind::Binary(..) | ExprKind::Unary(..) => format!("({})", text(&value)),
        _ => text(&value),
    };
    format!("`{to}(…)` cuts the fraction off. {keep}: `{to}({base}.round(0))`")
}

/// What to write for `float`, beside a `Decimal` or given as one.
pub(crate) fn keep_decimal(float: &Expr) -> String {
    match short(float).filter(|_| !matches!(float.kind, ExprKind::Binary(..))) {
        Some(name) => format!(
            "{INEXACT}. Make `{name}` a `Decimal` where it is first made; `Decimal({name})` is only for a float that comes from outside"
        ),
        None => format!("{INEXACT}. Work it out in `Decimal`s from the start"),
    }
}

/// The text of a number written alone, with its minus: `12`, `-0.5`.
pub(crate) fn written_number(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Int(n) => Some(n.to_string()),
        ExprKind::BigInt(text) | ExprKind::Float(text) => Some(text.clone()),
        ExprKind::Unary(UnaryOp::Neg, x) if !matches!(x.kind, ExprKind::Unary(..)) => {
            written_number(x).map(|n| format!("-{n}"))
        }
        _ => None,
    }
}

/// `12` for `12.0`: a number written with a point that has no fraction.
pub(crate) fn no_fraction(number: &str) -> Option<&str> {
    let (whole, fraction) = number.split_once('.')?;
    fraction.chars().all(|c| c == '0').then_some(whole)
}
