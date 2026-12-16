// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `base?.name(args)`, a call that runs only when `base` holds a value,
//! with the chain after it (`base?.name.len()`), and `base?.0`, a tuple's
//! field read the same way (spec 2.7): written as an `if let` the checker
//! reads as usual. So is an `if let` that takes its value apart (4.2).

use crate::parser::Parser;
use kavach_ast::{Block, Expr, ExprKind, Ident, Pattern, Span, Stmt, StmtKind};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// `base?.name(args).rest` (spec 2.7), what follows the name next:
    /// written as `if let v = base { v.name(args).rest } else { none }`.
    /// The value's name (`?`) can't be written, and it and its use take the
    /// places of the `?` and the `.` of `dot`, which no other name has.
    pub(crate) fn optional_chain(&mut self, base: Expr, name: Ident, dot: Span) -> Expr {
        // What is inside gets a place of its own, from the name on: types
        // are kept by place, and its type isn't the whole's.
        let field = Expr {
            span: name.span,
            kind: ExprKind::Field {
                base: Box::new(held(dot)),
                name,
                optional: false,
            },
        };
        self.held_chain(base, field, dot)
    }

    /// `base?.0` (spec 2.3, 2.7), the index just read, at `index`.
    pub(crate) fn optional_tuple_field(
        &mut self,
        base: Expr,
        number: u64,
        index: Span,
        dot: Span,
    ) -> Expr {
        let field = Expr {
            kind: ExprKind::TupleField {
                base: Box::new(held(dot)),
                index: number,
            },
            span: index,
        };
        self.held_chain(base, field, dot)
    }

    fn held_chain(&mut self, base: Expr, first: Expr, dot: Span) -> Expr {
        let start = base.span;
        let inner = self.chain(first, true);
        let end = self.span_from(start);
        if_held(base, inner, dot, end)
    }

    /// Whether the chain goes on after `base?.name`: a call, with type
    /// arguments or not, an index or another `.`. A field alone stays a field read through `?.`.
    pub(crate) fn optional_goes_on(&self) -> bool {
        !self.ends_held_chain()
            && match self.kind() {
                TokenKind::LParen
                | TokenKind::LBracket
                | TokenKind::Dot
                | TokenKind::QuestionDot => true,
                TokenKind::Lt => self.type_args_of_call(false),
                _ => false,
            }
    }

    /// `.unwrap()` and `with` end a `?.` chain (spec 2.7).
    pub(crate) fn ends_held_chain(&self) -> bool {
        match self.kind() {
            TokenKind::Dot => self.nth_text(1) == "unwrap",
            TokenKind::Keyword(Keyword::With) => true,
            _ => false,
        }
    }
}

impl Parser<'_> {
    /// Whether a pattern that takes a value apart comes next: a tuple's, a
    /// record's, a list's or a dict's, or a type's name (spec 1.12).
    pub(crate) fn at_taking_apart(&self) -> bool {
        match self.kind() {
            TokenKind::LParen | TokenKind::LBrace | TokenKind::LBracket => true,
            TokenKind::Ident => matches!(self.nth(1), TokenKind::LParen | TokenKind::Dot),
            _ => false,
        }
    }
}

/// The name (`?`) that holds the value of an `if let` with a pattern, at
/// the place of its `=`.
pub(crate) fn held_name(eq: Span) -> Ident {
    Ident {
        name: "?".into(),
        span: eq,
    }
}

/// `if let (a, b) = pair { … }` (spec 4.2): the block starts with
/// `const (a, b) = ?`, the value's name read at the pattern's last
/// character, which no other name has.
pub(crate) fn take_held_apart(pattern: Pattern, then: &mut Block) {
    let span = pattern.span;
    let last = held_name(Span {
        start: span.end.saturating_sub(1),
        end: span.end,
    });
    let value = Expr {
        span: last.span,
        kind: ExprKind::Name(last),
    };
    then.stmts.insert(
        0,
        Stmt {
            kind: StmtKind::Let {
                mutable: false,
                pattern,
                ty: None,
                value,
            },
            span,
        },
    );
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
