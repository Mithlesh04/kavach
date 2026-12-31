// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach lexer: turns source text into tokens (spec chapter 1).
//!
//! [`lex`] never fails. It returns every token it could read plus a list of
//! errors, so later stages can report many problems in one run.

mod code;
mod comments;
mod formats;
mod lexer;
mod literals;
mod markup;
mod markup_text;
mod names;
mod quotes;
mod steps;
mod strings;
mod tags;
mod token;

pub use code::Code;
pub use comments::block_comment_len;
pub use names::{is_name, letter_first};
pub use token::{Keyword, Span, Token, TokenKind};

/// A problem in the source text, such as an unknown character or an
/// unterminated string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    /// Its kind (spec 13.6): `syntax`, or `not-kavach` for a habit from
    /// another language.
    pub code: Code,
    pub message: String,
    pub span: Span,
}

/// The result of lexing: all tokens (always ending with [`TokenKind::Eof`])
/// and any errors found along the way.
#[derive(Clone, Debug)]
pub struct Lexed {
    pub tokens: Vec<Token>,
    pub errors: Vec<LexError>,
    /// Where each untagged string in quotes starts, in order, so a later
    /// stage can warn when one looks like it wanted a template (spec 1.7).
    pub plain: Vec<u32>,
    /// Where each template whose braces are text starts: one after a tag
    /// declared without `param` in the text lexed, or declared nowhere
    /// in it (spec 10.15).
    pub text_templates: Vec<u32>,
    /// Each `7 // 2`, where the `//` starts a comment and may be meant to
    /// divide, in order, so a later stage can warn (spec 1.2).
    pub floor_divisions: Vec<FloorDivision>,
}

/// A value, then a comment that is only a number or a name.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorDivision {
    /// The value before the comment, as written.
    pub value: String,
    /// The number or the name in the comment.
    pub by: String,
    /// The comment.
    pub span: Span,
    /// Where the value ends.
    pub after: u32,
}

/// Splits `src` into tokens. A tagged template has parameters only when
/// its tag is declared with `param` in `src` (see `tags.rs`).
pub fn lex(src: &str) -> Lexed {
    tags::lex(src)
}
