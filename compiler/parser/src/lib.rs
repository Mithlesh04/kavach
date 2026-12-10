// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach parser: turns tokens into a syntax tree ([`kavach_ast`]).
//!
//! [`parse`] never fails. It returns a tree for everything it could read and
//! a list of errors (lexer errors included), so many problems are reported
//! in one run.

mod exprs;
mod fns;
mod habits;
mod index;
mod items;
mod list_items;
mod literals;
mod loaded;
mod made_types;
mod maps;
mod optional_calls;
mod parser;
mod patterns;
mod places;
mod primary;
mod select;
mod stmts;
mod test_decls;
mod type_decls;
mod types;

use kavach_ast::{Code, File, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    /// Its kind (spec 13.6): `syntax`, or `not-kavach` for a habit from
    /// another language.
    pub code: Code,
    pub message: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Parsed {
    pub file: File,
    pub errors: Vec<SyntaxError>,
}

/// Lexes and parses one `.kav` file.
pub fn parse(src: &str) -> Parsed {
    let lexed = kavach_lexer::lex(src);
    let mut errors: Vec<SyntaxError> = lexed
        .errors
        .into_iter()
        .map(|e| SyntaxError {
            code: e.code,
            message: e.message,
            span: e.span,
        })
        .collect();
    let mut parser = parser::Parser::new(src, lexed.tokens);
    let mut file = parser.file();
    file.plain_strings = lexed.plain;
    // A lexer error (such as an unmatched `]`) often makes the parser stumble
    // at the same spot; keep only the lexer's clearer message.
    let lexer_starts: Vec<u32> = errors.iter().map(|e| e.span.start).collect();
    errors.extend(
        parser
            .errors
            .into_iter()
            .filter(|e| !lexer_starts.contains(&e.span.start)),
    );
    errors.sort_by_key(|e| e.span.start);
    Parsed { file, errors }
}
