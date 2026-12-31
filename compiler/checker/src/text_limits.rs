// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text with a limit, `String<max: n>` (spec 2.1, decision 0222): any
//! `String` may be given to one, and is checked while running where it is
//! given; a literal is checked here. The places to check, and the
//! `is_full()` calls, are noted by span for lowering and the interpreter.

use crate::checker::Checker;
use crate::ty::{Prim, SizeKind, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use std::collections::HashMap;

/// What a program does with a `String<max: n>` at a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextUse {
    /// The value at this span is given to one: it must fit.
    Fit,
    /// `target += part` on one, at the target's span: the joined text
    /// must fit.
    Append,
    /// `s.is_full()`, at the call's span.
    IsFull,
    /// `String<max: n>(x)` with an `x` that isn't text, at the call's
    /// start (`made_at`): the text made must fit.
    Made,
}

/// Where `TextUse::Made` is noted for the call at `span`: its own span is
/// for the place the text is then given to.
pub fn made_at(span: Span) -> (u32, u32) {
    (span.start, span.start)
}

/// Each place a `String<max: n>` is given text or asked `is_full()`,
/// by span, with its `n`.
#[derive(Default)]
pub(crate) struct Texts(pub(crate) HashMap<(u32, u32), (TextUse, Ty)>);

impl Checker<'_> {
    /// The `n` of `t`, when it is a `String<max: n>`.
    fn text_limit(&self, t: &Ty) -> Option<Ty> {
        match self.inf.shallow_keep(t) {
            Ty::Sized(base, SizeKind::Max, n)
                if matches!(self.inf.shallow(&base), Ty::Prim(Prim::String)) =>
            {
                Some(self.inf.shallow_keep(&n))
            }
            _ => None,
        }
    }

    /// Text `e`, of type `actual`, given where `expected` is a
    /// `String<max: n>`: a literal must fit now, other text is checked
    /// while running. `None` when `expected` isn't one or `e` isn't text.
    /// Where a `String<max: n>?` is expected, the text an optional holds
    /// is checked too (spec 2.7).
    pub(crate) fn text_fits(&mut self, e: &Expr, actual: &Ty, expected: &Ty) -> Option<bool> {
        let (mut actual, mut expected) = (actual.clone(), expected.clone());
        if let Ty::Optional(t) = self.inf.shallow_keep(&expected) {
            expected = *t;
            if let Ty::Optional(t) = self.inf.shallow_keep(&actual) {
                actual = *t;
            }
        }
        let (actual, expected) = (&actual, &expected);
        let n = self.text_limit(expected)?;
        if !matches!(self.inf.shallow(actual), Ty::Prim(Prim::String)) {
            return None;
        }
        let key = (e.span.start, e.span.end);
        // A number parameter nothing has said yet takes the limit of the
        // text given, or a literal's bytes, as a list's `n` does (2.9).
        let n = match n {
            Ty::Var(_) => {
                let given = (self.text_limit(actual)).or_else(|| literal_len(e).map(Ty::Num));
                if let Some(m) = given {
                    self.inf.unify(&n, &m);
                }
                self.inf.shallow_keep(&n)
            }
            n => n,
        };
        // A shorter limit always fits. It is noted all the same: a board
        // reads the limit where the text is given (spec 10.19).
        if let (Some(Ty::Num(m)), Ty::Num(k)) = (self.text_limit(actual), &n)
            && m <= *k
        {
            self.sizes.texts.0.insert(key, (TextUse::Fit, n));
            return Some(true);
        }
        if let (Some(len), Ty::Num(k)) = (literal_len(e), &n) {
            if len > *k {
                let shown = self.show(expected);
                self.error(
                    e.span,
                    Code::TypeMismatch,
                    format!("text of {len} bytes doesn't fit `{shown}` (spec 2.1)"),
                );
            }
            return Some(true);
        }
        self.sizes.texts.0.insert(key, (TextUse::Fit, n));
        Some(true)
    }

    /// Text `e`, of type `actual`, given where inline union `expected` has
    /// a `String<max: n>` and no other text: that member, or its optional,
    /// once `e` is checked as text given to it is.
    pub(crate) fn text_member(&mut self, e: &Expr, actual: &Ty, expected: &Ty) -> Option<Ty> {
        let members = self.union_inside(expected)?;
        let member = members.into_iter().find(|m| self.text_limit(m).is_some())?;
        let (text, optional) = match self.inf.shallow_keep(actual) {
            Ty::Optional(t) => (*t, true),
            t => (t, false),
        };
        if self.inf.resolve_keep(&text) == member {
            return None;
        }
        self.text_fits(e, &text, &member)?;
        Some(if optional {
            Ty::Optional(Box::new(member))
        } else {
            member
        })
    }

    /// `String<max: n>(x)`: `x` as text, which must fit as text given to
    /// a place of that type must. `None` for any other call.
    pub(crate) fn string_type_call(
        &mut self,
        name: &str,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        if name != "String" || generics.is_empty() {
            return None;
        }
        let string = Ty::Prim(Prim::String);
        let is_type = |g: &&TypeExpr| !matches!(g.kind, TypeKind::Num { .. });
        if let Some(g) = generics.iter().find(is_type) {
            self.error(
                g.span,
                Code::Arguments,
                "`String` takes no type: write `String<max: 24>` (spec 2.1)",
            );
            self.convert(Prim::String, args, span);
            return Some(string);
        }
        let nums: Vec<&TypeExpr> = generics.iter().collect();
        let made = self.sized_type(name, string, &nums);
        self.convert(Prim::String, args, span);
        if let ([a], Some(n)) = (args, self.text_limit(&made)) {
            let from = (self.expr_types.iter().rev())
                .find(|(at, _)| *at == a.value.span)
                .map(|(_, t)| self.inf.resolve_keep(t));
            let text = from.filter(|t| matches!(self.inf.shallow(t), Ty::Prim(Prim::String)));
            match text {
                Some(t) => {
                    self.text_fits(&a.value, &t, &made);
                }
                None => {
                    let at = made_at(span);
                    self.sizes.texts.0.insert(at, (TextUse::Made, n));
                }
            }
        }
        Some(made)
    }

    /// `target += part`, where `target`, of type `t`, may be a
    /// `String<max: n>`.
    pub(crate) fn note_text_append(&mut self, t: &Ty, target: Span) {
        if let Some(n) = self.text_limit(t) {
            let key = (target.start, target.end);
            self.sizes.texts.0.insert(key, (TextUse::Append, n));
        }
    }

    /// `s.is_full()` on a `String<max: n>` `s` of type `recv`: a `Bool`.
    pub(crate) fn text_is_full(
        &mut self,
        recv: &Ty,
        name: &Ident,
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        if name.name != "is_full" || !args.is_empty() {
            return None;
        }
        let n = self.text_limit(recv)?;
        let key = (span.start, span.end);
        self.sizes.texts.0.insert(key, (TextUse::IsFull, n));
        Some(Ty::Prim(Prim::Bool))
    }

    /// The places to check, settled now every type is known.
    pub(crate) fn settled_texts(&self) -> HashMap<(u32, u32), (TextUse, Ty)> {
        (self.sizes.texts.0.iter())
            .map(|(k, (u, t))| (*k, (*u, self.inf.resolve_keep(t))))
            .collect()
    }
}

/// How many bytes a text literal with no `{…}` has.
fn literal_len(e: &Expr) -> Option<i64> {
    let ExprKind::Str(parts) = &e.kind else {
        return None;
    };
    let mut len = 0;
    for p in parts {
        match p {
            StrPart::Text(t) => len += t.len() as i64,
            StrPart::Expr(_) => return None,
        }
    }
    Some(len)
}
