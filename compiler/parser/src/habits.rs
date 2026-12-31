// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Habits from other languages (spec 13.6): each is a `not-kavach` error
//! whose message names Kavach's way. A word is refused only where it is
//! the habit: `public fn` is refused, and a variable named `public` is
//! the program's own. After the error the parser reads on as Kavach
//! (`public fn` as `pub fn`), or skips the habit's line and its blocks,
//! so one mistake gives one message. The words that another language
//! starts a line with are in `other_words.rs`, its loops in
//! `other_loops.rs`.

use crate::other_values::{NO_TYPEOF, shown_params};
use crate::parser::Parser;
use kavach_ast::{Code, TypeExpr};
use kavach_lexer::{Keyword, TokenKind};

/// What may follow `public` or `async` where it is a habit.
fn declares(t: &TokenKind) -> bool {
    matches!(
        t,
        TokenKind::Keyword(
            Keyword::Fn | Keyword::Type | Keyword::Const | Keyword::Interface | Keyword::Agent
        )
    )
}

impl Parser<'_> {
    /// At the start of an item. A word Kavach doesn't need (`public fn`,
    /// `async fn`) is refused and dropped: `false`, the item is read on.
    /// A habit Kavach writes another way (`class`, `def`, `import`,
    /// `enum`) is refused and its line skipped: `true`.
    pub(crate) fn item_habit(&mut self) -> bool {
        let next = self.nth(1).clone();
        // `@cache` over a function.
        if self.at(&TokenKind::At) && next == TokenKind::Ident {
            let message = format!(
                "Kavach has no lines such as `@{}` over a declaration: write what it does in the function itself, and a test as a `test` block (spec 3.1, 11.8)",
                self.nth_text(1)
            );
            self.error_here(Code::NotKavach, message);
            self.recover_line();
            return true;
        }
        let ident = self.at(&TokenKind::Ident);
        let exported = ident
            && self.text() == "export"
            && (declares(&next)
                || matches!(next, TokenKind::Keyword(Keyword::Let))
                || matches!(
                    self.nth_text(1),
                    "default" | "function" | "class" | "enum" | "async"
                ) && *self.nth(2) != TokenKind::Eq);
        let dropped = match self.text() {
            "public" | "private" | "protected" | "internal" if ident && declares(&next) => Some(
                "Kavach has no `public` or `private`: write `pub`, as in `pub fn total()`; what has no `pub` is private already (spec 10.1)",
            ),
            "export" if exported => Some(
                "Kavach has no `export`: write `pub`, as in `pub fn total()`, so other files may use it (spec 10.1)",
            ),
            "async"
                if ident
                    && (next == TokenKind::Keyword(Keyword::Fn)
                        || self.nth_text(1) == "function") =>
            {
                Some(
                    "Kavach has no `async`: any function can wait, and `spawn` and `.wait()` run work at once (spec 9)",
                )
            }
            _ => None,
        };
        if let Some(message) = dropped {
            self.error_here(Code::NotKavach, message);
            self.bump();
            if exported {
                if self.text() == "default" {
                    self.bump();
                }
                return self.item_habit();
            }
            return false;
        }
        let Some(message) = self.other_word(false) else {
            return false;
        };
        self.error_here(Code::NotKavach, message);
        self.recover_line();
        true
    }

    /// At the start of a statement: `switch`, a `try { … } catch` block, a
    /// C-style `for` and the words of `other_words.rs` are refused, and the
    /// line skipped with its blocks. So is a line that starts with `..`
    /// (spec 1.1). Whether it was one.
    pub(crate) fn stmt_habit(&mut self) -> bool {
        if matches!(self.kind(), TokenKind::DotDot | TokenKind::DotDotEq) {
            self.error_here(Code::Syntax, "a line that starts with `..` doesn't continue the one before: write the range on one line (spec 1.1)");
            self.recover_line();
            return true;
        }
        let next = self.nth(1).clone();
        let message = match (self.kind(), self.text()) {
            // Python's, after a block with no braces.
            (TokenKind::Keyword(Keyword::Else), _) if next == TokenKind::Colon => {
                "an `else` goes after the `}` of its `if`: `} else { … }` (spec 4.1)".to_string()
            }
            // A program's own `switch(2)` is a call: no block follows it.
            (TokenKind::Ident, "switch")
                if next == TokenKind::Ident
                    || next == TokenKind::LParen && self.block_follows(1) =>
            {
                "Kavach has no `switch` or `case`: write `match`, as in `match day { 1 => … }` (spec 4.3)".to_string()
            }
            (TokenKind::Ident, "except") if matches!(next, TokenKind::Ident | TokenKind::Colon) => {
                "Kavach has no `except`: write `catch` after the call that can fail, as in `Int(text) catch 0` (spec 5)".to_string()
            }
            (TokenKind::Keyword(Keyword::Try), _)
                if next == TokenKind::Colon
                    || next == TokenKind::LBrace && self.after_block_is("catch") =>
            {
                "Kavach has no `try { … } catch` block: write `catch` after the call that can fail, as in `Int(text) catch 0` (spec 5)".to_string()
            }
            (TokenKind::Keyword(Keyword::Try), _)
                if next == TokenKind::LBrace && self.after_block_is("finally") =>
            {
                "Kavach has no `finally`: write `catch` after the call that can fail, and what must always run on the lines after it (spec 5)".to_string()
            }
            // Not `for {name, qty} in rows`, which takes a record apart.
            (TokenKind::Keyword(Keyword::For), _)
                if next == TokenKind::LBrace && !self.after_block_is("in") =>
            {
                "Kavach has no `for { … }`: write `while true { … }` (spec 4.5)".to_string()
            }
            (TokenKind::Keyword(Keyword::For), _) if next == TokenKind::LParen => {
                match self.for_of_in_parens() {
                    Some(message) => message,
                    None if self.c_style_for() => {
                        "Kavach has no C-style `for`: write `for i in 0..n` (spec 4.4)".to_string()
                    }
                    None => return false,
                }
            }
            _ => match self.other_line().or_else(|| self.other_word(true)) {
                Some(message) => message,
                None => return false,
            },
        };
        self.error_here(Code::NotKavach, message);
        self.recover_line();
        true
    }

    /// Where a statement should end: `? :`, `elif`, `name!(…)` and `:=`
    /// are habits, refused with Kavach's way. Whether it was one.
    pub(crate) fn end_habit(&mut self) -> bool {
        let message = match self.kind() {
            TokenKind::Ident if self.text() == "elif" => {
                "Kavach has no `elif`: write `else if` (spec 4.1)"
            }
            TokenKind::Bang
                if self.previous() == Some(&TokenKind::Ident)
                    && matches!(self.nth(1), TokenKind::LParen | TokenKind::LBracket) =>
            {
                "Kavach has no macros such as `println!`: write a line with `print(x)` (spec 1.10)"
            }
            TokenKind::Colon if *self.nth(1) == TokenKind::Eq => {
                "Kavach has no `:=`: write `let n = 0` (spec 1.4)"
            }
            // `a = b = 2`.
            TokenKind::Eq if self.previous() == Some(&TokenKind::Ident) => {
                "setting a name gives no value: set each one on its own line (spec 1.4)"
            }
            // `print "hi"`.
            TokenKind::StrStart | TokenKind::Ident | TokenKind::Int(_)
                if self.before(1).is_some_and(|(_, word)| word == "print")
                    && self.before(2).is_none_or(|(t, _)| {
                        matches!(t, TokenKind::Newline | TokenKind::LBrace)
                    }) =>
            {
                "a call has parentheses: write `print(x)` (spec 1.10)"
            }
            _ => match self.value_habit() {
                Some(message) => message,
                None => return false,
            },
        };
        self.error_here(Code::NotKavach, message);
        self.recover_line();
        true
    }

    /// `fn total(n: Int): Int {`, as TypeScript and Kotlin write a
    /// function's result: refused, and read as Kavach's.
    pub(crate) fn colon_result(&mut self) -> Option<TypeExpr> {
        if !self.at(&TokenKind::Colon) || *self.nth(1) != TokenKind::Ident {
            return None;
        }
        self.error_here(
            Code::NotKavach,
            "a function's result goes after `->`: `fn total(n: Int) -> Int` (spec 3.1)",
        );
        self.bump();
        Some(self.type_expr())
    }

    /// Where a value should start and none does.
    pub(crate) fn no_expression(&mut self) {
        if self.at(&TokenKind::Pipe) {
            self.error_here(
                Code::NotKavach,
                "Kavach has no `|x| …`: write a lambda as `x => …`, or `(a, b) => …` (spec 3.3)",
            );
            self.bump();
            while !self.at_end_of_line() && !self.at(&TokenKind::Pipe) {
                self.bump();
            }
            if self.eat(&TokenKind::Pipe) && !self.at_end_of_line() {
                self.expr();
            }
            return;
        }
        if self.bare_loop_arm() || self.other_start() {
            return;
        }
        // A name the keyword couldn't be, told where it is declared (1.6).
        if let TokenKind::Keyword(k) = *self.kind()
            && self.errors.iter().any(|e| {
                (e.message.strip_prefix('`'))
                    .and_then(|m| m.strip_prefix(k.as_str()))
                    .is_some_and(|m| m.starts_with("` is a keyword, so it can't"))
            })
        {
            return self.bump();
        }
        if self.required_module() {
            return;
        }
        self.error_here(Code::Syntax, "expected an expression");
        if !self.at_end_of_line() && !matches!(self.kind(), TokenKind::RParen | TokenKind::RBracket)
        {
            self.bump();
        }
    }

    /// Where a value should start: what another language writes there, read
    /// past. Whether it was one.
    fn other_start(&mut self) -> bool {
        let message = match self.kind() {
            TokenKind::Ellipsis => {
                "Kavach has no `...`: join lists with `+`, as in `xs + [3]` (spec 2.2), and copy a record with changes, as in `anna with { age: 3 }` (spec 2.4)".to_string()
            }
            // `0..<3`, Swift's; `xs[..2]`, Rust's.
            TokenKind::Lt if self.previous() == Some(&TokenKind::DotDot) => {
                "Kavach has no `..<`: `0..3` stops before 3 already (spec 1.8)".to_string()
            }
            TokenKind::DotDot => {
                "a range has a start, as in `0..2`; the first items of a list are a slice, `xs[:2]` (spec 1.8, 2.19)".to_string()
            }
            TokenKind::Gt if self.previous() == Some(&TokenKind::Lt) => {
                "Kavach has no `<>`: write `!=` (spec 1.8)".to_string()
            }
            TokenKind::Eq if self.previous() == Some(&TokenKind::Colon) => {
                "Kavach has no `:=`: write `let n = 0`, on its own line (spec 1.4)".to_string()
            }
            // `type(x)`, as Python asks a value's type.
            TokenKind::Keyword(Keyword::Type) if *self.nth(1) == TokenKind::LParen => {
                NO_TYPEOF.replace("typeof", "type(…)")
            }
            TokenKind::Keyword(Keyword::Fn) if *self.nth(1) == TokenKind::LParen => {
                let shown = shown_params(&self.parameter_names(1));
                self.error_here(
                    Code::NotKavach,
                    format!("a function without a name is a lambda: write `{shown} => …`, or `{shown} => {{ … }}` for several lines (spec 3.3)"),
                );
                let mut at = self.after_close(1).unwrap_or(1);
                while !matches!(self.nth(at), TokenKind::LBrace | TokenKind::Newline | TokenKind::Eof) {
                    at += 1;
                }
                if *self.nth(at) == TokenKind::LBrace {
                    at = self.after_close(at).unwrap_or(at);
                }
                self.go_back(self.position() + at);
                return true;
            }
            _ => return false,
        };
        // `{ ...anna, age: 3 }`: the rest in the braces is the same mistake.
        let spread = self.at(&TokenKind::Ellipsis) && self.previous() == Some(&TokenKind::LBrace);
        self.error_here(Code::NotKavach, message);
        self.bump();
        if spread {
            self.recover_line();
        } else if !self.at_end_of_line() {
            self.expr();
        }
        true
    }

    /// Where a value should end, in a line or in brackets: what another
    /// language goes on with there.
    pub(crate) fn value_habit(&self) -> Option<&'static str> {
        Some(match self.kind() {
            // `Int(text)?`, Rust's; `d!`, Swift's and Kotlin's.
            TokenKind::Question if self.ends_value(1) => {
                "Kavach has no `?` after a call: write `try` before it, as in `try Int(text)` (spec 5)"
            }
            TokenKind::Bang if *self.nth(1) != TokenKind::LParen => {
                "Kavach has no `!` after a value: say what a missing one means with `name ?? \"\"` or `if let name = name { … }` (spec 2.7)"
            }
            // `Point { x: 1 }`, `Point{x: 1}`.
            TokenKind::LBrace if self.makes_record() => {
                "a record is made with parentheses: `Point(x: 1, y: 2)` (spec 2.4)"
            }
            // `(x: Int): Int => …`.
            TokenKind::Colon if self.lambda_result() => {
                "a lambda's result has no written type: `(x: Int) => x * 2` (spec 3.3)"
            }
            TokenKind::Question => {
                "Kavach has no `? :`: `if` gives a value, as in `if ok { \"yes\" } else { \"no\" }` (spec 4.1)"
            }
            TokenKind::Keyword(Keyword::If) => {
                "in Kavach the `if` comes first: `if ok { \"yes\" } else { \"no\" }`, which gives a value too (spec 4.1)"
            }
            TokenKind::Keyword(Keyword::For) => {
                "Kavach has no comprehensions: write `xs.map(x => …)`, with `.filter(x => …)` before it to leave items out (spec 2.2)"
            }
            TokenKind::Keyword(Keyword::As) => {
                "Kavach has no `as` for a value: convert it with its type's name, `Int(x)` or `Float(x)` (spec 2.1)"
            }
            // `load() else { return }`, Swift's and Rust's.
            TokenKind::Keyword(Keyword::Else) if self.previous() != Some(&TokenKind::RBrace) => {
                "`else` belongs to an `if`: after a call that can fail write `catch { … }`, and for a value that may be `none`, `?? …` (spec 5.3, 2.7)"
            }
            // `(x) -> x * 2`, `x -> x * 2`.
            TokenKind::Arrow => {
                "a lambda is written with `=>`: `x => …`, or `(a, b) => …` (spec 3.3)"
            }
            // `1 not in xs`.
            TokenKind::Keyword(Keyword::Not) if *self.nth(1) == TokenKind::Keyword(Keyword::In) => {
                "`x not in xs` isn't Kavach: write `not xs.contains(x)` (spec 1.8)"
            }
            // `xs.map { it * 2 }`.
            TokenKind::LBrace
                if self.previous() == Some(&TokenKind::Ident)
                    && self.before(2).is_some_and(|(t, _)| *t == TokenKind::Dot) =>
            {
                "a function goes in the call's parentheses: `xs.map(x => …)` (spec 3.3)"
            }
            // `(Int) x`.
            TokenKind::Ident if self.after_cast() => {
                "a value is converted with its type's name, as a call: `Int(x)` or `Float(x)` (spec 2.1)"
            }
            _ => return None,
        })
    }

    /// Whether a value ends before the token `n` places ahead.
    fn ends_value(&self, n: usize) -> bool {
        matches!(
            self.nth(n),
            TokenKind::Newline
                | TokenKind::RParen
                | TokenKind::RBracket
                | TokenKind::RBrace
                | TokenKind::Comma
                | TokenKind::Dot
                | TokenKind::Eof
        )
    }

    /// At `{`: whether a type's name is before it and a field after it.
    fn makes_record(&self) -> bool {
        let named = self.before(1).is_some_and(|(t, text)| {
            *t == TokenKind::Ident && text.starts_with(char::is_uppercase)
        });
        let field = if *self.nth(1) == TokenKind::Newline {
            2
        } else {
            1
        };
        named
            && *self.nth(field) == TokenKind::Ident
            && matches!(
                self.nth(field + 1),
                TokenKind::Colon | TokenKind::Comma | TokenKind::RBrace
            )
    }

    /// At the `:` after `(…)`: whether a type and `=>` follow on the line.
    fn lambda_result(&self) -> bool {
        self.previous() == Some(&TokenKind::RParen)
            && (1..)
                .map(|i| self.nth(i))
                .take_while(|t| !matches!(t, TokenKind::Newline | TokenKind::Eof))
                .any(|t| *t == TokenKind::FatArrow)
    }

    /// Whether `(Int)`, a type alone in parentheses, comes right before.
    fn after_cast(&self) -> bool {
        let is = |n, kind| self.before(n).is_some_and(|(t, _)| *t == kind);
        is(1, TokenKind::RParen)
            && is(3, TokenKind::LParen)
            && self.before(2).is_some_and(|(t, text)| {
                *t == TokenKind::Ident
                    && matches!(
                        text,
                        "Int"
                            | "Float"
                            | "String"
                            | "int"
                            | "float"
                            | "double"
                            | "long"
                            | "char"
                            | "string"
                    )
            })
    }

    /// Whether a `{` follows the bracket that closes the one at offset
    /// `open`: `switch (day) {`.
    pub(crate) fn block_follows(&self, open: usize) -> bool {
        self.after_close(open)
            .is_some_and(|i| *self.nth(i) == TokenKind::LBrace)
    }

    /// At `try {`: whether the word after the block's `}` is `word`.
    fn after_block_is(&self, word: &str) -> bool {
        self.after_close(1)
            .is_some_and(|i| self.nth_text(i) == word)
    }

    /// At `for (`: whether a variable is set first, as C's `for (i = 0; …`,
    /// `for (let i = 0; …` and `for (int i = 0; …` do; Kavach's own
    /// `for (i, x) in …` takes a tuple apart.
    fn c_style_for(&self) -> bool {
        let declared = matches!(
            self.nth(2),
            TokenKind::Keyword(Keyword::Let | Keyword::Var | Keyword::Const)
        );
        let set =
            |at: usize| *self.nth(at) == TokenKind::Ident && *self.nth(at + 1) == TokenKind::Eq;
        declared || set(2) || (*self.nth(2) == TokenKind::Ident && set(3))
    }

    /// The offset of the token after the bracket that closes the one at
    /// offset `open`.
    pub(crate) fn after_close(&self, open: usize) -> Option<usize> {
        let mut depth = 0usize;
        let mut i = open;
        loop {
            match self.nth(i) {
                TokenKind::LParen | TokenKind::LBracket | TokenKind::LBrace => depth += 1,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                TokenKind::Eof => return None,
                _ => {}
            }
            i += 1;
        }
    }
}
