// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Forms other languages have for what fails, function types, variants
//! and modules (spec 13.6): `throws Error`, `catch (err) { … }`, `(Int) ->
//! Int`, `Square { s }`, `use std::fs`. Each function refuses one and reads
//! on past it.

use crate::parser::Parser;
use kavach_ast::{Code, Ident};
use kavach_lexer::{Keyword, TokenKind};

const FN_TYPE: &str = "a function's type starts with `fn`: `fn(Int) -> Int` (spec 3.4)";

impl Parser<'_> {
    /// `-> Int throws Error`: whether the error's type follows its word.
    pub(crate) fn throws(&mut self) -> bool {
        let found = matches!(self.text(), "throws" | "raises" | "throw")
            && *self.nth(1) == TokenKind::Ident;
        if found {
            let message = format!(
                "what a function can fail with goes after a `!`: `! {}` (spec 5.1)",
                self.nth_text(1)
            );
            self.error_here(Code::NotKavach, message);
            self.bump();
        }
        found
    }

    /// `catch (err) { … }` and `catch err { … }`: the error's name.
    pub(crate) fn caught_name(&mut self) -> Option<Ident> {
        let brackets = self.at(&TokenKind::LParen)
            && *self.nth(1) == TokenKind::Ident
            && *self.nth(2) == TokenKind::RParen
            && *self.nth(3) == TokenKind::LBrace;
        let bare = self.at(&TokenKind::Ident) && *self.nth(1) == TokenKind::LBrace;
        if !brackets && !bare {
            return None;
        }
        let name = self.nth_text(usize::from(brackets));
        let message =
            format!("the error's name goes before `=>`: `catch {name} => {{ … }}` (spec 5.3)");
        self.error_here(Code::NotKavach, message);
        if brackets {
            self.bump();
        }
        let name = self.ident("a name for the error");
        if brackets {
            self.bump();
        }
        Some(name)
    }

    /// `1 => for x in xs { … }`: an arm is a value or a block, and a loop is
    /// neither. Whether it was one.
    pub(crate) fn bare_loop_arm(&mut self) -> bool {
        if self.previous() != Some(&TokenKind::FatArrow) {
            return false;
        }
        if let TokenKind::Keyword(word @ (Keyword::For | Keyword::While)) = *self.kind() {
            let word = if word == Keyword::For { "for" } else { "while" };
            self.error_here(
                Code::Syntax,
                format!("an arm is a value or a block: write the loop in braces, `… => {{ {word} … }}` (spec 4.3)"),
            );
            self.loop_stmt(None);
            return true;
        }
        false
    }

    /// `m is Msg.Text(body)`: a variant's fields where its name alone goes.
    pub(crate) fn fields_after_is(&mut self, x: &str, ty: &str) {
        if self.at(&TokenKind::LParen)
            && let Some(after) = self.after_close(0)
        {
            self.error_here(
                Code::NotKavach,
                format!("`is` only asks: write `{x} is {ty}`, and take the fields with `match {x} {{ {ty}(…) => … }}` (spec 2.15, 4.3)"),
            );
            self.go_back(self.position() + after);
        }
    }

    /// `(Int) -> Int`, at its `->`: a function's type without `fn`.
    pub(crate) fn arrow_type(&mut self) -> bool {
        let found = self.at(&TokenKind::Arrow);
        if found {
            self.error_here(Code::NotKavach, FN_TYPE);
        }
        found
    }

    /// `Fn(Int) -> Int`, `func(int) int`: another word for `fn` in a type.
    pub(crate) fn at_other_fn_type(&self) -> bool {
        matches!(
            self.text(),
            "Fn" | "FnMut" | "Func" | "Function" | "func" | "function" | "fun"
        ) && *self.nth(1) == TokenKind::LParen
    }

    /// Reads past `fn`, or refuses the other word for it.
    pub(crate) fn fn_word(&mut self) {
        if !self.at_kw(Keyword::Fn) {
            self.error_here(Code::NotKavach, FN_TYPE);
        }
        self.bump();
    }

    /// `Square { s }` as a pattern: its fields in braces. Whether it was
    /// one.
    pub(crate) fn braces_pattern(&mut self) -> bool {
        let Some(end) = self
            .at(&TokenKind::LBrace)
            .then(|| self.after_close(0))
            .flatten()
        else {
            return false;
        };
        let pattern = matches!(
            self.nth(end),
            TokenKind::FatArrow
                | TokenKind::Arrow
                | TokenKind::Eq
                | TokenKind::Keyword(Keyword::If)
        );
        if pattern {
            self.error_here(
                Code::NotKavach,
                "a variant's fields go in parentheses, in a pattern too: `Square(side) => …` (spec 2.6)",
            );
            self.go_back(self.position() + end);
        }
        pattern
    }

    /// `use std::fs`, `use "std/fs"`: whether the path was one of them.
    pub(crate) fn other_path(&mut self) -> bool {
        let message = match self.kind() {
            TokenKind::Colon if *self.nth(1) == TokenKind::Colon => {
                "a module's parts are joined with dots: `use std.fs` (spec 10.2)"
            }
            TokenKind::Slash => "a module's parts are joined with dots: `use std.fs` (spec 10.2)",
            TokenKind::StrStart => {
                "a module's name has no quotes: `use std.fs`, or `use orders` for the file `src/orders.kav` (spec 10.2)"
            }
            _ => return false,
        };
        self.error_here(Code::NotKavach, message);
        self.recover_line();
        true
    }
}
