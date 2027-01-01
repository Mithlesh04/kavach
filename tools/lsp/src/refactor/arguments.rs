// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The list in parentheses of a function or of a call, and what adds one
//! to it or takes one out (spec 13.5).

use super::Edit;
use kavach_ast::Span;
use kavach_driver::Compiled;
use kavach_lexer::TokenKind;

/// The parameters or the arguments between two brackets, in the combined
/// source.
pub(super) struct List {
    /// Where the closing bracket is.
    close: usize,
    /// The start and the end of each, without the commas.
    parts: Vec<(usize, usize)>,
    /// The comma after the last, when it has one.
    comma: Option<usize>,
}

impl List {
    /// The list in the first brackets after the name at `from`, before `to`, whose
    /// parts hold `inside`.
    pub(super) fn after(
        c: &Compiled,
        from: u32,
        to: u32,
        inside: impl Iterator<Item = Span>,
    ) -> Option<List> {
        let inside: Vec<Span> = inside.collect();
        let text = c.src.get(from as usize..to as usize)?;
        let mut depth = 0;
        let mut out = List {
            close: 0,
            parts: Vec::new(),
            comma: None,
        };
        // The part being read.
        let mut part: Option<(usize, usize)> = None;
        for t in kavach_lexer::lex(text).tokens {
            let (start, end) = (
                t.span.start as usize + from as usize,
                t.span.end as usize + from as usize,
            );
            let within = |s: &Span| (s.start as usize) < end && start < s.end as usize;
            match t.kind {
                // Type arguments may come before: `ask<A, B>(…)`.
                TokenKind::LParen if depth == 0 => {
                    depth = 1;
                    continue;
                }
                _ if depth == 0 => continue,
                TokenKind::Newline => continue,
                TokenKind::LParen | TokenKind::LBrace | TokenKind::LBracket => depth += 1,
                TokenKind::RParen if depth == 1 => {
                    out.parts.extend(part);
                    out.close = start;
                    return Some(out);
                }
                TokenKind::RParen | TokenKind::RBrace | TokenKind::RBracket => depth -= 1,
                TokenKind::Comma if depth == 1 && !inside.iter().any(within) => {
                    out.parts.extend(part.take());
                    out.comma = Some(start);
                    continue;
                }
                _ => {}
            }
            out.comma = None;
            part = Some((part.map_or(start, |p| p.0), end));
        }
        None
    }

    /// `new` after the last part.
    pub(super) fn added(&self, c: &Compiled, new: &str) -> Option<Edit> {
        let edit = |at: usize, text: String| Edit {
            from: at,
            to: at,
            text,
        };
        let Some((start, end)) = self.parts.last().copied() else {
            return Some(edit(self.close, new.to_string()));
        };
        let after = self.comma.map_or(end, |c| c + 1);
        let comma = if self.comma.is_some() { "" } else { "," };
        if !c.src[after..self.close].contains('\n') {
            let last = if self.comma.is_some() { "," } else { "" };
            return Some(edit(after, format!("{comma} {new}{last}")));
        }
        // One on each line: a line of its own, before the comma's comment
        // could be taken for its own.
        let line = c.src[..start].rfind('\n').map_or(0, |i| i + 1);
        let indent: String = (c.src[line..].chars())
            .take_while(|c| c.is_whitespace() && *c != '\n')
            .collect();
        let end_of_line = after + c.src[after..].find('\n')?;
        let end_of_line = end_of_line - usize::from(c.src[..end_of_line].ends_with('\r'));
        let rest = &c.src[after..end_of_line];
        Some(Edit {
            from: after,
            to: end_of_line,
            text: format!("{comma}{rest}\n{indent}{new},"),
        })
    }

    /// The list without its part `at`.
    pub(super) fn without(&self, c: &Compiled, at: usize) -> Option<Edit> {
        let (start, end) = *self.parts.get(at)?;
        let own_line = |before: usize| c.src[self.parts[before].1..start].contains('\n');
        let (from, to) = match (self.parts.get(at + 1), at.checked_sub(1)) {
            (Some(next), _) => (start, next.0),
            // What is before it, a comment too, keeps its comma.
            (None, Some(before)) if self.comma.is_some() || own_line(before) => {
                let before = c.src[..start].trim_end().len();
                (before, self.comma.map_or(end, |c| c + 1))
            }
            (None, Some(before)) => (self.parts[before].1, end),
            (None, None) => (start, self.comma.map_or(end, |c| c + 1)),
        };
        Some(Edit {
            from,
            to,
            text: String::new(),
        })
    }
}
