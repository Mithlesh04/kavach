// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Operators. Integer overflow and division by zero are panics (spec 5.6).

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{BinaryOp, Expr, ExprKind, Span, UnaryOp};
use kavach_checker::Prim;
use kavach_runtime_core::BigInt;
use std::cmp::Ordering;
use std::rc::Rc;

/// The end of `a..infinity` (spec 1.8): one past the largest `Int` and
/// one more, so a `for` sees the count that overflows.
pub(crate) const ENDLESS: i128 = i64::MAX as i128 + 2;

/// The values an integer type can hold.
pub(crate) fn int_range(p: Prim) -> (i128, i128) {
    p.int_range()
        .unwrap_or((i64::MIN as i128, i64::MAX as i128))
}

/// How many bits `p` has.
fn width(p: Prim) -> u32 {
    let (lo, hi) = int_range(p);
    (hi + 1).trailing_zeros() + u32::from(lo < 0)
}

/// `n` if it fits in `p`.
pub(crate) fn fits(n: i128, p: Prim) -> Option<i128> {
    let (lo, hi) = int_range(p);
    (lo..=hi).contains(&n).then_some(n)
}

impl<'a> Interp<'a> {
    /// The type `UInt<bits: 12>(x)` or `Int<range: 1..=9>(x)` at `span`
    /// converts to (spec 2.1), from the checker; `None` for other calls.
    pub(crate) fn int_type_target(&self, name: &str, span: Span) -> Option<Prim> {
        if !matches!(name, "Int" | "UInt") {
            return None;
        }
        match self.type_at(&(span.start, span.end))? {
            kavach_checker::Ty::Prim(p) => Some(*p),
            kavach_checker::Ty::Result(ok, _) => match **ok {
                kavach_checker::Ty::Prim(p) => Some(p),
                _ => None,
            },
            _ => None,
        }
    }

    pub(crate) fn unary(&mut self, op: UnaryOp, v: Value<'a>, span: Span) -> Eval<'a> {
        Ok(match (op, v) {
            (UnaryOp::Not, Value::Bool(b)) => Value::Bool(!b),
            (UnaryOp::Neg, Value::Int(n, p)) => match fits(-n, p) {
                Some(n) => Value::Int(n, p),
                None => {
                    return Err(self.panic(
                        format!("integer overflow: -({n}) doesn't fit in {}", p.name()),
                        span,
                    ));
                }
            },
            (UnaryOp::Neg, Value::Float(f)) => Value::Float(-f),
            (UnaryOp::Neg, Value::Float32(f)) => Value::Float32(-f),
            (UnaryOp::Neg, v @ (Value::Decimal(_) | Value::BigDecimal(_))) => {
                let d = crate::bigint::any_decimal(&v).expect("a decimal");
                crate::bigint::decimal_value(d.neg())
            }
            (UnaryOp::Neg, Value::BigInt(n)) => Value::BigInt(std::rc::Rc::new(-&*n)),
            (UnaryOp::Neg, Value::Wide(n, p)) => return self.wide_op("neg", &n, &n, p, span),
            (UnaryOp::BitNot, Value::Wide(n, p)) => return self.wide_op("~", &n, &n, p, span),
            (UnaryOp::Deref, _) => {
                return Err(self.panic(crate::statics::raw_memory("`*p`"), span));
            }
            (UnaryOp::BitNot, Value::Int(n, p)) => {
                Value::Int(fits(!n, p).unwrap_or(!n & int_range(p).1), p)
            }
            (_, other) => {
                return Err(self.panic(
                    format!("can't apply this operator to {}", other.display()),
                    span,
                ));
            }
        })
    }

    pub(crate) fn binary(
        &mut self,
        op: BinaryOp,
        l: &'a Expr,
        r: &'a Expr,
        span: Span,
    ) -> Eval<'a> {
        use BinaryOp::*;
        // On every nested call's way, as in `1 + f(n - 1)`: written
        // without `?`, the rarer forms apart, to keep it small (spec 3.8).
        if matches!(op, And | Or | Default) {
            return self.short_circuit(op, l, r);
        }
        let a = match self.eval(l) {
            Ok(a) => a,
            stopped => return stopped,
        };
        let b = match self.eval(r) {
            Ok(b) => b,
            stopped => return stopped,
        };
        match op {
            Eq | NotEq | Lt | Le | Gt | Ge => {
                let made = self.compared(op, &a, &b, span).map(Value::Bool);
                // The first made ends first (spec 6.1).
                drop(a);
                made
            }
            Range | RangeInclusive => self.range(op, a, b, span),
            // In a `Decimal<digits: …, places: …>` (spec 2.1).
            _ => match self.places_of(&a, span) {
                Some(p) => self.places_arith(op, a, b, p, span),
                None => self.arith(op, a, b, span),
            },
        }
    }

