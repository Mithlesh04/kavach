// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a declaration and the names in it are written, for a move to
//! another module (spec 13.13).

use super::{place, same_file};
use kavach_ast::{Item, ItemKind, Span};
use kavach_driver::Compiled;
use kavach_lexer::TokenKind;
use kavach_resolver::DefKind;

/// The name an item that may move declares.
pub(super) fn named(item: &Item) -> Option<Span> {
    Some(match &item.kind {
        ItemKind::Fn(f) => f.name.span,
        ItemKind::Type(t) => t.name.span,
        ItemKind::Interface(i) => i.name.span,
        ItemKind::Capability(k) => k.name.span,
        ItemKind::Agent(a) => a.name.span,
        ItemKind::Literal(l) => l.name.span,
        ItemKind::Stmt(s) => match &s.kind {
            kavach_ast::StmtKind::Let {
                mutable: false,
                pattern,
                ..
            } => match &pattern.kind {
                kavach_ast::PatternKind::Binding(id) => id.span,
                _ => return None,
            },
            _ => return None,
        },
        _ => return None,
    })
}

/// The item of the file `path` whose full name is `full`, and its name.
pub(super) fn item_named<'c>(c: &'c Compiled, full: &str, path: &str) -> Option<(&'c Item, Span)> {
    let simple = full.rsplit('.').next().unwrap_or(full);
    c.own_items().iter().find_map(|i| {
        let name = named(i)?;
        let here = name.text(&c.src) == simple && same_file(&file_of(c, name.start), path);
        here.then_some((i, name))
    })
}

pub(super) fn file_of(c: &Compiled, at: u32) -> String {
    place(c, Span::new(at as usize, at as usize)).0
}

/// Where the item at `span` ends, without the space after it.
pub(super) fn trimmed_end(c: &Compiled, span: Span) -> usize {
    let text = &c.src[span.start as usize..span.end as usize];
    span.start as usize + text.trim_end().len()
}

pub(super) fn word_at(src: &str, at: usize) -> &str {
    let rest = &src[at..];
    let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
    &rest[..end.unwrap_or(rest.len())]
}

/// Past the `.` that comes next after `at`.
pub(super) fn after_dot(src: &str, at: usize) -> usize {
    let rest = &src[at..];
    let dot = rest.len() - rest.trim_start().len() + 1;
    let next = &rest[dot.min(rest.len())..];
    at + dot + next.len() - next.trim_start().len()
}

/// Where the code of the item at `at` starts, after its doc comment.
pub(super) fn after_docs(src: &str, mut at: usize) -> usize {
    while src[at..].starts_with("///") {
        let rest = &src[at..];
        let next = rest.find('\n').map_or(rest.len(), |i| i + 1);
        at += next + rest[next..].len() - rest[next..].trim_start().len();
    }
    at
}

pub(super) fn has_word(text: &str, word: &str) -> bool {
    let lexed = kavach_lexer::lex(text);
    let is = |t: &kavach_lexer::Token| t.kind == TokenKind::Ident && t.span.text(text) == word;
    lexed.tokens.iter().any(is)
}

/// The module name written before the name at `at`, and where: `orders` of
/// `orders.total`.
pub(super) fn qualifier(
    c: &Compiled,
    file: std::ops::Range<usize>,
    at: u32,
) -> Option<(u32, String)> {
    let before = c.src[file.start..at as usize].trim_end();
    let before = before.strip_suffix('.')?.trim_end();
    let start = before.rfind(|c: char| !c.is_alphanumeric() && c != '_');
    let start = start.map_or(0, |i| {
        i + before[i..].chars().next().map_or(1, char::len_utf8)
    });
    let from = (file.start + start) as u32;
    let def = c.resolution.uses.get(&from)?;
    let is_module = c.resolution.defs[*def].kind == DefKind::Module
        || c.resolution.module_defs.contains_key(def);
    is_module.then(|| (from, before[start..].to_string()))
}

/// Where a `use` goes in `text`: after its last one, or before its first
/// declaration, which then wants a blank line after it.
pub(super) fn place_for_use(text: &str) -> (usize, bool) {
    let items = kavach_parser::parse(text).file.items;
    let mut uses = items.iter().filter(|i| matches!(i.kind, ItemKind::Use(_)));
    match (uses.next_back(), items.first()) {
        (Some(last), _) => {
            let end = last.span.end as usize;
            let line = text[end..].find('\n').map_or(text.len(), |i| end + i + 1);
            (line, false)
        }
        (None, Some(first)) => (first.span.start as usize, true),
        _ => (0, true),
    }
}
