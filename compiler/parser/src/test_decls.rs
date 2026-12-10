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
        self.bump();
        let name_start = self.span();
        let name = if self.at(&TokenKind::StrStart) {
            let kind = self.string();
            Expr {
                kind,
                span: self.span_from(name_start),
            }
        } else {
            self.error_here(Code::Syntax, "expected the test's name in quotes");
            Expr {
                kind: ExprKind::Error,
                span: name_start,
            }
        };
        let uses = if self.eat_kw(Keyword::Uses) {
            self.paths("a capability")
        } else {
            Vec::new()
        };
        let mut with = Vec::new();
        if self.eat_kw(Keyword::With) {
            loop {
                let capability = self.ident("a capability name");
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
