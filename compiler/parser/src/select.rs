// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `select { … }` (spec 9.10): a wait on several channels. `select` is a
//! word only before `{`, and `after` only at the start of one of its arms
//! (spec 1.6).

use crate::parser::Parser;
use kavach_ast::{Block, Code, Expr, ExprKind, SelectArm, SelectWait, Stmt, StmtKind};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// `select { arm, … }`, at the word `select`. In `if select { … }` it
    /// could be a variable before a block: the wait wins, unless no block
    /// follows it, where one error names both readings (spec 1.6).
    pub(crate) fn select_expr(&mut self) -> ExprKind {
        let before_block = matches!(
            self.previous(),
            Some(TokenKind::Keyword(
                Keyword::If | Keyword::While | Keyword::Match | Keyword::In
            ))
        );
        let (word, start, errors) = (self.span(), self.position(), self.errors.len());
        let wait = self.select_wait_block();
        if !before_block || self.at(&TokenKind::LBrace) {
            return wait;
        }
        self.errors.truncate(errors);
        self.error(
            word,
            Code::Select,
            "`select {` starts a wait on several channels (spec 9.10), not the variable `select` before a block: to use the variable, write `(select)` (spec 1.6)",
        );
        self.go_back(start);
        ExprKind::Name(self.ident("a name"))
    }

    fn select_wait_block(&mut self) -> ExprKind {
        self.bump();
        let mut arms = Vec::new();
        if self.expect(&TokenKind::LBrace, "`{` to start the select's arms") {
            loop {
                self.skip_newlines();
                if self.at(&TokenKind::RBrace) || self.at(&TokenKind::Eof) {
                    break;
                }
                let before = self.position();
                let wait = self.select_wait();
                self.expect(&TokenKind::FatArrow, "`=>` after the select's wait");
                let body = self.arm_body();
                arms.push(SelectArm { wait, body });
                if !self.eat(&TokenKind::Comma) {
                    self.end_of_stmt();
                }
                if self.position() == before {
                    self.bump();
                }
            }
            self.expect(&TokenKind::RBrace, "`}` to close the select");
        }
        ExprKind::Select(arms)
    }

    /// What an arm of a `select` or a `match` runs: an expression, or one
    /// assignment, `else => more = false`, read as a block that holds it.
    pub(crate) fn arm_body(&mut self) -> Expr {
        let start = self.span();
        let target = self.expr();
        let kind = match self.assign(target) {
            StmtKind::Expr(e) => return e,
            kind => kind,
        };
        let span = self.span_from(start);
        let stmts = vec![Stmt { kind, span }];
        Expr {
            kind: ExprKind::Block(Block { stmts, span }),
            span,
        }
    }

    /// What an arm waits for: `else`, `after d`, or a call after an
    /// optional `pattern =`.
    fn select_wait(&mut self) -> SelectWait {
        if self.eat_kw(Keyword::Else) {
            return SelectWait::Else;
        }
        let named_after = match self.nth(1) {
            TokenKind::Dot | TokenKind::Eq | TokenKind::FatArrow => true,
            TokenKind::LParen => self.after_is_called(),
            _ => false,
        };
        if self.at_word("after") && !named_after {
            self.bump();
            // `after d =>`: the arrow ends the duration, not a lambda.
            return SelectWait::After(self.guard());
        }
        let pattern = self.binds_before_wait().then(|| {
            let p = self.pattern();
            self.expect(&TokenKind::Eq, "`=` between the pattern and the wait");
            p
        });
        SelectWait::Call {
            pattern,
            // `receive =>`: the arm's arrow, not a lambda.
            call: Box::new(self.guard()),
        }
    }

    /// At `after (`: whether a function named `after` is called for a
    /// channel's end, `after(x).take()`. Else it is a duration in
    /// parentheses, `after (end - now)`.
    fn after_is_called(&self) -> bool {
        let mut depth = 0usize;
        for i in 1.. {
            match self.nth(i) {
                TokenKind::LParen => depth += 1,
                TokenKind::RParen if depth == 1 => {
                    let method = self.nth_text(i + 2);
                    return *self.nth(i + 1) == TokenKind::Dot && matches!(method, "take" | "put");
                }
                TokenKind::RParen => depth -= 1,
                TokenKind::FatArrow | TokenKind::Newline | TokenKind::Eof => return false,
                _ => {}
            }
        }
        false
    }

    /// Whether the arm starts with `pattern =`: an `=` outside brackets
    /// before the arm's `=>`.
    fn binds_before_wait(&self) -> bool {
        let mut depth = 0usize;
        for i in 0.. {
            match self.nth(i) {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace if depth > 0 => {
                    depth -= 1
                }
                TokenKind::Eq if depth == 0 => return true,
                TokenKind::FatArrow | TokenKind::Newline | TokenKind::Eof if depth == 0 => {
                    return false;
                }
                TokenKind::RBrace | TokenKind::Eof => return false,
                _ => {}
            }
        }
        false
    }
}
