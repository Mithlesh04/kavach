// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `base?.name(args)`, a call that runs only when `base` holds a value
//! (spec 2.7): written as an `if let` the checker reads as usual.

use crate::parser::Parser;
use kavach_ast::{Block, Expr, ExprKind, Ident, Span, Stmt, StmtKind};

impl Parser<'_> {
    /// `base?.name(args)` (spec 2.7), the arguments next: written as
    /// `if let v = base { v.name(args) } else { none }`. The value's name
    /// (`?`) can't be written, and it and its use take the places of the
    /// `?` and the `.` of `dot`, which no other name has.
    pub(crate) fn optional_call(
        &mut self,
        base: Expr,
        name: Ident,
        dot: Span,
        start: Span,
    ) -> Expr {
        let at = |k: u32| Span {
            start: dot.start + k,
            end: dot.start + k + 1,
        };
        let value = |k: u32| Ident {
            name: "?".into(),
            span: at(k),
        };
        let args = self.args();
        let end = self.span_from(start);
        // The call inside gets a place of its own: types are kept by place,
        // and the call's isn't the whole's, which is optional.
        let inner = Span {
            start: name.span.start,
            end: end.end,
        };
        let method = name.span;
        let receiver = Expr {
            kind: ExprKind::Name(value(1)),
            span: at(1),
        };
        let call = Expr {
            kind: ExprKind::Call {
                callee: Box::new(Expr {
                    kind: ExprKind::Field {
                        base: Box::new(receiver),
                        name,
                        optional: false,
                    },
                    span: method,
                }),
                generics: Vec::new(),
                args,
            },
            span: inner,
        };
        let then = Block {
            stmts: vec![Stmt {
                kind: StmtKind::Expr(call),
                span: inner,
            }],
            span: inner,
        };
        let none = Expr {
            kind: ExprKind::None,
            span: at(0),
        };
        let otherwise = Expr {
            kind: ExprKind::Block(Block {
                stmts: vec![Stmt {
                    kind: StmtKind::Expr(none),
                    span: at(0),
                }],
                span: at(0),
            }),
            span: at(0),
        };
        Expr {
            kind: ExprKind::IfLet {
                name: value(0),
                value: Box::new(base),
                then,
                otherwise: Some(Box::new(otherwise)),
            },
            span: end,
        }
    }
}
