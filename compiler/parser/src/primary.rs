// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The smallest expressions: literals, names, strings, lambdas, collections,
//! blocks, `if` and `match`.

use crate::optional_calls::{held_name, take_held_apart};
use crate::parser::Parser;
use kavach_ast::{BinaryOp, Code, Expr, ExprKind, LambdaParam, MatchArm, Span, StrPart};
use kavach_lexer::{Keyword, TokenKind};

/// The decimal digits of whole-number literal `text`, which may be hex,
/// octal or binary.
fn big_digits(text: &str) -> String {
    let radix = match text.get(..2) {
        Some("0x") => 16,
        Some("0o") => 8,
        Some("0b") => 2,
        _ => return text.to_string(),
    };
    // Groups of 18 decimal digits, the lowest first.
    const GROUP: u64 = 1_000_000_000_000_000_000;
    let mut groups = vec![0u64];
    for d in text[2..].chars().filter_map(|c| c.to_digit(radix)) {
        let mut carry = u128::from(d);
        for g in &mut groups {
            carry += u128::from(*g) * u128::from(radix);
            *g = (carry % u128::from(GROUP)) as u64;
            carry /= u128::from(GROUP);
        }
        if carry > 0 {
            groups.push(carry as u64);
        }
    }
    let mut out = String::new();
    for g in groups.iter().rev() {
        match out.is_empty() {
            true => out = g.to_string(),
            false => out.push_str(&format!("{g:018}")),
        }
    }
    out
}

