// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The text of a tag's content (spec 1.16): its spaces as JSX leaves
//! them, and the mistakes in it, a `//` line, a symbol that goes in a
//! hole, an HTML entity. Split from `markup.rs`.

use crate::Code;
use crate::lexer::Lexer;
use crate::token::TokenKind;

/// The entities people write most, and the character each stands for.
const ENTITIES: &[(&str, char)] = &[
    ("nbsp", '\u{a0}'),
    ("amp", '&'),
    ("lt", '<'),
    ("gt", '>'),
    ("quot", '"'),
    ("apos", '\''),
    ("copy", '©'),
    ("mdash", '—'),
    ("ndash", '–'),
    ("hellip", '…'),
];

impl Lexer<'_> {
    /// A `<`, `>` or `}` in text: an error, as each goes in a hole.
    pub(crate) fn text_symbol(&mut self, c: char) {
        let at = self.pos;
        self.pos += 1;
        let message =
            format!("a `{c}` in a tag's content is written in a hole: `{{\"{c}\"}}` (spec 1.16)");
        self.error(at, self.pos, Code::Syntax, message);
    }

    /// `&nbsp;` and the other HTML entities: an error that shows the
    /// character to write instead.
    pub(crate) fn entity(&mut self) {
        let at = self.pos;
        self.pos += 1;
        let rest = self.rest();
        let len = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '#'))
            .unwrap_or(rest.len());
        if len == 0 || !rest[len..].starts_with(';') {
            return;
        }
        let name = &rest[..len];
        let number = match name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
            Some(hex) => u32::from_str_radix(hex, 16).ok(),
            None => name.strip_prefix('#').and_then(|d| d.parse().ok()),
        };
        let found = (number.and_then(char::from_u32))
            .or_else(|| ENTITIES.iter().find(|(n, _)| *n == name).map(|(_, c)| *c));
        self.pos += len + 1;
        let write = match found {
            Some('\u{a0}') => "the no-break space itself (U+00A0), or `{\" \"}`".to_string(),
            Some(c) if "<>{}".contains(c) => format!("`{{\"{c}\"}}`"),
            Some(c) => format!("`{c}`"),
            None => "the character itself".to_string(),
        };
        let message = format!(
            "Kavach reads no HTML entities, so `&{name};` would show as written: write {write} (spec 1.16)"
        );
        self.error(at, self.pos, Code::NotKavach, message);
    }

    /// Text from `start` to here, as a `TagText`, its spaces as JSX's
    /// rules leave them: nothing when no text is left. A line of text
    /// that starts with `//` is an error: it would be shown.
    pub(crate) fn text(&mut self, start: usize) {
        let raw = &self.src[start..self.pos];
        let mut at = start;
        for line in raw.split('\n') {
            let indent = line.len() - line.trim_start().len();
            if line.trim_start().starts_with("//") {
                let message = "a `//` in a tag's content is text, shown as written: write a comment as `{/* … */}` (spec 1.16)";
                self.error(at + indent, at + line.len(), Code::Syntax, message);
            }
            at += line.len() + 1;
        }
        let text = jsx_text(raw);
        if !text.is_empty() {
            self.tokens.push(crate::token::Token {
                kind: TokenKind::TagText(text),
                span: crate::token::Span::new(start, self.pos),
            });
        }
    }
}

/// Text as JSX keeps it: each line loses the spaces next to its line
/// breaks, lines with no text are dropped, and the rest are joined with
/// one space. Spaces inside a line stay.
pub(crate) fn jsx_text(raw: &str) -> String {
    let lines: Vec<String> = raw
        .split('\n')
        .map(|l| l.replace(['\t', '\r'], " "))
        .collect();
    let last_text = lines.iter().rposition(|l| !l.trim().is_empty());
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let mut part = line.as_str();
        if i > 0 {
            part = part.trim_start_matches(' ');
        }
        if i + 1 < lines.len() {
            part = part.trim_end_matches(' ');
        }
        if part.is_empty() {
            continue;
        }
        out.push_str(part);
        if Some(i) != last_text {
            out.push(' ');
        }
    }
    out
}
