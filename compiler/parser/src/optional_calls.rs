// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `base?.name(args)`, a call that runs only when `base` holds a value,
//! and `base?.0`, a tuple's field read the same way (spec 2.7): written
//! as an `if let` the checker reads as usual.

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
        let args = self.args();
        let end = self.span_from(start);
        // The call inside gets a place of its own: types are kept by place,
        // and the call's isn't the whole's, which is optional.
        let inner = Span {
            start: name.span.start,
            end: end.end,
        };
        let method = name.span;
        let call = Expr {
            kind: ExprKind::Call {
                callee: Box::new(Expr {
                    kind: ExprKind::Field {
                        base: Box::new(held(dot)),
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
        if_held(base, call, dot, end)
    }

    /// `base?.0` (spec 2.3, 2.7), the index just read, at `index`:
    /// written as `if let v = base { v.0 } else { none }`, as a call is.
    pub(crate) fn optional_tuple_field(
        &mut self,
        base: Expr,
        number: u64,
        index: Span,
        dot: Span,
        start: Span,
    ) -> Expr {
        let end = self.span_from(start);
        let field = Expr {
            kind: ExprKind::TupleField {
                base: Box::new(held(dot)),
                index: number,
            },
            span: index,
        };
        if_held(base, field, dot, end)
    }
}

/// The place `k` past the `?` of `dot`.
fn at(dot: Span, k: u32) -> Span {
    Span {
        start: dot.start + k,
        end: dot.start + k + 1,
    }
}

/// The value's name (`?`) at place `k`.
fn value(dot: Span, k: u32) -> Ident {
    Ident {
        name: "?".into(),
        span: at(dot, k),
    }
}

/// A use of the value `if_held` names, at the `.` of `dot`.
fn held(dot: Span) -> Expr {
    Expr {
        kind: ExprKind::Name(value(dot, 1)),
        span: at(dot, 1),
    }
}

/// `if let v = base { inner } else { none }`, spanning `end`.
fn if_held(base: Expr, inner: Expr, dot: Span, end: Span) -> Expr {
    let span = inner.span;
    let then = Block {
        stmts: vec![Stmt {
            kind: StmtKind::Expr(inner),
            span,
        }],
        span,
    };
    let none = Expr {
        kind: ExprKind::None,
        span: at(dot, 0),
    };
    let otherwise = Expr {
        kind: ExprKind::Block(Block {
            stmts: vec![Stmt {
                kind: StmtKind::Expr(none),
                span: at(dot, 0),
            }],
            span: at(dot, 0),
        }),
        span: at(dot, 0),
    };
    Expr {
        kind: ExprKind::IfLet {
            name: value(dot, 0),
            value: Box::new(base),
            then,
            otherwise: Some(Box::new(otherwise)),
        },
        span: end,
    }
}
