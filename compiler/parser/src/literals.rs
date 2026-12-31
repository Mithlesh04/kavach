// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tagged literals (spec 10.15): the `literal` declaration, and `sql"…"`,
//! `` sql`…` `` or `pg.sql"…"`, a name written right before a string.

use crate::parser::Parser;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_lexer::TokenKind;

impl Parser<'_> {
    /// The float literal here, without its `_`. An exponent past 10,000
    /// either way is refused, as in text (spec 2.1): written out in full,
    /// `1e4000000000` has more digits than memory holds.
    pub(crate) fn float_text(&mut self) -> String {
        let text = self.text().replace('_', "");
        let fits = text.split_once(['e', 'E']).is_none_or(|(_, e)| {
            e.parse::<i32>()
                .is_ok_and(|e| (-10_000..=10_000).contains(&e))
        });
        if fits {
            return text;
        }
        self.error_here(
            Code::Syntax,
            format!("`{text}` is out of range: an exponent goes from -10,000 to 10,000 (spec 2.1)"),
        );
        "0.0".to_string()
    }

    /// Whether a string starts right where `before` ends: `sql"…"`.
    pub(crate) fn tag_follows(&self, before: Span) -> bool {
        self.at(&TokenKind::StrStart) && self.span().start == before.end
    }

    /// The tagged literal whose tag is `segments`, at its string.
    pub(crate) fn tagged(&mut self, segments: Vec<Ident>) -> ExprKind {
        let first = segments.first().map_or(self.span(), |s| s.span);
        let start = self.span();
        let text = self.string();
        let span = self.span_from(start);
        let path = Path {
            span: Span {
                start: first.start,
                end: start.start,
            },
            segments,
        };
        let value = Expr { kind: text, span };
        ExprKind::Tagged {
            tag: path,
            args: vec![Arg { name: None, value }],
        }
    }

    /// `literal sql: Query check check_sql param pg_param schema
    /// "db/schema.sql" language "sql"`; `schema?` for a file that may be
    /// missing.
    pub(crate) fn literal_decl(&mut self) -> LiteralDecl {
        self.bump(); // `literal`
        let name = self.ident("the tag's name");
        self.expect(&TokenKind::Colon, "`:` and the type the literal makes");
        let ty = self.type_expr();
        if self.at_word("check") {
            self.bump();
        } else {
            self.error_here(
                Code::Syntax,
                "`check` and the function that checks the text: `check check_sql`",
            );
        }
        let check = self.ident("the function that checks the text");
        let param = self.at_word("param").then(|| {
            self.bump();
            self.ident("the function that writes a parameter: `param pg_param`")
        });
        let mut schema_optional = false;
        let schema = self.at_word("schema").then(|| {
            self.bump();
            schema_optional = self.eat(&TokenKind::Question);
            self.text_or("the file the checker reads, as text: `schema \"db/schema.sql\"`")
        });
        let language = self.at_word("language").then(|| {
            self.bump();
            self.text_or("the language's name, as text: `language \"sql\"`")
                .map(|(t, _)| t)
        });
        LiteralDecl {
            name,
            ty,
            check,
            param,
            schema: schema.flatten(),
            schema_optional,
            language: language.flatten(),
        }
    }

    /// Text in quotes with nothing in braces, and where it is written; or
    /// an error saying `what` is expected.
    fn text_or(&mut self, what: &str) -> Option<(String, Span)> {
        let start = self.span();
        match self.plain_text() {
            Some(text) => Some((text, self.span_from(start))),
            None => {
                self.error_here(Code::Syntax, what);
                None
            }
        }
    }
}