    /// `and`, `or` and `??`: they only evaluate the right side when needed.
    #[inline(never)]
    fn short_circuit(&mut self, op: BinaryOp, l: &'a Expr, r: &'a Expr) -> Eval<'a> {
        Ok(match op {
            BinaryOp::And => Value::Bool(
                self.eval(l)? == Value::Bool(true) && self.eval(r)? == Value::Bool(true),
            ),
            BinaryOp::Or => Value::Bool(
                self.eval(l)? == Value::Bool(true) || self.eval(r)? == Value::Bool(true),
            ),
            _ => match self.eval(l)? {
                Value::None => return self.eval(r),
                v => v,
            },
        })
    }

    /// `a..b` and `a..=b`.
    #[inline(never)]
    pub(crate) fn range(&self, op: BinaryOp, a: Value<'a>, b: Value<'a>, span: Span) -> Eval<'a> {
        match (a, b) {
            (Value::Int(x, p), Value::Int(y, _)) => {
                let end = if op == BinaryOp::RangeInclusive {
                    y + 1
                } else {
                    y
                };
                Ok(Value::Range(Rc::new((x, end, p))))
            }
            // `a..infinity` (spec 1.8), which only a `for` counts.
            (Value::Int(x, p), Value::Float(f)) if f == f64::INFINITY => {
                Ok(Value::Range(Rc::new((x, ENDLESS, p))))
            }
            // Wider than 64 bits (spec 2.1): the list of its numbers, as
            // native code makes it; a `for` counts them one at a time.
            // Past 1 GB it is a panic before the list is made (spec 5.6).
            (Value::Wide(x, p), Value::Wide(y, _)) => {
                let inclusive = op == BinaryOp::RangeInclusive;
                self.wide_list(&x, &y, p, inclusive).map_err(|count| {
                    let message =
                        format!("out of memory: a list of the {count} numbers of a range");
                    self.panic(message, span)
                })
            }
            _ => Err(self.panic("ranges need integers", span)),
        }
    }

    /// The numbers `x..y` (`..=` when `inclusive`) of a type wider than 64
    /// bits as a list, or their count when they take more than 1 GB, each
    /// at its width in whole 8-byte words (spec 5.6).
    pub(crate) fn wide_list(
        &self,
        x: &BigInt,
        y: &BigInt,
        p: Prim,
        inclusive: bool,
    ) -> Result<Value<'a>, BigInt> {
        let bytes = match p {
            Prim::Bits(n, _) => usize::from(n).div_ceil(64) * 8,
            _ => 16,
        };
        let count = y - x + u8::from(inclusive);
        if count > BigInt::from(kavach_runtime_core::MAX_REPEAT / bytes) {
            return Err(count);
        }
        let items: Vec<Value<'a>> = crate::wide::counted(x, y, inclusive, p).collect();
        Ok(Value::List(std::rc::Rc::new(items.into())))
    }

    /// Whether `a op b` holds, for a comparison `op`.
    pub(crate) fn compared(
        &self,
        op: BinaryOp,
        a: &Value<'a>,
        b: &Value<'a>,
        span: Span,
    ) -> Result<bool, crate::Flow<'a>> {
        use BinaryOp::*;
        Ok(match op {
            Eq => a == b,
            NotEq => a != b,
            // `NaN` is in no order: `<` and the others are false (1.8).
            _ if is_nan(a) || is_nan(b) => false,
            _ => {
                let ord = compare(a, b)
                    .ok_or_else(|| self.panic("these values can't be compared", span))?;
                match op {
                    Lt => ord == Ordering::Less,
                    Le => ord != Ordering::Greater,
                    Gt => ord == Ordering::Greater,
                    _ => ord != Ordering::Less,
                }
            }
        })
    }

    /// `a < b <= c` (spec 1.8): each operand once, left to right, stopping
    /// at the first pair that doesn't hold.
    pub(crate) fn chain(
        &mut self,
        first: &'a Expr,
        links: &'a [(BinaryOp, Expr)],
        span: Span,
    ) -> Eval<'a> {
        let mut left = self.eval(first)?;
        let mut start = first.span.start;
        for (op, x) in links {
            let right = self.eval(x)?;
            let holds = match self.c.chain_ops.get(&(start, x.span.end)) {
                Some(method) => self.own_compared(*op, method, &left, &right, span)?,
                None => self.compared(*op, &left, &right, span)?,
            };
            if !holds {
                return Ok(Value::Bool(false));
            }
            (left, start) = (right, x.span.start);
        }
        Ok(Value::Bool(true))
    }

    pub(crate) fn arith(
        &mut self,
        op: BinaryOp,
        a: Value<'a>,
        b: Value<'a>,
        span: Span,
    ) -> Eval<'a> {
        use BinaryOp::*;
        let zero = || "division by zero".to_string();
        match (a, b) {
            (Value::Int(x, p), Value::Int(y, _)) => {
                let result = match op {
                    Add => x.checked_add(y),
                    Sub => x.checked_sub(y),
                    Mul => x.checked_mul(y),
                    Div | Rem if y == 0 => return Err(self.panic(zero(), span)),
                    Div => x.checked_div(y),
                    Rem => x.checked_rem(y),
                    Pow if y < 0 => {
                        return Err(self.panic(
                            format!("{x} ** {y}: a whole number to a negative power isn't whole; use floats"),
                            span,
                        ));
                    }
                    Pow => kavach_runtime_core::int_pow(x, y),
                    BitAnd => Some(x & y),
                    BitOr => Some(x | y),
                    BitXor => Some(x ^ y),
                    // By 0 up to the width less one (spec 1); `x` has at
                    // most 64 bits, so `x << s` can't lose any in an i128.
                    Shl | Shr => match u32::try_from(y) {
                        Ok(s) if s < width(p) && op == Shl => Some(x << s),
                        Ok(s) if s < width(p) => Some(x >> s),
                        _ => None,
                    },
                    _ => None,
                };
                match result.and_then(|n| fits(n, p)) {
                    Some(n) => Ok(Value::Int(n, p)),
                    None => Err(self.panic(
                        format!(
                            "integer overflow: {x} {} {y} doesn't fit in {}",
                            op.as_str(),
                            p.name()
                        ),
                        span,
                    )),
                }
            }
            (Value::Float32(x), Value::Float32(y)) => {
                let got = match op {
                    Add => x + y,
                    Sub => x - y,
                    Mul => x * y,
                    Div => x / y,
                    // As a `Float`, then rounded once: native code does the same.
                    Pow => kavach_runtime_core::math::pow(f64::from(x), f64::from(y)) as f32,
                    _ => x % y,
                };
                if got.is_nan() {
                    // `**` is worked out as a `Float`, so shown as one.
                    let narrow = op != Pow;
                    let (x, y) = (f64::from(x), f64::from(y));
                    let message =
                        kavach_runtime_core::math::nan_watch_op(x, op.as_str(), y, narrow);
                    self.watch_nan(message, span)?;
                }
                Ok(Value::Float32(got))
            }
            (Value::Float(x), Value::Float(y)) => {
                let got = match op {
                    Add => x + y,
                    Sub => x - y,
                    Mul => x * y,
                    Div => x / y,
                    Pow => kavach_runtime_core::math::pow(x, y),
                    _ => x % y,
                };
                if got.is_nan() {
                    let message = kavach_runtime_core::math::nan_watch_op(x, op.as_str(), y, false);
                    self.watch_nan(message, span)?;
                }
                Ok(Value::Float(got))
            }
            (Value::BigInt(x), Value::BigInt(y)) => self.big_arith(op, &x, &y, span),
            (Value::Wide(x, p), Value::Wide(y, _)) => self.wide_op(op.as_str(), &x, &y, p, span),
            // A shift's amount is an `Int` (spec 1.8).
            (Value::Wide(x, p), Value::Int(y, _)) => {
                self.wide_op(op.as_str(), &x, &BigInt::from(y), p, span)
            }
            (a, b) if crate::bigint::any_decimal(&a).is_some() => {
                match (
                    crate::bigint::any_decimal(&a),
                    crate::bigint::any_decimal(&b),
                ) {
                    (Some(x), Some(y)) => self.decimal_arith(op, x, y, span),
                    _ => Err(self.panic("can't apply this operator to these values", span)),
                }
            }
            // Text nothing else holds grows in place (`s += part`, spec 6.1).
            (Value::Str(mut x), Value::Str(y)) if op == Add => {
                match std::rc::Rc::get_mut(&mut x) {
                    Some(text) => text.push_str(&y),
                    None => x = std::rc::Rc::new(format!("{x}{y}")),
                }
                Ok(Value::Str(x))
            }
            // `xs + ys` (spec 2.2): a new list; `xs += ys` grows `xs` in
            // place when nothing else holds it.
            (Value::List(mut x), Value::List(y)) if op == Add => {
                if x.limit.is_some() {
                    // A new list has no limit (spec 2.2).
                    let all: Vec<Value<'a>> = x.iter().chain(y.iter()).cloned().collect();
                    return Ok(Value::List(std::rc::Rc::new(all.into())));
                }
                std::rc::Rc::make_mut(&mut x).extend(y.iter().cloned());
                Ok(Value::List(x))
            }
            // Bytes nothing else holds grow in place (`data += piece`).
            (Value::Bytes(mut x), Value::Bytes(y)) if op == Add => {
                match std::rc::Rc::get_mut(&mut x) {
                    Some(data) => data.extend_from_slice(&y),
                    None => x = std::rc::Rc::new([&x[..], &y[..]].concat()),
                }
                Ok(Value::Bytes(x))
            }
            (x, y) => Err(self.panic(
                format!(
                    "can't use `{}` on {} and {}",
                    op.as_str(),
                    x.display(),
                    y.display()
                ),
                span,
            )),
        }
    }
}

