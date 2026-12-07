// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Colours inside a tagged literal (spec 10.15): when the tag's
//! declaration says `language "sql"`, the literal's text is read as SQL
//! and its keywords, strings, numbers and comments are marked, whatever
//! the tag is called. The marks are semantic tokens, so every editor with
//! a language client colours them, and no tag needs a setting. A tagged
//! template's `{…}` are Kavach code and are left to the grammar.

use crate::tokens::{COMMENT, KEYWORD, NUMBER, PROPERTY, STRING};
use kavach_ast::{Expr, ExprKind, ItemKind, Path, StrPart};
use kavach_driver::Compiled;
use kavach_resolver::DefKind;
use std::collections::HashMap;

/// What the server knows of one language: enough to find its words,
/// strings, numbers and comments.
struct Language {
    name: &'static str,
    line_comments: &'static [&'static str],
    block_comment: Option<(&'static str, &'static str)>,
    quotes: &'static [u8],
    /// Its keywords, apart by spaces.
    keywords: &'static str,
    /// SQL's keywords are the same in any case.
    any_case: bool,
    /// `\` escapes the next character in a string; SQL writes a quote
    /// twice instead.
    escapes: bool,
    /// A name right before `:` is a property: a quoted one in JSON, a
    /// word in CSS (inside `{…}`, or anywhere when there is no `{`).
    keys: Keys,
    /// CSS: `-` inside words, units after numbers (`4px`, `50%`), `#fff`,
    /// `@media` and `!important`.
    css: bool,
}

#[derive(PartialEq)]
enum Keys {
    None,
    Quoted,
    Words,
}

static LANGUAGES: [Language; 3] = [
    Language {
        name: "sql",
        line_comments: &["--"],
        block_comment: Some(("/*", "*/")),
        quotes: b"'",
        keywords: SQL,
        any_case: true,
        escapes: false,
        keys: Keys::None,
        css: false,
    },
    Language {
        name: "json",
        line_comments: &[],
        block_comment: None,
        quotes: b"\"",
        keywords: "true false null",
        any_case: false,
        escapes: true,
        keys: Keys::Quoted,
        css: false,
    },
    Language {
        name: "css",
        line_comments: &[],
        block_comment: Some(("/*", "*/")),
        quotes: b"'\"",
        keywords: "",
        any_case: false,
        escapes: true,
        keys: Keys::Words,
        css: true,
    },
];

/// The words of SQL that PostgreSQL and SQLite share most, and their
/// common types.
const SQL: &str = "add all alter analyze and as asc begin between bigint blob boolean by bytea \
    cascade case check collate column commit conflict constraint create cross date \
    decimal default delete desc distinct do drop else end except exists explain \
    false fetch filter first for foreign from full group having if ilike in index \
    inner insert int integer intersect interval into is join json jsonb key last \
    lateral left like limit not nothing null nulls numeric offset on only or order \
    outer over partition pragma primary real recursive references replace \
    returning right rollback rows select serial set table text then timestamp \
    timestamptz transaction true union unique update using uuid values varchar \
    view when where window with without";

/// One mark: where it starts in the combined source, its length in
/// UTF-16 code units, and its type.
pub type Mark = (u32, u32, u32, u32);

/// The `language` of each tag the program can use, by where the tag's
/// name is declared.
pub fn languages(c: &Compiled) -> HashMap<u32, String> {
    c.file
        .items
        .iter()
        .filter_map(|item| match &item.kind {
            ItemKind::Literal(l) => Some((l.name.span.start, l.language.clone()?)),
            _ => None,
        })
        .collect()
}

/// The marks inside the tagged literal `value` (its string, quotes
/// included) whose tag is `tag`, when the tag has a language the server
/// knows.
pub fn marks(
    c: &Compiled,
    languages: &HashMap<u32, String>,
    tag: &Path,
    value: &Expr,
) -> Vec<Mark> {
    let ExprKind::Str(parts) = &value.kind else {
        return Vec::new();
    };
    let declared = tag
        .segments
        .last()
        .and_then(|last| c.resolution.uses.get(&last.span.start))
        .map(|d| &c.resolution.defs[*d])
        .filter(|d| d.kind == DefKind::Literal)
        .and_then(|d| languages.get(&d.span?.start));
    let Some(language) =
        declared.and_then(|name| LANGUAGES.iter().find(|l| l.name == name.as_str()))
    else {
        return Vec::new();
    };
    let (start, end) = (value.span.start as usize + 1, value.span.end as usize - 1);
    let Some(text) = c.src.get(start..end) else {
        return Vec::new();
    };
    // `sql"""…"""` is a compile error (spec 1.7): nothing to read.
    if c.src[value.span.start as usize..].starts_with("\"\"\"") {
        return Vec::new();
    }
    // Each `{…}` of a template, braces included, relative to `text`.
    let holes: Vec<(usize, usize)> = parts
        .iter()
        .filter_map(|p| match p {
            StrPart::Expr(e) => {
                let open = text[..(e.span.start as usize).checked_sub(start)?].rfind('{')?;
                let after = (e.span.end as usize).checked_sub(start)?;
                Some((open, after + text.get(after..)?.find('}')? + 1))
            }
            StrPart::Text(_) => None,
        })
        .collect();
    let mut masked = text.as_bytes().to_vec();
    for &(a, b) in &holes {
        masked[a..b]
            .iter_mut()
            .filter(|ch| **ch != b'\n')
            .for_each(|ch| *ch = b' ');
    }
    let mut out = Vec::new();
    for (a, b, ty) in lex(language, &masked) {
        for (a, b) in pieces(text, a, b, &holes) {
            let len = text[a..b].encode_utf16().count() as u32;
            out.push(((start + a) as u32, len, ty, 0));
        }
    }
    out
}

