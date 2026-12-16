// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An `else if` that can't be true (spec 4.7): its condition compares a
//! variable with a literal, and an earlier condition of the same chain is
//! true whenever it is (`x > 20` after `x > 10`), so that branch ran; or
//! it is an earlier condition again.

use super::{NeverRuns, literal};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::cmp::Ordering;

/// `name op value`: a variable compared with a literal.
struct Fact {
    var: DefId,
    name: String,
    op: BinaryOp,
    value: Value,
    /// The variable holds a whole number.
    whole: bool,
}

enum Value {
    Int(i128),
    /// A number with a point, or a whole one past an `i128`: as written,
    /// and as near as a `Float` comes.
    Number(String, f64),
    /// The variable itself, a `Bool`, or after `not`.
    Is(bool),
    /// Text or a character, as written: only `==` and `!=` say anything
    /// about them.
    Other(String),
}

impl NeverRuns<'_> {
    /// The `if` at `e` and its `else if`s.
    pub(super) fn chain(&mut self, e: &Expr) {
        let mut facts: Vec<Fact> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        let mut at = e;
        while let ExprKind::If {
            cond, otherwise, ..
        } = &at.kind
        {
            let fact = self.fact(cond);
            let same = self.same_value(cond);
            let why = match &fact {
                Some(f) => (facts.iter().find(|g| implies(f, g))).map(|g| {
                    let (f, g) = (show(f), show(g));
                    match f == g {
                        true => format!(
                            "the same condition, `{f}`, is taken above. Remove this branch, or fix one of them"
                        ),
                        false => format!(
                            "`{f}` means `{g}`, and that branch is taken above. Check the order of the conditions"
                        ),
                    }
                }),
                None => (same.as_ref().filter(|s| seen.contains(s))).map(|_| {
                    "the same condition is taken above. Remove this branch, or fix one of them"
                        .to_string()
                }),
            };
            if let Some(why) = why
                && self.seen.insert(cond.span.start)
            {
                let message = format!("this condition is never true here: {why} (spec 4.7)");
                self.found.push((cond.span, Code::NeverRuns, message));
            }
            facts.extend(fact);
            seen.extend(same);
            match otherwise {
                Some(next) => at = next,
                None => break,
            }
        }
    }

    fn fact(&self, cond: &Expr) -> Option<Fact> {
        let (x, value, op) = match &cond.kind {
            // `open` and `not open`, a `Bool`.
            ExprKind::Name(x) => (x, Value::Is(true), BinaryOp::Eq),
            ExprKind::Unary(UnaryOp::Not, inner) => match &inner.kind {
                ExprKind::Name(x) => (x, Value::Is(false), BinaryOp::Eq),
                _ => return None,
            },
            ExprKind::Binary(op, a, b) => match (&a.kind, &b.kind) {
                (ExprKind::Name(x), _) => (x, value(b)?, *op),
                (_, ExprKind::Name(x)) => (x, value(a)?, flip(*op)),
                _ => return None,
            },
            _ => return None,
        };
        let var = *self.res.uses.get(&x.span.start)?;
        let ordered = matches!(
            op,
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
        );
        let number = matches!(value, Value::Int(_) | Value::Number(..));
        if !(ordered && number || matches!(op, BinaryOp::Eq | BinaryOp::NotEq)) {
            return None;
        }
        Some(Fact {
            var,
            name: x.name.clone(),
            op,
            value,
            whole: self.wholes.contains(&var),
        })
    }

    /// `e` as text that is the same for a condition with the same value:
    /// one that only reads variables and works out what it reads. `None`
    /// when it calls a function, which may give another value each time.
    fn same_value(&self, e: &Expr) -> Option<String> {
        let all = |xs: &[Expr]| -> Option<String> {
            let xs: Option<Vec<String>> = xs.iter().map(|x| self.same_value(x)).collect();
            Some(xs?.join(", "))
        };
        Some(match &e.kind {
            ExprKind::Name(x) => {
                let def = self.res.uses.get(&x.span.start)?;
                let kind = self.res.defs[*def].kind;
                matches!(kind, DefKind::Local { .. } | DefKind::Param).then(|| format!("#{def}"))?
            }
            ExprKind::SelfValue => "self".to_string(),
            ExprKind::None => "none".to_string(),
            ExprKind::Unary(op, x) if literal(e).is_none() && *op != UnaryOp::Deref => {
                format!("{op:?}({})", self.same_value(x)?)
            }
            ExprKind::Binary(op, a, b) => {
                let (a, b) = (self.same_value(a)?, self.same_value(b)?);
                format!("({a} {op:?} {b})")
            }
            ExprKind::Field {
                base,
                name,
                optional,
            } => format!("{}.{optional}.{}", self.same_value(base)?, name.name),
            ExprKind::TupleField { base, index } => format!("{}.{index}", self.same_value(base)?),
            ExprKind::Tuple(items) => format!("({})", all(items)?),
            ExprKind::List(items) => format!("[{}]", all(items)?),
            // `Bytes([1, 2])`, a value made from what it is given.
            ExprKind::Call { callee, args, .. } => match &callee.kind {
                ExprKind::Name(f) if crate::ty::Prim::from_name(&f.name).is_some() => {
                    let args: Option<Vec<String>> =
                        args.iter().map(|a| self.same_value(&a.value)).collect();
                    format!("{}({})", f.name, args?.join(", "))
                }
                _ => return None,
            },
            _ => literal(e)?,
        })
    }
}

