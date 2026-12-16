// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text written with another language's quotes (spec 1.7, 13.6): a quote
//! escaped inside quotes, `"{\"a\": 1}"`, and text in single quotes,
//! `'{"a": 1}'`. Each is one error that shows the text as Kavach writes
//! it, and is then read as that text.

use crate::Code;
use crate::lexer::Lexer;
use crate::token::TokenKind;

/// The longest text a message shows whole.
const SHOWN: usize = 120;

impl Lexer<'_> {
    fn rest_of_line(&self) -> &str {
        self.rest().split('\n').next().unwrap_or("")
    }

    /// At a `"`: whether the text is written with `\"` inside it, as other
    /// languages do, which is refused here. In Kavach a backslash in quotes
    /// is a backslash, so `"C:\"` is whole: only a line that can't be read
    /// that way is taken as the habit.
    pub(crate) fn escaped_quotes(&mut self) -> bool {
        // Inside a template's `{…}`, the line ends in the template's text.
        if (self.delims.iter()).any(|(d, _)| matches!(d, crate::lexer::Delim::Interp(_))) {
            return false;
        }
        // The line is read whole only for a text that holds a `\"`: a long
        // list's texts are often all on one line.
        let Some(end) = closing(&self.rest()[1..], '"') else {
            return false;
        };
        let inside = self.rest()[1..=end].to_string();
        if !inside.contains("\\\"") || !broken(self.rest_of_line()) {
            return false;
        }
        let message = format!(
            "text in quotes can't hold a quote, and `\\\"` doesn't make one: write the text in backticks{}",
            in_backticks(&inside)
        );
        self.other_text(end + 2, inside, Code::NotKavach, &message);
        true
    }

    /// At a `'`: whether text is written in single quotes, which is refused
    /// here; they hold one character.
    pub(crate) fn single_quoted_text(&mut self) -> bool {
        let Some(end) = closing(&self.rest()[1..], '\'') else {
            return false;
        };
        let inside = self.rest()[1..=end].to_string();
        let escape = inside.starts_with('\\');
        let one = match escape {
            true => inside.chars().count() == 2 || inside.starts_with("\\u"),
            false => inside.chars().count() < 2,
        };
        if one {
            return false;
        }
        let plain = inside.replace("\\'", "'");
        let message = if plain.contains(['"', '\\']) {
            format!(
                "a Char holds exactly one character: write text that holds a quote or an escape in backticks{}",
                in_backticks(&inside)
            )
        } else if plain.len() > SHOWN {
            "a Char holds exactly one character: write text in double quotes, `\"…\"` (spec 1.7)"
                .to_string()
        } else {
            format!(
                "a Char holds exactly one character: write text in double quotes, `\"{plain}\"` (spec 1.7)"
            )
        };
        self.other_text(end + 2, plain, Code::NotKavach, &message);
        true
    }

    /// Reports `message` at the literal of `len` bytes here, and reads it
    /// as `text`.
    pub(crate) fn other_text(&mut self, len: usize, text: String, code: Code, message: &str) {
        let start = self.pos;
        self.pos += 1;
        self.push(TokenKind::StrStart, start);
        self.pos = start + len - 1;
        if !text.is_empty() {
            self.push(TokenKind::Text(text), start + 1);
        }
        self.pos = start + len;
        self.push(TokenKind::StrEnd, start + len - 1);
        self.error(start, self.pos, code, message);
    }
}

/// Where the `quote` that closes a literal is in `rest`, what follows its
/// opening one: the first on its line with no backslash before it.
fn closing(rest: &str, quote: char) -> Option<usize> {
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => {
                if chars.next().is_some_and(|(_, c)| c == '\n') {
                    return None;
                }
            }
            '\n' => return None,
            c if c == quote => return Some(i),
            _ => {}
        }
    }
    None
}

/// Whether `line` can't be Kavach: read with its rules, a text in quotes
/// is left open or a backslash stands outside any text.
fn broken(line: &str) -> bool {
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        let end = match c {
            '"' => match rest.find('"') {
                Some(end) => end,
                None => return true,
            },
            '`' | '\'' => match closing(rest, c) {
                Some(end) => end,
                None => return false,
            },
            '\\' => return true,
            '/' if rest.starts_with(['/', '*']) => return false,
            _ => continue,
        };
        rest = &rest[end + 1..];
    }
    false
}

/// `: `…` (spec 1.7)`, the text between another language's quotes as a
/// template, with its escapes changed to a template's; only the rule for a
/// long one.
fn in_backticks(inside: &str) -> String {
    let mut out = String::new();
    let mut chars = inside.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some('"' | '\'' | '/')) => out.extend(chars.next()),
            ('\\', Some('n' | 't' | 'r' | '\\')) => {
                out.push(c);
                out.extend(chars.next());
            }
            // `\u0041`, JSON's and JavaScript's.
            ('\\', Some('u')) => {
                chars.next();
                out.push_str("\\u");
                if chars.peek() != Some(&'{') {
                    let digits: String = chars.by_ref().take(4).collect();
                    out.push_str(&format!("{{{digits}}}"));
                } else {
                    out.extend(chars.by_ref().take_while(|c| *c != '}'));
                    out.push('}');
                }
            }
            ('\\', _) => out.push_str("\\\\"),
            ('`' | '{', _) => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    let brace = if out.contains("\\{") {
        ", with `\\{` for a brace"
    } else {
        ""
    };
    match out.len() > SHOWN {
        true => format!("{brace} (spec 1.7)"),
        false => format!("{brace}: `` `{out}` `` (spec 1.7)"),
    }
}