/// The parts of `a..b` in `text` on one line each and outside `holes`,
/// as the protocol has no mark over lines.
fn pieces(text: &str, a: usize, b: usize, holes: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    let mut from = a;
    for (i, ch) in text[a..b].char_indices() {
        if ch == '\n' {
            cuts.push((from, a + i));
            from = a + i + 1;
        }
    }
    cuts.push((from, b));
    for &(h, e) in holes {
        cuts = cuts
            .into_iter()
            .flat_map(|(x, y)| [(x, y.min(h)), (x.max(e), y)])
            .collect();
    }
    cuts.into_iter()
        .filter(|(x, y)| x < y)
        .map(|(x, y)| (x, x + text[x..y].trim_end_matches('\r').len()))
        .filter(|(x, y)| x < y)
        .collect()
}

/// The marks of `text`, read as `lang`, as byte ranges and types.
fn lex(lang: &Language, text: &[u8]) -> Vec<(usize, usize, u32)> {
    let word =
        |ch: u8| ch.is_ascii_alphanumeric() || ch == b'_' || ch >= 0x80 || (lang.css && ch == b'-');
    let blocks = text.contains(&b'{');
    let (mut out, mut i, mut depth) = (Vec::new(), 0, 0usize);
    // Whether a `:` comes next, after spaces: then what is before it is a key.
    let key_at = |j: usize| text[j..].iter().find(|ch| !ch.is_ascii_whitespace()) == Some(&b':');
    while i < text.len() {
        let rest = &text[i..];
        let ch = text[i];
        let after_word = i > 0 && word(text[i - 1]);
        if lang
            .line_comments
            .iter()
            .any(|m| rest.starts_with(m.as_bytes()))
        {
            let end = rest
                .iter()
                .position(|&c| c == b'\n')
                .map_or(text.len(), |n| i + n);
            out.push((i, end, COMMENT));
            i = end;
        } else if let Some((open, close)) = lang
            .block_comment
            .filter(|(o, _)| rest.starts_with(o.as_bytes()))
        {
            let body = &text[i + open.len()..];
            let end = find(body, close.as_bytes())
                .map_or(text.len(), |n| i + open.len() + n + close.len());
            out.push((i, end, COMMENT));
            i = end;
        } else if lang.quotes.contains(&ch) {
            let mut j = i + 1;
            while j < text.len() {
                if text[j] == b'\\' && lang.escapes {
                    j += 2;
                } else if text[j] == ch {
                    // SQL writes a quote inside a string twice: `'it''s'`.
                    if text.get(j + 1) == Some(&ch) {
                        j += 2;
                    } else {
                        j += 1;
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            let j = j.min(text.len());
            let ty = if lang.keys == Keys::Quoted && key_at(j) {
                PROPERTY
            } else {
                STRING
            };
            out.push((i, j, ty));
            i = j;
        } else if ch.is_ascii_digit() && !after_word {
            let mut j = i;
            while j < text.len()
                && (text[j].is_ascii_digit()
                    || text[j] == b'_'
                    || (text[j] == b'.' && text.get(j + 1).is_some_and(u8::is_ascii_digit)))
            {
                j += 1;
            }
            if matches!(text.get(j), Some(b'e' | b'E')) {
                let sign = usize::from(matches!(text.get(j + 1), Some(b'+' | b'-')));
                if text.get(j + 1 + sign).is_some_and(u8::is_ascii_digit) {
                    j += 1 + sign;
                    while j < text.len() && text[j].is_ascii_digit() {
                        j += 1;
                    }
                }
            }
            if lang.css {
                while j < text.len() && (text[j].is_ascii_alphabetic() || text[j] == b'%') {
                    j += 1;
                }
            }
            out.push((i, j, NUMBER));
            i = j;
        } else if lang.css
            && (ch == b'#' || ch == b'@' || ch == b'!')
            && text.get(i + 1).is_some_and(|&c| word(c))
        {
            let end = (i + 1..text.len())
                .find(|&j| !word(text[j]))
                .unwrap_or(text.len());
            let name = &text[i + 1..end];
            let colour = ch == b'#'
                && matches!(name.len(), 3 | 4 | 6 | 8)
                && name.iter().all(u8::is_ascii_hexdigit);
            match ch {
                b'#' if colour => out.push((i, end, NUMBER)),
                b'@' => out.push((i, end, KEYWORD)),
                b'!' if name.eq_ignore_ascii_case(b"important") => out.push((i, end, KEYWORD)),
                _ => {}
            }
            i = end;
        } else if word(ch) && !after_word {
            let end = (i..text.len())
                .find(|&j| !word(text[j]))
                .unwrap_or(text.len());
            let name = &text[i..end];
            let keyword = lang.keywords.split_whitespace().any(|k| {
                if lang.any_case {
                    k.as_bytes().eq_ignore_ascii_case(name)
                } else {
                    k.as_bytes() == name
                }
            });
            if lang.keys == Keys::Words && (depth > 0 || !blocks) && key_at(end) {
                out.push((i, end, PROPERTY));
            } else if keyword {
                out.push((i, end, KEYWORD));
            }
            i = end;
        } else {
            match ch {
                b'{' => depth += 1,
                b'}' => depth = depth.saturating_sub(1),
                _ => {}
            }
            i += 1;
        }
    }
    out
}

/// Where `needle` first starts in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}
