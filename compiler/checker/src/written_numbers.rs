// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Written numbers whose type is worked out from what is around them
//! (spec 1.7, 2.1): `if big { 5_000 } else { small }`, `for x in [300]`,
//! `[]` and a later `push(300)`. While an expression is checked its type
//! may still be open, so each constant of number literals is noted, and
//! checked against its type once every type is known: a whole number must
//! be one the type holds, and a fraction one of no more places than a
//! `Decimal<digits: …, places: …>` has (`written_places.rs`). An operator
//! on a type still open, such as `2 ** 3`, is checked the same way.
//! Generic code is checked for each type it is called with
//! (`written_generic.rs`).

use crate::checker::Checker;
use crate::constants::{const_int, fits, holds_text, suggestion};
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use crate::written_generic::Need;
use crate::written_whole::holds;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use num_bigint::BigInt;
use std::collections::{BTreeMap, HashMap, HashSet};

/// What is kept about written numbers until every type is known.
#[derive(Default)]
pub(crate) struct Written {
    /// Each constant of number literals, the largest whole one
    /// (`62 / 1000`, not its `62`), with its type and the function it is
    /// in.
    constants: Vec<(Expr, Ty, Option<DefId>)>,
    /// The constants beside an operator or a comparison: there a range
    /// takes any `Int`, as the result is what is checked (spec 2.1).
    beside: HashSet<(u32, u32)>,
    /// The other side of a constant's product, as code: `gross` in
    /// `gross * (62 / 1000)`.
    pub(crate) factors: HashMap<(u32, u32), String>,
    /// Whole numbers written alone and taken as floats (`written_whole.rs`).
    pub(crate) floats: Vec<crate::written_whole::WholeFloat>,
    /// Operators on a type not known yet, or a type parameter.
    ops: Vec<(Span, Op, Ty, Option<DefId>)>,
    /// Generic functions used as values, and the methods operators call,
    /// each with its type arguments (`written_generic.rs`).
    pub(crate) calls: Vec<crate::generic_json::GenericCall>,
    /// Functions used as values, not called by an operator, whose type
    /// arguments something must decide (`type_args.rs`).
    pub(crate) values: Vec<crate::generic_json::GenericCall>,
    /// Constants that fit their type though a step of them doesn't, as
    /// `1000 / 10` in an `Int8`: each worked out here, exactly (2.1).
    pub(crate) fitted: HashMap<(u32, u32), (Prim, String)>,
}

/// An operator that only some number types have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Op {
    /// `a ** b`: not on a `Decimal` (spec 1.8).
    Power,
    /// `a & b`, `a << b`, `~a`: on whole numbers (spec 1.8).
    Bits(&'static str),
    /// `a..b` counts whole numbers (spec 1.8).
    Range,
    /// `-a`: not on an unsigned type (spec 1.8).
    Minus,
}

/// Whether `e` is number literals joined by arithmetic.
fn constant(e: &Expr) -> bool {
    use BinaryOp::*;
    match &e.kind {
        ExprKind::Int(_) | ExprKind::BigInt(_) | ExprKind::Float(_) => true,
        ExprKind::Unary(UnaryOp::Neg, x) => constant(x),
        ExprKind::Binary(Add | Sub | Mul | Div | Rem | Pow, l, r) => constant(l) && constant(r),
        _ => false,
    }
}

/// Whether `e` is one written number, with or without a minus.
pub(crate) fn one_number(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Int(_) | ExprKind::BigInt(_) | ExprKind::Float(_) => true,
        ExprKind::Unary(UnaryOp::Neg, x) => !matches!(x.kind, ExprKind::Unary(..)) && one_number(x),
        _ => false,
    }
}

/// The value of the first whole step of constant `e` that number type `p`
/// doesn't hold: a number in it, or what an operator in it gives. A float
/// holds one only exactly (spec 2.1); there a division keeps its fraction,
/// so what one gives is no whole number.
pub(crate) fn misfit(e: &Expr, p: Prim) -> Option<BigInt> {
    if !one_number(e) {
        let inside = match &e.kind {
            ExprKind::Binary(_, l, r) => misfit(l, p).or_else(|| misfit(r, p)),
            ExprKind::Unary(_, x) => misfit(x, p),
            _ => None,
        };
        if inside.is_some() {
            return inside;
        }
    }
    if matches!(p, Prim::Float | Prim::Float32) {
        let whole = crate::number_advice::division(e).is_none();
        return const_int(e).filter(|v| whole && !holds(p, v));
    }
    const_int(e).filter(|v| !fits(v, p))
}

fn at(e: &Expr) -> (u32, u32) {
    (e.span.start, e.span.end)
}

