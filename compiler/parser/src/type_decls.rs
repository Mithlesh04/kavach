// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `type` declarations: unions (`type Status = Pending | Paid`) and records
//! with fields, invariants and methods (spec 2.4-2.6, 7.3).

use crate::parser::{Parser, keyword_as_name};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    pub(crate) fn type_decl(&mut self) -> TypeDecl {
        self.bump();
        let name = self.ident("a type name");
        let generics = self.generic_params();
        let implements = self.implements();
        let camel = self.json_camel();
        let body = if self.eat(&TokenKind::Eq) {
            self.join_variant_lines();
            // `type Point = (x: Int, y: Int)` (spec 2.14), and `type Item
            // = String | [Int]`, an inline union only types can make (2.6).
            if self.at(&TokenKind::LParen) || self.type_union_ahead() {
                return TypeDecl {
                    name,
                    generics,
                    implements,
                    body: TypeBody::Alias(self.type_expr()),
                };
            }
            // `type NetId = distinct Int` (spec 2.21).
            if self.at_word("distinct")
                && matches!(
                    self.nth(1),
                    TokenKind::Ident | TokenKind::LBracket | TokenKind::LBrace | TokenKind::LParen
                )
            {
                let span = self.span();
                self.bump();
                let field = Field {
                    name: Ident {
                        name: "value".to_string(),
                        span,
                    },
                    ty: self.type_expr(),
                    json: Vec::new(),
                    default: None,
                    is_pub: true,
                    is_read: false,
                    is_secret: false,
                    docs: Vec::new(),
                };
                let body = RecordBody {
                    fields: vec![field],
                    methods: Vec::new(),
                    invariants: Vec::new(),
                    distinct: true,
                    c_union: false,
                    json_camel: false,
                };
                return TypeDecl {
                    name,
                    generics,
                    implements,
                    body: TypeBody::Record(body),
                };
            }
            let mut variants = vec![self.variant()];
            while self.eat(&TokenKind::Pipe) {
                variants.push(self.variant());
            }
            TypeBody::Union(variants)
        } else if self.at(&TokenKind::LBrace) {
            let mut record = self.record_body();
            record.json_camel = camel;
            TypeBody::Record(record)
        } else {
            let message = match self.at(&TokenKind::LParen) {
                true => {
                    "a type's fields go in braces, each on a line of its own: `type Point { … }` (spec 2.4)"
                }
                false => "expected `=` and variants, or `{` and fields",
            };
            self.error_here(Code::Syntax, message);
            TypeBody::Union(Vec::new())
        };
        TypeDecl {
            name,
            generics,
            implements,
            body,
        }
    }

    /// Makes one line of a union written over lines (spec 2.6): a line
    /// that starts with `|` goes on with it, and a `|` may come before the
    /// first variant. Doc comments before a variant are for readers.
    fn join_variant_lines(&mut self) {
        let mut at = 0;
        let mut depth = 0i32;
        let first = self.past_lines(at);
        if *self.nth(first) == TokenKind::Pipe {
            self.drop_tokens(at, first + 1);
        }
        loop {
            // At a variant's start.
            self.drop_tokens(at, self.past_lines(at));
            loop {
                use TokenKind::*;
                match self.nth(at) {
                    LParen | LBracket | LBrace => depth += 1,
                    RParen | RBracket | RBrace => depth -= 1,
                    Pipe if depth == 0 => break,
                    Newline if depth <= 0 => {
                        let next = self.past_lines(at);
                        if *self.nth(next) != Pipe {
                            return;
                        }
                        self.drop_tokens(at, next);
                        break;
                    }
                    Eof => return,
                    _ => {}
                }
                at += 1;
            }
            at += 1;
        }
    }

    /// Whether the members after `type X =` are types, not variants: one
    /// of them is written as only a type can be, as `[Int]`, `{String:
    /// Int}`, `Int?`, `Box<Int>`, `fn() -> Int`, `geo.Point` or `none`
    /// (spec 2.6). Bare names stay variants here; the driver makes a
    /// line of type names alone an inline union.
    fn type_union_ahead(&self) -> bool {
        use TokenKind::*;
        let mut n = 0;
        loop {
            // At a member's start.
            match self.nth(n) {
                LBracket | LBrace | Keyword(self::Keyword::Fn | self::Keyword::None) => {
                    return true;
                }
                // `partial User` (spec 2.24).
                Ident
                    if self.nth_text(n) == "partial"
                        && matches!(self.nth(n + 1), Ident | LParen) =>
                {
                    return true;
                }
                Ident => {
                    let lower = self.nth_text(n).starts_with(char::is_lowercase);
                    match self.nth(n + 1) {
                        Lt | Question => return true,
                        Dot if lower => return true,
                        // `User without password` (spec 2.24).
                        Ident
                            if matches!(self.nth_text(n + 1), "without" | "only")
                                && *self.nth(n + 2) == Ident =>
                        {
                            return true;
                        }
                        _ => {}
                    }
                }
                _ => return false,
            }
            // On to the next `|`, past a variant's fields or value.
            let mut depth = 0i32;
            loop {
                n += 1;
                match self.nth(n) {
                    LParen | LBracket | LBrace => depth += 1,
                    RParen | RBracket | RBrace => depth -= 1,
                    Pipe if depth == 0 => break,
                    Newline if depth <= 0 => return false,
                    Eof => return false,
                    _ => {}
                }
            }
            n += 1;
        }
    }

    fn variant(&mut self) -> Variant {
        // `"IN" | "US"`, as TypeScript writes a union (spec 2.6).
        if self.at(&TokenKind::StrStart) {
            return self.text_variant();
        }
        let mut name = self.ident("a variant name");
        // `U.S` or `New Zealand`: text that isn't one name (spec 2.6).
        if matches!(self.kind(), TokenKind::Dot | TokenKind::Ident) {
            name = self.spaced_variant(name);
        }
        let mut fields = Vec::new();
        if self.eat(&TokenKind::LParen) {
            while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
                // `Card(secret number: String)`, as a record field (2.11).
                let is_secret = self.eat_kw(Keyword::Secret);
                fields.push(self.field(Vec::new(), (false, false), is_secret));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            self.expect(&TokenKind::RParen, "`)`");
        }
        // `NotFound = 404`, `Get = "GET"`: an enum variant's value (2.6).
        let value = self
            .eat(&TokenKind::Eq)
            .then(|| self.variant_value())
            .flatten();
        Variant {
            name,
            fields,
            value,
        }
    }

    /// A variant's value: a whole number, or plain text in quotes (or in
    /// backticks, with nothing filled in).
    fn variant_value(&mut self) -> Option<VariantValue> {
        let negative = self.eat(&TokenKind::Minus);
        match self.kind().clone() {
            TokenKind::Int(n) => {
                self.bump();
                Some(VariantValue::Int(if negative {
                    -(n as i128)
                } else {
                    n as i128
                }))
            }
            TokenKind::StrStart if !negative => {
                let start = self.span();
                let ExprKind::Str(parts) = self.string() else {
                    return None;
                };
                let mut text = String::new();
                for part in parts {
                    match part {
                        StrPart::Text(t) => text.push_str(&t),
                        StrPart::Expr(_) => {
                            let span = self.span_from(start);
                            self.error(span, Code::Syntax, "a variant's text is fixed when compiling: write it without `{…}` (spec 2.6)");
                            return None;
                        }
                    }
                }
                Some(VariantValue::Text(text))
            }
            _ => {
                self.error_here(
                    Code::Syntax,
                    "expected a whole number or text in quotes for the variant",
                );
                None
            }
        }
    }

    /// `U.S` or `New Zealand` where a variant's name goes: refused, with
    /// the name and text to write instead. Gives that name.
    fn spaced_variant(&mut self, first: Ident) -> Ident {
        let start = first.span;
        while matches!(self.kind(), TokenKind::Dot | TokenKind::Ident) {
            self.bump();
        }
        let span = self.span_from(start);
        let text = span.text(self.src).to_string();
        let name = name_for(&text);
        self.error(
            span,
            Code::Syntax, format!(
                "`{text}` is not a variant name: a name is one word, with no dots or spaces. To keep this text, write `{name} = \"{text}\"` (spec 2.6)"
            ),
        );
        Ident { name, span }
    }

    /// `"IN"` where a variant goes: refused, with the name to write.
    fn text_variant(&mut self) -> Variant {
        let start = self.span();
        let text = match self.string() {
            ExprKind::Str(parts) => parts
                .iter()
                .map(|p| match p {
                    StrPart::Text(t) => t.as_str(),
                    StrPart::Expr(_) => "",
                })
                .collect::<String>(),
            _ => String::new(),
        };
        let span = self.span_from(start);
        let name = name_for(&text);
        self.error(
            span,
            Code::Syntax, format!(
                "a variant is a name, not text: to keep the text, write `{name} = \"{text}\"` (spec 2.6)"
            ),
        );
        Variant {
            name: Ident { name, span },
            fields: Vec::new(),
            value: Some(VariantValue::Text(text)),
        }
    }

    fn field(
        &mut self,
        docs: Vec<String>,
        (is_pub, is_read): (bool, bool),
        is_secret: bool,
    ) -> Field {
        let name = self.ident("a field name");
        // `summary?: String`: may be left out, so `String? = none` (2.4).
        let may_skip = self.eat(&TokenKind::Question);
        self.expect(&TokenKind::Colon, "`:` and the field's type");
        let mut ty = self.type_expr();
        let mut json = self.json_names(&name);
        let mut default = self.eat(&TokenKind::Eq).then(|| self.expr());
        if json.is_empty() && default.is_some() {
            json = self.late_json_names(&name);
        }
        if may_skip {
            if matches!(ty.kind, TypeKind::Optional(_)) {
                let message = format!(
                    "`{}?` already makes the field optional: write the type without `?`",
                    name.name
                );
                self.error(ty.span, Code::Syntax, message);
            } else {
                let span = ty.span;
                ty = TypeExpr {
                    kind: TypeKind::Optional(Box::new(ty)),
                    span,
                };
            }
            if let Some(d) = &default {
                let message = format!(
                    "`{0}?` is `none` when left out: for another default, write `{0}: T? = …`",
                    name.name
                );
                self.error(d.span, Code::Syntax, message);
            }
            default = Some(Expr {
                kind: ExprKind::None,
                span: name.span,
            });
        }
        Field {
            name,
            ty,
            json,
            default,
            is_pub,
            is_read,
            is_secret,
            docs,
        }
    }

    pub(crate) fn record_body(&mut self) -> RecordBody {
        let mut body = RecordBody {
            fields: Vec::new(),
            methods: Vec::new(),
            invariants: Vec::new(),
            distinct: false,
            c_union: false,
            json_camel: false,
        };
        let mut invariant = None;
        self.members(|p| {
            let start = p.span();
            let docs = p.docs();
            let is_pub = p.eat_kw(Keyword::Pub);
            let is_read = is_pub && p.pub_read();
            let is_secret = p.eat_kw(Keyword::Secret);
            if p.at_word("hook") && *p.nth(1) == TokenKind::Keyword(Keyword::Fn) {
                p.error_here(
                    Code::WrongPlace,
                    "`hook` goes only before a function outside a type: a method that calls a hook is a hook already, so leave the word out (spec 3.11)",
                );
                p.bump();
            }
            match p.kind() {
                TokenKind::Keyword(Keyword::Fn) => {
                    let kind = ItemKind::Fn(p.fn_decl(true));
                    body.methods.push(Item {
                        kind,
                        docs,
                        is_pub,
                        is_out: false,
                        span: p.span_from(start),
                    });
                }
                TokenKind::Keyword(Keyword::Invariant) => {
                    invariant.get_or_insert(p.span());
                    p.bump();
                    body.invariants.push(p.expr());
                }
                TokenKind::Ident => {
                    if let Some(at) = invariant.take() {
                        p.error(at, Code::Contract, "`invariant` goes after the type's fields: move it below the last one (spec 7.8)");
                    }
                    let field = p.field(docs, (is_pub, is_read), is_secret);
                    body.fields.push(field);
                    if p.at(&TokenKind::Comma) {
                        p.error_here(
                            Code::Syntax,
                            "each field goes on a line of its own, with no `,` between them (spec 2.4)",
                        );
                        p.recover_line();
                    }
                }
                _ => {
                    let at = p.position();
                    let keyword = match p.token_at(at) {
                        TokenKind::Keyword(k) if *p.token_at(at + 1) == TokenKind::Colon => {
                            Some(k.as_str())
                        }
                        _ => None,
                    };
                    match keyword {
                        Some(k) => {
                            let message = keyword_as_name(k, "a field name");
                            let json = format!("in JSON it can be `{k}`: `kind: … as \"{k}\"`");
                            p.error_here(Code::Syntax, format!("{message}; {json} (spec 2.12)"));
                        }
                        None => {
                            p.error_here(Code::Syntax, "expected a field, a method or an invariant")
                        }
                    }
                    p.recover_line();
                }
            }
        });
        body
    }
}

/// A variant name for `text`, for a message: each word capitalized,
/// short words in capitals kept (`U.S` is `US`, `"SPAIN"` is `Spain`).
fn name_for(text: &str) -> String {
    let words =
        text.split(|c: char| c.is_whitespace() || (c.is_ascii() && !c.is_ascii_alphanumeric()));
    let mut name = String::new();
    for word in words.filter(|w| !w.is_empty()) {
        if word.len() <= 3
            && word
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            name.push_str(word);
            continue;
        }
        let mut chars = word.chars();
        if let Some(c) = chars.next() {
            name.extend(c.to_uppercase());
            name.extend(chars.flat_map(char::to_lowercase));
        }
    }
    match name.chars().next() {
        Some(c) if c.is_alphabetic() => name,
        _ => "Name".to_string(),
    }
}
