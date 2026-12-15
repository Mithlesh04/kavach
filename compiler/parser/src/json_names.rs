// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A field's name in JSON (spec 2.12, *JSON names*, decision 0290):
//! `kind: String as "type"` beside one field, and `json camel` on a
//! record for all of them.

use crate::parser::Parser;
use kavach_ast::{Code, ExprKind, Ident, StrPart};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// `json camel` before a record's `{`: whether it is there.
    pub(crate) fn json_camel(&mut self) -> bool {
        if !self.at_word("json") {
            return false;
        }
        let start = self.span();
        self.bump();
        let camel = self.at_word("camel");
        if camel {
            self.bump();
        } else {
            self.error_here(
                Code::Syntax,
                "expected `camel` after `json`: `type User json camel { … }` names each field in JSON in camelCase (spec 2.12)",
            );
            if self.at(&TokenKind::Ident) {
                self.bump();
            }
        }
        if camel && self.at(&TokenKind::Eq) {
            let span = self.span_from(start);
            self.error(
                span,
                Code::Syntax,
                "`json camel` goes on a record: in a union, name a variant's field with `as`, as in `Paid(order_id: Int as \"orderId\")` (spec 2.12)",
            );
        }
        camel
    }

    /// `as "type"` after the type of `field`: its name in JSON.
    pub(crate) fn json_name(&mut self, field: &Ident) -> Option<Ident> {
        if !self.eat_kw(Keyword::As) {
            return None;
        }
        let start = self.span();
        if !self.at(&TokenKind::StrStart) {
            let message = format!(
                "a JSON name is text in quotes: `{}: … as \"type\"` (spec 2.12)",
                field.name
            );
            self.error_here(Code::Syntax, message);
            if self.at(&TokenKind::Ident) {
                self.bump();
            }
            return None;
        }
        let parts = match self.string() {
            ExprKind::Str(parts) => parts,
            _ => Vec::new(),
        };
        let span = self.span_from(start);
        let mut name = String::new();
        for part in parts {
            match part {
                StrPart::Text(t) => name.push_str(&t),
                StrPart::Expr(_) => {
                    let message =
                        "a JSON name is fixed when compiling: write it without `{…}` (spec 2.12)";
                    self.error(span, Code::Syntax, message);
                    return None;
                }
            }
        }
        if name.is_empty() {
            self.error(span, Code::Syntax, "a JSON name can't be empty (spec 2.12)");
            return None;
        }
        Some(Ident { name, span })
    }

    /// `as "type"` after the default of `field`, where it can't be: an
    /// error, and the name.
    pub(crate) fn late_json_name(&mut self, field: &Ident) -> Option<Ident> {
        let start = self.span();
        let json = self.json_name(field)?;
        let span = self.span_from(start);
        let message = format!(
            "a JSON name goes before the default: `{}: … as \"{}\" = …` (spec 2.12)",
            field.name, json.name
        );
        self.error(span, Code::Syntax, message);
        Some(json)
    }
}
