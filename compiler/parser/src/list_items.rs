// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `if` and `for` items inside a list literal (spec 2.2):
//! `[header, if signed_in { avatar }, for x in xs { row(x) }]`.

use crate::parser::Parser;
use kavach_ast::{Block, Code, Expr, ExprKind, Span, StmtKind};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// One item of a list literal. `forms` becomes true when it is an
    /// `if` or `for` that may give other than one item.
    pub(crate) fn list_item(&mut self, forms: &mut bool) -> Expr {
        let start = self.span();
        self.refuse_loop_prefix();
        if !self.at_kw(Keyword::For) {
            let e = self.expr();
            return self.item_if(e, forms);
        }
        *forms = true;
        self.bump();
        let pattern = Box::new(self.pattern());
        self.expect_kw(Keyword::In);
        let iter = Box::new(self.expr());
        let mut body = self.block();
        self.item_tail(&mut body, forms);
        Expr {
            kind: ExprKind::ItemsFor {
                pattern,
                iter,
                body,
            },
            span: self.span_from(start),
        }
    }

    /// `x: for …` or `on cores for …` as an item: its rounds give items in
    /// order, on one core, and nothing jumps out of it (spec 2.2).
    fn refuse_loop_prefix(&mut self) {
        let start = self.span();
        let label = self.at(&TokenKind::Ident) && self.at_loop_label();
        if !label && !(self.at_loop_place(0) && self.place_then_for()) {
            return;
        }
        if label {
            self.bump();
            self.bump();
        }
        self.loop_place();
        let at = self.span_from(start);
        self.error(at, Code::WrongPlace, "a `for` in a list literal takes no label and no `on`: it runs in order, on one core (spec 2.2)");
    }

    /// `if` (or `if let`) as an item: the last expression of each branch
    /// is an item again, and a missing `else` gives no item.
    fn item_if(&mut self, mut e: Expr, forms: &mut bool) -> Expr {
        let end = e.span.end;
        let (ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        }) = &mut e.kind
        else {
            return e;
        };
        self.item_tail(then, forms);
        match otherwise {
            None => {
                *forms = true;
                *otherwise = Some(Box::new(Expr {
                    kind: ExprKind::NoItem,
                    span: Span { start: end, end },
                }));
            }
            Some(o) => match &mut o.kind {
                ExprKind::Block(b) => self.item_tail(b, forms),
                ExprKind::If { .. } | ExprKind::IfLet { .. } => {
                    let span = o.span;
                    let inner = std::mem::replace(&mut **o, placeholder(span));
                    **o = self.item_if(inner, forms);
                }
                _ => {}
            },
        }
        e
    }

    /// The last line of an item body: a `for` there gives items too, and
    /// an `if` is an item `if`.
    fn item_tail(&mut self, b: &mut Block, forms: &mut bool) {
        let Some(last) = b.stmts.last_mut() else {
            return;
        };
        let span = last.span;
        match &mut last.kind {
            StmtKind::For {
                label: None,
                place: None,
                ..
            } => {
                let taken = std::mem::replace(&mut last.kind, StmtKind::Expr(placeholder(span)));
                let StmtKind::For {
                    pattern,
                    iter,
                    mut body,
                    ..
                } = taken
                else {
                    return;
                };
                *forms = true;
                self.item_tail(&mut body, forms);
                last.kind = StmtKind::Expr(Expr {
                    kind: ExprKind::ItemsFor {
                        pattern: Box::new(pattern),
                        iter: Box::new(iter),
                        body,
                    },
                    span,
                });
            }
            StmtKind::Expr(e) if matches!(e.kind, ExprKind::If { .. } | ExprKind::IfLet { .. }) => {
                let inner = std::mem::replace(e, placeholder(span));
                *e = self.item_if(inner, forms);
            }
            _ => {}
        }
    }
}

/// Stands in for a node while it is rebuilt.
fn placeholder(span: Span) -> Expr {
    Expr {
        kind: ExprKind::Error,
        span,
    }
}
