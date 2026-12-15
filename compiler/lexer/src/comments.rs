// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Comments (spec 1.2), and the two ways Python's habits meet them:
//! `# note`, refused with Kavach's `// note`, and `7 // 2`, where the `//`
//! was meant to divide and starts a comment.

use crate::lexer::{Delim, Lexer};
use crate::token::{Span, TokenKind};
use crate::{Code, FloorDivision};

/// A `#` that starts one of these is C's, not a comment.
const PREPROCESSOR: [&str; 8] = [
    "include", "define", "undef", "if", "ifdef", "ifndef", "endif", "pragma",
];

impl Lexer<'_> {
    /// A `// …` comment, to the end of its line.
    pub(crate) fn line_comment(&mut self) {
        let start = self.pos;
        self.eat_while(|c| c != '\n');
        self.floor_division(start);
    }

    /// Notes the comment at `start` when it is only a number or a name
    /// right after a value, as in `7 // 2`, `total // people` and
    /// `(lo + hi) // 2`: Python's whole-number division. A comment lined
    /// up further right, or inside brackets still open, is left alone.
    fn floor_division(&mut self, start: usize) {
        let src = self.src;
        let by = src[start + 2..self.pos].trim();
        let before = &src[..start];
        let gap = before.len() - before.trim_end_matches(' ').len();
        let number = by.len() < 10 && by.parse::<u32>().is_ok_and(|n| n > 1);
        let name = by.starts_with(crate::lexer::is_ident_start)
            && by.chars().all(crate::lexer::is_ident_continue)
            && crate::Keyword::lookup(by).is_none();
        if gap > 1
            || !(number || name)
            || !matches!(self.delims.last(), None | Some((Delim::Brace, _)))
        {
            return;
        }
        let Some(first) = self.divided_from() else {
            return;
        };
        let end = self.tokens[self.tokens.len() - 1].span.end;
        let value = &src[self.tokens[first].span.start as usize..end as usize];
        if end as usize + gap == start && value != by {
            self.floor_divisions.push(FloorDivision {
                value: value.to_string(),
                by: by.to_string(),
                span: Span::new(start, self.pos),
                after: end,
            });
        }
    }

    /// The first token of the value the last one ends, when it is a whole
    /// number, a name, or sums in parentheses.
    fn divided_from(&self) -> Option<usize> {
        let last = self.tokens.len().checked_sub(1)?;
        match self.tokens[last].kind {
            TokenKind::Int(_) | TokenKind::Ident => return Some(last),
            TokenKind::RParen => {}
            _ => return None,
        }
        let mut depth = 0;
        let mut sums = false;
        for i in (0..=last).rev() {
            match self.tokens[i].kind {
                TokenKind::RParen => depth += 1,
                TokenKind::LParen => {
                    depth -= 1;
                    if depth == 0 {
                        // `f(a + b)` is a call: a comment after one often
                        // says what it gives.
                        let grouped = i == 0
                            || matches!(
                                self.tokens[i - 1].kind,
                                TokenKind::Eq
                                    | TokenKind::Plus
                                    | TokenKind::Minus
                                    | TokenKind::Star
                                    | TokenKind::Keyword(crate::Keyword::Return)
                            );
                        return (sums && grouped).then_some(i);
                    }
                }
                TokenKind::Plus | TokenKind::Minus | TokenKind::Star => sums = true,
                TokenKind::Comma | TokenKind::Newline => return None,
                _ => {}
            }
        }
        None
    }

    /// Whether the `#` here starts a comment, as in Python: it is the
    /// first thing on its line, or a space follows it. Not right inside
    /// `[ ]`, where `#1` counts from the end (spec 2.19).
    pub(crate) fn at_hash_comment(&self) -> bool {
        if matches!(
            self.delims.last(),
            Some((Delim::Bracket | Delim::Interp(_), _))
        ) {
            return false;
        }
        let after = &self.rest()[1..];
        if after.is_empty() || after.starts_with([' ', '\t', '\r', '\n']) {
            return true;
        }
        let line = self.src[..self.pos].rsplit('\n').next().unwrap_or("");
        let word = after
            .split(|c: char| !c.is_alphanumeric())
            .next()
            .unwrap_or("");
        line.trim().is_empty()
            && after.starts_with(|c: char| c.is_alphabetic() || c == '!' || c == '#')
            && !PREPROCESSOR.contains(&word)
    }

    /// `# note`: refused, and skipped as the comment it is.
    pub(crate) fn hash_comment(&mut self) {
        let start = self.pos;
        self.eat_while(|c| c != '\n');
        let text = self.src[start..self.pos]
            .trim_start_matches(['#', '!'])
            .trim();
        let short: String = text.chars().take(40).collect();
        let shown = match text {
            "" => "// note".to_string(),
            _ if text.contains('`') => "// …".to_string(),
            _ if short.len() < text.len() => format!("// {}…", short.trim_end()),
            _ => format!("// {text}"),
        };
        self.error(
            start,
            self.pos,
            Code::NotKavach,
            format!("a comment in Kavach starts with `//`, not `#`: write `{shown}` (spec 1.2)"),
        );
    }

    /// A `/* … */` comment (spec 1.2), which may hold others: skipped
    /// like spaces, its line breaks included.
    pub(crate) fn block_comment(&mut self) {
        let start = self.pos;
        match block_comment_len(self.rest()) {
            Some(len) => self.pos += len,
            None => {
                self.pos = self.src.len();
                self.error(
                    start,
                    start + 2,
                    Code::Syntax,
                    "this `/*` comment is never closed with `*/`",
                );
            }
        }
    }

    pub(crate) fn doc_comment(&mut self) {
        let start = self.pos;
        self.pos += 3;
        if self.peek() == Some(' ') {
            self.pos += 1;
        }
        let text_start = self.pos;
        self.eat_while(|c| c != '\n');
        let text = self.src[text_start..self.pos]
            .trim_end_matches('\r')
            .to_string();
        self.push(TokenKind::DocComment(text), start);
    }
}

/// The length of the `/* … */` comment `rest` starts with, the comments
/// inside it included; none when it is never closed.
pub fn block_comment_len(rest: &str) -> Option<usize> {
    let bytes = rest.as_bytes();
    let (mut depth, mut i) = (0usize, 0);
    while i + 1 < bytes.len() {
        match (bytes[i], bytes[i + 1]) {
            (b'/', b'*') => {
                depth += 1;
                i += 2;
            }
            (b'*', b'/') => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => i += 1,
        }
    }
    None
}

pub(crate) fn is_line_comment(rest: &str) -> bool {
    rest.starts_with("//") && (!rest.starts_with("///") || rest.starts_with("////"))
}