/// The value of literal `e`.
fn value(e: &Expr) -> Option<Value> {
    let number = |digits: &str, sign: &str| {
        let digits = format!("{sign}{digits}");
        match digits.parse() {
            Ok(n) => Some(Value::Int(n)),
            Err(_) => digits.parse().ok().map(|f| Value::Number(digits, f)),
        }
    };
    match &e.kind {
        ExprKind::Int(v) => Some(Value::Int(i128::from(*v))),
        ExprKind::Float(digits) | ExprKind::BigInt(digits) => number(digits, ""),
        ExprKind::Unary(UnaryOp::Neg, x) => match &x.kind {
            ExprKind::Int(v) => Some(Value::Int(-i128::from(*v))),
            ExprKind::Float(digits) | ExprKind::BigInt(digits) => number(digits, "-"),
            _ => None,
        },
        ExprKind::Bool(b) => Some(Value::Is(*b)),
        _ => Some(Value::Other(literal(e)?)),
    }
}

/// `a op x` as `x op' a`.
fn flip(op: BinaryOp) -> BinaryOp {
    match op {
        BinaryOp::Lt => BinaryOp::Gt,
        BinaryOp::Le => BinaryOp::Ge,
        BinaryOp::Gt => BinaryOp::Lt,
        BinaryOp::Ge => BinaryOp::Le,
        other => other,
    }
}

/// How `a` and `b` compare, when that is sure: two numbers as near as a
/// `Float` comes to each other are equal only when written alike.
fn order(a: &Value, b: &Value) -> Option<Ordering> {
    let near = |v: &Value| match v {
        Value::Int(n) => Some(*n as f64),
        Value::Number(_, f) => Some(*f),
        _ => None,
    };
    match (a, b) {
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        (Value::Number(a, _), Value::Number(b, _)) if a == b => Some(Ordering::Equal),
        _ => (near(a)?.partial_cmp(&near(b)?)).filter(|o| o.is_ne()),
    }
}

/// Whether `g` holds whenever `f` does, for the same variable.
fn implies(f: &Fact, g: &Fact) -> bool {
    if f.var != g.var {
        return false;
    }
    use BinaryOp::*;
    let equal = match (&f.value, &g.value) {
        (Value::Is(a), Value::Is(b)) => a == b,
        (Value::Other(a), Value::Other(b)) => a == b,
        (a, b) => {
            let Some(o) = order(a, b) else {
                return false;
            };
            // The next whole number: `n > 10` is `n >= 11`.
            let next = |by: i128| match (f.whole, a, b) {
                (true, Value::Int(a), Value::Int(b)) => a.checked_add(by) == Some(*b),
                _ => false,
            };
            return match (f.op, g.op) {
                // `x == a`: `g` holds for `a` itself.
                (Eq, op) => holds(op, o),
                (Gt, Gt | NotEq) | (Ge, Ge) => o.is_ge(),
                (Lt, Lt | NotEq) | (Le, Le) => o.is_le(),
                (Gt, Ge) => o.is_ge() || next(1),
                (Lt, Le) => o.is_le() || next(-1),
                (Ge, Gt | NotEq) => o.is_gt(),
                (Le, Lt | NotEq) => o.is_lt(),
                (NotEq, NotEq) => o.is_eq(),
                _ => false,
            };
        }
    };
    match (f.op, g.op) {
        (Eq, Eq) | (NotEq, NotEq) => equal,
        (Eq, NotEq) => !equal,
        _ => false,
    }
}

/// Whether `a op b` is true, `a` and `b` comparing as `o`.
fn holds(op: BinaryOp, o: Ordering) -> bool {
    match op {
        BinaryOp::Eq => o.is_eq(),
        BinaryOp::NotEq => o.is_ne(),
        BinaryOp::Lt => o.is_lt(),
        BinaryOp::Le => o.is_le(),
        BinaryOp::Gt => o.is_gt(),
        BinaryOp::Ge => o.is_ge(),
        _ => false,
    }
}

fn show(f: &Fact) -> String {
    let op = match f.op {
        BinaryOp::Eq => "==",
        BinaryOp::NotEq => "!=",
        BinaryOp::Lt => "<",
        BinaryOp::Le => "<=",
        BinaryOp::Gt => ">",
        BinaryOp::Ge => ">=",
        _ => "?",
    };
    let value = match &f.value {
        Value::Int(v) => v.to_string(),
        Value::Number(s, _) | Value::Other(s) => s.clone(),
        Value::Is(b) => match (f.op, b) {
            (BinaryOp::Eq, true) => return f.name.clone(),
            (BinaryOp::Eq, false) => return format!("not {}", f.name),
            _ => b.to_string(),
        },
    };
    format!("{} {op} {value}", f.name)
}
