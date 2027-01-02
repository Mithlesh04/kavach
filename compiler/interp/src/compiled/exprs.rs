// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Expressions compiled: names, literals, operators, `if`, blocks,
//! `return` and field reads. Each does what `eval_kind` does for its form.

use super::operands::in_place;
use super::{Code, leaf, plain, walked, walked_after};
use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::*;
use kavach_checker::Prim;
use kavach_resolver::{DefId, DefKind};
use kavach_runtime_core::Decimal;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// The code for `e`.
    pub(crate) fn expr_code(&self, e: &'a Expr) -> Code<'a> {
        // Something noted at it: the tree walk's other paths (`eval`).
        if self.tables.noted(e.span) {
            return walked(e);
        }
        match &e.kind {
            ExprKind::Name(id) => self.name_code(e, id),
            ExprKind::Binary(op, l, r) => self.binary_code(e, *op, l, r),
            ExprKind::Compare(first, links) => self.chain_code(e, first, links),
            ExprKind::Call { callee, args, .. } => self.call_code(e, callee, args),
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => self.if_code(e, cond, then, otherwise.as_deref()),
            ExprKind::Block(b) | ExprKind::Unsafe(b) => {
                let b = self.block_code(b);
                plain(e, move |i| b(i))
            }
            ExprKind::Return(Some(x)) => {
                let x = self.expr_code(x);
                plain(e, move |i| match x(i) {
                    Ok(v) => Err(Flow::Return(v)),
                    stopped => stopped,
                })
            }
            ExprKind::Return(None) => plain(e, |_| Err(Flow::Return(Value::Unit))),
            ExprKind::Field {
                base,
                name,
                optional,
            } => self.field_code(e, base, name, *optional),
            ExprKind::Index { base, index } => self.index_code(e, base, index),
            ExprKind::TupleField { base, index } => self.tuple_field_code(e, base, *index),
            ExprKind::Tuple(items) if !items.is_empty() => self.items_code(e, items, false),
            ExprKind::List(items) => self.items_code(e, items, true),
            ExprKind::Unary(op, x) => self.unary_code(e, *op, x),
            ExprKind::Match { scrutinee, arms } => self.match_code(e, scrutinee, arms, None),
            ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            } => self.if_let_code(e, (name, value), then, otherwise.as_deref()),
            ExprKind::Str(parts) if parts.iter().any(|p| matches!(p, StrPart::Expr(_))) => {
                self.text_code(e, parts)
            }
            ExprKind::Map(entries) => self.map_code(e, entries),
            _ => match self.literal(e) {
                Some(v) => leaf(e, move |_| Ok(v.clone())),
                None => self.part_code(e).unwrap_or_else(|| walked(e)),
            },
        }
    }

    /// A variable's or a parameter's value; any other name as `name` reads it.
    fn name_code(&self, e: &'a Expr, id: &'a Ident) -> Code<'a> {
        let span = e.span;
        let Some(def) = self.local_def(id) else {
            return plain(e, move |i| i.name(id, span));
        };
        if self.tables.last_reads.borrow().contains(&id.span.start) {
            return leaf(e, move |i| match i.frame().vars.remove(&def) {
                Some(v) => Ok(i.named_value(v, span)),
                None => i.name(id, span),
            });
        }
        leaf(e, move |i| {
            match i.frames.last().and_then(|f| f.vars.get(&def)) {
                Some(v @ Value::Context(..)) => Ok(i.named_value(v.clone(), span)),
                Some(v) => Ok(v.copied()),
                // A module constant, worked out on its first read (1.13).
                None => {
                    let made = i.name(id, span);
                    match i.walked(span) {
                        Ok(()) => made,
                        Err(stop) => Err(stop),
                    }
                }
            }
        })
    }

    /// The variable or parameter `id` names, if it names one.
    pub(super) fn local_def(&self, id: &Ident) -> Option<DefId> {
        let def = self.use_at(id.span.start)?;
        matches!(
            self.c.resolution.defs[def].kind,
            DefKind::Local { .. } | DefKind::Param
        )
        .then_some(def)
    }

    /// The value of literal `e`, when it is the same each time it runs:
    /// not of a generic number type, whose type is the running call's,
    /// and holding nothing a value of its own must hold (`eval_other`).
    pub(super) fn literal(&self, e: &'a Expr) -> Option<Value<'a>> {
        let generic = self.tables.param_literals.contains_key(&e.span.start);
        Some(match &e.kind {
            ExprKind::Int(n) if !generic => match self.literal_type(e.span) {
                Prim::Float32 => Value::Float32(*n as f32),
                Prim::Float => Value::Float(*n as f64),
                Prim::BigInt => return None,
                p if p.is_wide() => return None,
                Prim::Decimal | Prim::Places(..) => Value::Decimal(Decimal::from_int(*n as i128)),
                p => Value::Int(*n as i128, p),
            },
            ExprKind::Float(text) if !generic => self.float_literal(text, e.span),
            ExprKind::Char(c) => Value::Char(*c),
            ExprKind::Bool(b) => Value::Bool(*b),
            ExprKind::None => Value::None,
            ExprKind::Str(parts) if parts.iter().all(|p| matches!(p, StrPart::Text(_))) => {
                let mut s = String::new();
                for part in parts {
                    if let StrPart::Text(t) = part {
                        s.push_str(t);
                    }
                }
                Value::Str(Rc::from(s))
            }
            _ => return None,
        })
    }

    fn binary_code(&self, e: &'a Expr, op: BinaryOp, l: &'a Expr, r: &'a Expr) -> Code<'a> {
        use BinaryOp::*;
        let ops = self.operands(l, r);
        let (l, r) = (self.expr_code(l), self.expr_code(r));
        let true_ = |v: &Value<'a>| *v == Value::Bool(true);
        match op {
            And => plain(e, move |i| match l(i) {
                Ok(a) if !true_(&a) => Ok(Value::Bool(false)),
                Ok(_) => r(i).map(|b| Value::Bool(true_(&b))),
                stopped => stopped,
            }),
            Or => plain(e, move |i| match l(i) {
                Ok(a) if true_(&a) => Ok(Value::Bool(true)),
                Ok(_) => r(i).map(|b| Value::Bool(true_(&b))),
                stopped => stopped,
            }),
            Default => plain(e, move |i| match l(i) {
                Ok(Value::None) => r(i),
                made => made,
            }),
            // Made for each common operator, so its `quick` is folded in.
            Add => arith_leaf::<ADD>(e, op, ops, (l, r)),
            Sub => arith_leaf::<SUB>(e, op, ops, (l, r)),
            Mul => arith_leaf::<MUL>(e, op, ops, (l, r)),
            Lt => arith_leaf::<LT>(e, op, ops, (l, r)),
            Le => arith_leaf::<LE>(e, op, ops, (l, r)),
            Gt => arith_leaf::<GT>(e, op, ops, (l, r)),
            Ge => arith_leaf::<GE>(e, op, ops, (l, r)),
            _ => arith_leaf::<ANY>(e, op, ops, (l, r)),
        }
    }

    /// `a < b <= c` (spec 1.8), as `chain` works it out, with the method
    /// each link of a program's own type calls found once.
    fn chain_code(&self, e: &'a Expr, first: &'a Expr, links: &'a [(BinaryOp, Expr)]) -> Code<'a> {
        let span = e.span;
        let mut start = first.span.start;
        let mut compiled = Vec::new();
        for (op, x) in links {
            let method = self
                .c
                .chain_ops
                .get(&(start, x.span.end))
                .map(String::as_str);
            compiled.push((*op, self.expr_code(x), method));
            start = x.span.start;
        }
        // `a <= 0.0`, read in place.
        let ops = match (&compiled[..], links) {
            ([(_, _, None)], [(_, x)]) => self.operands(first, x),
            _ => None,
        };
        let op = links.first().map_or(BinaryOp::Eq, |(op, _)| *op);
        let first = self.expr_code(first);
        let walk = plain(e, move |i| {
            let mut left = first(i)?;
            for (op, x, method) in &compiled {
                let right = x(i)?;
                let holds = match method {
                    Some(m) => i.own_compared(*op, m, &left, &right, span)?,
                    None => match quick(*op, &left, &right) {
                        Some(Value::Bool(holds)) => holds,
                        _ => i.compared(*op, &left, &right, span)?,
                    },
                };
                if !holds {
                    return Ok(Value::Bool(false));
                }
                left = right;
            }
            Ok(Value::Bool(true))
        });
        if ops.is_none() {
            return walk;
        }
        leaf(e, move |i| match in_place(i, op, &ops) {
            Some(holds) => Ok(holds),
            None => walk(i),
        })
    }

    /// `if`, as `if_expr` works it out.
    fn if_code(
        &self,
        e: &'a Expr,
        cond: &'a Expr,
        then: &'a Block,
        otherwise: Option<&'a Expr>,
    ) -> Code<'a> {
        let (cond, then) = (self.expr_code(cond), self.block_code(then));
        let otherwise = otherwise.map(|o| self.expr_code(o));
        plain(e, move |i| {
            let floor = i.hold_waiting();
            let made = match cond(i) {
                Ok(Value::Bool(true)) => then(i),
                Ok(_) => match &otherwise {
                    Some(o) => o(i),
                    None => Ok(Value::Unit),
                },
                Err(stop) => Err(stop),
            };
            i.drop_floor = floor;
            made
        })
    }

    /// `base.name`, as `eval_other` reads it: in place when `base` is
    /// `self` or a variable (`local_field`). The other forms of a field
    /// read, through a type, a module, a duration or a distinct type, are
    /// the tree walk's.
    fn field_code(&self, e: &'a Expr, base: &'a Expr, name: &'a Ident, optional: bool) -> Code<'a> {
        let unit = kavach_checker::DURATION_UNITS
            .iter()
            .any(|(u, _)| *u == name.name);
        let local = match &base.kind {
            ExprKind::SelfValue => Some(None),
            ExprKind::Name(id) => match self.local_def(id) {
                Some(def) => Some(Some(def)),
                None => return walked(e),
            },
            _ => None,
        };
        if unit || self.distinct_expr(base) {
            return walked(e);
        }
        let local = local.filter(|_| !self.tables.noted(base.span));
        let (base, span, name) = (self.expr_code(base), e.span, name.name.as_str());
        let base = plain(e, move |i| {
            let v = base(i)?;
            if optional && v == Value::None {
                return Ok(Value::None);
            }
            i.get_field(&v, name, span)
        });
        let Some(def) = local else {
            return base;
        };
        // Read in place, no value is walked over.
        leaf(e, move |i| {
            if let Some(frame) = i.frames.last() {
                let value = match def {
                    None => frame.self_value.as_ref(),
                    Some(def) => frame.vars.get(&def),
                };
                if let Some(v @ (Value::Record { .. } | Value::Variant { .. })) = value {
                    return i.get_field(v, name, span);
                }
            }
            base(i)
        })
    }
}

/// The operators `arith_leaf` is made for, by number, and `ANY` for the
/// others, whose operator is the one given.
const ADD: u8 = 0;
const SUB: u8 = 1;
const MUL: u8 = 2;
const LT: u8 = 3;
const LE: u8 = 4;
const GT: u8 = 5;
const GE: u8 = 6;
const ANY: u8 = 7;

/// `l op r` for an operator worked out by `arith` or `compared`: in place
/// when it can be, else each side, then `quick` or the slow path. A
/// leaf's wrapper: only the slow path may walk over a value.
fn arith_leaf<'a, const K: u8>(
    e: &'a Expr,
    op: BinaryOp,
    ops: super::operands::Operands<'a>,
    (l, r): (Code<'a>, Code<'a>),
) -> Code<'a> {
    use BinaryOp::*;
    let op = match K {
        ADD => Add,
        SUB => Sub,
        MUL => Mul,
        LT => Lt,
        LE => Le,
        GT => Gt,
        GE => Ge,
        _ => op,
    };
    let span = e.span;
    leaf(e, move |i| {
        if let Some(v) = in_place(i, op, &ops) {
            return Ok(v);
        }
        let a = match l(i) {
            Ok(a) => a,
            stopped => return stopped,
        };
        let b = match r(i) {
            Ok(b) => b,
            stopped => return stopped,
        };
        if let Some(v) = quick(op, &a, &b) {
            a.let_go();
            b.let_go();
            return Ok(v);
        }
        let made = match op {
            Eq | NotEq | Lt | Le | Gt | Ge => {
                let made = i.compared(op, &a, &b, span).map(Value::Bool);
                // The first made ends first (spec 6.1).
                drop(a);
                made
            }
            Range | RangeInclusive => i.range(op, a, b, span),
            _ => match i.places_of(&a, span) {
                Some(p) => i.places_arith(op, a, b, p, span),
                None => i.arith(op, a, b, span),
            },
        };
        walked_after(i, made, span)
    })
}

