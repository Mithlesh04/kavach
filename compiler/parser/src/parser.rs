// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The token cursor and helpers shared by every part of the parser.

use crate::SyntaxError;
use kavach_ast::{Code, Expr, Ident, Path, Span};
use kavach_lexer::{Keyword, Token, TokenKind};

pub(crate) struct Parser<'a> {
    pub(crate) src: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    /// Where the program's own files end and the standard library's start.
    own_end: usize,
    /// Set inside `list[…]`, whose message shows the types in it too.
    pub(crate) in_other_type: bool,
    pub(crate) errors: Vec<SyntaxError>,
    /// Above zero while parsing a dot lambda such as `.status == Paid`.
    pub(crate) dot_lambda: u32,
    /// Where the match guard being read starts: there, outside brackets,
    /// `x => …` ends the guard instead of starting a lambda.
    guard_from: Option<usize>,
    /// Set where a `,` ends a type (a parameter list, type arguments, a
    /// tuple), so `User without a, b` there names only `a` (spec 2.24).
    pub(crate) comma_ends_type: bool,
    /// Where each tag's function name starts (spec 1.16).
    pub(crate) tag_names: Vec<u32>,
    /// The value before a `|>` whose call isn't read yet (spec 1.8).
    pub(crate) piped: Option<crate::pipe::Piped>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(src: &'a str, tokens: Vec<Token>, own_end: usize) -> Self {
        // Lexer errors are already reported; their tokens carry no meaning.
        let tokens = tokens
            .into_iter()
            .filter(|t| t.kind != TokenKind::Error)
            .collect();
        Parser {
            src,
            tokens,
            pos: 0,
            own_end,
            in_other_type: false,
            errors: Vec::new(),
            dot_lambda: 0,
            guard_from: None,
            comma_ends_type: false,
            tag_names: Vec::new(),
            piped: None,
        }
    }

    /// An expression an arm's `=>` ends: a match guard (spec 4.3) or the
    /// wait of a select's arm (spec 9.10).
    pub(crate) fn guard(&mut self) -> Expr {
        let outer = self.guard_from.replace(self.pos);
        let guard = self.expr();
        self.guard_from = outer;
        guard
    }

    /// Whether a `=>` here ends a guard: one is being read, and no bracket
    /// is open in it, as in `if text.any(c => c == 'a')`.
    pub(crate) fn arrow_ends_guard(&self) -> bool {
        use TokenKind::*;
        let Some(from) = self.guard_from else {
            return false;
        };
        let opens = (self.tokens[from..self.pos].iter()).map(|t| match t.kind {
            LParen | LBracket | LBrace | InterpStart => 1,
            RParen | RBracket | RBrace | InterpEnd => -1,
            _ => 0,
        });
        opens.sum::<i32>() == 0
    }

    pub(crate) fn kind(&self) -> &TokenKind {
        &self.tokens[self.pos].kind
    }

    pub(crate) fn nth(&self, n: usize) -> &TokenKind {
        let i = (self.pos + n).min(self.tokens.len() - 1);
        &self.tokens[i].kind
    }

    /// The first place from `n` on that holds no line break and no doc
    /// comment.
    pub(crate) fn past_lines(&self, mut n: usize) -> usize {
        while matches!(self.nth(n), TokenKind::Newline | TokenKind::DocComment(_)) {
            n += 1;
        }
        n
    }

    /// Takes the tokens from `from` up to `to` places ahead away.
    pub(crate) fn drop_tokens(&mut self, from: usize, to: usize) {
        self.tokens.drain(self.pos + from..self.pos + to);
    }

    /// The text of the token `n` places ahead.
    pub(crate) fn nth_text(&self, n: usize) -> &'a str {
        let i = (self.pos + n).min(self.tokens.len() - 1);
        self.tokens[i].span.text(self.src)
    }

    /// Where the token `n` places ahead is.
    pub(crate) fn nth_span(&self, n: usize) -> Span {
        let i = (self.pos + n).min(self.tokens.len() - 1);
        self.tokens[i].span
    }

    pub(crate) fn token_at(&self, i: usize) -> &TokenKind {
        &self.tokens[i.min(self.tokens.len() - 1)].kind
    }

    pub(crate) fn position(&self) -> usize {
        self.pos
    }

    /// Reads again from `position`, a place given by `position()`.
    pub(crate) fn go_back(&mut self, position: usize) {
        self.pos = position;
    }

    /// Whether the program declares `name` or a `use` brings it in: it then
    /// keeps the program's meaning (spec 1.15).
    pub(crate) fn declares(&self, name: &str) -> bool {
        let mut in_use = false;
        let own = |t: &Token| (t.span.start as usize) < self.own_end;
        (self.tokens.iter().take_while(|t| own(t)).enumerate()).any(|(i, t)| {
            match t.kind {
                TokenKind::Keyword(Keyword::Use) => in_use = true,
                TokenKind::Newline => in_use = false,
                _ => {}
            }
            let declared = i > 0
                && matches!(
                    self.tokens[i - 1].kind,
                    TokenKind::Keyword(
                        Keyword::Fn
                            | Keyword::Type
                            | Keyword::Interface
                            | Keyword::Agent
                            | Keyword::Const
                            | Keyword::Let
                    )
                );
            t.kind == TokenKind::Ident && (declared || in_use) && t.span.text(self.src) == name
        })
    }

    /// Whether the file declares an agent `name`.
    pub(crate) fn declares_agent(&self, name: &str) -> bool {
        (self.tokens.windows(2)).any(|t| {
            t[0].kind == TokenKind::Keyword(Keyword::Agent) && t[1].span.text(self.src) == name
        })
    }

    /// The kind of the token before the current one, if any.
    pub(crate) fn previous(&self) -> Option<&TokenKind> {
        self.pos.checked_sub(1).map(|i| &self.tokens[i].kind)
    }

    /// The token `n` places back, and its text.
    pub(crate) fn before(&self, n: usize) -> Option<(&TokenKind, &'a str)> {
        let t = &self.tokens[self.pos.checked_sub(n)?];
        Some((
            &t.kind,
            &self.src[t.span.start as usize..t.span.end as usize],
        ))
    }

    /// Where the token before the current one is.
    pub(crate) fn previous_span(&self) -> Span {
        self.tokens[self.pos.saturating_sub(1)].span
    }

    pub(crate) fn span(&self) -> Span {
        self.tokens[self.pos].span
    }

    pub(crate) fn text(&self) -> &'a str {
        self.span().text(self.src)
    }

    /// A span from `start` to the end of the last consumed token.
    pub(crate) fn span_from(&self, start: Span) -> Span {
        let end = if self.pos == 0 {
            start.start
        } else {
            self.tokens[self.pos - 1].span.end
        };
        Span {
            start: start.start,
            end: end.max(start.start),
        }
    }

    pub(crate) fn at(&self, kind: &TokenKind) -> bool {
        self.kind() == kind
    }

    pub(crate) fn at_kw(&self, keyword: Keyword) -> bool {
        matches!(self.kind(), TokenKind::Keyword(k) if *k == keyword)
    }

    /// At a contextual keyword such as `fails` or `context` (spec 1.6).
    pub(crate) fn at_word(&self, word: &str) -> bool {
        self.at(&TokenKind::Ident) && self.text() == word
    }

    /// `(n)` after the `gpu` of `gpu(n) fn` (spec 15.6): a device's number
    /// written in the code.
    pub(crate) fn gpu_device(&mut self) -> Option<u64> {
        if !self.eat(&TokenKind::LParen) {
            return None;
        }
        let n = match *self.kind() {
            TokenKind::Int(n) => Some(n),
            _ => {
                self.error_here(
                    Code::Syntax, "`gpu(n) fn` takes a device's number written in the code, 0 or more: `gpu(1) fn` (spec 15.6)",
                );
                None
            }
        };
        self.bump();
        self.expect(&TokenKind::RParen, "`)`");
        n
    }

    /// `unsafe` before `gpu` (spec 15.9), taken: `unsafe gpu kernel fn`.
    pub(crate) fn unsafe_gpu(&mut self) -> bool {
        let here = self.at_kw(kavach_lexer::Keyword::Unsafe)
            && *self.nth(1) == TokenKind::Ident
            && self.nth_text(1) == "gpu";
        if here {
            self.bump();
            if !self.at_gpu_fn() {
                let why = "`unsafe` before `gpu` marks a kernel run in groups: `unsafe gpu kernel fn` (spec 15.9)";
                self.error_here(kavach_ast::Code::Syntax, why);
            }
        }
        here
    }

    /// At `gpu fn`, `gpu vertex fn` or `gpu fragment fn` (spec 15), with
    /// `gpu` the current word.
    pub(crate) fn at_gpu_fn(&self) -> bool {
        let fn_kw = TokenKind::Keyword(kavach_lexer::Keyword::Fn);
        *self.nth(1) == fn_kw
            || (*self.nth(1) == TokenKind::Ident
                && matches!(self.nth_text(1), "vertex" | "fragment" | "kernel")
                && *self.nth(2) == fn_kw)
            // `gpu(1) fn` (spec 15.6); `gpu(n) fn` too, refused later.
            || (*self.nth(1) == TokenKind::LParen
                && *self.nth(3) == TokenKind::RParen
                && *self.nth(4) == fn_kw)
    }

    pub(crate) fn at_end_of_line(&self) -> bool {
        matches!(
            self.kind(),
            TokenKind::Newline | TokenKind::RBrace | TokenKind::Eof
        )
    }

    pub(crate) fn bump(&mut self) {
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
    }

    pub(crate) fn eat(&mut self, kind: &TokenKind) -> bool {
        let found = self.at(kind);
        if found {
            self.bump();
        }
        found
    }

    pub(crate) fn eat_kw(&mut self, keyword: Keyword) -> bool {
        let found = self.at_kw(keyword);
        if found {
            self.bump();
        }
        found
    }

    pub(crate) fn expect(&mut self, kind: &TokenKind, what: &str) -> bool {
        let found = self.eat(kind);
        if !found {
            let closes = matches!(
                kind,
                TokenKind::RParen | TokenKind::RBracket | TokenKind::RBrace
            );
            match closes.then(|| self.value_habit()).flatten() {
                Some(habit) => self.error_here(Code::NotKavach, habit),
                None => self.error_here(Code::Syntax, format!("expected {what}")),
            }
        }
        found
    }

    pub(crate) fn expect_word(&mut self, word: &str) {
        if self.at_word(word) {
            self.bump();
        } else {
            self.error_here(Code::Syntax, format!("expected `{word}`"));
        }
    }

    pub(crate) fn expect_kw(&mut self, keyword: Keyword) {
        if !self.eat_kw(keyword) {
            self.error_here(Code::Syntax, format!("expected `{}`", keyword.as_str()));
        }
    }

    /// Records an error, keeping only the first one at any position so a
    /// single mistake doesn't produce a cascade.
    pub(crate) fn error(&mut self, span: Span, code: Code, message: impl Into<String>) {
        if self.errors.iter().any(|e| e.span.start == span.start) {
            return;
        }
        self.errors.push(SyntaxError {
            code,
            message: message.into(),
            span,
        });
    }

    pub(crate) fn error_here(&mut self, code: Code, message: impl Into<String>) {
        let span = self.span();
        self.error(span, code, message);
    }

    pub(crate) fn skip_newlines(&mut self) {
        while self.at(&TokenKind::Newline) {
            self.bump();
        }
    }

    /// The next token that is not a line break, without consuming anything.
    pub(crate) fn peek_past_newlines(&self) -> &TokenKind {
        let mut i = self.pos;
        while self.tokens[i].kind == TokenKind::Newline {
            i += 1;
        }
        &self.tokens[i].kind
    }

    pub(crate) fn ident(&mut self, what: &str) -> Ident {
        let span = self.span();
        if self.at(&TokenKind::Ident) {
            let name = self.text().to_string();
            self.bump();
            Ident { name, span }
        } else if let TokenKind::Keyword(k) = *self.kind() {
            // `fn while()`: one error at the name, then read on as if it
            // were one, so nothing further on fails because of it (1.6).
            self.error_here(Code::Syntax, keyword_as_name(k.as_str(), what));
            self.bump();
            Ident {
                name: String::new(),
                span,
            }
        } else {
            self.error_here(Code::Syntax, format!("expected {what}"));
            Ident {
                name: String::new(),
                span: Span {
                    start: span.start,
                    end: span.start,
                },
            }
        }
    }

    /// A method's name, where `var`, a word kept only to catch another
    /// language's `var x = …`, is a name too: `t.var()` (spec 14.33).
    pub(crate) fn method_ident(&mut self, what: &str) -> Ident {
        if self.at_kw(Keyword::Var) {
            let span = self.span();
            self.bump();
            return Ident {
                name: "var".to_string(),
                span,
            };
        }
        self.ident(what)
    }

    /// `a.b.c`
    pub(crate) fn path(&mut self, what: &str) -> Path {
        let start = self.span();
        let mut segments = vec![self.ident(what)];
        while self.at(&TokenKind::Dot) && *self.nth(1) == TokenKind::Ident {
            self.bump();
            segments.push(self.ident(what));
        }
        Path {
            segments,
            span: self.span_from(start),
        }
    }

    /// `a, b.c, d` (at least one).
    pub(crate) fn paths(&mut self, what: &str) -> Vec<Path> {
        let mut paths = vec![self.path(what)];
        while self.eat(&TokenKind::Comma) {
            paths.push(self.path(what));
        }
        paths
    }

    /// Skips to the end of the current line (or the `}` that closes the
    /// current block) after an error, so parsing can carry on.
    pub(crate) fn recover_line(&mut self) {
        use TokenKind::*;
        let mut depth = 0usize;
        loop {
            match self.kind() {
                Eof => return,
                Newline if depth == 0 => return,
                LParen | LBracket | LBrace | InterpStart | StrStart => depth += 1,
                // At depth 0, `}` ends the enclosing block: stop before it.
                RBrace | InterpEnd | StrEnd if depth == 0 => return,
                // Stray `)` or `]` at depth 0: skip them (the lexer reported them).
                RParen | RBracket if depth == 0 => {}
                RParen | RBracket | RBrace | InterpEnd | StrEnd => depth -= 1,
                _ => {}
            }
            self.bump();
        }
    }

    /// Consumes one `>`; splits a `>>` token when it closes two generic lists.
    pub(crate) fn close_angle(&mut self) {
        match self.kind() {
            TokenKind::Gt => self.bump(),
            TokenKind::Shr => {
                let token = &mut self.tokens[self.pos];
                token.kind = TokenKind::Gt;
                token.span.start += 1;
            }
            _ => self.error_here(Code::Syntax, "expected `>`"),
        }
    }
}

/// The error for a keyword where a name goes (spec 1.6), with what the
/// name was for when `what` says it: "expected a function name" becomes
/// "`while` is a keyword, so it can't name a function".
pub(crate) fn keyword_as_name(word: &str, what: &str) -> String {
    let thing = what.strip_suffix(" after `.`").unwrap_or(what);
    match thing.strip_suffix(" name") {
        Some(thing) if !thing.ends_with("'s") && !matches!(thing, "a" | "a new") => {
            format!("`{word}` is a keyword, so it can't name {thing}: choose another name")
        }
        _ => format!("`{word}` is a keyword, so it can't be a name: choose another name"),
    }
}