impl Checker<'_> {
    /// The type of number literal `e`, which its place decides (spec 1.7).
    pub(crate) fn number_literal(&mut self, e: &Expr) -> Ty {
        let (kind, text) = match &e.kind {
            ExprKind::Int(n) if i64::try_from(*n).is_ok() => (VarKind::IntLiteral, n.to_string()),
            ExprKind::Int(n) => (VarKind::WideLiteral, n.to_string()),
            ExprKind::BigInt(digits) => (VarKind::WideLiteral, digits.clone()),
            ExprKind::Float(text) => (VarKind::FloatLiteral, text.clone()),
            _ => return Ty::Error,
        };
        let t = self.inf.fresh(kind);
        self.literals.push((e.span.start, t.clone()));
        self.float_texts.push((e.span, text));
        t
    }

    /// How many constants are noted: before an expression is checked,
    /// for `note_constant` after it.
    pub(crate) fn noted_constants(&self) -> usize {
        self.sizes.written.constants.len()
    }

    /// Notes `e`, of type `t`, if it is a constant of number literals, in
    /// place of its parts, noted since there were `before`.
    pub(crate) fn note_constant(&mut self, before: usize, e: &Expr, t: &Ty) {
        // Any other number type known here is checked already
        // (`constants.rs`).
        let open =
            matches!(t, Ty::Var(_) | Ty::Param(_)) || matches!(t, Ty::Prim(p) if p.is_decimal());
        if constant(e) && open {
            // `2 ** 70`: each number fits an `Int`, and the whole doesn't.
            if let Ty::Var(v) = self.inf.resolve(t)
                && self.inf.kind(v) == VarKind::IntLiteral
                && !one_number(e)
                && const_int(e).is_some_and(|v| !fits(&v, Prim::Int))
            {
                let wide = self.inf.fresh(VarKind::WideLiteral);
                self.inf.unify(t, &wide);
            }
            let constants = &mut self.sizes.written.constants;
            constants.truncate(before);
            constants.push((e.clone(), t.clone(), self.current_fn));
        }
    }

    /// Notes `e`, beside an operator or a comparison.
    pub(crate) fn note_beside(&mut self, e: &Expr) {
        if constant(e) {
            self.sizes.written.beside.insert(at(e));
        }
    }

    /// Notes `gross * (62 / 1000)` and `gross * 0.062`, for what to write
    /// instead.
    pub(crate) fn note_product(&mut self, op: BinaryOp, l: &Expr, r: &Expr) {
        for x in [l, r].into_iter().filter(|x| one_number(x)) {
            // A minus is no part of the number's own span.
            let number = match &x.kind {
                ExprKind::Unary(_, n) => n,
                _ => x,
            };
            let sides = (op, l.clone(), r.clone());
            (self.sizes.made.operands).insert(number.span.start, sides);
        }
        if op != BinaryOp::Mul {
            return;
        }
        for (x, other) in [(l, r), (r, l)] {
            if constant(x)
                && !one_number(x)
                && let Some(code) = crate::always_panics::help::receiver(other)
            {
                self.sizes.written.factors.insert(at(x), code);
            }
        }
    }

    /// Notes operator `op` at `span`, on a value of type `t`, when `t` is
    /// not known yet or is a type parameter.
    pub(crate) fn note_op(&mut self, span: Span, op: Op, t: &Ty) {
        if matches!(self.inf.resolve(t), Ty::Var(_) | Ty::Param(_)) {
            let noted = (span, op, t.clone(), self.current_fn);
            self.sizes.written.ops.push(noted);
        }
    }

    /// Notes `-x` or `~x`, as `note_op`; a number literal's own minus
    /// is part of it.
    pub(crate) fn note_unary(&mut self, op: UnaryOp, x: &Expr, t: &Ty) {
        match op {
            UnaryOp::Neg if !constant(x) => self.note_op(x.span, Op::Minus, t),
            UnaryOp::BitNot => self.note_op(x.span, Op::Bits("~"), t),
            _ => {}
        }
    }

    /// Checks what was noted, now every type is known.
    pub(crate) fn check_written_numbers(&mut self) {
        let written = std::mem::take(&mut self.sizes.written);
        // `2 * x`: the 2 is noted before `x` makes it a float.
        let floats: HashSet<_> = (written.floats.iter())
            .map(|w| (w.span.start, w.span.end))
            .collect();
        self.check_whole_floats(written.floats);
        let mut needs: Vec<(DefId, Option<DefId>, Need)> = Vec::new();
        // A lambda's body may be checked twice: the last time counts.
        let constants: BTreeMap<_, _> = (written.constants.into_iter())
            .filter(|(e, ..)| !floats.contains(&at(e)))
            .map(|(e, t, f)| (at(&e), (e, t, f)))
            .collect();
        for (span, (e, t, f)) in constants {
            let beside = written.beside.contains(&span);
            match self.inf.resolve(&t) {
                Ty::Prim(p) if p.is_int() => self.whole_in_type(&e, p, beside),
                Ty::Prim(Prim::Places(digits, places)) => {
                    let factor = written.factors.get(&span).map(String::as_str);
                    let before = self.errors.len();
                    self.places_in_type(&e, digits, places, factor);
                    // One mistake, one message (13.6).
                    if self.errors.len() == before {
                        self.divided_in_decimal(&e, factor);
                    }
                }
                Ty::Prim(p) if p.is_decimal() => {
                    let factor = written.factors.get(&span).map(String::as_str);
                    self.divided_in_decimal(&e, factor);
                }
                Ty::Param(t) => {
                    let factor = written.factors.get(&span).map(String::as_str);
                    self.divided_in_generic(&e, t, factor);
                    needs.push((t, f, Need::Number(e, beside)));
                }
                Ty::Prim(Prim::BigInt) => self.big_value(&e),
                Ty::Var(v) if self.inf.kind(v) == VarKind::WideLiteral => self.big_value(&e),
                _ => {}
            }
        }
        let ops: BTreeMap<_, _> = (written.ops.into_iter())
            .map(|noted| ((noted.0.start, noted.0.end), noted))
            .collect();
        for (span, op, t, f) in ops.into_values() {
            match self.inf.resolve(&t) {
                Ty::Prim(p) => self.op_on(span, op, p),
                Ty::Param(t) if op == Op::Power => needs.push((t, f, Need::Power)),
                Ty::Param(_) => self.op_on_param(span, op, &t),
                Ty::Var(v) if self.inf.kind(v) == VarKind::WideLiteral => {
                    self.op_on(span, op, Prim::BigInt);
                }
                _ => {}
            }
        }
        self.check_generic_numbers(needs, written.calls);
    }

    /// Whether `span` is in a constant that fits its type though a step of
    /// it doesn't.
    pub(crate) fn in_fitted(&self, span: Span) -> bool {
        (self.sizes.written.fitted.keys())
            .any(|(start, end)| *start <= span.start && span.end <= *end)
    }

    /// Constant `e`, a `BigInt`, worked out here (decision 0041).
    fn big_value(&mut self, e: &Expr) {
        if let Some(v) = const_int(e) {
            self.big_constants.insert(at(e), v.to_string());
        }
    }

    /// Constant `e` in whole-number type `p`.
    fn whole_in_type(&mut self, e: &Expr, p: Prim, beside: bool) {
        let range = matches!(p, Prim::Ranged(..));
        let holder = if beside && range { Prim::Int } else { p };
        let Some(v) = const_int(e) else {
            // Not worked out while compiling (`7 / 0`): its own numbers.
            if let Some(v) = misfit(e, holder) {
                self.misfit_error(e, &v, holder);
            }
            return;
        };
        if !fits(&v, holder) {
            self.misfit_error(e, &v, holder);
        } else if !one_number(e) && misfit(e, p).is_some() {
            (self.sizes.written.fitted).insert(at(e), (p, v.to_string()));
        }
    }

    fn misfit_error(&mut self, e: &Expr, v: &BigInt, p: Prim) {
        let code = match one_number(e) {
            true => Code::TypeMismatch,
            false => Code::AlwaysFails,
        };
        let fix = match p {
            Prim::Ranged(..) => String::new(),
            _ => format!(", or {}", suggestion(v, p)),
        };
        let (name, holds) = (p.name(), holds_text(p));
        let message = format!(
            "`{v}` doesn't fit in `{name}`, which holds {holds}, and how it is used makes it one: write a number that fits{fix} (spec 2.1)"
        );
        self.error(e.span, code, message);
    }

    /// Operator `op` on number type `p`.
    fn op_on(&mut self, span: Span, op: Op, p: Prim) {
        let t = Ty::Prim(p);
        let e = Expr {
            kind: ExprKind::Error,
            span,
        };
        match op {
            Op::Power => {
                self.check_power(&e, &t);
            }
            Op::Bits(op) if !p.is_int() => {
                let message = format!(
                    "`{op}` works on whole-number types of a fixed size, and how this one is used makes it a `{}` (spec 1.8)",
                    p.name()
                );
                self.error(span, Code::Operators, message);
            }
            Op::Bits(op) => {
                self.no_bits_on_range(&e, &t, op);
            }
            Op::Range if !p.is_int() => self.range_of_others(span, p.name()),
            Op::Range => {}
            Op::Minus => {
                self.signed_for_minus(UnaryOp::Neg, &e, &t);
            }
        }
    }

    /// Operator `op` on type parameter `t`, which may be a `Float`.
    fn op_on_param(&mut self, span: Span, op: Op, t: &Ty) {
        let name = self.show(t);
        match op {
            Op::Bits(op) => {
                let message = format!(
                    "`{op}` works on whole numbers, and `{name}` may be a `Float` or a `Decimal` (spec 1.8, 2.9)"
                );
                self.error(span, Code::Operators, message);
            }
            Op::Range => self.range_of_others(span, &name),
            Op::Power | Op::Minus => {}
        }
    }

    /// `for n in 1..3 { price * n }` with a `Decimal` `price`.
    fn range_of_others(&mut self, span: Span, name: &str) {
        let message = format!(
            "a range counts whole numbers, and how this one is used makes its numbers a `{name}`: convert each where it is used, as `{name}(n)` (spec 1.8)"
        );
        self.error(span, Code::TypeMismatch, message);
    }
}
