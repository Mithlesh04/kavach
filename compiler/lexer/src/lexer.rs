// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The main loop: spaces, comments, line breaks, names and punctuation.
//! Numbers and characters are in `literals.rs`, strings in `strings.rs`.

use crate::comments::{block_comment_len, is_line_comment};
use crate::strings::MultiLine;
use crate::token::{Keyword, PUNCTUATION, Span, Token, TokenKind, continues_line};
use crate::{Code, FloorDivision, LexError, Lexed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StrKind {
    /// A template in backticks on one line: fills in `{…}`, reads escapes
    /// (spec 1.7, decision 0131).
    Template,
    /// `"…"`, and `sql"…"`: exactly what is written.
    Raw,
    /// A template whose text starts on the line after its backtick.
    TemplateMulti,
    /// `"""…"""`, and `sql"""…"""`: a compile error (decision 0143), read
    /// to its closing `"""` as text over lines, so one error is reported.
    RawMulti,
}

impl StrKind {
    pub(crate) fn is_multi(self) -> bool {
        matches!(self, StrKind::TemplateMulti | StrKind::RawMulti)
    }

    pub(crate) fn is_raw(self) -> bool {
        matches!(self, StrKind::Raw | StrKind::RawMulti)
    }

    /// The character that closes it after its text.
    pub(crate) fn closer(self) -> &'static str {
        match self {
            StrKind::Template | StrKind::TemplateMulti => "`",
            StrKind::Raw => "\"",
            StrKind::RawMulti => "\"\"\"",
        }
    }
}

/// An open bracket, or the `{` of a string interpolation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Delim {
    Paren,
    Bracket,
    Brace,
    Interp(StrKind),
    /// A `{` in a tag: an attribute's value or a hole (spec 1.16).
    Hole,
    /// A tag's start, from `<` to `>`, with where its name is.
    TagHead(u32, u32),
    /// A tag's content, up to its closing tag, with where its name is.
    TagBody(u32, u32),
}