impl Parser<'_> {
    pub(crate) fn primary(&mut self) -> Expr {
        let start = self.span();
        let kind = match self.kind().clone() {
            TokenKind::Int(value) => {
                self.bump();
                ExprKind::Int(value)
            }
            TokenKind::Float => {
                let text = self.text().replace('_', "");
                self.bump();
                ExprKind::Float(text)
            }
            TokenKind::BigInt => {
                let digits = big_digits(&self.text().replace('_', ""));
                self.bump();
                ExprKind::BigInt(digits)
            }
            TokenKind::Char(c) => {
                self.bump();
                ExprKind::Char(c)
            }
            TokenKind::Keyword(
                k @ (Keyword::True
                | Keyword::False
                | Keyword::None
                | Keyword::Infinity
                | Keyword::SelfValue),
            ) => {
                self.bump();
                match k {
                    Keyword::True => ExprKind::Bool(true),
                    Keyword::False => ExprKind::Bool(false),
                    Keyword::None => ExprKind::None,
                    Keyword::Infinity => ExprKind::Infinity,
                    _ => ExprKind::SelfValue,
                }
            }
            TokenKind::StrStart => self.string(),
            TokenKind::TagOpen => self.tag(),
            TokenKind::Ident if *self.nth(1) == TokenKind::FatArrow && !self.arrow_ends_guard() => {
                let name = self.ident("a parameter name");
                self.bump();
                let body = Box::new(self.expr());
                ExprKind::Lambda {
                    params: vec![LambdaParam { name, ty: None }],
                    body,
                }
            }
            // `provide Theme = value { … }` (spec 3.12): a word only there.
            TokenKind::Ident
                if self.at_word("provide")
                    && *self.nth(1) == TokenKind::Ident
                    && *self.nth(2) == TokenKind::Eq =>
            {
                self.provide()
            }
            // `select { … }` (spec 9.10): a word only before `{`.
            TokenKind::Ident if self.at_word("select") && *self.nth(1) == TokenKind::LBrace => {
                self.select_expr()
            }
            // `await load()`, a habit (spec 13.6): read as `load()`.
            TokenKind::Ident if self.at_word("await") && *self.nth(1) == TokenKind::Ident => {
                self.error_here(Code::NotKavach, "Kavach has no `await`: any function can wait, so call it, `load()`; `spawn` and `.wait()` run work at once (spec 9)");
                self.bump();
                return self.primary();
            }
            // `new User()`, `lambda x: x + 1`: habits (spec 13.6).
            TokenKind::Ident if self.at_other_value() => return self.other_value(),
            TokenKind::Ident => {
                let name = self.ident("a name");
                // `sql"…"` (spec 10.15).
                if self.tag_follows(name.span) {
                    self.tagged(vec![name])
                } else {
                    ExprKind::Name(name)
                }
            }
            TokenKind::LParen if self.paren_is_lambda() && !self.arrow_ends_guard() => {
                self.lambda()
            }
            TokenKind::LParen => return self.paren_or_tuple(),
            TokenKind::LBracket => self.list_or_map(),
            TokenKind::LBrace if self.at_map() => self.map_literal(),
            TokenKind::LBrace => ExprKind::Block(self.block()),
            TokenKind::Keyword(Keyword::If) => self.if_expr(),
            TokenKind::Keyword(Keyword::Match) => self.match_expr(),
            TokenKind::Keyword(Keyword::Arena) => {
                self.bump();
                ExprKind::Arena(self.block())
            }
            TokenKind::Keyword(Keyword::Unsafe) => {
                self.bump();
                ExprKind::Unsafe(self.block())
            }
            TokenKind::Dot if self.dot_lambda > 0 => {
                // `.status` inside a dot lambda: the field access is read by postfix.
                return Expr {
                    kind: ExprKind::It,
                    span: Span {
                        start: start.start,
                        end: start.start,
                    },
                };
            }
            // `!ready`, as C, JavaScript and Rust write it (spec 1.8): read
            // as `not ready`, so one mistake gives one error.
            TokenKind::Bang => {
                // The name it negates, when there is one: `not locked`.
                let shown = match self.nth(1) {
                    TokenKind::Ident => format!("not {}", self.nth_text(1)),
                    _ => "not (…)".to_string(),
                };
                self.error_here(
                    Code::NotKavach,
                    format!(
                        "Kavach has no `!` for \"not\": write `not`, as in `{shown}` (spec 1.8)"
                    ),
                );
                self.bump();
                ExprKind::Unary(kavach_ast::UnaryOp::Not, Box::new(self.unary()))
            }
            // `#k` outside `[ ]` (spec 2.19).
            TokenKind::Hash => {
                self.error_here(
                    Code::Syntax, "`#` counts from the end, and is written only inside `[ ]`: `xs[#1]` is the last item (spec 2.19)",
                );
                self.bump();
                return self.unary();
            }
            TokenKind::Dot => {
                self.error_here(
                    Code::Syntax,
                    "a leading `.` only works as a function argument, like `items.filter(.paid)`",
                );
                self.bump();
                self.eat(&TokenKind::Ident);
                ExprKind::Error
            }
            _ => {
                self.no_expression();
                ExprKind::Error
            }
        };
        Expr {
            kind,
            span: self.span_from(start),
        }
    }

    fn provide(&mut self) -> ExprKind {
        self.bump();
        let name = self.ident("a type's name");
        self.bump();
        let value = Box::new(self.expr());
        let body = self.block();
        ExprKind::Provide { name, value, body }
    }

    pub(crate) fn string(&mut self) -> ExprKind {
        self.bump();
        let mut parts = Vec::new();
        loop {
            match self.kind().clone() {
                TokenKind::Text(text) => {
                    self.bump();
                    parts.push(StrPart::Text(text));
                }
                TokenKind::InterpStart => {
                    self.bump();
                    parts.push(StrPart::Expr(self.expr()));
                    self.expect(
                        &TokenKind::InterpEnd,
                        "`}` to close the `{…}` in the string",
                    );
                }
                TokenKind::StrEnd => {
                    self.bump();
                    break;
                }
                // The lexer gives nothing else inside a string.
                _ => break,
            }
        }
        ExprKind::Str(parts)
    }

    /// `(a, b) => …`: a `(` whose matching `)` is followed by `=>`.
    fn paren_is_lambda(&self) -> bool {
        let mut depth = 0usize;
        let mut i = self.position();
        loop {
            match self.token_at(i) {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return *self.token_at(i + 1) == TokenKind::FatArrow;
                    }
                }
                TokenKind::Eof | TokenKind::Newline => return false,
                _ => {}
            }
            i += 1;
        }
    }

    fn lambda(&mut self) -> ExprKind {
        self.bump();
        let mut params = Vec::new();
        while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
            if self.at_word("inout") && *self.nth(1) == TokenKind::Ident {
                self.error_here(Code::Syntax, "a lambda can't have `inout` parameters (spec 3.9): give the function a name, as `fn bump(inout n: Int) { … }`");
                self.bump();
            }
            let name = self.ident("a parameter name");
            let ty = self.eat(&TokenKind::Colon).then(|| self.type_in(true));
            params.push(LambdaParam { name, ty });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)`");
        self.expect(&TokenKind::FatArrow, "`=>`");
        ExprKind::Lambda {
            params,
            body: Box::new(self.expr()),
        }
    }

    fn paren_or_tuple(&mut self) -> Expr {
        let start = self.span();
        self.bump();
        if self.at_anon_field() {
            let mut fields = Vec::new();
            while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
                let name = self.ident("a field name");
                self.expect(&TokenKind::Colon, "`:` and the field's value");
                fields.push((name, self.expr()));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "`)`");
            return Expr {
                kind: ExprKind::AnonRecord(fields),
                span: self.span_from(start),
            };
        }
        let mut items = Vec::new();
        let mut trailing_comma = false;
        while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
            items.push(self.expr());
            trailing_comma = self.eat(&TokenKind::Comma);
            if !trailing_comma {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)`");
        let span = self.span_from(start);
        if items.len() == 1 && !trailing_comma {
            let inner = items.pop().unwrap();
            return Expr {
                kind: inner.kind,
                span,
            };
        }
        // There is no tuple of one item (spec 2.3).
        if items.len() == 1 {
            self.error(
                span,
                Code::Check,
                "a tuple has two items or more: write the value without `(…,)` (spec 2.3)",
            );
        }
        Expr {
            kind: ExprKind::Tuple(items),
            span,
        }
    }

    /// After `(`: a field name and `:`, so an anonymous record
    /// (spec 2.14). `(x: Int) => …` was taken as a lambda before this.
    pub(crate) fn at_anon_field(&self) -> bool {
        matches!(self.kind(), TokenKind::Ident) && *self.nth(1) == TokenKind::Colon
    }

    /// `[1, 2]` and `[]` (spec 2.2); a map written `["a": 1]` or `[:]` is
    /// read too, with an error that says to write braces (decision 0129).
    fn list_or_map(&mut self) -> ExprKind {
        let open = self.span();
        self.bump();
        if self.at(&TokenKind::Colon) && *self.nth(1) == TokenKind::RBracket {
            self.error(
                open,
                Code::NotKavach,
                "an empty dict is written `{:}` (spec 2.2)",
            );
            self.bump();
            self.bump();
            return ExprKind::Map(Vec::new());
        }
        if self.eat(&TokenKind::RBracket) {
            return ExprKind::List(Vec::new());
        }
        let mut forms = false;
        let first = self.list_item(&mut forms);
        let kind = if self.eat(&TokenKind::Colon) {
            self.error(
                open,
                Code::NotKavach,
                "a dict is written with braces: `{\"anna\": 31}` (spec 2.2)",
            );
            let mut entries = vec![(first, self.expr())];
            while self.eat(&TokenKind::Comma) && !self.at(&TokenKind::RBracket) {
                let key = self.expr();
                self.expect(&TokenKind::Colon, "`:` between key and value");
                entries.push((key, self.expr()));
            }
            ExprKind::Map(entries)
        } else {
            let mut items = vec![first];
            while self.eat(&TokenKind::Comma) && !self.at(&TokenKind::RBracket) {
                items.push(self.list_item(&mut forms));
            }
            // `if` and `for` items (spec 2.2).
            if forms {
                ExprKind::ListOf(items)
            } else {
                ExprKind::List(items)
            }
        };
        self.expect(&TokenKind::RBracket, "`]`");
        kind
    }

    fn if_expr(&mut self) -> ExprKind {
        self.bump();
        if self.if_const() || self.eat_kw(Keyword::Let) {
            // `if let (a, b) = pair` takes the value apart (spec 4.2).
            let apart = self.at_taking_apart().then(|| self.pattern());
            let name = match apart {
                Some(_) => held_name(self.span()),
                None => self.ident("a name"),
            };
            self.expect(&TokenKind::Eq, "`=`");
            let value = Box::new(self.expr());
            let mut then = self.block();
            if let Some(pattern) = apart {
                take_held_apart(pattern, &mut then);
            }
            let otherwise = self.else_branch();
            return ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            };
        }
        let cond = Box::new(self.condition());
        let then = self.block();
        let otherwise = self.else_branch();
        ExprKind::If {
            cond,
            then,
            otherwise,
        }
    }

    /// The condition of an `if` or a `while`. An `=` there is a mistake for
    /// `==` (spec 4.1): one error says so, and it is read as `==`.
    pub(crate) fn condition(&mut self) -> Expr {
        let cond = self.expr();
        if !self.at(&TokenKind::Eq) {
            return cond;
        }
        self.error_here(
            Code::NotKavach,
            "`=` sets a variable: to compare, write `==` (spec 4.1)",
        );
        self.bump();
        let right = self.expr();
        Expr {
            span: Span {
                start: cond.span.start,
                end: right.span.end,
            },
            kind: ExprKind::Binary(BinaryOp::Eq, Box::new(cond), Box::new(right)),
        }
    }

    fn else_branch(&mut self) -> Option<Box<Expr>> {
        let elif = self.elif();
        if !elif && *self.peek_past_newlines() != TokenKind::Keyword(Keyword::Else) {
            return None;
        }
        self.skip_newlines();
        if !elif {
            self.bump();
        }
        let start = self.span();
        let kind = if elif || self.at_kw(Keyword::If) {
            self.if_expr()
        } else {
            ExprKind::Block(self.block())
        };
        Some(Box::new(Expr {
            kind,
            span: self.span_from(start),
        }))
    }

    fn match_expr(&mut self) -> ExprKind {
        self.bump();
        let scrutinee = Box::new(self.expr());
        let mut arms = Vec::new();
        if self.expect(&TokenKind::LBrace, "`{` to start the match arms") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at(&TokenKind::Eof) {
                    break;
                }
                let before = self.position();
                let told = self.arm_word();
                let pattern = if told {
                    self.pattern()
                } else {
                    self.arm_pattern()
                };
                let guard = (self.eat_kw(Keyword::If) || self.other_guard()).then(|| self.guard());
                self.arm_arrow(told);
                let body = self.arm_body();
                arms.push(MatchArm {
                    pattern,
                    guard,
                    body,
                });
                if !self.eat(&TokenKind::Comma) {
                    self.end_of_stmt();
                }
                if self.position() == before {
                    self.bump();
                }
            }
            self.expect(&TokenKind::RBrace, "`}` to close the match");
        }
        ExprKind::Match { scrutinee, arms }
    }
}