impl<'a> Interp<'a> {
    /// The NaN watch's panic, for an operation at `span` that gave `NaN`:
    /// when the watch is on and `span` is the program's own code.
    pub(crate) fn watch_nan(
        &self,
        message: String,
        span: Span,
    ) -> Result<(), crate::value::Flow<'a>> {
        if self.watch_nan && !self.c.in_std(span.start) {
            return Err(self.panic(message, span));
        }
        Ok(())
    }
}

/// The order items of a list sort in: as `compare`, with `NaN` after
/// every number, so a list holding one still sorts (spec 14.2).
pub(crate) fn list_order(a: &Value<'_>, b: &Value<'_>) -> Ordering {
    match (a.unsealed(), b.unsealed()) {
        (Value::Float32(x), Value::Float32(y)) if x.is_nan() || y.is_nan() => {
            x.is_nan().cmp(&y.is_nan())
        }
        (Value::Float(x), Value::Float(y)) if x.is_nan() || y.is_nan() => {
            x.is_nan().cmp(&y.is_nan())
        }
        _ => compare(a, b).unwrap_or(Ordering::Equal),
    }
}

pub(crate) fn compare(a: &Value<'_>, b: &Value<'_>) -> Option<Ordering> {
    // A sealed value orders as its value (decision 0169).
    match (a.unsealed(), b.unsealed()) {
        (Value::Int(x, _), Value::Int(y, _)) => Some(x.cmp(y)),
        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y),
        (Value::Float32(x), Value::Float32(y)) => x.partial_cmp(y),
        (Value::Decimal(x), Value::Decimal(y)) => x.partial_cmp(y),
        (Value::Decimal(_) | Value::BigDecimal(_), Value::Decimal(_) | Value::BigDecimal(_)) => {
            Some(crate::bigint::any_decimal(a)?.compare(&crate::bigint::any_decimal(b)?))
        }
        (Value::BigInt(x), Value::BigInt(y)) | (Value::Wide(x, _), Value::Wide(y, _)) => {
            Some(x.cmp(y))
        }
        (Value::Str(x), Value::Str(y)) => Some(x.cmp(y)),
        (Value::Char(x), Value::Char(y)) => Some(x.cmp(y)),
        // `false` before `true`; tuples item by item (spec 1.8).
        (Value::Bool(x), Value::Bool(y)) => Some(x.cmp(y)),
        (Value::Tuple(xs), Value::Tuple(ys)) => {
            for (x, y) in xs.iter().zip(ys) {
                match list_order(x, y) {
                    Ordering::Equal => {}
                    other => return Some(other),
                }
            }
            Some(xs.len().cmp(&ys.len()))
        }
        // Lists and rings item by item, the shorter first when one runs
        // out; `Bytes` byte by byte (spec 1.8).
        (Value::List(xs), Value::List(ys)) => {
            for (x, y) in xs.iter().zip(ys.iter()) {
                match list_order(x, y) {
                    Ordering::Equal => {}
                    other => return Some(other),
                }
            }
            Some(xs.len().cmp(&ys.len()))
        }
        (Value::Bytes(x), Value::Bytes(y)) => Some(x.cmp(y)),
        _ => None,
    }
}

