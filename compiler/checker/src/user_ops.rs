// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Operators for a program's own types (spec 2.16, decision 0109): a type
//! that implements `Add`, `Sub`, `Mul`, `Div`, `Rem`, `Pow`, `Neg`,
//! `MatMul`, `Comparable`, `Compare`, `BitAnd`, `BitOr`, `BitNot`,
//! `BitXor`, `Shl` or `Shr` gets the operator, which calls its method.
//! Each use is noted, and the driver turns it into that method call. An
//! interface implemented more than once is `op_impls.rs`'s.

use crate::checker::Checker;
use crate::number_advice::written_number;
use crate::number_mismatch::Beside;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

/// Each operator interface and its method.
const OPERATORS: &[(&str, &str)] = &[
    ("Add", "add"),
    ("Sub", "sub"),
    ("Mul", "mul"),
    ("Div", "div"),
    ("Rem", "rem"),
    ("Pow", "pow"),
    ("Neg", "neg"),
    ("MatMul", "matmul"),
    ("Comparable", "compare"),
    ("Compare", "lt"),
    ("Compare", "le"),
    ("Compare", "gt"),
    ("Compare", "ge"),
    ("BitAnd", "bit_and"),
    ("BitOr", "bit_or"),
    ("BitNot", "bit_not"),
    ("BitXor", "bit_xor"),
    ("Shl", "shl"),
    ("Shr", "shr"),
];

/// The method of `Compare` (spec 2.16) for a comparison.
fn compare_method(op: BinaryOp) -> Option<&'static str> {
    Some(match op {
        BinaryOp::Lt => "lt",
        BinaryOp::Le => "le",
        BinaryOp::Gt => "gt",
        BinaryOp::Ge => "ge",
        _ => return None,
    })
}

/// The method an operator calls on a program's own type.
pub(crate) fn method_of(op: BinaryOp) -> Option<&'static str> {
    use BinaryOp::*;
    Some(match op {
        Add => "add",
        Sub => "sub",
        Mul => "mul",
        Div => "div",
        Rem => "rem",
        Pow => "pow",
        MatMul => "matmul",
        BitAnd => "bit_and",
        BitOr => "bit_or",
        BitXor => "bit_xor",
        Shl => "shl",
        Shr => "shr",
        Lt | Le | Gt | Ge => "compare",
        _ => return None,
    })
}

/// The interface that gives a method's operator.
fn interface_of(method: &str) -> &'static str {
    OPERATORS
        .iter()
        .find(|(_, m)| *m == method)
        .map_or("", |(i, _)| i)
}

