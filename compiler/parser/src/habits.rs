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
            TokenKind::Bang if self.previous() == Some(&TokenKind::Ident) => {
                "Kavach has no macros such as `println!`: write a line with `print(x)` (spec 1.10)"
            }
            TokenKind::Colon if *self.nth(1) == TokenKind::Eq => {
                "Kavach has no `:=`: write `let n = 0` (spec 1.4)"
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
        self.error_here(Code::Syntax, "expected an expression");
        if !self.at_end_of_line() && !matches!(self.kind(), TokenKind::RParen | TokenKind::RBracket)
        {
            self.bump();
        }
    }

    /// Where a value should end, in a line or in brackets: what another
    /// language goes on with there.
    pub(crate) fn value_habit(&self) -> Option<&'static str> {
        Some(match self.kind() {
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
            _ => return None,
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