/// `a op b` for two `Float`s or two integers of one type, when it is
/// what `arith` or `compared` gives with nothing to report: no `NaN`, no
/// overflow, no division. `None` sends every other case to them.
#[inline(always)]
pub(super) fn quick<'a>(op: BinaryOp, a: &Value<'a>, b: &Value<'a>) -> Option<Value<'a>> {
    use BinaryOp::*;
    match (a, b) {
        (Value::Float(x), Value::Float(y)) => {
            let got = match op {
                Add => x + y,
                Sub => x - y,
                Mul => x * y,
                Lt => return Some(Value::Bool(x < y)),
                Le => return Some(Value::Bool(x <= y)),
                Gt => return Some(Value::Bool(x > y)),
                Ge => return Some(Value::Bool(x >= y)),
                _ => return None,
            };
            (!got.is_nan()).then_some(Value::Float(got))
        }
        (Value::Int(x, p), Value::Int(y, _)) => {
            let n = match op {
                Add => x.checked_add(*y)?,
                Sub => x.checked_sub(*y)?,
                Mul => x.checked_mul(*y)?,
                Lt => return Some(Value::Bool(x < y)),
                Le => return Some(Value::Bool(x <= y)),
                Gt => return Some(Value::Bool(x > y)),
                Ge => return Some(Value::Bool(x >= y)),
                _ => return None,
            };
            Some(Value::Int(crate::ops::fits(n, *p)?, *p))
        }
        _ => None,
    }
}
