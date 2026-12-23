// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tags (spec 1.16, decision 0323): `<name a={x} b="y">content</name>`
//! is the call `name(a: x, b: "y", children: […])`. The content is a
//! list literal: text and the holes beside it make one `Content` item,
//! each tag inside one more, and an `if` or `for` in a hole is an item
//! `if` or `for` (spec 2.2) whose last expressions are `Content` again.
//! The checker decides what each `Content` gives, by its types.

use crate::parser::Parser;
use kavach_ast::{Arg, BinaryOp, Block, Code, Expr, ExprKind, Ident, Span, StmtKind, StrPart};
use kavach_lexer::TokenKind;

impl Parser<'_> {
    /// A tag, from its `<` to its `/>` or closing tag.
    pub(crate) fn tag(&mut self) -> ExprKind {
        let open = self.span();
        self.bump();
        let callee = self.tag_callee(open);
        let mut args = Vec::new();
        let mut key = None;
        loop {
            match self.kind() {
                TokenKind::TagEnd | TokenKind::TagSelfClose | TokenKind::Eof => break,
                _ => {}
            }
            let Some(arg) = self.attribute() else {
                continue;
            };
            match arg.name.as_ref().is_some_and(|n| n.name == "key") {
                true => key = Some(arg),
                false => args.push(arg),
            }
        }
        if self.at(&TokenKind::TagEnd) {
            let start = self.span();
            self.bump();
            let items = self.content();
            let span = self.span_from(start);
            if let Some(given) = args
                .iter()
                .find(|a| a.name.as_ref().is_some_and(|n| n.name == "children"))
            {
                let at = given.name.as_ref().map_or(span, |n| n.span);
                self.error(at, Code::Arguments, "`children` is given twice: by this attribute and by the tag's content. Leave one out (spec 1.16)");
            } else if !items.is_empty() {
                let name = Ident {
                    name: "children".to_string(),
                    span: Span::new(start.start as usize, start.end as usize),
                };
                let list = Expr {
                    kind: ExprKind::ListOf(items),
                    span,
                };
                args.push(Arg {
                    name: Some(name),
                    value: list,
                });
            }
        } else {
            self.eat(&TokenKind::TagSelfClose);
        }
        args.extend(key);
        ExprKind::Call {
            callee: Box::new(callee),
            generics: Vec::new(),
            args,
        }
    }

    /// The tag's name: a function, or a module and a function. It is
    /// written as declared, in `snake_case`.
    fn tag_callee(&mut self, open: Span) -> Expr {
        // `<>`: the lexer has said what to write.
        if self.at(&TokenKind::TagEnd) {
            return Expr {
                kind: ExprKind::Error,
                span: open,
            };
        }
        let first = self.ident("a function's name after `<`");
        if !first.name.is_empty() {
            self.tag_names.push(first.span.start);
        }
        let mut callee = Expr {
            span: first.span,
            kind: ExprKind::Name(first.clone()),
        };
        let mut last = first;
        while self.eat(&TokenKind::Dot) {
            let name = self.ident("a function's name after `.`");
            let span = Span::new(callee.span.start as usize, name.span.end as usize);
            last = name.clone();
            callee = Expr {
                kind: ExprKind::Field {
                    base: Box::new(callee),
                    name,
                    optional: false,
                },
                span,
            };
        }
        if last.name.starts_with(|c: char| c.is_uppercase()) {
            let fix = snake_case(&last.name);
            let message = format!(
                "a tag calls a function, and functions are named in snake_case: write `<{fix} />` (spec 1.16)"
            );
            self.error(
                Span::new(open.start as usize, last.span.end as usize),
                Code::NotKavach,
                message,
            );
        }
        callee
    }

    /// One attribute: `name`, `name="text"` or `name={value}`, as a named
    /// argument; `None` after an error.
    fn attribute(&mut self) -> Option<Arg> {
        if self.at(&TokenKind::LBrace) && *self.nth(1) == TokenKind::Ellipsis {
            self.error_here(
                Code::NotKavach,
                "Kavach has no spreading in a tag: give each argument by its name (spec 1.16)",
            );
            self.skip_hole();
            return None;
        }
        if !matches!(self.kind(), TokenKind::Ident | TokenKind::Keyword(_)) {
            self.error_here(
                Code::Syntax,
                "expected an attribute: `name`, `name=\"text\"` or `name={value}` (spec 1.16)",
            );
            self.bump();
            return None;
        }
        let name = self.ident("an attribute's name");
        if self.at(&TokenKind::Minus) {
            let message = "an attribute is a parameter, so its name has no `-`: write it with `_` (spec 1.16)";
            self.error(name.span, Code::Syntax, message);
            while self.eat(&TokenKind::Minus) {
                self.ident("an attribute's name");
            }
        }
        let value = if self.eat(&TokenKind::Eq) {
            let start = self.span();
            match self.kind() {
                TokenKind::StrStart => {
                    let kind = self.string();
                    Expr {
                        kind,
                        span: self.span_from(start),
                    }
                }
                TokenKind::LBrace => {
                    self.bump();
                    let value = self.expr();
                    self.expect(&TokenKind::RBrace, "`}` to close the attribute's value");
                    value
                }
                _ => {
                    self.error_here(Code::Syntax, "an attribute's value is text in quotes or a value in braces: `name=\"text\"` or `name={value}` (spec 1.16)");
                    self.bump();
                    return None;
                }
            }
        } else {
            Expr {
                kind: ExprKind::Bool(true),
                span: name.span,
            }
        };
        Some(Arg {
            name: Some(name),
            value,
        })
    }

    /// Skips a `{…}`, its brackets balanced.
    fn skip_hole(&mut self) {
        let mut depth = 0usize;
        loop {
            match self.kind() {
                TokenKind::Eof => return,
                TokenKind::LBrace => depth += 1,
                TokenKind::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        self.bump();
                        return;
                    }
                }
                _ => {}
            }
            self.bump();
        }
    }

    /// The content up to the closing tag, as the items of `children`.
    fn content(&mut self) -> Vec<Expr> {
        let mut items = Vec::new();
        let mut run: Vec<StrPart> = Vec::new();
        let mut from: Option<Span> = None;
        loop {
            let at = self.span();
            match self.kind().clone() {
                TokenKind::TagText(text) => {
                    self.bump();
                    run.push(StrPart::Text(text));
                    from.get_or_insert(at);
                }
                TokenKind::LBrace => {
                    let Some(e) = self.hole() else {
                        continue;
                    };
                    if matches!(
                        e.kind,
                        ExprKind::If { .. }
                            | ExprKind::IfLet { .. }
                            | ExprKind::ItemsFor { .. }
                            | ExprKind::Match { .. }
                    ) {
                        self.flush(&mut run, &mut from, &mut items);
                        items.push(content_tails(e));
                    } else {
                        from.get_or_insert(e.span);
                        run.push(StrPart::Expr(e));
                    }
                }
                TokenKind::TagOpen => {
                    self.flush(&mut run, &mut from, &mut items);
                    let kind = self.tag();
                    let e = Expr {
                        kind,
                        span: self.span_from(at),
                    };
                    items.push(content_of(e));
                }
                TokenKind::TagClose | TokenKind::Eof => break,
                _ => {
                    self.error_here(Code::Syntax, "unexpected token in a tag's content");
                    self.bump();
                }
            }
        }
        self.flush(&mut run, &mut from, &mut items);
        self.eat(&TokenKind::TagClose);
        items
    }

    /// The text and holes read since the last item, as one `Content`.
    fn flush(&mut self, run: &mut Vec<StrPart>, from: &mut Option<Span>, items: &mut Vec<Expr>) {
        let Some(start) = from.take() else {
            return;
        };
        items.push(Expr {
            kind: ExprKind::Content(std::mem::take(run)),
            span: self.span_from(start),
        });
    }

    /// A `{…}` in the content: an expression, an item `if` or `for`, or
    /// nothing for `{}` and `{/* … */}`.
    fn hole(&mut self) -> Option<Expr> {
        self.bump();
        if self.eat(&TokenKind::RBrace) {
            return None;
        }
        if self.at(&TokenKind::Ellipsis) {
            self.error_here(Code::NotKavach, "Kavach has no spreading in a tag: a list in a hole gives its items already, as `{rows}` (spec 1.16)");
            self.skip_rest_of_hole();
            return None;
        }
        let mut forms = false;
        let e = self.list_item(&mut forms);
        if let ExprKind::Binary(BinaryOp::And | BinaryOp::Or, _, _) = e.kind {
            self.error(e.span, Code::NotKavach, "a hole shows what it holds, and `and` gives a `Bool`: write `{if ok { <p>Hi</p> }}` (spec 1.16)");
        }
        self.expect(&TokenKind::RBrace, "`}` to close the hole");
        Some(e)
    }

    fn skip_rest_of_hole(&mut self) {
        while !matches!(self.kind(), TokenKind::RBrace | TokenKind::Eof) {
            self.bump();
        }
        self.eat(&TokenKind::RBrace);
    }
}

