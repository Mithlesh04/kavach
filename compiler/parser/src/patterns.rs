// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Patterns for `match`, `let` and `for` (spec 4.3).

use crate::parser::{Parser, keyword_as_name};
use kavach_ast::{Code, FieldPattern, ListItem, MapKey, Pattern, PatternKind, RecordFieldPattern};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// The patterns of a `match` arm: one, or several with `|` between
    /// them (spec 4.3). `told`: the arm began with `case`, so a `:` ends it.
    pub(crate) fn arm_patterns(&mut self, told: bool) -> Pattern {
        let start = self.span();
        let one = |p: &mut Self| if told { p.pattern() } else { p.arm_pattern() };
        let first = one(self);
        let mut all = vec![first];
        loop {
            // A `|` may start the next line.
            if self.at(&TokenKind::Newline) && *self.nth(1) == TokenKind::Pipe {
                self.bump();
            }
            // `1, 2 =>` and `1 or 2 =>` of other languages.
            let other = match self.kind() {
                TokenKind::Pipe => false,
                TokenKind::Comma => *self.nth(1) != TokenKind::Newline,
                TokenKind::Keyword(Keyword::Or) => true,
                _ => break,
            };
            if other {
                self.error_here(
                    Code::NotKavach,
                    "an arm's patterns have `|` between them: `1 | 2 => …` (spec 4.3)",
                );
            }
            self.bump();
            self.skip_newlines();
            all.push(one(self));
        }
        if all.len() == 1 {
            return all.remove(0);
        }
        Pattern {
            kind: PatternKind::AnyOf(all),
            span: self.span_from(start),
        }
    }

    /// One pattern of a `match` arm: any pattern, or `s: String`, a member of
    /// an inline union with a name for it (spec 2.6).
    pub(crate) fn arm_pattern(&mut self) -> Pattern {
        if !(self.at(&TokenKind::Ident) && *self.nth(1) == TokenKind::Colon) {
            return self.pattern();
        }
        let start = self.span();
        let name = self.ident("a name for the value");
        self.bump();
        let ty = self.type_in(true);
        Pattern {
            kind: PatternKind::Typed(name, ty),
            span: self.span_from(start),
        }
    }

    /// The `=>` after an arm's pattern, where other languages write `:`
    /// or `->`.
    /// `told`: the arm began with `case`, and its `:` is that mistake too.
    pub(crate) fn arm_arrow(&mut self, told: bool) {
        match self.kind() {
            TokenKind::Colon | TokenKind::Arrow if told => self.bump(),
            TokenKind::Colon | TokenKind::Arrow => {
                self.error_here(
                    Code::NotKavach,
                    "Kavach writes `=>` after a pattern: `1 => …` (spec 4.3)",
                );
                self.bump();
            }
            _ => {
                self.expect(&TokenKind::FatArrow, "`=>` after the pattern");
            }
        }
    }

    /// A pattern inside another's brackets, where no `|` goes.
    fn inner_pattern(&mut self) -> Pattern {
        let p = self.pattern();
        if self.at(&TokenKind::Pipe) {
            self.error_here(
                Code::Syntax,
                "`|` goes between an arm's whole patterns: `(1, x) | (2, x) => …` (spec 4.3)",
            );
            while self.eat(&TokenKind::Pipe) {
                self.pattern();
            }
        }
        p
    }

    pub(crate) fn pattern(&mut self) -> Pattern {
        let start = self.span();
        let kind = match self.kind() {
            TokenKind::Ident => self.name_pattern(),
            TokenKind::Keyword(Keyword::None) => {
                self.bump();
                PatternKind::None
            }
            TokenKind::LParen => {
                self.bump();
                let mut items = Vec::new();
                while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
                    items.push(self.inner_pattern());
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "`)`");
                PatternKind::Tuple(items)
            }
            TokenKind::LBracket => self.list_pattern(),
            TokenKind::LBrace => self.record_pattern(),
            TokenKind::Int(_)
            | TokenKind::BigInt
            | TokenKind::Float
            | TokenKind::Char(_)
            | TokenKind::StrStart
            | TokenKind::Minus
            | TokenKind::Keyword(Keyword::True | Keyword::False) => {
                let lo = self.unary();
                let inclusive = self.at(&TokenKind::DotDotEq);
                if inclusive || self.at(&TokenKind::DotDot) {
                    self.bump();
                    let hi = self.unary();
                    PatternKind::Range { lo, hi, inclusive }
                } else {
                    PatternKind::Literal(lo)
                }
            }
            // `else => …` in a `match`.
            TokenKind::Keyword(Keyword::Else)
                if matches!(
                    self.nth(1),
                    TokenKind::FatArrow | TokenKind::Arrow | TokenKind::Colon
                ) =>
            {
                self.error_here(
                    Code::NotKavach,
                    "the arm for every other value is `_ => …` (spec 4.3)",
                );
                self.bump();
                PatternKind::Wildcard
            }
            // `const match = 3`: a keyword where a name goes (spec 1.6).
            TokenKind::Keyword(k) => {
                self.error_here(Code::Syntax, keyword_as_name(k.as_str(), "a variable name"));
                self.bump();
                PatternKind::Wildcard
            }
            _ => {
                self.error_here(Code::Syntax, "expected a pattern");
                if !self.at_end_of_line() && !self.at(&TokenKind::FatArrow) {
                    self.bump();
                }
                PatternKind::Wildcard
            }
        };
        Pattern {
            kind,
            span: self.span_from(start),
        }
    }

    /// `[first, second = 0, ...rest]` (spec 1.12). A key in it is a
    /// dict's, whose pattern is written with braces: an error says so.
    fn list_pattern(&mut self) -> PatternKind {
        let open = self.span();
        self.bump();
        let mut items = Vec::new();
        let mut rest = None;
        while !self.at(&TokenKind::RBracket) && !self.at(&TokenKind::Eof) {
            if self.eat(&TokenKind::Ellipsis) {
                rest = Some(self.ident("a name for the rest of the list"));
                if !self.at(&TokenKind::RBracket) {
                    self.error_here(Code::Syntax, "`...rest` comes last in a list pattern");
                    // The items after it, skipped to the `]`: one mistake,
                    // one message.
                    while !self.at(&TokenKind::RBracket) && !self.at_end_of_line() {
                        self.bump();
                    }
                }
                break;
            }
            let key = match self.key_follows() {
                true => self.map_key(),
                false => None,
            };
            if key.is_some() {
                self.error(
                    open,
                    Code::Syntax,
                    "a dict pattern is written with braces, as a dict is: `{\"anna\": a}` (spec 1.12)",
                );
            }
            let pattern = self.pattern();
            let default = self.eat(&TokenKind::Eq).then(|| self.expr());
            items.push(ListItem {
                key,
                pattern,
                default,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RBracket, "`]`");
        PatternKind::List { items, rest }
    }

    /// Whether a key and its `:` come next: `"anna":`, `7:`, `-1:`, not a
    /// literal in a key's place, `[0, y]`, which may not match.
    fn key_follows(&self) -> bool {
        let mut end = 0;
        if *self.kind() == TokenKind::StrStart {
            while !matches!(self.nth(end), TokenKind::StrEnd | TokenKind::Eof) {
                end += 1;
            }
        } else if *self.kind() == TokenKind::Minus {
            end = 1;
        }
        *self.nth(end + 1) == TokenKind::Colon
    }

    /// The key before an item of a map pattern: `host:`, `"anna":`, `7:`.
    fn map_key(&mut self) -> Option<MapKey> {
        if self.at(&TokenKind::Ident) && *self.nth(1) == TokenKind::Colon {
            let name = self.ident("a key");
            self.bump();
            return Some(MapKey::Name(name));
        }
        let literal = matches!(
            self.kind(),
            TokenKind::Int(_)
                | TokenKind::BigInt
                | TokenKind::StrStart
                | TokenKind::Char(_)
                | TokenKind::Minus
        );
        if !literal {
            return None;
        }
        let key = self.unary();
        self.expect(&TokenKind::Colon, "`:` and a name for the value");
        Some(MapKey::Literal(key))
    }

    /// `{ name, age: years, city = "unknown" }` (spec 1.12): a record's
    /// fields, or a dict's text keys, as the value's type says. A key
    /// written as a literal, `{"anna": a, 7: seven}`, makes it a dict's.
    fn record_pattern(&mut self) -> PatternKind {
        self.bump();
        let mut fields = Vec::new();
        let mut keyed = Vec::new();
        while !self.at(&TokenKind::RBrace) && !self.at(&TokenKind::Eof) {
            let key = match self.at(&TokenKind::Ident) {
                true => None,
                false => self.map_key(),
            };
            let field = match key {
                Some(_) => None,
                None => Some(self.ident("a field name")),
            };
            let pattern = match &field {
                Some(f) if !self.eat(&TokenKind::Colon) => Pattern {
                    span: f.span,
                    kind: PatternKind::Binding(f.clone()),
                },
                _ => self.pattern(),
            };
            let default = self.eat(&TokenKind::Eq).then(|| self.expr());
            let key = key.or_else(|| field.clone().map(MapKey::Name));
            keyed.push(ListItem {
                key,
                pattern: pattern.clone(),
                default: default.clone(),
            });
            if let Some(field) = field {
                fields.push(RecordFieldPattern {
                    field,
                    pattern,
                    default,
                });
            }
            // A pattern over lines, as a list of names may be (spec 1.1).
            let more = self.eat(&TokenKind::Comma);
            self.skip_newlines();
            if !more {
                break;
            }
        }
        self.expect(&TokenKind::RBrace, "`}`");
        match keyed.len() == fields.len() {
            true => PatternKind::Record(fields),
            false => PatternKind::List {
                items: keyed,
                rest: None,
            },
        }
    }

    /// `_`, a binding, `ok(…)` / `err(…)`, or a variant (names start with a
    /// capital letter, spec 1.5).
    fn name_pattern(&mut self) -> PatternKind {
        let text = self.text();
        if text == "_" {
            self.bump();
            return PatternKind::Wildcard;
        }
        if (text == "ok" || text == "err") && *self.nth(1) == TokenKind::LParen {
            self.bump();
            self.bump();
            let inner = Box::new(self.inner_pattern());
            self.eat(&TokenKind::Comma);
            self.expect(&TokenKind::RParen, "`)`");
            return if text == "ok" {
                PatternKind::Ok(inner)
            } else {
                PatternKind::Err(inner)
            };
        }
        // A small-letter name is a binding, unless a `.` follows: then it
        // names a module (`fs.NotFound`, spec 10.2).
        let module = *self.nth(1) == TokenKind::Dot;
        if !module && !text.chars().next().is_some_and(char::is_uppercase) {
            return PatternKind::Binding(self.ident("a name"));
        }
        let path = self.path("a variant name");
        let fields = self.at(&TokenKind::LParen).then(|| self.field_patterns());
        self.braces_pattern();
        PatternKind::Variant { path, fields }
    }

    fn field_patterns(&mut self) -> Vec<FieldPattern> {
        self.bump();
        let mut fields = Vec::new();
        while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
            let name =
                (self.at(&TokenKind::Ident) && *self.nth(1) == TokenKind::Colon).then(|| {
                    let name = self.ident("a field name");
                    self.bump();
                    name
                });
            let pattern = self.inner_pattern();
            fields.push(FieldPattern { name, pattern });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)`");
        fields
    }
}