pub(crate) struct Lexer<'a> {
    pub(crate) src: &'a str,
    pub(crate) pos: usize,
    pub(crate) tokens: Vec<Token>,
    pub(crate) errors: Vec<LexError>,
    /// Open delimiters with the position where each was opened.
    pub(crate) delims: Vec<(Delim, usize)>,
    /// Set while reading the text of a string (outside its interpolations).
    pub(crate) in_string: Option<StrKind>,
    /// Indentation bookkeeping for each open multi-line string.
    pub(crate) multiline: Vec<MultiLine>,
    /// Where each untagged string in quotes starts (see [`Lexed::plain`]).
    pub(crate) plain: Vec<u32>,
    /// Each `7 // 2` (see [`Lexed::floor_divisions`]).
    pub(crate) floor_divisions: Vec<FloorDivision>,
    /// Which tags take parameters, and the open template's braces.
    pub(crate) tags: crate::tags::Tags,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(src: &'a str, tags: crate::tags::Tags) -> Self {
        Lexer {
            src,
            pos: 0,
            tokens: Vec::new(),
            errors: Vec::new(),
            delims: Vec::new(),
            in_string: None,
            multiline: Vec::new(),
            plain: Vec::new(),
            floor_divisions: Vec::new(),
            tags,
        }
    }

    pub(crate) fn run(mut self) -> Lexed {
        loop {
            if let Some(kind) = self.in_string {
                self.string_body(kind);
            } else if let Some((Delim::TagHead(..), _)) = self.delims.last() {
                self.tag_head();
            } else if let Some((Delim::TagBody(..), _)) = self.delims.last() {
                self.tag_content();
            } else if self.skip_trivia() {
                self.token();
            } else {
                break;
            }
        }
        self.tags_left_at_end();
        let open_strings: Vec<usize> = self
            .delims
            .iter()
            .filter(|(d, _)| matches!(d, Delim::Interp(_)))
            .map(|&(_, at)| at)
            .collect();
        for at in open_strings {
            self.error(
                at,
                at + 1,
                Code::Syntax, "this `{` is never closed: write `\\{` for a brace in a template, or write the text in quotes (spec 1.7)",
            );
        }
        let end = self.src.len();
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::new(end, end),
        });
        Lexed {
            tokens: self.tokens,
            errors: self.errors,
            plain: self.plain,
            floor_divisions: self.floor_divisions,
            text_templates: self.tags.text_templates,
        }
    }

    /// A template; one whose text starts on the next line spans lines.
    fn open_template(&mut self) {
        let next_line = self.rest()[1..]
            .trim_start_matches([' ', '\t', '\r'])
            .starts_with('\n');
        let kind = if next_line {
            StrKind::TemplateMulti
        } else {
            StrKind::Template
        };
        self.open_string(kind, 1);
    }

    pub(crate) fn rest(&self) -> &'a str {
        &self.src[self.pos..]
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    pub(crate) fn peek_nth(&self, n: usize) -> Option<char> {
        self.rest().chars().nth(n)
    }

    pub(crate) fn eat_while(&mut self, keep: impl Fn(char) -> bool) {
        while let Some(c) = self.peek() {
            if !keep(c) {
                break;
            }
            self.pos += c.len_utf8();
        }
    }

    /// Adds a token that runs from `start` to the current position.
    pub(crate) fn push(&mut self, kind: TokenKind, start: usize) {
        self.tokens.push(Token {
            kind,
            span: Span::new(start, self.pos),
        });
    }

    pub(crate) fn error(
        &mut self,
        start: usize,
        end: usize,
        code: Code,
        message: impl Into<String>,
    ) {
        self.errors.push(LexError {
            code,
            message: message.into(),
            span: Span::new(start, end),
        });
    }

    /// Reports an error and adds an `Error` token from `start` to here.
    pub(crate) fn error_token(&mut self, start: usize, code: Code, message: impl Into<String>) {
        self.error(start, self.pos, code, message);
        self.push(TokenKind::Error, start);
    }

    /// Skips spaces, comments and line breaks, adding `Newline` tokens where a
    /// statement ends. Returns false at the end of the input.
    pub(crate) fn skip_trivia(&mut self) -> bool {
        loop {
            match self.peek() {
                None => return false,
                Some(' ' | '\t' | '\r') => self.pos += 1,
                // A byte order mark, as some editors write first (spec 1.1).
                Some('\u{feff}') => self.pos += '\u{feff}'.len_utf8(),
                Some('\n') => self.line_break(),
                Some('/') if is_line_comment(self.rest()) => self.line_comment(),
                Some('/') if self.rest().starts_with("/*") => self.block_comment(),
                Some(_) => return true,
            }
        }
    }

    fn line_break(&mut self) {
        let start = self.pos;
        self.close_open_interpolations();
        self.pos += 1;
        if !self.statement_continues() {
            self.push(TokenKind::Newline, start);
        }
    }

    /// Spec 1.1: a line break ends a statement unless it is inside `(…)` or
    /// `[…]`, the line ends with an operator, or the next line starts with `.`,
    /// `?.` or `|>` (not `..`, a range).
    fn statement_continues(&self) -> bool {
        if matches!(
            self.delims.last(),
            Some((
                Delim::Paren | Delim::Bracket | Delim::Interp(_) | Delim::Hole | Delim::TagHead(..),
                _
            ))
        ) {
            return true;
        }
        match self.tokens.last() {
            None => return true,
            Some(t) if t.kind == TokenKind::Newline || continues_line(&t.kind) => return true,
            Some(_) => {}
        }
        let mut rest = self.rest();
        loop {
            rest = rest.trim_start_matches([' ', '\t', '\r', '\n']);
            if is_line_comment(rest) {
                rest = rest.find('\n').map_or("", |i| &rest[i..]);
            } else if rest.starts_with("/*") {
                rest = &rest[block_comment_len(rest).unwrap_or(rest.len())..];
            } else {
                return ["?.", "|>"].iter().any(|t| rest.starts_with(t))
                    || rest.starts_with('.') && !rest.starts_with("..");
            }
        }
    }

    pub(crate) fn token(&mut self) {
        let start = self.pos;
        let rest = self.rest();
        let Some(c) = self.peek() else { return };
        // `r"…"`: a quoted string is raw already (spec 1.7, decision 0131).
        if c == 'r' && rest[1..].starts_with('"') {
            self.pos += 1;
            if self.rest().starts_with("\"\"\"") {
                self.triple_quotes(start, "");
            } else {
                self.error(
                    start,
                    start + 1,
                    Code::NotKavach, "a string in quotes is exactly what is written already: drop the `r` (spec 1.7)",
                );
                self.open_string(StrKind::Raw, 1);
            }
        } else if c == '`' {
            self.open_template();
        } else if is_ident_start(c) {
            self.eat_while(is_ident_continue);
            let kind = match Keyword::lookup(&self.src[start..self.pos]) {
                Some(keyword) => TokenKind::Keyword(keyword),
                None => TokenKind::Ident,
            };
            let ident = kind == TokenKind::Ident;
            self.push(kind, start);
            // `sql"…"`: a name right before a quote tags a raw literal, and
            // one right before a backtick a template (spec 10.15).
            if ident {
                let rest = self.rest();
                if rest.starts_with("\"\"\"") {
                    let src = self.src;
                    self.triple_quotes(start, &src[start..self.pos]);
                } else if rest.starts_with('"') {
                    self.open_string(StrKind::Raw, 1);
                } else if rest.starts_with('`') {
                    self.open_template();
                }
            }
        } else if c.is_ascii_digit() {
            self.number();
        } else if rest.starts_with("\"\"\"") {
            self.triple_quotes(start, "");
        } else if c == '"' {
            if !self.escaped_quotes() {
                self.open_string(StrKind::Raw, 1);
            }
        } else if c == '#' && self.at_hash_comment() {
            self.hash_comment();
        } else if c == '\'' {
            self.char_literal();
        } else if rest.starts_with("///") {
            self.doc_comment();
        } else if c == ';' && matches!(self.delims.last(), Some((Delim::Bracket, _))) {
            // `[0; 5]`, Rust's: read on as a list, so it says so once.
            self.pos += 1;
            self.error(
                start,
                self.pos,
                Code::NotKavach,
                "Kavach has no `[x; n]`: write `(0..n).map(_ => x)` (spec 2.2)",
            );
            self.push(TokenKind::Comma, start);
        } else if c == ';' {
            self.pos += 1;
            self.error_token(
                start,
                Code::NotKavach,
                "Kavach has no semicolons: a statement ends at the end of its line",
            );
        } else if rest.starts_with("===") || rest.starts_with("!==") {
            // JavaScript's strict comparisons: an error, and the expression
            // goes on as `==` or `!=`, so it says so once.
            let (op, fix, kind) = match rest.starts_with("===") {
                true => ("===", "==", TokenKind::EqEq),
                false => ("!==", "!=", TokenKind::NotEq),
            };
            self.pos += 3;
            self.error(
                start,
                self.pos,
                Code::NotKavach, format!("Kavach has no `{op}`: write `{fix}`, which compares values by their contents (spec 1.8)"),
            );
            self.punctuation(kind, start);
        } else if let Some(op) = crate::steps::step_habit(&self.src[..start], rest) {
            self.step_habit(start, op);
        } else if rest.starts_with("&&") || rest.starts_with("||") {
            // C's and JavaScript's logic symbols: an error, and the
            // expression goes on as `and` or `or`, so it says so once.
            let (op, word, kind) = match rest.starts_with("&&") {
                true => ("&&", "and", Keyword::And),
                false => ("||", "or", Keyword::Or),
            };
            self.pos += 2;
            self.error(
                start,
                self.pos,
                Code::NotKavach,
                format!("Kavach has no `{op}`: write `{word}` (spec 1.8)"),
            );
            self.punctuation(TokenKind::Keyword(kind), start);
        } else if c == '<' && (self.at_tag() || rest.starts_with("<>") && self.value_may_start()) {
            self.tag_open();
        } else if c == ':' && self.format_habit(start) {
        } else if let Some((text, kind)) = PUNCTUATION.iter().find(|(t, _)| rest.starts_with(t)) {
            self.pos += text.len();
            self.punctuation(kind.clone(), start);
        } else if c == '$' && rest[1..].starts_with(|c: char| c.is_ascii_digit()) {
            // `cost <= $5`: the number is read on.
            self.pos += 1;
            self.error(
                start,
                self.pos,
                Code::Syntax,
                "an amount of money is written as a plain number, without `$`: `5.00` (spec 1.7)"
                    .to_string(),
            );
        } else {
            self.pos += c.len_utf8();
            self.error_token(start, Code::Syntax, format!("unexpected character `{c}`"));
        }
    }

    fn punctuation(&mut self, kind: TokenKind, start: usize) {
        match kind {
            TokenKind::LParen => self.delims.push((Delim::Paren, start)),
            TokenKind::LBracket => self.delims.push((Delim::Bracket, start)),
            TokenKind::LBrace => self.delims.push((Delim::Brace, start)),
            TokenKind::RParen => self.close(Delim::Paren, ")", start),
            TokenKind::RBracket => self.close(Delim::Bracket, "]", start),
            TokenKind::RBrace if self.close_brace(start) => {
                return;
            }
            _ => {}
        }
        self.push(kind, start);
    }

    fn close(&mut self, want: Delim, text: &str, start: usize) {
        if matches!(self.delims.last(), Some((d, _)) if *d == want) {
            self.delims.pop();
        } else {
            self.error(
                start,
                self.pos,
                Code::Syntax,
                format!("unexpected `{text}`: nothing here to close"),
            );
        }
    }

    /// A `{` in one-line text that the line ends before closing: one error
    /// at the `{`, and the text ends there, so the rest of the file is read
    /// as code again (spec 1.7).
    fn close_open_interpolations(&mut self) {
        while let Some(index) = self
            .delims
            .iter()
            .rposition(|(d, _)| matches!(d, Delim::Interp(k) if !k.is_multi()))
        {
            let at = self.delims[index].1;
            self.delims.truncate(index);
            self.error(
                at,
                at + 1,
                Code::Syntax, "this `{` is never closed: write `\\{` for a brace in a template, or write the text in quotes (spec 1.7)",
            );
            self.push(TokenKind::InterpEnd, self.pos);
            self.push(TokenKind::StrEnd, self.pos);
            self.in_string = None;
        }
    }

    /// Closes a block or an interpolation. Brackets left open inside it are
    /// reported. Returns true when the `}` ended an interpolation.
    fn close_brace(&mut self, start: usize) -> bool {
        let found = self
            .delims
            .iter()
            .rposition(|(d, _)| matches!(d, Delim::Brace | Delim::Interp(_) | Delim::Hole));
        let Some(index) = found else {
            self.error(
                start,
                self.pos,
                Code::Syntax,
                "unexpected `}`: nothing here to close",
            );
            return false;
        };
        let unclosed: Vec<usize> = self.delims.drain(index + 1..).map(|(_, at)| at).collect();
        for at in unclosed {
            // `print(7 // 2)`, Python's whole-number division.
            let line = self.src[at..].lines().next().unwrap_or_default();
            let message = match line.split_once("//") {
                Some((_, rest)) if rest.contains([')', ']']) => {
                    "this bracket is never closed: `//` starts a comment, and a division is `7 / 2`, a whole number for two `Int`s (spec 1.2, 1.8)"
                }
                _ => "this bracket is never closed",
            };
            self.error(at, at + 1, Code::Syntax, message);
        }
        match self.delims.pop() {
            Some((Delim::Interp(kind), _)) => {
                self.push(TokenKind::InterpEnd, start);
                self.in_string = Some(kind);
                true
            }
            Some((Delim::Hole, _)) => {
                self.push(TokenKind::RBrace, start);
                true
            }
            _ => false,
        }
    }
}

pub(crate) fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

pub(crate) fn is_ident_continue(c: char) -> bool {
    c == '_' || c.is_alphanumeric() || is_mark_like(c)
}

/// Non-ASCII characters that may continue a name, such as combining
/// marks (the accent in `e\u{301}`). The standard library has no
/// Unicode category tables, so this approximates UAX #31: it accepts marks
/// and rejects whitespace, punctuation, symbols and emoji.
fn is_mark_like(c: char) -> bool {
    !c.is_ascii()
        && !c.is_whitespace()
        && !c.is_control()
        && !matches!(
            c as u32,
            0x00A0..=0x00BF | 0x00D7 | 0x00F7 | 0x2000..=0x2BFF | 0x3000..=0x303F | 0xFE10..=0xFE6F | 0x1F000..=0x1FAFF
        )
}
