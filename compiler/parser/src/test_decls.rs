// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `test` blocks (spec 11.8): `test "name" uses … with … approvals: [yes,
//! no] { … }`.

use crate::parser::Parser;
use kavach_ast::*;
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    pub(crate) fn test_decl(&mut self) -> TestDecl {
        let word = self.span();
        self.bump();
        // Called only with the name's quotes next (`item`).
        let name_start = self.span();
        let kind = self.string();
        // `test"abc"` with a tag `test` (spec 1.6): the test block wins.
        if word.end == name_start.start && self.at_end_of_line() {
            self.error(
                word,
                Code::Literal,
                "`test` and text at the start of a line is a test block (spec 11.8), not a literal of the tag `test`: give the literal a name, `const t = test\"…\"`, or the test a `{ … }` (spec 1.6)",
            );
            return TestDecl {
                name: Expr {
                    kind,
                    span: self.span_from(name_start),
                },
                uses: Vec::new(),
                with: Vec::new(),
                approvals: None,
                body: Block {
                    stmts: Vec::new(),
                    span: word,
                },
            };
        }
        let name = Expr {
            kind,
            span: self.span_from(name_start),
        };
        let uses = if self.eat_kw(Keyword::Uses) {
            self.paths("a capability")
        } else {
            Vec::new()
        };
        let mut with = Vec::new();
        if self.eat_kw(Keyword::With) {
            loop {
                let mut capability = self.ident("a capability name");
                // `with Payments.refund = (order_id, amount) => …`: one
                // method's fake, kept as the name `Payments.refund`
                // (decision 0317); `with pay.Payments.refund = …` and
                // `with pay.Payments = …` name it through its module
                // (spec 11.8). The driver tells the parts apart.
                while self.eat(&TokenKind::Dot) {
                    let method = self.ident("a method's name");
                    capability = Ident {
                        name: format!("{}.{}", capability.name, method.name),
                        span: Span {
                            start: capability.span.start,
                            end: method.span.end,
                        },
                    };
                }
                if self.at(&TokenKind::LBrace) {
                    let message = format!(
                        "`with` says what stands in for `{0}`: `with {0} = fake` (spec 11.8)",
                        capability.name
                    );
                    self.error_here(Code::Syntax, message);
                    break;
                }
                self.expect(&TokenKind::Eq, "`=` and an implementation");
                with.push((capability, self.expr()));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        let approvals = self.approvals();
        let body = self.block();
        TestDecl {
            name,
            uses,
            with,
            approvals,
            body,
        }
    }

    /// `approvals: [yes, no]`, the answers to approval requests (11.8).
    fn approvals(&mut self) -> Option<Vec<bool>> {
        if !(self.at_word("approvals") && *self.nth(1) == TokenKind::Colon) {
            return None;
        }
        self.bump();
        self.bump();
        let mut answers = Vec::new();
        self.expect(&TokenKind::LBracket, "`[` and the answers, `yes` or `no`");
        while !self.at(&TokenKind::RBracket) && !self.at(&TokenKind::Eof) {
            match self.at_word("yes") || self.at_word("no") {
                true => answers.push(self.text() == "yes"),
                false => self.error_here(
                    Code::Syntax,
                    "an approval's answer is `yes` or `no` (spec 11.8)",
                ),
            }
            self.bump();
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBracket, "`]` after the answers");
        Some(answers)
    }
}
