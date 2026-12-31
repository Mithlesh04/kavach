// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Operators and postfix chains (spec 1.8): `catch` is loosest, then the
//! binary precedence table, then unary operators, then calls and fields.

use crate::parser::Parser;
use kavach_ast::{BinaryOp, Code, Expr, ExprKind, Span, UnaryOp};
use kavach_lexer::{Keyword, TokenKind};

pub(crate) const COMPARISON: u8 = 4;
const RANGE: u8 = 5;

/// Spec 1.8, loosest first: `??`, `or`, `and`, comparisons, ranges, `|`,
/// `^`, `&`, shifts, `+ -`, `* / %`.
fn binary_op(kind: &TokenKind) -> Option<(BinaryOp, u8)> {
    use TokenKind::*;
    Some(match kind {
        QuestionQuestion => (BinaryOp::Default, 1),
        Keyword(self::Keyword::Or) => (BinaryOp::Or, 2),
        Keyword(self::Keyword::And) => (BinaryOp::And, 3),
        EqEq => (BinaryOp::Eq, COMPARISON),
        NotEq => (BinaryOp::NotEq, COMPARISON),
        Lt => (BinaryOp::Lt, COMPARISON),
        Le => (BinaryOp::Le, COMPARISON),
        Gt => (BinaryOp::Gt, COMPARISON),
        Ge => (BinaryOp::Ge, COMPARISON),
        DotDot => (BinaryOp::Range, RANGE),
        DotDotEq => (BinaryOp::RangeInclusive, RANGE),
        Pipe => (BinaryOp::BitOr, 6),
        Caret => (BinaryOp::BitXor, 7),
        Amp => (BinaryOp::BitAnd, 8),
        Shl => (BinaryOp::Shl, 9),
        Shr => (BinaryOp::Shr, 9),
        Plus => (BinaryOp::Add, 10),
        Minus => (BinaryOp::Sub, 10),
        Star => (BinaryOp::Mul, 11),
        Slash => (BinaryOp::Div, 11),
        Percent => (BinaryOp::Rem, 11),
        At => (BinaryOp::MatMul, 11),
        _ => return None,
    })
}

