// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What the checker knows of `std.tensor` (spec 14.33, decision 0136):
//!
//! - a tensor holds numbers or `Bool`s, so `Tensor<String>` is an error;
//! - `Tensor<U>(t)` converts each number, as `U(x)` converts one; the
//!   driver calls the tensor's own `converted<U>()` for it;
//! - a number given as an argument where a `Tensor<T>` is asked for is a
//!   tensor of shape `[]`: `tensor.where(t < 0.0, 0.0, t)`;
//! - NumPy's names for its methods are errors that name Kavach's.

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

impl Checker<'_> {
    /// `Tensor` of `std.tensor`, when the program has it.
    pub(crate) fn tensor_def(&self) -> Option<DefId> {
        self.res.std_type("Tensor")
    }

    /// Whether `t` is a number type, or a type parameter bound to one.
    fn is_number(&self, t: &Ty) -> bool {
        match self.inf.resolve(t) {
            Ty::Prim(p) => p.is_numeric(),
            t @ Ty::Param(_) => self.number_param(&t, false),
            _ => false,
        }
    }

    /// `Tensor<U>(t)`: the converted tensor's type, or `None` when the call
    /// is not one (a tensor made from its fields).
    pub(crate) fn tensor_conversion(
        &mut self,
        def: DefId,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        if self.tensor_def() != Some(def) {
            return None;
        }
        let [a] = args else {
            return None;
        };
        if a.name.is_some() {
            return None;
        }
        // `Tensor<Float, dims: 2>(t)` checks the shape (spec 14.33).
        if (generics.iter()).any(|g| matches!(g.kind, TypeKind::Num { .. })) {
            return Some(self.tensor_fit(generics, &a.value, span));
        }
        let [g] = generics else {
            return None;
        };
        let to = self.lower(g, None);
        let got = self.value(&a.value, None);
        let from = match self.inf.resolve(&got) {
            Ty::Adt(d, targs) if d == def => targs.first().cloned().unwrap_or(Ty::Error),
            Ty::Error => return Some(Ty::Error),
            other => {
                let shown = self.show(&other);
                self.error(
                    a.value.span,
                    Code::TypeMismatch,
                    format!(
                        "`Tensor<U>(t)` converts a tensor's numbers, and this is {} (spec 14.33)",
                        crate::op_impls::a_shown(&shown)
                    ),
                );
                return Some(Ty::Error);
            }
        };
        for t in [&from, &to] {
            if !self.is_number(t) && !matches!(self.inf.resolve(t), Ty::Var(_) | Ty::Error) {
                let shown = self.show(t);
                self.error(span, Code::TypeMismatch, format!("`Tensor<U>(t)` converts numbers, as `U(x)` does, and `{shown}` is not a number type (`T: Number`, spec 14.33)"));
            }
        }
        self.tensor_casts.insert((span.start, span.end));
        Some(Ty::Adt(def, vec![to]))
    }

    /// A number given where a `Tensor<T>` is asked for, as an argument: a
    /// tensor of shape `[]` holding it. Whether it was one.
    pub(crate) fn number_as_tensor(&mut self, arg: &Expr, actual: &Ty, want: &Ty) -> bool {
        let Some(def) = self.tensor_def() else {
            return false;
        };
        let Ty::Adt(d, targs) = self.inf.resolve(want) else {
            return false;
        };
        let item = match (d == def, targs.first()) {
            (true, Some(item)) => item.clone(),
            _ => return false,
        };
        let a = self.inf.resolve(actual);
        let plain = match &a {
            Ty::Prim(_) | Ty::Param(_) => true,
            Ty::Var(v) => self.inf.kind(*v) != VarKind::Any,
            _ => false,
        };
        if !plain {
            return false;
        }
        let before = self.inf.clone();
        if !self.inf.unify(&a, &item) {
            self.inf = before;
            return false;
        }
        self.as_tensors
            .insert((arg.span.start, arg.span.end), Ty::Adt(def, vec![item]));
        true
    }

    /// Each `Tensor<X>` the program uses holds numbers or `Bool`s: one
    /// error for each other item type, where it is first seen.
    pub(crate) fn check_tensor_items(&mut self) {
        let Some(def) = self.tensor_def() else {
            return;
        };
        let mut seen: Vec<(Span, Ty)> = Vec::new();
        let mut found: Vec<(Span, Ty)> = Vec::new();
        for (span, t) in self.expr_types.iter().chain(&self.written_tensors) {
            seen.clear();
            self.tensors_in(&self.inf.resolve(t), def, &mut seen);
            found.extend(seen.drain(..).map(|(_, x)| (*span, x)));
        }
        found.sort_by_key(|(s, _)| (s.start, s.end));
        let mut told: Vec<String> = Vec::new();
        for (span, item) in found {
            let shown = self.show(&item);
            // `tensor.zeros<String>(…)`: its `Number` bound refused the
            // type already (`not_a_number`); one mistake, one message.
            let refused = format!("this is `{shown}`");
            if told.contains(&shown) || self.errors.iter().any(|e| e.message.contains(&refused)) {
                continue;
            }
            told.push(shown.clone());
            if matches!(item, Ty::Prim(Prim::Ranged(..))) {
                self.error(span, Code::TypeMismatch, format!("a tensor's items have no range, so `Tensor<{shown}>` is not a type: arithmetic on items would leave it. Use `Tensor<Int>` (spec 14.33)"));
                continue;
            }
            if matches!(item, Ty::Prim(Prim::Places(..))) {
                self.error(span, Code::TypeMismatch, format!("a tensor of fixed places, `Tensor<{shown}>`, is not built yet: its items would not be rounded. Use `Tensor<Decimal>`, and convert each number with `Decimal(x)` (spec 14.33)"));
                continue;
            }
            self.error(span, Code::TypeMismatch, format!("a tensor holds numbers or `Bool`s, so `Tensor<{shown}>` is not a type: its item type is a number type (`T: Number`) or `Bool` (spec 14.33)"));
        }
    }

    /// The item types of the tensors in `t` that are neither numbers nor
    /// `Bool`, numbers with a range, which arithmetic would leave, or
    /// ones with fixed places, which it would not round.
    fn tensors_in(&self, t: &Ty, def: DefId, out: &mut Vec<(Span, Ty)>) {
        match t {
            Ty::Adt(d, args) => {
                if *d == def
                    && let Some(item) = args.first()
                {
                    let item = self.inf.resolve(item);
                    let fine = match &item {
                        Ty::Prim(Prim::Ranged(..) | Prim::Places(..)) => false,
                        Ty::Prim(p) => p.is_numeric() || *p == Prim::Bool,
                        Ty::Param(_) | Ty::Var(_) | Ty::Error | Ty::Never => true,
                        _ => false,
                    };
                    if !fine {
                        out.push((Span::new(0, 0), item));
                    }
                }
                for a in args {
                    self.tensors_in(&self.inf.resolve(a), def, out);
                }
            }
            Ty::List(x) | Ty::Optional(x) | Ty::Set(x) => {
                self.tensors_in(&self.inf.resolve(x), def, out)
            }
            Ty::Tuple(xs) => xs
                .iter()
                .for_each(|x| self.tensors_in(&self.inf.resolve(x), def, out)),
            _ => {}
        }
    }

    /// `tensor.from_bytes<T>(b, shape)` or `tensor.view_bytes<T>(b, shape)`,
    /// when `name` names one of them in `std.tensor`: `T` written, a number
    /// of fixed size, as for `b.as_list<T>()` (spec 14.33, 2.13).
    pub(crate) fn check_from_bytes(&mut self, name: &Ident, generics: &[TypeExpr], span: Span) {
        let Some(def) = self.res.def_at(name.span.start) else {
            return;
        };
        let in_tensor =
            |s: Span| self.res.modules[self.res.module_at(s.start)].name == "std.tensor";
        if def.kind != kavach_resolver::DefKind::Fn
            || !matches!(def.name.as_str(), "from_bytes" | "view_bytes")
            || !def.span.is_some_and(in_tensor)
        {
            return;
        }
        let what = format!("tensor.{}", def.name);
        let how = format!("{what}<Float32>(b, shape)");
        self.fixed_number(generics, span, &what, &how);
    }

    /// Whether `def` is `tensor.of`, which makes one dimension.
    fn is_tensor_of(&self, def: DefId) -> bool {
        let d = &self.res.defs[def];
        let in_tensor =
            |s: Span| self.res.modules[self.res.module_at(s.start)].name == "std.tensor";
        d.name == "of" && d.span.is_some_and(in_tensor)
    }

    /// `tensor.of(numbers, shape: [2, 2])`, as other libraries take one:
    /// an error that shows Kavach's way (spec 14.33).
    pub(crate) fn tensor_given_a_shape(&mut self, def: DefId, args: &[Arg]) -> bool {
        let [_, shape] = args else {
            return false;
        };
        let list = matches!(shape.value.kind, ExprKind::List(_));
        let named = shape.name.as_ref().is_some_and(|n| n.name == "shape");
        if !self.is_tensor_of(def) || !(named || shape.name.is_none() && list) {
            return false;
        }
        for a in args {
            self.infer(&a.value, None);
        }
        let sizes = match &shape.value.kind {
            ExprKind::List(items) => (items.iter())
                .map(|x| match x.kind {
                    ExprKind::Int(n) => Some(n.to_string()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>(),
            _ => None,
        };
        let written = sizes.map_or("[…]".to_string(), |s| format!("[{}]", s.join(", ")));
        self.error(shape.value.span, Code::NotKavach, format!("`tensor.of` makes a tensor of one dimension: give it a shape with `tensor.of(…).reshape({written})` (spec 14.33)"));
        true
    }

    /// `tensor.of([[1, 2], [3, 4]])`, as NumPy writes a table of rows: an
    /// error that names `of_rows` (spec 14.33). `given` is the call's type.
    pub(crate) fn tensor_of_lists(&mut self, def: DefId, given: Ty, args: &[Arg]) -> Ty {
        if !self.is_tensor_of(def) {
            return given;
        }
        let Ty::Adt(_, items) = self.inf.resolve(&given) else {
            return given;
        };
        let Some(Ty::List(row)) = items.first().map(|t| self.inf.resolve(t)) else {
            return given;
        };
        let how = match self.inf.resolve(&row) {
            Ty::List(_) => {
                "for more dimensions than two, write `tensor.of(numbers).reshape([…])`, with the numbers in one list"
            }
            _ => "for a list of rows, write `tensor.of_rows(…)`",
        };
        let at = args.first().map_or(Span::new(0, 0), |a| a.value.span);
        self.error(at, Code::NotKavach, format!("`tensor.of` takes the numbers of one dimension, not lists of them: {how} (spec 14.33)"));
        Ty::Error
    }

    /// `t.sum(axis: -1)`: a written negative axis is an error, as
    /// `xs[-1]` is (spec 14.33, 2.19).
    pub(crate) fn check_written_axis(&mut self, def: DefId, args: &[Arg]) {
        if self.tensor_def() != Some(def) {
            return;
        }
        for a in args {
            if a.name.as_ref().is_some_and(|n| n.name == "axis")
                && let ExprKind::Unary(UnaryOp::Neg, x) = &a.value.kind
                && matches!(x.kind, ExprKind::Int(_))
            {
                self.error(a.value.span, Code::Literal, "axes count from 0, and a written negative axis is not one: the last axis is `t.dims() - 1` (spec 14.33)");
            }
        }
    }

    /// Kavach's name for a NumPy name used on a tensor (spec 14.33).
    pub(crate) fn numpy_name(&self, recv: &Ty, name: &str) -> Option<&'static str> {
        let Ty::Adt(d, _) = self.inf.resolve(recv) else {
            return None;
        };
        if Some(d) != self.tensor_def() {
            return None;
        }
        Some(match name {
            "ndim" | "rank" => "dims()",
            "size" | "length" => "len()",
            "clip" => "clamp(lo, hi)",
            "astype" => "Tensor<U>(t)",
            "T" => "transpose()",
            "dot" => "a @ b",
            "tolist" => "items",
            "scale" => "t * k",
            "product" => "matmul(b, fast: true)",
            _ => return None,
        })
    }
}

/// NumPy's and PyTorch's names for a function of `std.tensor` whose
/// Kavach name differs (spec 14.33): `tensor.concat` is a `not-kavach`
/// error that names `tensor.concatenate`.
pub(crate) fn numpy_function(module: &str, name: &str) -> Option<String> {
    let kavach = match (module, name) {
        ("tensor", "concat" | "cat") => "concatenate",
        ("tensor", "identity") => "eye",
        _ => return None,
    };
    Some(format!(
        "`tensor.{name}` is another library's name: Kavach's is `tensor.{kavach}` (spec 14.33)"
    ))
}
