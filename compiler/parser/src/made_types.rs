// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Types made from other types (spec 2.24): `User without password`,
//! `User only id, name`, and TypeScript's names for them refused with
//! the Kavach form; and types other languages write with brackets after
//! a name, `string[]` and `list[str]` (spec 13.6).

use crate::parser::Parser;
use kavach_ast::{Code, Span, TypeExpr, TypeKind, kavach_type};
use kavach_lexer::TokenKind;

/// TypeScript's utility types that Kavach writes with words (spec 2.24).
const TYPESCRIPT: [&str; 5] = ["Omit", "Pick", "Partial", "Exclude", "Extract"];

impl Parser<'_> {
    /// A type, with the `,` after it ending it when `comma_ends` is set:
    /// in a parameter list, type arguments, a tuple or an anonymous
    /// record type, `User without a, b` must be in parentheses (2.24).
    pub(crate) fn type_in(&mut self, comma_ends: bool) -> TypeExpr {
        let old = std::mem::replace(&mut self.comma_ends_type, comma_ends);
        let t = self.type_expr();
        self.comma_ends_type = old;
        t
    }

    /// `ty` followed by `without a, b` or `only a, b`, maybe several
    /// times: `User without password only id` (spec 2.24). The words are
    /// keywords only here, before a name (1.6).
    pub(crate) fn made_type(&mut self, mut ty: TypeExpr, start: Span) -> TypeExpr {
        while (self.at_word("without") || self.at_word("only")) && *self.nth(1) == TokenKind::Ident
        {
            let only = self.text() == "only";
            self.bump();
            let mut names = vec![self.ident("a field name")];
            while !self.comma_ends_type
                && self.at(&TokenKind::Comma)
                && *self.nth(1) == TokenKind::Ident
                && !matches!(self.nth(2), TokenKind::Colon)
                && !(*self.nth(2) == TokenKind::Question && *self.nth(3) == TokenKind::Colon)
            {
                self.bump();
                names.push(self.ident("a field name"));
            }
            ty = TypeExpr {
                kind: TypeKind::Made {
                    base: Box::new(ty),
                    only,
                    names,
                },
                span: self.span_from(start),
            };
            // `User without password?`: `password?` reads as a name.
            if self.at(&TokenKind::Question) {
                let shown = ty.span.text(self.src).to_string();
                self.error_here(
                    Code::Syntax,
                    format!("an optional of a type made with `without` or `only` is written in parentheses: `({shown})?` (spec 2.24)"),
                );
                self.bump();
                ty = TypeExpr {
                    kind: TypeKind::Optional(Box::new(ty)),
                    span: self.span_from(start),
                };
            }
        }
        ty
    }

    /// Whether a `[` follows the type just read with no space between: no
    /// Kavach type has one there.
    pub(crate) fn brackets_follow(&self) -> bool {
        self.at(&TokenKind::LBracket) && self.previous_span().end == self.span().start
    }

    /// `string[]`, `int[3]`, `list[str]`, `Dict[str, int]`, after the type
    /// `ty`: refused with Kavach's form.
    pub(crate) fn other_brackets(&mut self, mut ty: TypeExpr) -> TypeExpr {
        let start = ty.span;
        while self.brackets_follow() {
            self.bump();
            let inside = std::mem::replace(&mut self.in_other_type, true);
            let mut args = Vec::new();
            while !matches!(
                self.kind(),
                TokenKind::RBracket | TokenKind::Newline | TokenKind::Eof | TokenKind::Int(_)
            ) {
                args.push(self.type_in(true));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            if matches!(self.kind(), TokenKind::Int(_)) {
                self.bump();
            }
            self.in_other_type = inside;
            self.expect(&TokenKind::RBracket, "`]`");
            let kind = match (args.is_empty(), ty.kind) {
                (false, TypeKind::Named { mut path, .. }) => {
                    // Python's `List` and `Dict`, as its own `list` and `dict`.
                    if let [one] = path.segments.as_mut_slice()
                        && matches!(one.name.as_str(), "List" | "Dict" | "Set")
                    {
                        one.name = one.name.to_lowercase();
                    }
                    TypeKind::Named { path, args }
                }
                (_, kind) => TypeKind::List(Box::new(TypeExpr { kind, span: start })),
            };
            ty = TypeExpr {
                kind,
                span: self.span_from(start),
            };
        }
        self.other_list(ty)
    }

    /// `[]string`, Go's list, at its `[`.
    pub(crate) fn go_list(&mut self) -> TypeKind {
        let start = self.span();
        self.bump();
        self.bump();
        let item = Box::new(self.type_one());
        let ty = TypeExpr {
            kind: TypeKind::List(item),
            span: self.span_from(start),
        };
        self.other_list(ty).kind
    }

    /// Refuses `ty`, a type another language writes this way.
    fn other_list(&mut self, ty: TypeExpr) -> TypeExpr {
        if self.in_other_type {
            return ty;
        }
        let written = ty.span.text(self.src);
        // A type's name starts with a capital letter (spec 1.5).
        let own = |name: &str| name.starts_with(char::is_uppercase) && self.declares(name);
        let kavach = kavach_type(&ty, &own);
        let message =
            format!("`{written}` isn't how Kavach writes this type: write `{kavach}` (spec 2.2)");
        self.error(ty.span, Code::NotKavach, message);
        TypeExpr {
            kind: TypeKind::Error,
            span: ty.span,
        }
    }

    /// `Omit<User, "password">`: TypeScript's utility types take field
    /// names as text, which no Kavach type does, so the type is refused
    /// with the Kavach form (spec 2.24). `None` when this isn't one.
    pub(crate) fn typescript_type(&mut self) -> Option<TypeKind> {
        let name = self.text();
        if !TYPESCRIPT.contains(&name) || *self.nth(1) != TokenKind::Lt || !self.text_in_angles() {
            return None;
        }
        let at = self.span();
        self.bump();
        self.bump();
        let base = self.type_in(true);
        let mut names = Vec::new();
        while self.eat(&TokenKind::Comma) || self.eat(&TokenKind::Pipe) {
            match self.kind().clone() {
                TokenKind::StrStart => {
                    self.bump();
                    if let TokenKind::Text(t) = self.kind().clone() {
                        names.push(t);
                        self.bump();
                    }
                    self.expect(&TokenKind::StrEnd, "the end of the text");
                }
                _ => {
                    let t = self.type_in(true);
                    names.push(t.span.text(self.src).to_string());
                }
            }
        }
        self.close_angle();
        let base = base.span.text(self.src).to_string();
        let kavach = match name {
            "Omit" | "Exclude" => format!("{base} without {}", names.join(", ")),
            "Pick" | "Extract" => format!("{base} only {}", names.join(", ")),
            _ => format!("partial {base}"),
        };
        self.error(
            at,
            Code::NotKavach,
            format!(
                "`{name}` is TypeScript's, not a Kavach type (spec 2.24)\nhelp: write `{kavach}`"
            ),
        );
        Some(TypeKind::Error)
    }

    /// Whether the `<…>` starting one token ahead holds text, as
    /// TypeScript's `Omit<User, "password">` does.
    fn text_in_angles(&self) -> bool {
        let mut depth = 0i32;
        for i in 1..64 {
            match self.nth(i) {
                TokenKind::Lt => depth += 1,
                TokenKind::Gt => depth -= 1,
                TokenKind::Shr => depth -= 2,
                TokenKind::StrStart => return true,
                TokenKind::Newline | TokenKind::Eof => return false,
                _ => {}
            }
            if depth <= 0 {
                return false;
            }
        }
        false
    }

    /// Whether `partial` starts a type here, `partial User` (spec 2.24):
    /// a keyword only before a type.
    pub(crate) fn partial_follows(&self) -> bool {
        self.at_word("partial") && matches!(self.nth(1), TokenKind::Ident | TokenKind::LParen)
    }

    /// `partial T`: `partial` takes the one type right after it, so
    /// `partial User without id` is `(partial User) without id`.
    pub(crate) fn partial_type(&mut self, start: Span) -> TypeExpr {
        self.bump();
        let base = self.type_one();
        TypeExpr {
            kind: TypeKind::Partial(Box::new(base)),
            span: self.span_from(start),
        }
    }
}
