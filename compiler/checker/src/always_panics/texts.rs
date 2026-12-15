// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text the compiler knows (spec 1.8, 2.1): a literal, a template of
//! known values, known text joined with `+`, and a variable set to one.
//! Known text too long for the `String<max: n>` it is given to always
//! panics, as a character past its end does.

use super::{Holds, Known};
use crate::text_limits::TextUse;
use crate::ty::{Prim, Ty};
use kavach_ast::*;

/// The longest known text kept, in bytes.
const MOST: usize = 10_000;

impl Known<'_, '_> {
    /// The text of `e` when the compiler knows it.
    pub(super) fn text(&self, e: &Expr) -> Option<String> {
        let text = match &e.kind {
            ExprKind::Str(parts) => {
                let mut out = String::new();
                for p in parts {
                    match p {
                        StrPart::Text(t) => out.push_str(t),
                        StrPart::Expr(x) => out.push_str(&self.printed(x)?),
                    }
                }
                out
            }
            ExprKind::Binary(BinaryOp::Add, l, r) => self.text(l)? + &self.text(r)?,
            ExprKind::Name(id) => {
                let d = self.checker.res.uses.get(&id.span.start)?;
                match self.consts.get(d).or_else(|| self.lets.get(d))? {
                    Holds::Text(t) => t.clone(),
                    _ => return None,
                }
            }
            _ => return None,
        };
        (text.len() <= MOST).then_some(text)
    }

    /// What `{x}` writes in a template, for known text, a whole number, a
    /// `Bool` and a `Char`.
    fn printed(&self, x: &Expr) -> Option<String> {
        match &x.kind {
            ExprKind::Bool(b) => Some(b.to_string()),
            ExprKind::Char(c) => Some(c.to_string()),
            _ => match self.text(x) {
                Some(t) => Some(t),
                None => self.whole(x).and(self.value(x)).map(|n| n.to_string()),
            },
        }
    }

    /// The limit of the `String<max: n>` at `span` that is used as `kind`.
    fn text_max(&self, span: Span, kind: TextUse) -> Option<i64> {
        let (used, n) = self.checker.sizes.texts.0.get(&(span.start, span.end))?;
        match self.checker.inf.resolve_keep(n) {
            Ty::Num(n) if *used == kind => Some(n),
            _ => None,
        }
    }

    /// Known text `e` given to a `String<max: n>` that it doesn't fit.
    pub(super) fn text_given(&mut self, e: &Expr) {
        if let Some(max) = self.text_max(e.span, TextUse::Fit)
            && let Some(text) = self.text(e)
        {
            self.too_long(e.span, &text, max);
        }
    }

    /// `line += part`, `line` and `part` known text: what `line` holds
    /// now, or an error when its type's limit is passed.
    pub(super) fn text_appended(&mut self, s: &Stmt, line: &Expr, part: &Expr) -> Option<Holds> {
        let text = self.text(line)? + &self.text(part)?;
        match self.text_max(line.span, TextUse::Append) {
            Some(max) if self.too_long(s.span, &text, max) => None,
            _ => (text.len() <= MOST).then_some(Holds::Text(text)),
        }
    }

    fn too_long(&mut self, span: Span, text: &str, max: i64) -> bool {
        let long = i64::try_from(text.len()).is_ok_and(|n| n > max);
        if long {
            let why = format!(
                "this always panics: text of {} bytes doesn't fit String<max: {max}> (spec 2.1)",
                text.len()
            );
            self.errors.push((span, why));
        }
        long
    }

    /// `s[i]` with known text and an `i` past its characters (spec 2.19).
    pub(super) fn text_index(&mut self, e: &Expr, base: &Expr, index: &Expr) {
        let string = matches!(
            self.types.get(&(base.span.start, base.span.end)),
            Some(Ty::Prim(Prim::String))
        );
        if !string {
            return;
        }
        let (Some(text), Some(i)) = (self.text(base), self.value(index)) else {
            return;
        };
        let n = text.chars().count();
        if !super::lists::inside(&i, n) {
            let characters = if n == 1 { "character" } else { "characters" };
            let why = format!(
                "this always panics: index {i} is out of range: the text has {n} {characters} (spec 2.19)"
            );
            self.errors.push((e.span, why));
        }
    }
}
