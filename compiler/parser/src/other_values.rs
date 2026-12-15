// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values written with another language's word (spec 13.6): `new User()`,
//! `lambda x: x + 1`, `function (x) { … }`.

use crate::parser::Parser;
use kavach_ast::{Code, Expr, ExprKind};
use kavach_lexer::TokenKind;

impl Parser<'_> {
    /// Whether a value starts here with another language's word.
    pub(crate) fn at_other_value(&self) -> bool {
        let next = self.nth(1);
        match self.text() {
            "new" => {
                *next == TokenKind::Ident
                    && matches!(
                        self.nth(2),
                        TokenKind::LParen | TokenKind::Lt | TokenKind::Dot
                    )
                    && self.nth_text(1).starts_with(char::is_uppercase)
            }
            "lambda" => {
                *next == TokenKind::Ident
                    && matches!(self.nth(2), TokenKind::Colon | TokenKind::Comma)
            }
            // A program's own `function(3)` is never followed by a block
            // in an argument or after `=`.
            "function" => {
                *next == TokenKind::LParen
                    && self.block_follows(1)
                    && matches!(
                        self.previous(),
                        Some(TokenKind::LParen | TokenKind::Comma | TokenKind::Eq)
                    )
            }
            _ => false,
        }
    }

    /// Refuses the word, and reads on past it.
    pub(crate) fn other_value(&mut self) -> Expr {
        let start = self.span();
        match self.text() {
            "new" => {
                let message = format!("Kavach has no `new`: {}", self.made(self.nth_text(1)));
                self.error_here(Code::NotKavach, message);
                self.bump();
                return self.primary();
            }
            "lambda" => {
                let mut colon = 2;
                while matches!(self.nth(colon), TokenKind::Comma | TokenKind::Ident) {
                    colon += 1;
                }
                let names: Vec<&str> = (1..colon)
                    .filter(|i| *self.nth(*i) == TokenKind::Ident)
                    .map(|i| self.nth_text(i))
                    .collect();
                let message = format!(
                    "Kavach has no `lambda`: write `{} => …` (spec 3.3)",
                    shown_params(&names)
                );
                self.error_here(Code::NotKavach, message);
                self.go_back(self.position() + colon);
                if self.eat(&TokenKind::Colon) {
                    return self.expr();
                }
            }
            _ => {
                let message = format!(
                    "Kavach has no `function`: write a lambda, `{} => …` (spec 3.3)",
                    shown_params(&self.parameter_names(1))
                );
                self.error_here(Code::NotKavach, message);
                let end = self
                    .after_close(1)
                    .and_then(|block| self.after_close(block));
                self.go_back(self.position() + end.unwrap_or(1));
            }
        }
        Expr {
            kind: ExprKind::Error,
            span: self.span_from(start),
        }
    }

    /// How Kavach makes what `new name()` makes.
    fn made(&self, name: &str) -> String {
        let built_in = match name {
            "Map" | "Object" => "an empty dict is written `{:}` (spec 2.2)",
            "Array" => "an empty list is written `[]` (spec 2.2)",
            "Set" => "a set is written `Set.of(1, 2)` (spec 2.2)",
            "Date" => "write `time.now()`, after `use std.time` (spec 14.4)",
            _ => "",
        };
        if !built_in.is_empty() && !self.declares(name) {
            return built_in.to_string();
        }
        format!("write `{name}(…)`, with each field by its name, as in `{name}(id: 1)` (spec 2.4)")
    }
}

/// `x` or `(a, b)`, a lambda's parameters.
fn shown_params(names: &[&str]) -> String {
    match names {
        [one] => one.to_string(),
        _ => format!("({})", names.join(", ")),
    }
}