/// `e` as a `Content` item of its own.
fn content_of(e: Expr) -> Expr {
    let span = e.span;
    Expr {
        kind: ExprKind::Content(vec![StrPart::Expr(e)]),
        span,
    }
}

/// An item `if`, `for` or `match` from a hole, its last expressions made
/// `Content` items, so what each gives follows the hole's rules.
fn content_tails(mut e: Expr) -> Expr {
    match &mut e.kind {
        ExprKind::ItemsFor { body, .. } => tail(body),
        ExprKind::If {
            then, otherwise, ..
        }
        | ExprKind::IfLet {
            then, otherwise, ..
        } => {
            tail(then);
            if let Some(o) = otherwise {
                let span = o.span;
                let other = std::mem::replace(&mut **o, placeholder(span));
                **o = match other.kind {
                    ExprKind::Block(mut b) => {
                        tail(&mut b);
                        Expr {
                            kind: ExprKind::Block(b),
                            span: other.span,
                        }
                    }
                    ExprKind::NoItem => other,
                    _ => content_tails(other),
                };
            }
        }
        _ => return content_of(e),
    }
    e
}

/// Makes the last expression of item body `b` a `Content` item.
fn tail(b: &mut Block) {
    let Some(last) = b.stmts.last_mut() else {
        return;
    };
    if let StmtKind::Expr(x) = &mut last.kind
        && !matches!(x.kind, ExprKind::NoItem)
    {
        let taken = std::mem::replace(x, placeholder(x.span));
        *x = content_tails(taken);
    }
}

fn placeholder(span: Span) -> Expr {
    Expr {
        kind: ExprKind::Error,
        span,
    }
}

/// `CartRow` as `cart_row`.
fn snake_case(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
