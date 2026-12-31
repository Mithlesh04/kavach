// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Habits inside a declaration, a `match` or a loop's first line (spec
//! 13.6): `case 1:`, `T extends Shape`, `*args`, `&mut Int`, `0..<3`.
//! Each function refuses one and reads on past it, so the parser goes on
//! as if Kavach's way was written.

use crate::exprs::COMPARISON;
use crate::parser::Parser;
use kavach_ast::{BinaryOp, Code, Expr, Pattern, PatternKind};
use kavach_lexer::{Keyword, TokenKind};

impl Parser<'_> {
    /// `a xor b`, `7 div 2` and `7 mod 2`: read as the operator Kavach
    /// writes, when the operator's place binds at least as tightly as `min`.
    pub(crate) fn word_operator(&mut self, min: u8) -> Option<(BinaryOp, u8)> {
        let (write, op, prec) = match self.text() {
            "xor" => (
                "`a != b` for two `Bool`s, or `a ^ b` for the bits of two whole numbers",
                BinaryOp::NotEq,
                COMPARISON,
            ),
            "div" => (
                "`a / b`: of two whole numbers it is a whole number",
                BinaryOp::Div,
                11,
            ),
            "mod" => ("`a % b`", BinaryOp::Rem, 11),
            _ => return None,
        };
        let value = matches!(
            self.nth(1),
            TokenKind::Ident
                | TokenKind::Int(_)
                | TokenKind::LParen
                | TokenKind::Keyword(Keyword::True | Keyword::False | Keyword::Not)
        );
        if !self.at(&TokenKind::Ident) || !value || prec < min {
            return None;
        }
        let message = format!("Kavach has no `{}`: write {write} (spec 1.8)", self.text());
        self.error_here(Code::NotKavach, message);
        Some((op, prec))
    }

    /// `x >>> 2`, at its `>>`: refused, and read as `x >> 2`.
    pub(crate) fn third_angle(&mut self, x: &Expr) {
        if *self.nth(1) != TokenKind::Gt {
            return;
        }
        let x = x.span.text(self.src);
        self.error_here(
            Code::NotKavach,
            format!("Kavach has no `>>>`: `>>` keeps the sign, so write `{x} >> …`, and give a number that is never negative an unsigned type, such as `UInt64` (spec 1.8)"),
        );
        self.bump();
    }

    /// `case 1` and `default` before a `match` arm's pattern. Whether it
    /// was one: a `:` after the pattern is part of the same mistake.
    pub(crate) fn arm_word(&mut self) -> bool {
        let next = self.nth(1);
        let message = match self.text() {
            "case"
                if !matches!(
                    next,
                    TokenKind::FatArrow | TokenKind::Colon | TokenKind::Keyword(Keyword::If)
                ) =>
            {
                "an arm has no `case`: write its pattern alone, `1 => …` (spec 4.3)"
            }
            "default" if matches!(next, TokenKind::Colon | TokenKind::Arrow) => {
                "Kavach has no `default`: the arm for every other value is `_ => …` (spec 4.3)"
            }
            _ => return false,
        };
        let case = self.text() == "case";
        self.error_here(Code::NotKavach, message);
        if case {
            self.bump();
        }
        true
    }

    /// `n when n > 2`: whether a guard starts with another language's word.
    pub(crate) fn other_guard(&mut self) -> bool {
        let found = matches!(self.text(), "when" | "where")
            && !matches!(self.nth(1), TokenKind::FatArrow | TokenKind::Newline);
        if found {
            self.error_here(
                Code::NotKavach,
                "an arm's guard is written with `if`: `n if n > 2 => …` (spec 4.3)",
            );
            self.bump();
        }
        found
    }

    /// `let a, b = f()`: the names after the first.
    pub(crate) fn bare_names(&mut self, first: Pattern) -> Pattern {
        if !self.at(&TokenKind::Comma) {
            return first;
        }
        self.error_here(
            Code::NotKavach,
            "several names go in parentheses, and so do their values: `let (a, b) = (1, 2)` (spec 1.14)",
        );
        let span = first.span;
        let mut names = vec![first];
        while self.eat(&TokenKind::Comma) {
            names.push(self.pattern());
        }
        Pattern {
            kind: PatternKind::Tuple(names),
            span: self.span_from(span),
        }
    }

    /// The values after the first in `let a, b = 1, 2`, refused already.
    pub(crate) fn bare_values(&mut self) {
        while self.eat(&TokenKind::Comma) {
            self.expr();
        }
    }

    /// `T extends Shape` in `<…>`: whether a bound follows its word.
    pub(crate) fn other_bound(&mut self) -> bool {
        let found = matches!(self.text(), "extends" | "implements" | "super")
            && *self.nth(1) == TokenKind::Ident;
        if found {
            self.error_here(
                Code::NotKavach,
                "what a type parameter must have goes after a `:`: `<T: Number>` (spec 2.9)",
            );
            self.bump();
        }
        found
    }

    /// `type Square implements Shape`, `type Square extends Shape`.
    pub(crate) fn other_implements(&mut self) -> bool {
        let found =
            matches!(self.text(), "extends" | "implements") && *self.nth(1) == TokenKind::Ident;
        if found {
            let message = format!(
                "what a type implements goes after a `:`: `: {0}`. That is an interface: a type takes no fields or methods from another type, so hold one in a field instead (spec 2.8)",
                self.nth_text(1)
            );
            self.error_here(Code::NotKavach, message);
            self.bump();
        }
        found
    }

    /// `*args`, `**kwargs`, `...args` where a parameter goes. Whether it
    /// was one.
    pub(crate) fn rest_parameter(&mut self) -> bool {
        let next = self.nth(1);
        if !matches!(
            self.kind(),
            TokenKind::Star | TokenKind::StarStar | TokenKind::Ellipsis
        ) || *next != TokenKind::Ident
        {
            return false;
        }
        let name = self.nth_text(1);
        let message = match self.kind() {
            TokenKind::StarStar => format!(
                "Kavach has no `**{name}`: name each parameter, with a default for one that may be left out, or take a dict, `{name}: {{String: Int}}` (spec 3.2)"
            ),
            _ => format!(
                "a function takes a fixed number of arguments: for any number of them, take a list, `{name}: [Int]` (spec 3.2)"
            ),
        };
        self.error_here(Code::NotKavach, message);
        self.bump();
        self.bump();
        if self.eat(&TokenKind::Colon) {
            self.type_in(true);
        }
        true
    }

    /// The `?` of `limit?: Int`, a parameter that may be left out.
    pub(crate) fn optional_parameter(&mut self, name: &str) {
        if self.at(&TokenKind::Question) && *self.nth(1) == TokenKind::Colon {
            self.error_here(
                Code::NotKavach,
                format!(
                    "a parameter that may be left out has a default: `{name}: Int? = none` (spec 3.2)"
                ),
            );
            self.bump();
        }
    }

    /// `&Int`, `&mut Int`, `*Int` where a type goes: refused and passed.
    pub(crate) fn reference_type(&mut self) {
        let message = match self.kind() {
            TokenKind::Amp => {
                "Kavach has no references: write the type alone, `xs: [Int]`, as nothing is copied until it changes, or `inout xs: [Int]` to change the caller's (spec 3.9, 6.1)"
            }
            _ => {
                "Kavach has no `*` before a type: write the type alone, or `inout` before the parameter's name to change the caller's value; an address, for `unsafe` code, is a `Ptr<Int>` (spec 3.9, 6.4)"
            }
        };
        self.error_here(Code::NotKavach, message);
        self.bump();
        if self.at_word("mut") {
            self.bump();
        }
    }

    /// After a loop's range, where its block should start: `0...3`,
    /// `1 to 3`, `0..10 step 2`. Whether it was one.
    pub(crate) fn other_range(&mut self) -> bool {
        let value = !matches!(self.nth(1), TokenKind::LBrace | TokenKind::Newline);
        let message = match (self.kind(), self.text()) {
            (TokenKind::Ellipsis, _) => {
                "Kavach has no `...`: `0..=3` counts to 3, and `0..3` stops before it (spec 1.8)"
            }
            (TokenKind::Ident, "to" | "until" | "through") if value => {
                "a range is written with dots: `0..=3` counts to 3, and `0..3` stops before it (spec 1.8)"
            }
            (TokenKind::Ident, "downTo" | "downto") if value => {
                "a range counts up: for the other way, write `for i in (1..=3)[::-1]` (spec 1.8, 2.19)"
            }
            (TokenKind::Ident, "step" | "by") if value => {
                "a step goes in brackets after the range: `for i in (0..10)[::2]` (spec 1.8, 2.19)"
            }
            _ => return false,
        };
        self.error_here(Code::NotKavach, message);
        while !self.at_end_of_line() && !self.at(&TokenKind::LBrace) {
            self.bump();
        }
        true
    }
}
