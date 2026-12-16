// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The Kavach parser: turns tokens into a syntax tree ([`kavach_ast`]).
//!
//! [`parse`] never fails. It returns a tree for everything it could read and
//! a list of errors (lexer errors included), so many problems are reported
//! in one run.

mod agents;
mod args;
mod capability;
mod exprs;
mod fns;
mod habits;
mod index;
mod items;
mod json_names;
mod list_items;
mod literals;
mod loaded;
mod made_types;
mod maps;
mod optional_calls;
mod other_loops;
mod other_values;
mod other_words;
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
    parse_program(src, src.len())
}

/// Lexes and parses a program's files, one after another, with the standard
/// library's from `own_end` on: what those declare is no name of the
/// program's, which a message about a habit leaves alone (spec 1.15).
pub fn parse_program(src: &str, own_end: usize) -> Parsed {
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
    let mut parser = parser::Parser::new(src, lexed.tokens, own_end);
    let mut file = parser.file();
    file.plain_strings = lexed.plain;
    file.floor_divisions = lexed.floor_divisions;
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
