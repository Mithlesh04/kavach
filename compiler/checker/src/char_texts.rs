// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text of one character written where a `Char` is expected is that
//! `Char` (spec 2.1, decision 0295): `s[0] == "h"` is `s[0] == 'h'`. The
//! checker notes each one, and the program then holds the `Char` in its
//! place (`as_chars`), so no later stage sees the text.

use crate::checker::Checker;
use crate::number_mismatch::Beside;
use crate::ty::{Prim, Ty};
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::*;
use std::collections::HashSet;

const CHAR: Ty = Ty::Prim(Prim::Char);

/// The one character of a text written out whole, with no `{…}`.
fn one_char(e: &Expr) -> Option<char> {
    let ExprKind::Str(parts) = &e.kind else {
        return None;
    };
    let [StrPart::Text(text)] = parts.as_slice() else {
        return None;
    };
    let mut chars = text.chars();
    chars.next().filter(|_| chars.next().is_none())
}

impl Checker<'_> {
    /// Notes `e` as the `Char` it is, when it is text of one character
    /// and a `Char`, or one that may be missing, is expected.
    pub(crate) fn char_text(&mut self, e: &Expr, expected: &Ty) -> bool {
        if one_char(e).is_none() {
            return false;
        }
        let expected = match self.inf.shallow(expected) {
            Ty::Optional(inner) => self.inf.shallow(&inner),
            t => t,
        };
        if expected != CHAR {
            return false;
        }
        self.unions.char_texts.insert((e.span.start, e.span.end));
        self.expr_types.push((e.span, CHAR));
        true
    }

    /// `left op right` with text `left`: `right`, read with `left`'s type
    /// `t`, and the type the two compare as. `"a" <= c` compares `Char`s
    /// when `c` is one.
    pub(crate) fn read_beside(&mut self, l: Beside, left: &Expr, right: &Expr, t: &Ty) -> Ty {
        if one_char(left).is_none() || self.inf.shallow(t) != Ty::Prim(Prim::String) {
            return self.expect_read(l, right, t);
        }
        let found = self.value(right, Some(t));
        if self.inf.shallow(&found) == CHAR {
            self.char_text(left, &CHAR);
            return CHAR;
        }
        if !self.fits(&found, t, crate::fits::Flow::Value(right)) {
            self.mismatch(right, t, &found);
        }
        t.clone()
    }

    /// Why text `e` isn't a `Char`: how many characters it has, with
    /// their code points when they may look like fewer (`é` written as
    /// `e` and an accent, a family of emoji).
    pub(crate) fn not_one_char(e: &Expr) -> String {
        let text = match &e.kind {
            ExprKind::Str(parts) => match parts.as_slice() {
                [] => "",
                [StrPart::Text(text)] => text.as_str(),
                _ => return String::new(),
            },
            _ => return String::new(),
        };
        let points: Vec<String> = (text.chars().take(8))
            .map(|c| format!("U+{:04X}", u32::from(c)))
            .collect();
        let listed = match text.is_ascii() || points.len() == 8 {
            true => String::new(),
            false => format!(" ({})", points.join(" ")),
        };
        match text.chars().count() {
            0 => ": a `Char` is one character, and this text is empty (spec 2.1)".to_string(),
            n => format!(": a `Char` is one character, and this text has {n}{listed} (spec 2.1)"),
        }
    }
}

/// Each text of `file` at a span of `texts` made the `Char` it is.
pub(crate) fn as_chars(file: &mut File, texts: &HashSet<(u32, u32)>) {
    if !texts.is_empty() {
        walk_file(&mut AsChars { texts }, file);
    }
}

struct AsChars<'t> {
    texts: &'t HashSet<(u32, u32)>,
}

impl VisitMut for AsChars<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let Some(c) = one_char(e)
            && self.texts.contains(&(e.span.start, e.span.end))
        {
            e.kind = ExprKind::Char(c);
            return;
        }
        walk_expr(self, e);
    }
}
