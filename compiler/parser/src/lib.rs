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
mod chain;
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
mod other_agents;
mod other_forms;
mod other_loops;
mod other_marks;
mod other_values;
mod other_words;
mod parser;
mod patterns;
mod pipe;
mod places;
mod primary;
mod select;
mod stmts;
mod tags;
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

/// The first of `ends` where a `{` from that file is still open.
fn first_unclosed(tokens: &[kavach_lexer::Token], ends: &[usize]) -> Option<usize> {
    let mut tokens = tokens.iter().peekable();
    ends.iter().copied().find(|&end| {
        let mut open = 0i32;
        while let Some(t) = tokens.next_if(|t| (t.span.start as usize) < end) {
            open += match t.kind {
                kavach_lexer::TokenKind::LBrace => 1,
                kavach_lexer::TokenKind::RBrace => -1,
                _ => 0,
            };
        }
        open > 0
    })
}

/// Lexes and parses one `.kav` file.
pub fn parse(src: &str) -> Parsed {
    parse_program(src, src.len(), &[])
}

/// Lexes and parses a program's files, one after another, with the standard
/// library's from `own_end` on: what those declare is no name of the
/// program's, which a message about a habit leaves alone (spec 1.15).
/// `ends` is where each of the program's files ends: one whose block is
/// never closed ends there, so the files after it aren't read as that
/// block's statements.
pub fn parse_program(src: &str, own_end: usize, ends: &[usize]) -> Parsed {
    let lexed = kavach_lexer::lex(src);
    if let Some(end) = first_unclosed(&lexed.tokens, ends)
        && end < src.len()
    {
        let mut parsed = parse(&src[..end]);
        // The missing `}` is a mistake in this file, not at the next one's
        // start.
        let last = end.saturating_sub(1) as u32;
        for e in &mut parsed.errors {
            e.span = Span {
                start: e.span.start.min(last),
                end: e.span.end.min(last),
            };
        }
        // The files after it, each where it was: what they declare is there
        // for this one's messages and an editor's completion.
        let rest = format!("{}{}", " ".repeat(end), &src[end..]);
        let later: Vec<usize> = ends.iter().copied().filter(|e| *e > end).collect();
        let after = parse_program(&rest, own_end, &later);
        parsed.file.items.extend(after.file.items);
        parsed.file.plain_strings.extend(after.file.plain_strings);
        parsed.file.tag_names.extend(after.file.tag_names);
        (parsed.file.floor_divisions).extend(after.file.floor_divisions);
        parsed.errors.extend(after.errors);
        return parsed;
    }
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
    // `for (let i = 0; i < 3; i++)`: its `;` and `++` are the same mistake.
    for e in &parser.errors {
        if e.message.contains("no C-style `for`") {
            let from = e.span.start as usize;
            let line = src[from..].find('\n').map_or(src.len(), |n| from + n);
            errors.retain(|l| !(from..line).contains(&(l.span.start as usize)));
        }
    }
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