impl Parser<'_> {
    pub(crate) fn expr(&mut self) -> Expr {
        let start = self.span();
        let expr = self.binary(0);
        if !self.eat_kw(Keyword::Catch) {
            return expr;
        }
        let named = self.at(&TokenKind::Ident) && *self.nth(1) == TokenKind::FatArrow;
        let binding = named.then(|| {
            let name = self.ident("a name for the error");
            self.bump();
            name
        });
        let binding = binding.or_else(|| self.caught_name());
        // `a catch b catch c` is `a catch (b catch c)` (spec 5.3).
        let handler = self.expr();
        Expr {
            kind: ExprKind::Catch {
                expr: Box::new(expr),
                binding,
                handler: Box::new(handler),
            },
            span: self.span_from(start),
        }
    }

    fn binary(&mut self, min: u8) -> Expr {
        let start = self.span();
        let mut lhs = self.unary();
        let mut last_prec = None;
        loop {
            // `x is Circle` (spec 2.15): `is` is a keyword only here (1.6).
            // `x instanceof Circle`: JavaScript's, read as `x is Circle`.
            let instance = self.at_word("instanceof") && *self.nth(1) == TokenKind::Ident;
            if COMPARISON >= min && (instance || self.at_is()) {
                if instance {
                    let (x, ty) = (lhs.span.text(self.src), self.nth_text(1));
                    let message =
                        format!("Kavach has no `instanceof`: write `{x} is {ty}` (spec 2.15)");
                    self.error_here(Code::NotKavach, message);
                }
                self.bump();
                let ty = self.type_expr();
                self.fields_after_is(lhs.span.text(self.src), ty.span.text(self.src));
                lhs = Expr {
                    kind: ExprKind::Is(Box::new(lhs), ty),
                    span: self.span_from(start),
                };
                continue;
            }
            // `x is not none`, `x is not Circle`: Python's.
            let not = *self.nth(1) == TokenKind::Keyword(Keyword::Not);
            let of = if not { 2 } else { 1 };
            if COMPARISON >= min
                && self.at_word("is")
                && (not || *self.nth(1) == TokenKind::Keyword(Keyword::None))
            {
                let x = lhs.span.text(self.src);
                let message = match (self.nth(of), not) {
                    (TokenKind::Keyword(Keyword::None), true) => {
                        format!("`none` is a value: write `{x} != none` (spec 2.7)")
                    }
                    (TokenKind::Keyword(Keyword::None), false) => {
                        format!("`none` is a value: write `{x} == none` (spec 2.7)")
                    }
                    _ => format!(
                        "Kavach has no `is not`: write `not ({x} is {})` (spec 2.15)",
                        self.nth_text(of)
                    ),
                };
                self.error_here(Code::NotKavach, message);
                self.go_back(self.position() + of + 1);
                continue;
            }
            // `x in xs` outside a `for` (spec 1.8): Python's, not Kavach's.
            if COMPARISON >= min && self.at_kw(Keyword::In) {
                self.error_here(
                    Code::NotKavach,
                    "`x in xs` isn't Kavach outside a `for`: write `xs.contains(x)` (spec 1.8)",
                );
                self.bump();
                self.binary(COMPARISON + 1);
                continue;
            }
            let Some((op, prec)) = binary_op(self.kind()).or_else(|| self.word_operator(min))
            else {
                break;
            };
            if prec < min {
                break;
            }
            if last_prec == Some(prec) && prec == RANGE {
                self.error_here(
                    Code::Syntax,
                    "ranges can't be chained: use `and` or parentheses",
                );
            }
            let chained = last_prec == Some(prec) && prec == COMPARISON;
            last_prec = Some(prec);
            if op == BinaryOp::Shr {
                self.third_angle(&lhs);
            }
            self.bump();
            // `0..` (spec 1.8): a range always has an end.
            if prec == RANGE
                && matches!(
                    self.kind(),
                    TokenKind::LBrace
                        | TokenKind::RParen
                        | TokenKind::RBracket
                        | TokenKind::Comma
                        | TokenKind::Newline
                        | TokenKind::Eof
                )
            {
                let from = lhs.span.text(self.src);
                self.error_here(
                    Code::Syntax,
                    format!("a range needs an end: write `{from}..infinity` for one that never ends (spec 1.8)"),
                );
                break;
            }
            // `a ?? b ?? c` is `a ?? (b ?? c)` (spec 1.8).
            let rhs = self.binary(if op == BinaryOp::Default {
                prec
            } else {
                prec + 1
            });
            // `a < b < c` (spec 1.8): the comparisons so far, one more.
            let kind = match lhs.kind {
                ExprKind::Binary(first, a, b) if chained => {
                    ExprKind::Compare(a, vec![(first, *b), (op, rhs)])
                }
                ExprKind::Compare(a, mut links) if chained => {
                    links.push((op, rhs));
                    ExprKind::Compare(a, links)
                }
                kind => ExprKind::Binary(
                    op,
                    Box::new(Expr {
                        kind,
                        span: lhs.span,
                    }),
                    Box::new(rhs),
                ),
            };
            lhs = Expr {
                kind,
                span: self.span_from(start),
            };
        }
        lhs
    }

    /// Whether `is` and a type follow: a type check (spec 2.15).
    fn at_is(&self) -> bool {
        self.at_word("is")
            && matches!(
                self.nth(1),
                TokenKind::Ident
                    | TokenKind::LBracket
                    | TokenKind::LBrace
                    | TokenKind::LParen
                    | TokenKind::Keyword(Keyword::Fn)
            )
    }

    pub(crate) fn unary(&mut self) -> Expr {
        let start = self.span();
        let op = match self.kind() {
            TokenKind::Minus => UnaryOp::Neg,
            TokenKind::Keyword(Keyword::Not) => UnaryOp::Not,
            TokenKind::Tilde => UnaryOp::BitNot,
            TokenKind::Star => UnaryOp::Deref,
            _ => return self.prefix_keyword(),
        };
        // `-7.abs()` is 7 (spec 1.8): the minus belongs to the literal.
        if op == UnaryOp::Neg
            && matches!(
                self.nth(1),
                TokenKind::Int(_) | TokenKind::BigInt | TokenKind::Float
            )
            && *self.nth(2) == TokenKind::Dot
        {
            self.bump();
            let literal = self.primary();
            let negative = Expr {
                kind: ExprKind::Unary(op, Box::new(literal)),
                span: self.span_from(start),
            };
            let base = self.postfix(negative);
            return self.power(base, start);
        }
        self.bump();
        let operand = self.unary();
        Expr {
            kind: ExprKind::Unary(op, Box::new(operand)),
            span: self.span_from(start),
        }
    }

    /// `try`, `fail`, `return`, `break`, `continue` and `spawn`.
    fn prefix_keyword(&mut self) -> Expr {
        let start = self.span();
        let kind = match self.kind() {
            TokenKind::Keyword(Keyword::Try) => {
                self.bump();
                let expr = Box::new(self.unary());
                let context = self.at_word("context").then(|| {
                    self.bump();
                    Box::new(self.unary())
                });
                ExprKind::Try { expr, context }
            }
            TokenKind::Keyword(Keyword::Fail) => {
                self.bump();
                ExprKind::Fail(Box::new(self.expr()))
            }
            TokenKind::Keyword(Keyword::Return) => {
                self.bump();
                let ends = self.at_end_of_line()
                    || matches!(self.kind(), TokenKind::RParen | TokenKind::Comma);
                ExprKind::Return((!ends).then(|| Box::new(self.expr())))
            }
            TokenKind::Keyword(Keyword::Break) => {
                self.bump();
                ExprKind::Break(self.label_after_jump())
            }
            TokenKind::Keyword(Keyword::Continue) => {
                self.bump();
                ExprKind::Continue(self.label_after_jump())
            }
            TokenKind::Keyword(Keyword::Spawn) => {
                self.bump();
                let kind = self.spawn_kind();
                let x = Box::new(self.unary());
                // `spawn work() within 5.seconds` (spec 9.6).
                let within = self.at_word("within").then(|| {
                    self.bump();
                    Box::new(self.unary())
                });
                ExprKind::Spawn(kind, x, within)
            }
            TokenKind::Ident if self.at_value_place() => self.value_place(),
            _ => {
                let primary = self.primary();
                let base = self.postfix(primary);
                return self.power(base, start);
            }
        };
        Expr {
            kind,
            span: self.span_from(start),
        }
    }

    /// `base ** exponent` (spec 1.8): tighter than a minus on its left
    /// (`-2 ** 2` is `-(2 ** 2)`), and right to left, since the exponent
    /// is a unary expression that may hold another `**`.
    fn power(&mut self, base: Expr, start: Span) -> Expr {
        if !self.at(&TokenKind::StarStar) {
            return base;
        }
        self.bump();
        let exponent = self.unary();
        Expr {
            kind: ExprKind::Binary(BinaryOp::Pow, Box::new(base), Box::new(exponent)),
            span: self.span_from(start),
        }
    }

    fn postfix(&mut self, expr: Expr) -> Expr {
        self.chain(expr, false)
    }

    /// `expr` and the chain after it. `held` for the rest of a `?.` chain
    /// (spec 2.7), which ends at `.unwrap(` and at `with`: those read the
    /// optional the whole chain gives.
    pub(crate) fn chain(&mut self, mut expr: Expr, held: bool) -> Expr {
        let start = expr.span;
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
                    let call = ExprKind::Call {
                        callee: Box::new(expr),
                        generics: Vec::new(),
                        args: self.args(),
                    };
                    self.scoped(call, start)
                }
                TokenKind::Lt if self.generic_call_follows(&expr) => {
                    let generics = self.type_args();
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
                        args: self.args(),
                    }
                }
                TokenKind::LBracket => {
                    self.bump();
                    let index = self.index_inside();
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
                        fields: self.with_fields(),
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
