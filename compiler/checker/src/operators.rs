// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Rules of single operators beyond "both sides the same number type"
//! (spec 1.8): `**`, compound assignment, and no `==` on functions.

use crate::checker::{Checker, Shape};
use crate::infer::VarKind;
use crate::number_mismatch::Beside;
use crate::ty::{Prim, Ty};
use crate::written_numbers::Op;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;
use std::collections::HashSet;

impl Checker<'_> {
    /// `a ?? b` (spec 2.7): `a` is a `T?`, and `b` a `T`, giving a `T`, or
    /// a `T?`, giving the first of the two that holds a value, as a `T?`.
    pub(crate) fn check_default(&mut self, l: &Expr, r: &Expr) -> Ty {
        let lt = self.value(l, None);
        let inner = match self.inf.shallow(&lt) {
            Ty::Optional(inner) => *inner,
            Ty::Var(v) if self.inf.kind(v) == VarKind::Any => return self.value(r, None),
            Ty::Error => return self.value(r, None),
            other => {
                let shown = self.show(&other);
                self.error(l.span, Code::TypeMismatch, format!("`??` needs an optional value on the left, but this is `{shown}`, which is never `none`"));
                return self.value(r, None);
            }
        };
        let given = self.inf.resolve(&inner);
        if let Some(float) = self.whole_given(r, &given) {
            return float;
        }
        let hint = self.beside(&inner);
        let rt = self.value(r, Some(&hint));
        let want = match self.inf.shallow(&rt) {
            Ty::Optional(_) => Ty::Optional(Box::new(inner)),
            _ => inner,
        };
        let fits = self.fits(&rt, &want, crate::fits::Flow::Value(r));
        if !fits {
            self.mismatch(r, &want, &rt);
        }
        want
    }

    /// `a ** b` works on whole numbers and floats, not on `Decimal`.
    pub(crate) fn check_power(&mut self, e: &Expr, t: &Ty) -> bool {
        if !matches!(self.inf.resolve(t), Ty::Prim(p) if p.is_decimal()) {
            self.note_op(e.span, Op::Power, t);
            return true;
        }
        self.error(e.span, Code::Operators, NO_POWER);
        false
    }

    /// The right side of `l op r`, `lt` being the left side's type: a
    /// shift's amount is always an `Int` (spec 1.8), as one amount suits
    /// every width; other operators take two values of one type. A `gpu
    /// fn` has no `Int` (15.1), so there the amount has the left's type.
    /// The result's type: `lt`, or none after a mistake that leaves the
    /// result unknown, so no other message follows from it (13.6).
    pub(crate) fn right_operand(&mut self, op: BinaryOp, l: &Expr, r: &Expr, lt: Ty) -> Ty {
        if matches!(op, BinaryOp::Shl | BinaryOp::Shr) && !self.in_gpu_fn() {
            self.check_exactly(r, &Ty::Prim(Prim::Int));
            return lt;
        }
        self.number_then_own(op, l, r, lt)
    }

    /// `-x`'s type, `t` being `x`'s: a minus on an unsigned number is a
    /// compile error (spec 1.8), as it never gives one of its values but 0.
    pub(crate) fn signed_for_minus(&mut self, op: UnaryOp, x: &Expr, t: &Ty) -> Ty {
        let unsigned = match self.inf.resolve(t) {
            Ty::Prim(Prim::UInt8 | Prim::UInt16 | Prim::UInt32 | Prim::UInt64) => true,
            Ty::Prim(Prim::Bits(_, signed)) => !signed,
            _ => false,
        };
        if op != UnaryOp::Neg || !unsigned {
            return t.clone();
        }
        let shown = self.show(t);
        self.error(
            x.span,
            Code::Operators,
            format!("`{shown}` has no sign, so it has no `-x`: convert it first, as in `-Int(x)` (spec 1.8)"),
        );
        Ty::Error
    }

    /// `x op= v` is `x = x op v`, so `op` must apply to `x` (of type
    /// `t`), as it would in `x op v`: whether it does. A dict's entry
    /// (`ages[name] += 1`) is its value, which may itself be an optional.
    pub(crate) fn check_compound(&mut self, op: BinaryOp, target: &Expr, t: &Ty) -> bool {
        let whole = self.inf.resolve(t);
        // `v += xs` on a list of fixed length (spec 2.2).
        if op == BinaryOp::Add {
            self.check_fixed_change(t, "+=", target.span);
            self.note_text_append(t, target.span);
        }
        let t = match &target.kind {
            ExprKind::Index { .. } => self.map_slot(target),
            _ => None,
        };
        let t = t.map_or(whole, |t| self.inf.resolve(&t));
        if op == BinaryOp::MatMul {
            return self.no_matrix_product(target, &t);
        }
        // `log += ["step"]`: a list grows by another (spec 2.2).
        if op == BinaryOp::Add && matches!(t, Ty::Prim(Prim::String | Prim::Bytes) | Ty::List(_)) {
            return true;
        }
        let int_only = matches!(
            op,
            BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor | BinaryOp::Shl | BinaryOp::Shr
        );
        if int_only && self.no_bits_on_range(target, &t, op.as_str()) {
            return false;
        }
        if !self.require_number(target, &t, int_only) {
            return false;
        }
        if int_only {
            self.note_op(target.span, Op::Bits(op.as_str()), &t);
        }
        op != BinaryOp::Pow || self.check_power(target, &t)
    }

    /// `l @ r` or `l @= r` with `l`, of type `t`, no matrix: never right.
    pub(crate) fn no_matrix_product(&mut self, l: &Expr, t: &Ty) -> bool {
        if !matches!(self.inf.resolve(t), Ty::Error) {
            let shown = self.show(t);
            self.error(l.span, Code::TypeMismatch, format!("`@` is the matrix product, for a `Tensor` (spec 14.33) or a type with `MatMul` (2.16), and this is `{shown}`: multiply numbers with `*`"));
        }
        false
    }
}

