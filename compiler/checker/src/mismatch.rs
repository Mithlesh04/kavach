// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Messages about a value that doesn't fit where it is used, and the
//! small helpers they share (split from `checker.rs`).

use crate::checker::Checker;
use crate::number_mismatch::Beside;
use crate::ty::Ty;
use kavach_ast::{Arg, Code, Expr, ExprKind, Span};
use kavach_resolver::DefId;
use std::collections::HashSet;

/// The calls told that their function gives no value.
#[derive(Default)]
pub(crate) struct Nothing {
    /// Each such call's function, and where the call is.
    told: Vec<(DefId, Span)>,
    /// The functions with no `->` whose last line is a value.
    no_arrow: HashSet<DefId>,
}

impl Checker<'_> {
    /// `print(w.close())`: `e`, of type `t`, goes where a value does, to
    /// `use` or `keep`, and a call of a function that gives none has none
    /// (spec 13.6). Gives `t`, or an error's type, so one mistake has one
    /// message.
    pub(crate) fn some_value(&mut self, e: &Expr, t: Ty, to: &str) -> Ty {
        if !matches!(self.inf.shallow(&t), Ty::Unit) {
            return t;
        }
        let what = self.describe(e);
        let here = if to == "use" { " here" } else { "" };
        if let Some(def) = self.called(e) {
            self.unions.nothing.told.push((def, e.span));
        }
        self.error(
            e.span,
            Code::NoValue,
            format!("{what} returns nothing, so there is no value to {to}{here}"),
        );
        Ty::Error
    }

    /// The value `e`, of type `t`, that a `const` or `let` keeps. One whose
    /// `written` type isn't a type is told at that type alone.
    pub(crate) fn kept_value(&mut self, e: &Expr, t: Ty, written: Option<&Ty>) -> Ty {
        match written {
            Some(Ty::Error) => t,
            _ => self.some_value(e, t, "keep"),
        }
    }

    /// The function call `e` calls, also under a `try`.
    fn called(&self, e: &Expr) -> Option<DefId> {
        match &e.kind {
            ExprKind::Try { expr, .. } => self.called(expr),
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Name(f) => self.res.uses.get(&f.span.start).copied(),
                ExprKind::Field { name, .. } => self.method_calls.get(&name.span.start).copied(),
                _ => None,
            },
            _ => None,
        }
    }

    /// An error about `e`, the last line of a function with no `->`.
    pub(crate) fn last_value_error(&mut self, e: &Expr, code: Code, message: String) {
        if code == Code::NoValue {
            self.unions.nothing.no_arrow.extend(self.current_fn);
        }
        self.error(e.span, code, message);
    }

    /// Once every body is checked: a function told to write its `->` gives
    /// a value then, so its calls have no mistake of their own (13.6).
    /// Types nothing decides are said only alone, too (`open_types.rs`).
    pub(crate) fn drop_no_value_repeats(&mut self) {
        self.forget_undecided();
        let nothing = std::mem::take(&mut self.unions.nothing);
        let again: Vec<Span> = (nothing.told.iter())
            .filter(|(def, _)| nothing.no_arrow.contains(def))
            .map(|(_, span)| *span)
            .collect();
        (self.errors).retain(|e| e.code != Code::NoValue || !again.contains(&e.span));
    }

    /// `names.map(n => print(n))`: `name` collects what its function
    /// gives, and this one gives nothing (spec 13.6, 14.2).
    pub(crate) fn nothing_collected(
        &mut self,
        name: &str,
        args: &[Arg],
        params: &[(String, Ty, bool)],
        ret: Ty,
    ) -> Ty {
        if !holds_nothing(&self.inf.resolve(&ret)) {
            return ret;
        }
        for (a, (_, p, _)) in args.iter().zip(params) {
            if let Ty::Fn(_, gives, _) = self.inf.shallow(p)
                && matches!(self.inf.shallow(&gives), Ty::Unit)
            {
                self.error(
                    a.value.span,
                    Code::NoValue,
                    format!("this function returns nothing, so `{name}` has no values to collect: to call it for each item, write `for_each` (spec 14.2)"),
                );
                return Ty::Error;
            }
        }
        ret
    }

    /// `mismatch` for `r`, which meets the value `beside` names, of type
    /// `lt`, in an operator, a comparison or an assignment.
    pub(crate) fn mismatch_beside(&mut self, beside: Beside, r: &Expr, lt: &Ty, rt: &Ty) {
        let Some(message) = self.numbers_apart(Some(beside), r, lt, rt, false) else {
            return self.mismatch(r, lt, rt);
        };
        // Whether a `Decimal` is in the expression isn't known yet.
        if let Some(exact) = self.numbers_apart(Some(beside), r, lt, rt, true)
            && exact != message
        {
            let advice = (r.span, message.clone(), exact);
            self.sizes.float_advice.push(advice);
        }
        self.note_call(r.span, r, Some(beside));
        self.error(r.span, Code::TypeMismatch, message)
    }

    pub(crate) fn mismatch(&mut self, e: &Expr, expected: &Ty, actual: &Ty) {
        if let Some((code, message)) = self.tensor_mismatch(expected, actual) {
            return self.error(e.span, code, message);
        }
        if let Some(message) = self.sized_mismatch(expected, actual) {
            return self.error(e.span, Code::CanFail, message);
        }
        if let Some(message) = self.inner_mismatch(e, expected, actual) {
            return self.error(e.span, Code::TypeMismatch, message);
        }
        if let Some((code, message)) = self.frozen_mismatch(e, expected, actual) {
            return self.error(e.span, code, message);
        }
        if let Some(message) = self.variants_mismatch(expected, actual) {
            return self.error(e.span, Code::TypeMismatch, message);
        }
        let (want, got) = (self.show(expected), self.show(actual));
        let (we, ga) = (self.inf.resolve(expected), self.inf.resolve(actual));
        if let Some(message) = self.numbers_apart(None, e, &we, &ga, false) {
            self.note_call(e.span, e, None);
            return self.error(e.span, Code::TypeMismatch, message);
        }
        if let Some(message) = self.secret_mismatch(&we, &ga, &want, &got) {
            return self.error(e.span, Code::Secret, message);
        }
        let (code, message) = match (&we, &ga, &e.kind) {
            (_, _, ExprKind::None) => (
                Code::TypeMismatch,
                format!(
                    "`{want}` can't hold `none`: write `{want}?` for a value that may be missing"
                ),
            ),
            (Ty::Prim(p), Ty::Prim(q), _) if p.is_numeric() && q.is_numeric() => (
                Code::TypeMismatch,
                format!(
                    "there are no implicit number conversions: expected `{want}`, found `{got}`; convert with `{want}({})`",
                    crate::number_advice::text(e)
                ),
            ),
            (Ty::Map(..), Ty::Unit, ExprKind::Block(b)) if b.stmts.is_empty() => (
                Code::NotKavach,
                format!(
                    "an empty dict is written `{{:}}` (spec 2.2): expected `{want}`, but this returns nothing"
                ),
            ),
            (_, Ty::Unit, _) => (
                Code::NoValue,
                format!("expected `{want}`, but this returns nothing"),
            ),
            (Ty::Fn(_, w, _), Ty::Fn(_, g, _), _)
                if matches!(**g, Ty::Result(..)) && !matches!(**w, Ty::Result(..)) =>
            {
                (
                    Code::CanFail,
                    format!(
                        "`{got}` can fail, so it doesn't fit `{want}`: handle the error inside it, or write `! ErrorType` in the function type (spec 3.4)"
                    ),
                )
            }
            (Ty::Builtin(a, x), Ty::Builtin(b, y), _)
                if *a == "Shared"
                    && *b == "Shared"
                    && matches!(x.first(), Some(Ty::Optional(t)) if Some(&**t) == y.first()) =>
            {
                (
                    Code::CannotChange,
                    format!(
                        "expected `{want}`, found `{got}`: every copy of a `Shared` sees one value, so its type can't change; make it as `{want}` from the start"
                    ),
                )
            }
            // A whole record doesn't fit a shape made from it (2.24).
            (Ty::Anon(fs, made), Ty::Adt(d, _), _)
                if made.0.as_ref().is_some_and(|m| m.record == Some(*d)) =>
            {
                (
                    Code::TypeMismatch,
                    self.whole_record(e, *d, fs, &want, &got),
                )
            }
            (Ty::List(_), Ty::Builtin("Stream", _), _) => (
                Code::TypeMismatch,
                format!(
                    "a `{got}` is not a list: write `.to_list()` to keep all of it in memory (spec 2.22)"
                ),
            ),
            _ if self.only_limits_differ(&we, &ga) => (
                Code::Capability,
                format!(
                    "expected `{want}`, found `{got}`: the `uses` limits of the functions in them don't fit, as a function may use only what its type's `uses` lists (spec 3.4)"
                ),
            ),
            _ => (
                Code::TypeMismatch,
                format!("expected `{want}`, found `{got}`"),
            ),
        };
        // An `Unknown` fits nowhere else until its type is checked (2.23).
        let message = message + &self.unknown_help(&ga, e, &want, "…");
        let message = message + &self.fit_help(e, &we, &ga);
        let message = match want == got {
            true => message + &self.modules_apart(&we, &ga),
            false => message,
        };
        self.error(e.span, code, message);
    }

    /// Two types of one name from different modules, which read alike in
    /// a message (`Screen` of `std.gpu` and of `std.system`): where each
    /// comes from.
    fn modules_apart(&self, want: &Ty, got: &Ty) -> String {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        adts(want, &mut a);
        adts(got, &mut b);
        let module = |d: usize| {
            let at = self.res.defs[d].span.map_or(0, |s| s.start);
            self.res.modules[self.res.module_at(at)].name.clone()
        };
        let mut notes: Vec<String> = Vec::new();
        for (x, y) in a.iter().flat_map(|x| b.iter().map(move |y| (*x, *y))) {
            let name = self.def_name(x);
            if x != y && name == self.def_name(y) {
                let note = format!(
                    "the `{name}` expected is `{}`'s, the one found is `{}`'s",
                    module(x),
                    module(y)
                );
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
        }
        match notes.is_empty() {
            true => String::new(),
            false => format!(" ({})", notes.join("; ")),
        }
    }

    /// Whether `expected` and `actual` are one type but for the `uses`
    /// limits of functions in them.
    fn only_limits_differ(&self, expected: &Ty, actual: &Ty) -> bool {
        (self.has_limit(expected) || self.has_limit(actual))
            && self.inf.clone().unify(actual, expected)
            && !self.limits_fit(actual, expected, crate::fits::Way::Out)
    }

    /// Whether `ty` carries no value worth keeping. A number literal's
    /// type, still open, is a value (spec 3.1, 3.7); only a type nothing
    /// has said anything about yet is not.
    pub(crate) fn is_nothing(&self, ty: &Ty) -> bool {
        match self.inf.shallow(ty) {
            Ty::Unit | Ty::Never | Ty::Error => true,
            Ty::Var(v) => self.inf.kind(v) == crate::infer::VarKind::Any,
            _ => false,
        }
    }

    /// `the call to add`-style description of an expression, for messages.
    pub(crate) fn describe(&self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Call { callee, .. } => match &callee.kind {
                ExprKind::Name(id) => format!("`{}`", id.name),
                ExprKind::Field { name, .. } => format!("`{}`", name.name),
                _ => "this call".to_string(),
            },
            ExprKind::Try { expr, .. } => self.describe(expr),
            _ => "this".to_string(),
        }
    }
}

