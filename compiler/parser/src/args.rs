// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call's arguments (spec 3.2).

use crate::parser::Parser;
use kavach_ast::{Arg, Code, Expr, ExprKind, Ident, Span, SpawnKind};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// `(a, name: b, .field > 2)`. Positional arguments come first (spec 3.2).
    pub(crate) fn args(&mut self) -> Vec<Arg> {
        self.bump();
        let mut args: Vec<Arg> = Vec::new();
        while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
            let start = self.span();
            let name = match self.nth(1) {
                TokenKind::Colon | TokenKind::Eq if self.at(&TokenKind::Ident) => {
                    self.equals_for_colon();
                    let name = self.ident("an argument name");
                    self.bump();
                    Some(name)
                }
                _ => None,
            };
            if name.is_none() && args.iter().any(|a| a.name.is_some()) {
                self.error(
                    start,
                    Code::Syntax,
                    "positional arguments must come before named ones",
                );
            }
            let value = self.arg_value();
            args.push(Arg { name, value });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)` to close the arguments");
        args
    }

    fn arg_value(&mut self) -> Expr {
        if !self.at(&TokenKind::Dot) {
            return self.expr();
        }
        let start = self.span();
        self.dot_lambda += 1;
        let body = self.expr();
        self.dot_lambda -= 1;
        Expr {
            kind: ExprKind::DotLambda(Box::new(body)),
            span: self.span_from(start),
        }
    }

    /// `f(size=3)`, Python's named argument: refused at the name, and then
    /// read as `f(size: 3)`.
    fn equals_for_colon(&mut self) {
        if *self.nth(1) != TokenKind::Eq {
            return;
        }
        let name = self.text();
        // The value, when it is one token or one text.
        let value = match (self.nth(2), self.nth(3), self.nth(4)) {
            (TokenKind::StrStart, TokenKind::StrEnd, _) => Some(3),
            (TokenKind::StrStart, TokenKind::Text(_), TokenKind::StrEnd) => Some(4),
            (_, TokenKind::Comma | TokenKind::RParen, _) => Some(2),
            _ => None,
        };
        let value = match value {
            Some(last) => Span {
                start: self.nth_span(2).start,
                end: self.nth_span(last).end,
            }
            .text(self.src),
            None => "…",
        };
        self.error_here(
            Code::NotKavach,
            format!(
                "an argument's name is followed by `:`, not `=`: write `{name}: {value}` (spec 3.2)"
            ),
        );
    }

    /// `tasks.spawn(x)` (spec 9.2, decision 0320), at the `spawn` after
    /// the dot: the method `spawn` of a `Tasks`, given `spawn x`, so `x`
    /// is spawned as `spawn x` is, and the method takes the task over.
    pub(crate) fn owned_spawn(&mut self, base: Expr, start: Span) -> ExprKind {
        let word = self.span();
        self.bump();
        let name = Ident {
            name: "spawn".to_string(),
            span: word,
        };
        let callee = Expr {
            kind: ExprKind::Field {
                base: Box::new(base),
                name,
                optional: false,
            },
            span: self.span_from(start),
        };
        if !self.at(&TokenKind::LParen) {
            self.error_here(
                Code::Syntax,
                "`.spawn` is a method of `Tasks`: write `tasks.spawn(work())` (spec 9.2)",
            );
            return callee.kind;
        }
        self.bump();
        let x = self.expr();
        self.expect(&TokenKind::RParen, "`)` after the spawned call");
        // From the word `spawn` on: a span of its own, apart from `x`'s.
        let spawned = Expr {
            kind: ExprKind::Spawn(SpawnKind::Coroutine, Box::new(x), None),
            span: self.span_from(word),
        };
        ExprKind::Call {
            callee: Box::new(callee),
            generics: Vec::new(),
            args: vec![Arg {
                name: None,
                value: spawned,
            }],
        }
    }

    /// Whether a `spawn` follows the dot: `tasks.spawn(x)`.
    pub(crate) fn at_owned_spawn(&self) -> bool {
        self.at_kw(Keyword::Spawn)
    }
}
