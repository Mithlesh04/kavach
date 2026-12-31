// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x |> f(b)`, the call `f(x, b)` (spec 1.8, decision 0332): `x` becomes
//! the first argument of the first call after `|>`. Nothing past the
//! parser knows of it, so it is checked and runs as that call.

use crate::exprs::binary_op;
use crate::parser::Parser;
use kavach_ast::{Arg, Code, Expr, ExprKind, Span};
use kavach_lexer::{Keyword, TokenKind};

/// The value before a `|>`, waiting for the call after it.
pub(crate) struct Piped {
    value: Expr,
    /// Whether the call spans the value too. Not after `try`, which does:
    /// types are kept by place, and the two have different ones.
    spans: bool,
}

impl Parser<'_> {
    /// `|> f(b) |> …` after `value`, which starts at `start`.
    pub(crate) fn pipes(&mut self, mut value: Expr, start: Span) -> Expr {
        if !self.at(&TokenKind::PipeGt) {
            return value;
        }
        while self.eat(&TokenKind::PipeGt) {
            value = self.piped_into(value, start, true);
        }
        self.operator_after_pipe(value.span);
        value
    }

    fn piped_into(&mut self, value: Expr, start: Span, spans: bool) -> Expr {
        if self.eat_kw(Keyword::Try) {
            let expr = Box::new(self.piped_into(value, start, false));
            let context = self.at_word("context").then(|| {
                self.bump();
                Box::new(self.unary())
            });
            return Expr {
                kind: ExprKind::Try { expr, context },
                span: self.span_from(start),
            };
        }
        let at = self.span();
        let x = value.span.text(self.src);
        let shown = match x.len() > 40 || x.contains('\n') {
            true => "x",
            false => x,
        }
        .to_string();
        let message = match self.kind() {
            TokenKind::Dot | TokenKind::QuestionDot => Some(format!(
                "a method is called with `.`, not `|>`: write `{shown}{}{}()` (spec 1.8)",
                self.text(),
                self.nth_text(1)
            )),
            TokenKind::Minus | TokenKind::Tilde | TokenKind::Keyword(Keyword::Not) => {
                let op = self.text();
                let space = if op == "not" { " " } else { "" };
                Some(format!(
                    "`|>` needs a call after it: write `{op}{space}({shown} |> f())` (spec 1.8)"
                ))
            }
            TokenKind::Keyword(Keyword::Spawn) => Some(format!(
                "`|>` needs a call after it: write `spawn f({shown})` (spec 1.8)"
            )),
            _ => None,
        };
        if let Some(message) = message {
            self.error(at, Code::Syntax, message);
            self.bump();
        }
        let callee = self.primary();
        self.piped = Some(Piped { value, spans });
        let call = self.postfix(callee);
        let Some(Piped { value, .. }) = self.piped.take() else {
            return call;
        };
        if !matches!(call.kind, ExprKind::Error) {
            let f = call.span.text(self.src);
            let message = match &call.kind {
                ExprKind::Name(_) | ExprKind::Field { .. } => {
                    format!("`|>` needs a call after it: write `|> {f}()` (spec 1.8)")
                }
                ExprKind::Lambda { .. } => "`|>` needs a call after it, not a lambda: give the \
                     value a name, or write a function and call it (spec 1.8)"
                    .to_string(),
                _ => "`|>` needs a call after it, as in `x |> f()` (spec 1.8)".to_string(),
            };
            self.error(call.span, Code::Syntax, message);
        }
        Expr {
            kind: ExprKind::Call {
                callee: Box::new(call),
                generics: Vec::new(),
                args: vec![Arg { name: None, value }],
            },
            span: self.span_from(start),
        }
    }

    /// A call's arguments, the value of a `|>` that waits for the call
    /// first. The call then starts where that value does.
    pub(crate) fn args_with_piped(&mut self, start: &mut Span, held: bool) -> Vec<Arg> {
        let piped = self.piped.take();
        let mut args = self.args();
        if let Some(Piped { value, spans }) = piped {
            if spans && !held {
                *start = value.span;
            }
            args.insert(0, Arg { name: None, value });
        }
        args
    }

    /// What stands before the call a `|>` waits for, as the index of
    /// `x |> steps[next()]()`: a call in it isn't the one.
    pub(crate) fn before_piped<T>(&mut self, read: impl FnOnce(&mut Self) -> T) -> T {
        let piped = self.piped.take();
        let out = read(self);
        self.piped = piped;
        out
    }

    /// `x |> f() + 1`: refused, as `+` binds tighter than `|>` and `f() + 1`
    /// is no call.
    fn operator_after_pipe(&mut self, pipe: Span) {
        let is = self.at_is();
        let other = matches!(
            self.kind(),
            TokenKind::StarStar | TokenKind::Keyword(Keyword::In)
        );
        if !is && !other && binary_op(self.kind()).is_none() {
            return;
        }
        let op = self.text().to_string();
        let whole = pipe.text(self.src);
        let whole = match whole.len() > 60 || whole.contains('\n') {
            true => "x |> f()",
            false => whole,
        };
        self.error_here(
            Code::Syntax,
            format!("`{op}` binds tighter than `|>`: write `({whole}) {op} …`, with parentheses (spec 1.8)"),
        );
        self.bump();
        if is {
            self.type_expr();
        } else {
            self.binary(0);
        }
    }
}
