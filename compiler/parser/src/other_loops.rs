// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Loops as other languages write them (spec 4.4, 13.6): `for k, v in d`,
//! `for x of xs`, `for (const x of xs)`, and a block after a `:`.

use crate::parser::Parser;
use kavach_ast::{Code, Pattern, PatternKind};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// A loop's pattern and the `in` after it. `for k, v in d` is refused,
    /// and read as `for (k, v) in d`; `for x of xs` as `for x in xs`.
    pub(crate) fn loop_names(&mut self) -> Pattern {
        let start = self.span();
        let mut pattern = self.pattern();
        let several = self.at(&TokenKind::Comma);
        if several {
            let mut items = vec![pattern];
            while self.eat(&TokenKind::Comma) {
                items.push(self.pattern());
            }
            pattern = Pattern {
                kind: PatternKind::Tuple(items),
                span: self.span_from(start),
            };
        }
        let of = self.at_word("of");
        if several || of {
            let names = pattern.span.text(self.src);
            let over = self.looped_over(1);
            let message = match several {
                true => format!(
                    "a loop's names go in brackets: write `for ({names}) in {over} (spec 4.4)"
                ),
                false => format!(
                    "Kavach's loop has `in`, not `of`: write `for {names} in {over} (spec 4.4)"
                ),
            };
            self.error(start, Code::NotKavach, message);
        }
        if of {
            self.bump();
        } else {
            self.expect_kw(Keyword::In);
        }
        pattern
    }

    /// What the loop goes over, from the token `from` places ahead up to
    /// the loop's block, as Kavach writes it; then a backtick, and the
    /// module it needs.
    fn looped_over(&self, from: usize) -> String {
        let end = self.loop_end(from);
        if end == from {
            return "xs`".to_string();
        }
        // `name(…)`, to the end.
        let call = |at: usize| {
            *self.nth(at + 1) == TokenKind::LParen && self.after_close(at + 1) == Some(end)
        };
        let word = self.nth_text(from);
        if word == "enumerate" && call(from) && end > from + 3 && !self.declares(word) {
            let comma = (from + 2..end - 1).find(|i| *self.nth(*i) == TokenKind::Comma);
            let list = self.written(from + 2, comma.unwrap_or(end - 1));
            let list = match list.strip_suffix(".items()") {
                Some(dict) => format!("{dict}.to_list()"),
                None => list.to_string(),
            };
            return format!("{list}.enumerate()`");
        }
        if word == "zip" && call(from) && !self.declares(word) {
            let pairs = self.written(from, end);
            return format!("collections.{pairs}`, after `use std.collections`");
        }
        if word == "Object" && self.nth_text(from + 2) == "entries" && call(from + 2) {
            return format!("{}`", self.written(from + 4, end - 1));
        }
        // `d.items()` and `xs.entries()`.
        if end > from + 4 && *self.nth(end - 4) == TokenKind::Dot && call(end - 3) {
            let base = self.written(from, end - 4);
            match self.nth_text(end - 3) {
                "items" if !self.declares("items") => return format!("{base}`"),
                "entries" if !self.declares("entries") => return format!("{base}.enumerate()`"),
                _ => {}
            }
        }
        format!("{}`", self.written(from, end))
    }

    /// The place of the token that ends what the loop goes over.
    fn loop_end(&self, from: usize) -> usize {
        let mut end = from;
        let mut depth = 0usize;
        loop {
            match self.nth(end) {
                TokenKind::Newline | TokenKind::Eof => return end,
                TokenKind::LBrace | TokenKind::Colon | TokenKind::RParen if depth == 0 => {
                    return end;
                }
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    depth = depth.saturating_sub(1)
                }
                _ => {}
            }
            end += 1;
        }
    }

    /// At `for (`: JavaScript's `for (const x of xs)` and `for (const k in
    /// d)`, whose `of` or `in` is inside the brackets.
    pub(crate) fn for_of_in_parens(&self) -> Option<String> {
        let close = self.after_close(1)? - 1;
        let first = match self.nth(2) {
            TokenKind::Keyword(Keyword::Let | Keyword::Const | Keyword::Var) => 3,
            _ => 2,
        };
        // Past the names: one, or several in brackets.
        let at = match self.nth(first) {
            TokenKind::Ident => first + 1,
            TokenKind::LBracket | TokenKind::LParen => self.after_close(first)?,
            _ => return None,
        };
        let word = self.nth_text(at);
        if at >= close || !matches!(word, "of" | "in") {
            return None;
        }
        let names = (first..at)
            .filter(|i| *self.nth(*i) == TokenKind::Ident)
            .map(|i| self.nth_text(i))
            .collect::<Vec<_>>()
            .join(", ");
        let names = match (word, at - first) {
            // JavaScript's `in` gives an object's keys.
            ("in", 1) => format!("({names}, _)"),
            (_, 1) => names,
            _ => format!("({names})"),
        };
        let over = self.looped_over(at + 1);
        Some(format!(
            "Kavach has no `for (… {word} …)`: write `for {names} in {over} (spec 4.4)"
        ))
    }

    /// At the `:` Python writes before a block: refused. Whether it was
    /// one.
    pub(crate) fn colon_block(&mut self) -> bool {
        if !self.at(&TokenKind::Colon) {
            return false;
        }
        self.error_here(
            Code::NotKavach,
            "a block goes in braces: write `{` here, and `}` on a line after the block (spec 1.1)",
        );
        self.bump();
        true
    }
}
