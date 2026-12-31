// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values written with another language's word (spec 13.6): `new User()`,
//! `lambda x: x + 1`, `function (x) { … }`.

use crate::parser::Parser;
use kavach_ast::{Code, Expr, ExprKind};
use kavach_lexer::TokenKind;

/// What to write for `typeof x`.
pub(crate) const NO_TYPEOF: &str = "Kavach has no `typeof`: a value's type is known when the program is checked; ask which type a union holds with `x is Int` (spec 2.15)";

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
            // `async () => …`; a call of the program's own `async` has no `=>`.
            "async" => match next {
                TokenKind::Ident => *self.nth(2) == TokenKind::FatArrow,
                TokenKind::LParen => {
                    (self.after_close(1)).is_some_and(|i| *self.nth(i) == TokenKind::FatArrow)
                }
                _ => false,
            },
            "typeof" => matches!(
                next,
                TokenKind::Ident | TokenKind::Int(_) | TokenKind::StrStart
            ),
            // A program's own `function(3)` is never followed by a block
            // in an argument or after `=`.
            "function" | "func" | "fun" => {
                *next == TokenKind::LParen
                    && self.function_block().is_some()
                    && matches!(
                        self.previous(),
                        Some(TokenKind::LParen | TokenKind::Comma | TokenKind::Eq)
                    )
            }
            _ => false,
        }
    }

    /// Where the block of `function (x) {` or `func(n int) int {` starts:
    /// a type's name may come before it.
    fn function_block(&self) -> Option<usize> {
        let mut at = self.after_close(1)?;
        while matches!(
            self.nth(at),
            TokenKind::Ident | TokenKind::Colon | TokenKind::Arrow
        ) {
            at += 1;
        }
        (*self.nth(at) == TokenKind::LBrace).then_some(at)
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
            "async" => {
                self.error_here(Code::NotKavach, "Kavach has no `async`: any function can wait, a lambda too, and `spawn` runs work at once (spec 9)");
                self.bump();
                return self.expr();
            }
            "typeof" => {
                self.error_here(Code::NotKavach, NO_TYPEOF);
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
                    "Kavach has no `{}`: write a lambda, `{} => …` (spec 3.3)",
                    self.text(),
                    shown_params(&self.parameter_names(1))
                );
                self.error_here(Code::NotKavach, message);
                let end = self
                    .function_block()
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
        if self.declares_agent(name) {
            return format!("`{name}` is an agent, so start one with `{name}.start()` (spec 8.8)");
        }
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
pub(crate) fn shown_params(names: &[&str]) -> String {
    match names {
        [one] => one.to_string(),
        _ => format!("({})", names.join(", ")),
    }
}
