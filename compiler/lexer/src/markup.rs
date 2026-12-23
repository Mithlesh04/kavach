// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tags: calls written as HTML (spec 1.16, decision 0323).
//!
//! A `<` starts a tag where a value may start, as the token before says,
//! and a letter follows it. The tag's start is read as code up to its `>`
//! or `/>`; its content is text up to the next `<` or `{`, and each `{…}`
//! is code again. The lexer matches each `</name>` with its tag, so the
//! parser always gets whole tags: one left open is closed with an empty
//! `TagClose`, after one error.

use crate::Code;
use crate::lexer::{Delim, Lexer, is_ident_continue, is_ident_start};
use crate::token::{Keyword, TokenKind};

/// The words that start a declaration: a content line that starts with
/// one, at the line's very start, ends the content of a tag left open.
const DECLARATIONS: &[&str] = &[
    "fn", "pub", "type", "const", "use", "hook", "test", "agent", "interface", "capability",
    "extend", "extern", "literal",
];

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
    /// Whether the `<` here starts a tag (spec 1.16).
    pub(crate) fn at_tag(&self) -> bool {
        let next = self.rest()[1..].chars().next();
        next.is_some_and(is_ident_start) && self.value_may_start()
    }

    /// Whether a value may start here, by the token before: none, a line
    /// break, an opening bracket, a `,`, `:`, `=`, `=>`, an operator, or a
    /// keyword a value follows. After a name, a value or a closing
    /// bracket, `<` compares or starts type arguments.
    pub(crate) fn value_may_start(&self) -> bool {
        use Keyword as W;
        use TokenKind as T;
        let Some(t) = self.tokens.last() else {
            return true;
        };
        match &t.kind {
            T::Keyword(k) => matches!(
                k,
                W::Return
                    | W::And
                    | W::Or
                    | W::Not
                    | W::In
                    | W::Try
                    | W::If
                    | W::Match
                    | W::While
                    | W::Assert
                    | W::Require
                    | W::Ensure
                    | W::Fail
                    | W::Catch
                    | W::Spawn
            ),
            T::Dot | T::QuestionDot | T::DotDot | T::DotDotEq | T::Arrow => false,
            T::Newline | T::LParen | T::LBracket | T::LBrace | T::InterpStart | T::Bang | T::Tilde => true,
            k => crate::token::continues_line(k),
        }
    }

    /// `<name`: the tag's start, read as code up to its `>` or `/>`.
    /// `<>` is an error, read as a tag with no name to recover.
    pub(crate) fn tag_open(&mut self) {
        let start = self.pos;
        self.pos += 1;
        self.push(TokenKind::TagOpen, start);
        let name = self.pos;
        if self.rest().starts_with('>') {
            let message = "Kavach has no `<>`: a tag calls a function, and `<>` names none. Put the items in one element, such as Roop's `<fragment>` (spec 1.16)";
            self.error(start, start + 2, Code::NotKavach, message);
            self.delims.push((Delim::TagHead(name as u32, name as u32), start));
            return;
        }
        loop {
            let word = self.pos;
            self.eat_while(is_ident_continue);
            let kind = match Keyword::lookup(&self.src[word..self.pos]) {
                Some(k) => TokenKind::Keyword(k),
                None => TokenKind::Ident,
            };
            self.push(kind, word);
            let rest = self.rest();
            if !(rest.starts_with('.') && rest[1..].starts_with(is_ident_start)) {
                break;
            }
            self.pos += 1;
            self.push(TokenKind::Dot, self.pos - 1);
        }
        let head = Delim::TagHead(name as u32, self.pos as u32);
        self.delims.push((head, start));
    }

    /// One step inside a tag's start: its `>` or `/>`, an attribute's
    /// `{`, or a token. Anything that can't be there ends the start, after
    /// an error, as unfinished code does.
    pub(crate) fn tag_head(&mut self) {
        let done = !self.skip_trivia();
        let rest = self.rest();
        let at = self.pos;
        let Some(&(Delim::TagHead(a, b), open)) = self.delims.last() else {
            return;
        };
        let declaration = self.src[..at].ends_with('\n') && self.declaration_at(at);
        if done || declaration || rest.starts_with(['}', ')', ']', '(', '[', '<', ';']) {
            let name = &self.src[a as usize..b as usize];
            let message = format!("`<{name}` is never finished: end it with `>`, or with `/>` when it has no content (spec 1.16)");
            self.error(open, b as usize, Code::Syntax, message);
            self.delims.pop();
            self.push(TokenKind::TagSelfClose, at);
            if declaration {
                self.push(TokenKind::Newline, at);
            }
        } else if rest.starts_with("/>") {
            self.pos += 2;
            self.delims.pop();
            self.push(TokenKind::TagSelfClose, at);
        } else if rest.starts_with('>') {
            self.pos += 1;
            self.delims.pop();
            self.delims.push((Delim::TagBody(a, b), open));
            self.push(TokenKind::TagEnd, at);
        } else if rest.starts_with('{') {
            self.open_hole();
        } else if rest.starts_with('"') {
            self.open_string(crate::lexer::StrKind::Raw, 1);
        } else if rest.starts_with(is_ident_start) {
            self.eat_while(is_ident_continue);
            let kind = match Keyword::lookup(&self.src[at..self.pos]) {
                Some(k) => TokenKind::Keyword(k),
                None => TokenKind::Ident,
            };
            self.push(kind, at);
        } else {
            self.token();
        }
    }

    /// A `{` in a tag: an attribute's value or a hole, read as code.
    fn open_hole(&mut self) {
        let at = self.pos;
        self.pos += 1;
        self.delims.push((Delim::Hole, at));
        self.push(TokenKind::LBrace, at);
    }

    /// One step inside a tag's content: text, a hole, a tag inside it or
    /// the closing tag.
    pub(crate) fn tag_content(&mut self) {
        let rest = self.rest();
        if rest.is_empty() {
            return self.leave_tags();
        }
        if rest.starts_with('{') {
            return self.open_hole();
        }
        if rest.starts_with("</") {
            return self.tag_close();
        }
        if rest.starts_with("<>") || rest.starts_with('<') && rest[1..].starts_with(is_ident_start) {
            return self.tag_open();
        }
        let start = self.pos;
        let mut leave = false;
        while let Some(c) = self.peek() {
            match c {
                '<' if start != self.pos => break,
                '{' => break,
                '\n' if self.declaration_follows() => {
                    leave = true;
                    break;
                }
                '}' if self.brace_line() => {
                    leave = true;
                    break;
                }
                '<' | '>' | '}' => self.text_symbol(c),
                '&' => self.entity(),
                _ => self.pos += c.len_utf8(),
            }
        }
        self.text(start);
        if leave {
            self.leave_tags();
        }
    }

    /// A `<`, `>` or `}` in text: an error, as each goes in a hole.
    fn text_symbol(&mut self, c: char) {
        let at = self.pos;
        self.pos += 1;
        let message = format!("a `{c}` in a tag's content is written in a hole: `{{\"{c}\"}}` (spec 1.16)");
        self.error(at, self.pos, Code::Syntax, message);
    }

    /// `&nbsp;` and the other HTML entities: an error that shows the
    /// character to write instead.
    fn entity(&mut self) {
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
        let message = format!("Kavach reads no HTML entities, so `&{name};` would show as written: write {write} (spec 1.16)");
        self.error(at, self.pos, Code::NotKavach, message);
    }

    /// Whether the line after the `\n` here starts, at its very start,
    /// with a word that begins a declaration.
    fn declaration_follows(&self) -> bool {
        self.declaration_at(self.pos + 1)
    }

    /// Whether a word that begins a declaration starts at `at`.
    fn declaration_at(&self, at: usize) -> bool {
        let next = &self.src[at..];
        let word = next.split(|c: char| !is_ident_continue(c)).next().unwrap_or("");
        DECLARATIONS.contains(&word)
    }

    /// Whether the `}` here is the first thing on its line and closes a
    /// block the tag is in: the tag was left open.
    fn brace_line(&self) -> bool {
        let line = self.src[..self.pos].rsplit('\n').next().unwrap_or("");
        line.trim().is_empty() && self.delims.iter().any(|(d, _)| *d == Delim::Brace)
    }

    /// Text from `start` to here, as a `TagText`, its spaces as JSX's
    /// rules leave them: nothing when no text is left. A line of text
    /// that starts with `//` is an error: it would be shown.
    fn text(&mut self, start: usize) {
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

    /// `</name>`: closes the tag of that name. Tags opened inside it and
    /// left open are closed first, each with an error.
    fn tag_close(&mut self) {
        let start = self.pos;
        self.pos += 2;
        self.eat_while(|c| c == ' ' || c == '\t');
        let name = self.pos;
        self.eat_while(|c| is_ident_continue(c) || c == '.');
        let name = self.src[name..self.pos].to_string();
        self.eat_while(|c| c == ' ' || c == '\t');
        if self.peek() == Some('>') {
            self.pos += 1;
        } else {
            self.error(start, self.pos, Code::Syntax, "a closing tag ends with `>`");
        }
        let open: Vec<(u32, u32, usize)> = (self.delims.iter().rev())
            .map_while(|(d, at)| match *d {
                Delim::TagBody(a, b) => Some((a, b, *at)),
                _ => None,
            })
            .collect();
        let named = |&(a, b, _): &(u32, u32, usize)| self.src[a as usize..b as usize] == name;
        match open.iter().position(named) {
            Some(depth) => {
                for &(a, b, at) in &open[..depth] {
                    let inner = &self.src[a as usize..b as usize];
                    let message = format!("`<{inner}>` is never closed: write `<{inner} />` for a tag with no content, or close it with `</{inner}>` (spec 1.16)");
                    self.error(at, b as usize + 1, Code::Syntax, message);
                    self.delims.pop();
                    self.push(TokenKind::TagClose, start);
                    let last = self.tokens.len() - 1;
                    self.tokens[last].span.end = start as u32;
                }
            }
            None => {
                let (a, b, at) = open[0];
                let inner = &self.src[a as usize..b as usize];
                let line = self.src[..at].matches('\n').count() + 1;
                let message = format!("`</{name}>` doesn't close `<{inner}>`, opened on line {line}: write `</{inner}>` (spec 1.16)");
                self.error(start, self.pos, Code::Syntax, message);
            }
        }
        self.delims.pop();
        self.push(TokenKind::TagClose, start);
    }

    /// Closes every tag left open here, after one error at the innermost:
    /// at the end of the text, or where a declaration or a block's `}`
    /// shows that it was never closed.
    fn leave_tags(&mut self) {
        let Some(&(Delim::TagBody(a, b), open)) = self.delims.last() else {
            return;
        };
        let name = &self.src[a as usize..b as usize];
        let message = format!("`<{name}>` is never closed: close it with `</{name}>` (spec 1.16)");
        self.error(open, b as usize + 1, Code::Syntax, message);
        while let Some(&(d, _)) = self.delims.last() {
            let kind = match d {
                Delim::TagBody(..) => TokenKind::TagClose,
                Delim::TagHead(..) => TokenKind::TagSelfClose,
                Delim::Hole => TokenKind::RBrace,
                _ => break,
            };
            self.delims.pop();
            self.tokens.push(crate::token::Token {
                kind,
                span: crate::token::Span::new(self.pos, self.pos),
            });
        }
    }
}

impl Lexer<'_> {
    /// At the end of the text: each hole and tag still open is an error.
    pub(crate) fn tags_left_at_end(&mut self) {
        for (d, at) in std::mem::take(&mut self.delims) {
            let message = match d {
                Delim::Hole => "this `{` is never closed (spec 1.16)".to_string(),
                Delim::TagBody(a, b) => {
                    let name = &self.src[a as usize..b as usize];
                    format!("`<{name}>` is never closed: close it with `</{name}>` (spec 1.16)")
                }
                _ => {
                    self.delims.push((d, at));
                    continue;
                }
            };
            self.error(at, at + 1, Code::Syntax, message);
        }
    }
}

/// Text as JSX keeps it: each line loses the spaces next to its line
/// breaks, lines with no text are dropped, and the rest are joined with
/// one space. Spaces inside a line stay.
pub(crate) fn jsx_text(raw: &str) -> String {
    let lines: Vec<String> = raw.split('\n').map(|l| l.replace(['\t', '\r'], " ")).collect();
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