/// Whether `e` is a whole-number literal, or a float literal with no
/// fraction (`0.0`, `-1.0`): values `==` on floats compares safely.
fn whole_literal(e: &Expr) -> bool {
    match &e.kind {
        // An infinity is exact too: `x == infinity` holds only for it.
        ExprKind::Int(_) | ExprKind::Infinity => true,
        ExprKind::Float(text) => text
            .split_once('.')
            .is_some_and(|(_, frac)| frac.chars().all(|c| c == '0')),
        ExprKind::Unary(UnaryOp::Neg, x) => whole_literal(x),
        _ => false,
    }
}

/// `x % 2`, giving `x`.
fn halved(e: &Expr) -> Option<&Expr> {
    match &e.kind {
        ExprKind::Binary(BinaryOp::Rem, x, two) if matches!(two.kind, ExprKind::Int(2)) => Some(x),
        _ => None,
    }
}

impl Checker<'_> {
    /// `x`, compared with the value `beside` names, of type `t`: the type
    /// they are compared as, the comparison checked.
    pub(crate) fn compare_read(&mut self, beside: Beside, x: &Expr, t: &Ty) -> Ty {
        let t = self.expect_read(beside, x, t);
        if let Beside::Operator(l, op) | Beside::Link(l, op) = beside {
            self.check_compare(op, l, x, &t);
        }
        t
    }

    /// Comparisons that work but rarely mean what they say (spec 1.8):
    /// `==` on computed floats, and `x % 2 == 1` on signed numbers.
    pub(crate) fn check_compare(&mut self, op: BinaryOp, l: &Expr, r: &Expr, t: &Ty) {
        if !matches!(op, BinaryOp::Eq | BinaryOp::NotEq) {
            return;
        }
        self.no_fn_compare(op, l, r, t);
        if self.stream_misuse(l, t, op.as_str()) {
            return;
        }
        if self.in_example {
            return;
        }
        // A literal's type not settled yet is the one it defaults to.
        let ty = match self.inf.resolve(t) {
            Ty::Var(v) if self.inf.kind(v) == crate::infer::VarKind::FloatLiteral => {
                Ty::Prim(Prim::Float)
            }
            Ty::Var(v) if self.inf.kind(v).is_whole() => {
                self.inf.kind(v).own().map_or(t.clone(), Ty::Prim)
            }
            t => t,
        };
        let exact = self.is_exact(l) && self.is_exact(r);
        if matches!(ty, Ty::Prim(Prim::Float | Prim::Float32))
            && !whole_literal(l)
            && !whole_literal(r)
            && !exact
        {
            let o = op.as_str();
            self.warn(
                l.span,
                Code::Operators, &format!("`{o}` on floats compares every bit, and rounding makes most computed values differ (`0.1 + 0.2` worked out while running isn't `0.3`): use `a.near(b)`, or `Decimal` for exact amounts"),
            );
        }
        let signed = matches!(
            ty,
            Ty::Prim(Prim::Int | Prim::Int8 | Prim::Int16 | Prim::Int32 | Prim::BigInt)
        );
        // The side that isn't `x % 2`, if one is.
        let other = match (halved(l), halved(r)) {
            (Some(_), _) => Some(&r.kind),
            (_, Some(_)) => Some(&l.kind),
            _ => None,
        };
        if signed && matches!(other, Some(ExprKind::Int(1))) {
            let fix = if op == BinaryOp::Eq {
                "x % 2 != 0"
            } else {
                "x % 2 == 0"
            };
            let o = op.as_str();
            self.warn(
                l.span,
                Code::Operators, &format!("`x % 2 {o} 1` is wrong for a negative odd `x`, since `-3 % 2` is `-1`: write `{fix}`"),
            );
        }
    }

    /// `f == g` on functions, or on values that hold one, is a compile
    /// error (spec 1.8): two functions can't be told equal reliably.
    /// Comparing with `none` stays: it asks whether a value is there.
    /// A type parameter compared here is checked at each call instead.
    /// `std.memo` alone compares functions, as the very same function
    /// value (decision 0197).
    fn no_fn_compare(&mut self, op: BinaryOp, l: &Expr, r: &Expr, t: &Ty) {
        let none = |e: &Expr| matches!(e.kind, ExprKind::None);
        let module = &self.res.modules[self.res.module_at(l.span.start)].name;
        if none(l) || none(r) || module == "std.memo" {
            return;
        }
        let ty = self.inf.resolve(t);
        let o = op.as_str();
        let Some(path) = self.fn_path(&ty, &mut HashSet::new()) else {
            for p in self.inf.params(&ty) {
                self.compared.entry(p).or_insert(o);
            }
            return;
        };
        let what = match ty {
            Ty::Fn(..) => format!("functions can't be compared with `{o}`"),
            _ => format!(
                "`{}` holds a function{}, and functions can't be compared with `{o}`",
                self.show(&ty),
                its(&path)
            ),
        };
        self.error(l.span, Code::Operators, format!("{what}\n{HELP}"));
    }

    /// A generic function that compares its `T` with `==` or `!=` can't
    /// be given a type that holds a function (spec 1.8): the call is the
    /// error. A function that gives its own type parameter for such a `T`
    /// compares that parameter too, so its callers are checked the same.
    /// A generic type whose methods compare its `T` is checked the same
    /// where it is given its arguments: a value made, a static function
    /// called, or the type written.
    pub(crate) fn check_compared_params(&mut self) {
        let mut given: Vec<_> = (self.generic_calls.iter())
            .map(|(_, callee, args, span)| (*callee, args.clone(), *span, None))
            .chain(self.types_given.iter().cloned())
            .collect();
        // A `let`'s written type first: its value is then not told again.
        given.sort_by_key(|g| g.3.is_none());
        let mut told = HashSet::new();
        let mut covered: Vec<(DefId, Span)> = Vec::new();
        loop {
            let mut grew = false;
            for (callee, args, span, value) in &given {
                for (p, ty) in args {
                    let Some(&o) = self.compared.get(p) else {
                        continue;
                    };
                    for q in self.inf.params(ty) {
                        grew |= self.compared.insert(q, o).is_none();
                    }
                    let ty = self.inf.resolve(ty);
                    let Some(path) = self.fn_path(&ty, &mut HashSet::new()) else {
                        continue;
                    };
                    if !told.insert((span.start, *p)) {
                        continue;
                    }
                    let inside = |v: &Span| v.start <= span.start && span.end <= v.end;
                    if covered.iter().any(|(q, v)| q == p && inside(v)) {
                        continue;
                    }
                    covered.extend(value.map(|v| (*p, v)));
                    let (f, name) = (self.def_name(*callee), self.def_name(*p));
                    let held = match ty {
                        Ty::Fn(..) => "a function".to_string(),
                        _ => format!("which holds a function{}", its(&path)),
                    };
                    let message = format!(
                        "`{f}` compares its `{name}` with `{o}`, and here that is `{}`, {held}: functions can't be compared (spec 1.8)\n{HELP}",
                        self.show(&ty)
                    );
                    self.error(*span, Code::Operators, message);
                }
            }
            // Until no function or type learns of another parameter it compares.
            if !grew {
                break;
            }
        }
    }

    /// Where a value of type `t` holds a function: the field's path, as
    /// `on_click` or `Run.action`, empty for the value itself or one
    /// inside a list, an optional and the like; `None` when it holds none.
    fn fn_path(&self, t: &Ty, seen: &mut HashSet<DefId>) -> Option<String> {
        let field = |name: &str, path: String| match path.is_empty() {
            true => name.to_string(),
            false => format!("{name}.{path}"),
        };
        match self.inf.shallow(t) {
            Ty::Fn(..) => Some(String::new()),
            Ty::Adt(def, args) => {
                if let Some(path) = args.iter().find_map(|a| self.fn_path(a, seen)) {
                    return Some(path);
                }
                if !seen.insert(def) {
                    return None;
                }
                match self.types.get(&def).map(|t| &t.shape) {
                    Some(Shape::Record(fields)) => (fields.iter())
                        .find_map(|f| Some(field(&f.name, self.fn_path(&f.ty, seen)?))),
                    Some(Shape::Union(variants)) => variants.iter().find_map(|v| {
                        let found = (v.fields.iter())
                            .find_map(|f| Some(field(&f.name, self.fn_path(&f.ty, seen)?)))?;
                        Some(field(&v.name, found))
                    }),
                    _ => None,
                }
            }
            Ty::List(t) | Ty::Optional(t) | Ty::Set(t) => self.fn_path(&t, seen),
            Ty::Sized(t, ..) | Ty::Frozen(t, ..) => self.fn_path(&t, seen),
            Ty::Map(k, v) => self.fn_path(&k, seen).or_else(|| self.fn_path(&v, seen)),
            Ty::Tuple(ts) | Ty::Union(ts) => ts.iter().find_map(|t| self.fn_path(t, seen)),
            Ty::Anon(fields, _) => {
                (fields.iter()).find_map(|(name, t)| Some(field(name, self.fn_path(t, seen)?)))
            }
            _ => None,
        }
    }
}

/// Why a `Decimal` has no `**` (spec 1.8).
pub(crate) const NO_POWER: &str =
    "`**` works on whole numbers and floats, not on `Decimal`: multiply instead";

const HELP: &str = "help: compare a key or a name that stands for each function instead";

/// `, its `on_click``: the field that holds a function, when there is one.
fn its(path: &str) -> String {
    match path.is_empty() {
        true => String::new(),
        false => format!(", its `{path}`"),
    }
}
