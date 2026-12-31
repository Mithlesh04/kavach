// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What follows a value (spec 1.8): calls, fields, indexing and `with`.

use crate::parser::Parser;
use kavach_ast::{Expr, ExprKind, Span};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    pub(crate) fn postfix(&mut self, expr: Expr) -> Expr {
        self.chain(expr, false)
    }

    /// `expr` and the chain after it. `held` for the rest of a `?.` chain
    /// (spec 2.7), which ends at `.unwrap(` and at `with`: those read the
    /// optional the whole chain gives.
    pub(crate) fn chain(&mut self, mut expr: Expr, held: bool) -> Expr {
        let mut start = expr.span;
        loop {
            if held && self.ends_held_chain() {
                return expr;
            }
            let kind = match self.kind() {
                TokenKind::Dot | TokenKind::QuestionDot => {
                    let optional = self.at(&TokenKind::QuestionDot);
                    let dot = self.span();
                    self.bump();
                    if let TokenKind::Int(index) = self.kind().clone() {
                        let at = self.span();
                        self.bump();
                        // `t?.0` (spec 2.7): read only when `t` holds a value.
                        if optional {
                            expr = self.optional_tuple_field(expr, index, at, dot);
                            continue;
                        }
                        ExprKind::TupleField {
                            base: Box::new(expr),
                            index,
                        }
                    } else if !optional && self.at_owned_spawn() {
                        self.owned_spawn(expr, start)
                    } else {
                        let name = self.method_ident("a field or method name after `.`");
                        // `x?.m(a)` (spec 2.7): `if let v = x { v.m(a) } else { none }`.
                        if optional && self.optional_goes_on() {
                            expr = self.optional_chain(expr, name, dot);
                            continue;
                        }
                        // `pg.sql"…"` (spec 10.15).
                        match (&expr.kind, optional) {
                            (ExprKind::Name(module), false) if self.tag_follows(name.span) => {
                                self.tagged(vec![module.clone(), name])
                            }
                            _ => ExprKind::Field {
                                base: Box::new(expr),
                                name,
                                optional,
                            },
                        }
                    }
                }
                TokenKind::LParen => {
                    self.typed_empty_list(&expr);
                    let args = self.args_with_piped(&mut start, held);
                    let call = ExprKind::Call {
                        callee: Box::new(expr),
                        generics: Vec::new(),
                        args,
                    };
                    self.scoped(call, start)
                }
                TokenKind::Lt if self.generic_call_follows(&expr) => {
                    let generics = self.before_piped(Self::type_args);
                    // `List<Float, len: n>.filled(0.0)`: a function of the
                    // type with its numbers (spec 2.2).
                    let callee = match self.eat(&TokenKind::Dot) {
                        true => {
                            let name = self.ident("a function name after `.`");
                            let (base, optional) = (Box::new(expr), false);
                            let kind = ExprKind::Field {
                                base,
                                name,
                                optional,
                            };
                            Expr {
                                kind,
                                span: self.span_from(start),
                            }
                        }
                        false => expr,
                    };
                    ExprKind::Call {
                        callee: Box::new(callee),
                        generics,
                        args: self.args_with_piped(&mut start, held),
                    }
                }
                TokenKind::LBracket => {
                    self.bump();
                    let index = self.before_piped(Self::index_inside);
                    self.expect(&TokenKind::RBracket, "`]`");
                    ExprKind::Index {
                        base: Box::new(expr),
                        index: Box::new(index),
                    }
                }
                TokenKind::Keyword(Keyword::With) => {
                    self.bump();
                    ExprKind::With {
                        base: Box::new(expr),
                        fields: self.before_piped(Self::with_fields),
                    }
                }
                _ => return expr,
            };
            expr = Expr {
                kind,
                span: self.span_from(start),
            };
        }
    }

    /// A block given to `log.span(…)`, `random.seeded(…)` or `gpu.on(…)` on the same
    /// line (spec 4.8); any other call is left as it is, so `if f(x) {`
    /// keeps its meaning. The checker makes sure they are the standard
    /// library's.
    fn scoped(&mut self, call: ExprKind, start: Span) -> ExprKind {
        let ExprKind::Call { callee, .. } = &call else {
            return call;
        };
        let takes_block = match &callee.kind {
            ExprKind::Field { base, name, .. } => {
                matches!(
                    (&base.kind, name.name.as_str()),
                    (ExprKind::Name(m), "span") if m.name == "log"
                ) || matches!(
                    (&base.kind, name.name.as_str()),
                    (ExprKind::Name(m), "seeded") if m.name == "random"
                ) || matches!(
                    (&base.kind, name.name.as_str()),
                    (ExprKind::Name(m), "on") if m.name == "gpu"
                )
            }
            _ => false,
        };
        if !takes_block || !self.at(&TokenKind::LBrace) {
            return call;
        }
        let call = Expr {
            kind: call,
            span: self.span_from(start),
        };
        ExprKind::Scoped {
            call: Box::new(call),
            body: self.block(),
        }
    }

    fn with_fields(&mut self) -> Vec<(kavach_ast::Ident, Expr)> {
        let mut fields = Vec::new();
        // `user with changes` (spec 2.24): one field with no name.
        if !self.at(&TokenKind::LBrace) && !self.at(&TokenKind::Newline) {
            let span = self.span();
            let name = kavach_ast::Ident {
                name: String::new(),
                span,
            };
            fields.push((name, self.unary()));
            return fields;
        }
        if !self.expect(&TokenKind::LBrace, "`{` after `with`") {
            return fields;
        }
        loop {
            self.skip_newlines();
            if self.at(&TokenKind::RBrace) || self.at(&TokenKind::Eof) {
                break;
            }
            let name = self.ident("a field name");
            self.expect(&TokenKind::Colon, "`:` and the new value");
            fields.push((name, self.expr()));
            if !self.eat(&TokenKind::Comma) && !self.at(&TokenKind::Newline) {
                break;
            }
        }
        self.skip_newlines();
        self.expect(&TokenKind::RBrace, "`}` to close `with`");
        fields
    }
}