/// Whether `v` is a float that is `NaN`.
pub(crate) fn is_nan(v: &Value<'_>) -> bool {
    match v.unsealed() {
        Value::Float(f) => f.is_nan(),
        Value::Float32(f) => f.is_nan(),
        _ => false,
    }
}

impl<'a> Interp<'a> {
    /// `assert` (spec 11.8): a failing comparison shows both sides, as
    /// `assertion failed: total == 10 (left: 9, right: 10)`, each worked
    /// out once; other conditions show only their text.
    pub(crate) fn assert_stmt(&mut self, e: &'a Expr) -> Eval<'a> {
        use BinaryOp::*;
        let text = self.text(e.span);
        if let ExprKind::Binary(op @ (Eq | NotEq | Lt | Le | Gt | Ge), l, r) = &e.kind {
            let (a, b) = (self.eval(l)?, self.eval(r)?);
            if self.compared(*op, &a, &b, e.span)? {
                return Ok(Value::Unit);
            }
            // A side made from a secret isn't shown (spec 8.7).
            let mut shown = |side: &Expr, v: Value<'a>| {
                let at = (side.span.start, side.span.end);
                match self.c.made.secret_sides.contains(&at) {
                    true => "<secret>".to_string(),
                    false => self.shown_in_line(&v, true),
                }
            };
            let (a, b) = (shown(l, a), shown(r, b));
            return Err(self.panic(
                format!("assertion failed: {text} (left: {a}, right: {b})"),
                e.span,
            ));
        }
        match self.eval(e)? {
            Value::Bool(true) => Ok(Value::Unit),
            _ => Err(self.panic(format!("assertion failed: {text}"), e.span)),
        }
    }
}