impl Checker<'_> {
    /// `type Vec2: Mul<Float>`: notes that `owner` has the operator, taking
    /// the other operand's type and giving the result's. Whether `i` names
    /// an operator interface at all.
    pub(crate) fn note_operator(
        &mut self,
        owner: Option<DefId>,
        i: &TypeExpr,
        self_ty: &Ty,
    ) -> bool {
        if let Some(noted) = self.note_indexer(owner, i, self_ty) {
            return noted;
        }
        let TypeKind::Named { args, .. } = &i.kind else {
            return false;
        };
        let Some(name) = self.res.builtin_named(i) else {
            return false;
        };
        let Some(&(iface, method)) = OPERATORS.iter().find(|(n, _)| *n == name) else {
            return false;
        };
        let Some(def) = owner else {
            let shown = self.show(self_ty);
            self.error(i.span, Code::Operators, format!("`{shown}` keeps its own operators: a built-in type can't implement `{iface}` (spec 2.16)"));
            return true;
        };
        let given: Vec<Ty> = args.iter().map(|a| self.lower(a, Some(self_ty))).collect();
        if iface == "Compare" {
            let [other, out] = given.as_slice() else {
                self.error(i.span, Code::Style, "`Compare` is written `Compare<Other, Result>`: `Compare<Float, Bool>` (spec 2.16)");
                return true;
            };
            for m in ["lt", "le", "gt", "ge"] {
                self.note_impl(def, m, (other.clone(), out.clone(), i.span));
            }
            return true;
        }
        let me = self_ty.clone();
        let (other, out) = match (method, given.as_slice()) {
            ("neg" | "bit_not", []) => (Ty::Unit, me),
            ("neg" | "bit_not", [out]) => (Ty::Unit, out.clone()),
            ("compare", []) => (me, Ty::Prim(Prim::Int)),
            (_, []) => (me.clone(), me),
            (_, [other]) => (other.clone(), me),
            (_, [other, out]) if !matches!(method, "neg" | "bit_not" | "compare") => {
                (other.clone(), out.clone())
            }
            _ => {
                self.error(i.span, Code::Arguments, format!("`{iface}` takes too many type arguments: `{iface}`, `{iface}<Other>` or `{iface}<Other, Result>` (spec 2.16)"));
                return true;
            }
        };
        self.note_impl(def, method, (other, out, i.span));
        true
    }

    /// Each operator method is there, with the operator's types, pure and
    /// unable to fail (spec 2.16).
    pub(crate) fn check_operator_methods(&mut self) {
        let mut wanted: Vec<_> = (self.operators.keys())
            .filter(|(_, m)| !interface_of(m).is_empty())
            .copied()
            .collect();
        wanted.sort();
        let wanted: Vec<_> = (wanted.into_iter())
            .flat_map(|(def, m)| self.impls(def, m).into_iter().map(move |i| (def, m, i)))
            .collect();
        let mut both = Vec::new();
        for (def, method, (other, out, span)) in wanted {
            let ty = self.res.defs[def].name.clone();
            let iface = interface_of(method);
            if method == "lt" && self.operators.contains_key(&(def, "compare")) {
                both.push((def, span));
            }
            let (shown_other, shown_out) = (self.show(&other), self.show(&out));
            let want = if matches!(method, "neg" | "bit_not") {
                format!("fn {method}(self) -> {shown_out}")
            } else {
                format!("fn {method}(self, other: {shown_other}) -> {shown_out}")
            };
            let name = self.variant_for(def, method, &other);
            let Some(sig) = self.methods.get(&def).and_then(|m| m.get(&name)).cloned() else {
                self.error(
                    span,
                    Code::TypeMismatch,
                    format!("`{ty}` says it implements `{iface}`, so it needs the method `{want}`"),
                );
                continue;
            };
            let params: Vec<Ty> = sig.params.iter().map(|p| self.inf.resolve(&p.ty)).collect();
            let fits = sig.has_self
                && match method {
                    "neg" | "bit_not" => params.is_empty(),
                    _ => params.len() == 1 && params[0] == self.inf.resolve(&other),
                }
                && self.inf.resolve(&sig.ret) == self.inf.resolve(&out);
            if !fits {
                self.error(
                    span,
                    Code::TypeMismatch,
                    format!("`{ty}.{method}` must be `{want}` for `{iface}` (spec 2.16)"),
                );
                continue;
            }
            let uses = sig
                .def
                .and_then(|d| self.fn_uses.get(&d))
                .is_some_and(|u| !u.is_empty());
            if sig.errors.is_some() || !sig.uses.is_empty() || uses {
                self.error(span, Code::Operators, format!("`{ty}.{method}` gives an operator, so it can't use capabilities (`uses`) or fail (`!`): an operator never touches the outside world or fails (spec 2.16)"));
            }
        }
        for (def, span) in both {
            let ty = self.res.defs[def].name.clone();
            self.error(span, Code::Operators, format!("`{ty}` has both `Comparable` and `Compare`, so `<` would have two meanings: keep one (spec 2.16)"));
        }
        let mut more: Vec<_> = self.more_impls.keys().copied().collect();
        more.sort();
        for (def, m) in more {
            if !matches!(m, "le" | "gt" | "ge") && !interface_of(m).is_empty() {
                self.check_impls_differ(def, m, interface_of(m), "on the right");
            }
        }
    }

    /// `a + b` (or `a < b`) with `a` of a program's own type: checks `b`,
    /// notes the call, and gives the result's type. `None` when `a` is not
    /// a program's own type.
    pub(crate) fn user_binary(&mut self, op: BinaryOp, l: &Expr, r: &Expr, lt: &Ty) -> Option<Ty> {
        // `a + b` on a `T: Add` (spec 2.16).
        if let Some(m) = method_of(op)
            && let Some(t) = self.param_binary(m, l, r, lt)
        {
            return Some(t);
        }
        let Ty::Adt(def, args) = self.inf.resolve(lt) else {
            return None;
        };
        // A distinct type compares as its value does, and has no
        // arithmetic (spec 2.21).
        if self.distinct.contains(&def) {
            if compare_method(op).is_some() {
                return None;
            }
            let ty = self.show(lt);
            self.error(l.span, Code::Operators, format!("a distinct type has no `{}`: work on `.value` and make a new one, as in `{ty}(n.value + 1)` (spec 2.21)", op.as_str()));
            self.value(r, None);
            return Some(Ty::Error);
        }
        let mut method = method_of(op)?;
        if let Some(m) = compare_method(op)
            && !self.operators.contains_key(&(def, "compare"))
            && self.operators.contains_key(&(def, m))
        {
            method = m;
        }
        let impls = self.impls(def, method);
        let Some((other, out, _)) = impls.first().cloned() else {
            let (ty, iface) = (self.show(lt), interface_of(method));
            let help = (self.library_operator(op, l, r, lt))
                .unwrap_or_else(|| format!("give it one by implementing `{iface}` (spec 2.16)"));
            self.error(
                l.span,
                Code::Operators,
                format!("`{ty}` has no `{}`: {help}", op.as_str()),
            );
            self.value(r, None);
            return Some(Ty::Error);
        };
        let subst = self.subst_of(def, &args);
        let key = (l.span.start, r.span.end);
        let out = if impls.len() == 1 {
            let other = self.inf.subst(&other, &subst);
            if self.whole_given(r, &other).is_none() {
                self.check_exactly(r, &other);
            }
            self.inf.subst(&out, &subst)
        } else {
            let got = self.value(r, None);
            let chosen = (self.choose_impl(&impls, &subst, &got))
                .or_else(|| self.float_impl(&impls, &subst, r));
            let Some(i) = chosen else {
                let (ty, shown) = (self.show(lt), self.show(&got));
                let takes = self.shown_impls(&impls, &subst);
                self.error(
                    r.span,
                    Code::TypeMismatch,
                    format!(
                        "`{ty}` has `{}` for {takes} on the right, and this is {} (spec 2.16)",
                        op.as_str(),
                        crate::op_impls::a_shown(&shown)
                    ),
                );
                return Some(Ty::Error);
            };
            let (o, out, _) = &impls[i];
            let name = self.variant_for(def, method, o);
            if name != method {
                self.chosen.insert(key, name);
            }
            self.inf.subst(out, &subst)
        };
        let name = (self.chosen.get(&key).cloned()).unwrap_or_else(|| method.to_string());
        self.check_wheres(def, &name, &subst, l.span);
        self.user_ops.insert(key, method);
        Some(if method == "compare" {
            Ty::Prim(Prim::Bool)
        } else {
            out
        })
    }

    /// `-a` (`method` is `neg`) or `~a` (`bit_not`) with `a` of a
    /// program's own type.
    pub(crate) fn user_unary(&mut self, method: &'static str, x: &Expr, t: &Ty) -> Option<Ty> {
        if let Some(t) = self.param_unary(method, x, t) {
            return Some(t);
        }
        let Ty::Adt(def, args) = self.inf.resolve(t) else {
            return None;
        };
        let Some((_, out, _)) = self.operators.get(&(def, method)).cloned() else {
            let (ty, iface) = (self.show(t), interface_of(method));
            let op = if method == "neg" { "-" } else { "~" };
            self.error(
                x.span,
                Code::Operators,
                format!("`{ty}` has no `{op}`: give it one by implementing `{iface}` (spec 2.16)"),
            );
            return Some(Ty::Error);
        };
        let subst = self.subst_of(def, &args);
        self.check_wheres(def, method, &subst, x.span);
        self.user_negs.insert((x.span.start, x.span.end));
        Some(self.inf.subst(&out, &subst))
    }

    /// `c += a` with `c` of a program's own type: `c = c.add(a)`, so the
    /// result must be `c`'s own type. Whether it was one.
    pub(crate) fn user_assign(
        &mut self,
        op: BinaryOp,
        target: &Expr,
        value: &Expr,
        t: &Ty,
    ) -> bool {
        let Some(result) = self.user_binary(op, target, value, t) else {
            return false;
        };
        if !matches!(result, Ty::Error) && self.inf.resolve(&result) != self.inf.resolve(t) {
            let (got, want) = (self.show(&result), self.show(t));
            self.error(target.span, Code::TypeMismatch, format!("`{}=` gives a `{got}` here, which can't be stored in this `{want}`: write `x = x {} v` into a new variable", op.as_str(), op.as_str()));
        }
        if let Some(m) = self.user_ops.remove(&(target.span.start, value.span.end)) {
            self.user_assigns
                .insert((target.span.start, value.span.end), m);
        }
        true
    }

    /// The right of `n op r` with `n` a number of type `lt`, and what
    /// `n op r` gives: as `check_expect`, but `2.0 * v` with `v` of a
    /// program's own type says to swap them; then an error's type, as
    /// what `2.0 * v` gives is unknown. A whole number written on either
    /// side of a float is one (spec 2.1).
    pub(crate) fn number_then_own(&mut self, op: BinaryOp, l: &Expr, r: &Expr, lt: Ty) -> Ty {
        use BinaryOp::*;
        let mixes = matches!(op, Add | Sub | Mul | Div | Rem | Pow);
        if mixes && self.whole_as_float(r, &lt).is_some() {
            self.note_power(op, l, &lt);
            return lt;
        }
        // `p + 1` on a range: the result is checked, not the 1 (spec 2.1).
        self.range_operand = matches!(self.inf.resolve(&lt), Ty::Prim(Prim::Ranged(..)))
            && crate::constants::const_int(r).is_some();
        self.note_beside(r);
        let hint = self.beside_left(l, &lt);
        let rt = self.value(r, hint.as_ref());
        self.range_operand = false;
        let lt = match mixes.then(|| self.whole_checked(l, &rt)).flatten() {
            Some(float) => {
                self.note_power(op, l, &float);
                float
            }
            None => lt,
        };
        // `1 + (r / 100.0)` with an error inside: what it gives isn't known.
        if written_number(l).is_some() && self.inf.resolve(&rt) == Ty::Error {
            return Ty::Error;
        }
        // `2 ** d`: a `Decimal` has no `**` on either side (1.8).
        let decimal = matches!(self.inf.resolve(&rt), Ty::Prim(p) if p.is_decimal());
        if op == Pow && decimal && !self.check_power(r, &rt) {
            return Ty::Error;
        }
        if self.fits(&rt, &lt, crate::fits::Flow::Value(r)) {
            return lt;
        }
        let own = match (self.inf.resolve(&rt), method_of(op)) {
            (Ty::Adt(def, _), Some(m)) => {
                self.operators.contains_key(&(def, m))
                    || compare_method(op).is_some_and(|c| self.operators.contains_key(&(def, c)))
            }
            _ => false,
        };
        if own {
            let (ty, op) = (self.show(&self.inf.shallow(&rt)), op.as_str());
            self.error(r.span, Code::Operators, format!("`{ty}` goes on the left of `{op}`: write `x {op} n`, not `n {op} x` (spec 2.16)"));
            return Ty::Error;
        }
        self.mismatch_beside(Beside::Operator(l, op), r, &lt, &rt);
        // Two number types: which one the result would be isn't known, so
        // no other message follows from it (13.6).
        match self.number_type(&lt).is_some() && self.number_type(&rt).is_some() {
            true => Ty::Error,
            false => lt,
        }
    }

    /// `a & b`, `a | b` or `~a` on a `Bool`: an error naming `and`, `or`
    /// or `not`, one name per job (spec 2.16). Whether it was one.
    pub(crate) fn bits_on_bool(&mut self, e: &Expr, t: &Ty, op: &str) -> bool {
        if self.inf.resolve(t) != Ty::Prim(Prim::Bool) {
            return false;
        }
        let word = match op {
            "&" => "and",
            "|" => "or",
            "~" => "not",
            _ => return false,
        };
        self.error(
            e.span,
            Code::Style,
            format!("`{op}` on a `Bool` is written `{word}` (spec 2.16)"),
        );
        true
    }
}