/// The records, unions and other declared types in `ty`, at any depth.
pub(crate) fn adts(ty: &Ty, out: &mut Vec<usize>) {
    match ty {
        Ty::Adt(d, ts) => {
            out.push(*d);
            ts.iter().for_each(|t| adts(t, out));
        }
        Ty::List(t) | Ty::Set(t) | Ty::Optional(t) | Ty::Range(t) => adts(t, out),
        Ty::Sized(t, ..) | Ty::Frozen(t, ..) | Ty::Variants(t, ..) => adts(t, out),
        Ty::Map(k, v) | Ty::Result(k, v) => {
            adts(k, out);
            adts(v, out);
        }
        Ty::Tuple(ts) | Ty::Union(ts) | Ty::Builtin(_, ts) => ts.iter().for_each(|t| adts(t, out)),
        Ty::Fn(ps, r, _) => {
            ps.iter().for_each(|t| adts(t, out));
            adts(r, out);
        }
        Ty::Anon(fs, _) => fs.iter().for_each(|(_, t)| adts(t, out)),
        _ => {}
    }
}

/// Whether `t` is a collection or a stream of nothing at all.
fn holds_nothing(t: &Ty) -> bool {
    match t {
        Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Map(_, x) => {
            **x == Ty::Unit || holds_nothing(x)
        }
        // `for_each` with a function that can fail gives nothing itself.
        Ty::Result(x, _) => holds_nothing(x),
        Ty::Builtin("Stream", xs) => xs.contains(&Ty::Unit),
        _ => false,
    }
}
