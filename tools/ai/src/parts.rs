// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where a declaration's doc comment, signature and body are in its file
//! (spec 13.13).

use crate::places::{Part, Place, What};
use kavach_lsp::Declared;
use std::sync::Arc;

/// `place`, its file, cut to `part` of the declaration `d` in it.
pub(crate) fn part_of(d: &Declared, mut place: Place, part: Part) -> Place {
    let text = Arc::clone(&place.text);
    let (from, to) = match d.item {
        // A handler starts at its `on`.
        Some(item) if d.kind == "on" => {
            let before = text[..item.start as usize].trim_end();
            let on = before.len() - "on".len();
            (docs_above(&text, on), item.end as usize)
        }
        Some(item) => (item.start as usize, item.end as usize),
        None => part_lines(&text, d),
    };
    let code = after_docs(&text, from, to);
    let body = match d.in_braces {
        true => opening(&text, d.name.end as usize, to).map(|at| (at, to)),
        false => d.body.map(|b| (b.start as usize, b.end as usize)),
    };
    (place.from, place.to) = match part {
        Part::Whole => (from, to),
        Part::Doc => (from, code),
        Part::Signature => (code, body.map_or(to, |b| b.0)),
        Part::Body => body.unwrap_or((to, to)),
    };
    place.what = What::Named {
        full: d.full.clone(),
        part,
        inner: d.item.is_none(),
        shares: shares(&text, d),
    };
    let kept = text[place.from..place.to].trim_end().len();
    place.to = place.from + kept;
    // Whole lines keep the indent of the first.
    let line = text[..place.from].rfind('\n').map_or(0, |i| i + 1);
    if text[line..place.from].trim().is_empty() && place.from < place.to {
        place.from = line;
    }
    place
}

/// Where the first `{` between `from` and `to` is.
fn opening(text: &str, from: usize, to: usize) -> Option<usize> {
    let tokens = kavach_lexer::lex(text).tokens;
    let open = tokens.iter().find(|t| {
        t.kind == kavach_lexer::TokenKind::LBrace && (from..to).contains(&(t.span.start as usize))
    })?;
    Some(open.span.start as usize)
}

/// The lines of a field, a variant or a parameter, its docs before it.
fn part_lines(text: &str, d: &Declared) -> (usize, usize) {
    let line = text[..d.name.start as usize]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let from = line + (text[line..].len() - text[line..].trim_start().len());
    let end = d.end as usize;
    let to = text[end..].find('\n').map_or(text.len(), |i| end + i);
    match starts_line(text, d) {
        true => (docs_above(text, from), to),
        // The docs above are those of what is before it on its line.
        false => (from, to),
    }
}

/// Where the doc comment right above the code at `from` starts, or `from`.
fn docs_above(text: &str, from: usize) -> usize {
    let mut from = from;
    loop {
        let line = text[..from].rfind('\n').map_or(0, |i| i + 1);
        let above = &text[..line.saturating_sub(1)];
        let start = above.rfind('\n').map_or(0, |i| i + 1);
        let doc = &text[start..line];
        if !doc.trim_start().starts_with("///") {
            return from;
        }
        from = start + (doc.len() - doc.trim_start().len());
    }
}

/// Whether the field, variant or parameter `d` is the first on its line.
fn starts_line(text: &str, d: &Declared) -> bool {
    let at = d.name.start as usize;
    let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let mut before = text[from..at].split_whitespace();
    before.all(|w| w == "|" || w == "secret" || w.starts_with("pub"))
}

/// Whether other code is on the lines of `d`.
fn shares(text: &str, d: &Declared) -> bool {
    let (start, end) = match d.item {
        Some(item) => (item.start as usize, item.end as usize),
        None => (d.name.start as usize, d.end as usize),
    };
    let from = text[..start].rfind('\n').map_or(0, |i| i + 1);
    let to = text[end..].find('\n').map_or(text.len(), |i| end + i);
    let after = text[end..to].trim_start();
    let after = after.strip_prefix(',').unwrap_or(after).trim_start();
    let alone = match d.item {
        Some(_) => matches!((text[from..start].trim(), d.kind), ("", _) | ("on", "on")),
        None => starts_line(text, d),
    };
    !alone || !(after.is_empty() || after.starts_with("//"))
}

/// Where the code of a declaration starts, after its doc comment.
pub(crate) fn after_docs(text: &str, mut from: usize, to: usize) -> usize {
    while text[from..to].starts_with("///") {
        let rest = &text[from..to];
        let next = rest.find('\n').map_or(rest.len(), |i| i + 1);
        from += next + rest[next..].len() - rest[next..].trim_start().len();
    }
    from
}
