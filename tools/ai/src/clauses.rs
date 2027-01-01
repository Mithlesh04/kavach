// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One kind of clause as a place (spec 13.13): `total/require`,
//! `Order/invariant`, `Seller/can`, `orders/use`. One that isn't there is
//! an empty place where its first would go.

use crate::edit::{Edit, Op, put};
use crate::parts::part_of;
use crate::places::{Part, Place, What};
use kavach_lexer::{Keyword, Token, TokenKind, lex};
use kavach_lsp::{Declared, indented};

/// A function's, in the order they are written.
const OF_FN: [&str; 4] = ["uses", "require", "ensure", "example"];
/// An agent's, but for its handlers, which have names.
const OF_AGENT: [&str; 5] = ["can", "model", "settings", "limit", "approve"];

/// `require` and 2 for `require2`, the second; `None` for no clause.
pub(crate) fn asked(part: &str) -> Option<(&str, Option<usize>)> {
    let word = part.trim_end_matches(|c: char| c.is_ascii_digit());
    let known = OF_FN.contains(&word) || OF_AGENT.contains(&word);
    let number = &part[word.len()..];
    if !known && !matches!(word, "invariant" | "use") {
        return None;
    }
    match number {
        "" => Some((word, None)),
        _ => Some((word, Some(number.parse().ok()?))),
    }
}

/// A clause found: its bytes.
struct Found<'a> {
    word: &'a str,
    from: usize,
    to: usize,
}

/// The clauses `word` of `d`, all of them or the one numbered, in its file
/// `place`.
pub(crate) fn of_declared(
    d: &Declared,
    place: Place,
    word: &str,
    number: Option<usize>,
) -> Result<Place, String> {
    let of = match d.kind {
        "fn" | "method" | "on" => OF_FN.contains(&word),
        "agent" => OF_AGENT.contains(&word),
        "type" => word == "invariant",
        _ => false,
    };
    if !of {
        return Err(format!("`{}` is no place for `{word}`", d.full));
    }
    let text = place.text.to_string();
    let whole = part_of(d, place.clone(), Part::Whole);
    let line = line_start(&text, whole.from);
    let before = &text[line..whole.from + (whole.code().len() - whole.code().trim_start().len())];
    if !before.trim().is_empty() {
        return Err(format!(
            "`{}` has other code on its line: change what holds it, or the line itself",
            d.full
        ));
    }
    let outer = before.to_string();
    let (all, empty) = match OF_FN.contains(&word) {
        true => {
            let signature = part_of(d, place.clone(), Part::Signature);
            in_signature(&text, d.name.end as usize, signature.to, word)
        }
        false => {
            let body = part_of(d, place.clone(), Part::Body);
            let open = body.from + (body.code().len() - body.code().trim_start().len());
            if !text[open..].starts_with('{') || !text[open..body.to].contains('\n') {
                return Err(format!("`{}` has no body of several lines", d.full));
            }
            in_body(&text, open, body.to, word)
        }
    };
    one(place, &d.full, word, number, &all, empty, outer)
}

/// The `use` lines of the file `place`.
pub(crate) fn of_file(place: Place, number: Option<usize>) -> Result<Place, String> {
    let text = place.text.to_string();
    let mut all = Vec::new();
    let mut depth = 0;
    let tokens = lex(&text).tokens;
    for (i, t) in tokens.iter().enumerate() {
        depth += step(&t.kind);
        let starts = i == 0 || tokens[i - 1].kind == TokenKind::Newline;
        if depth != 0 || !starts || t.kind == TokenKind::Newline {
            continue;
        }
        let line = until(&tokens[i..], |t, d| d == 0 && t.kind == TokenKind::Newline);
        let word = (line.iter())
            .find(|t| matches!(t.kind, TokenKind::Keyword(k) if k != Keyword::Pub))
            .filter(|t| t.kind == TokenKind::Keyword(Keyword::Use));
        // `pub use` and `pub(out) use`; nothing else has a `use` so early.
        let early = word.is_some_and(|w| w.span.start - t.span.start < 12);
        all.push(Found {
            word: if early { "use" } else { "" },
            from: t.span.start as usize,
            to: line.last().map_or(t.span.end, |l| l.span.end) as usize,
        });
    }
    // Below the comment that the file starts with.
    let header = |l: &&str| l.starts_with("//") && !l.starts_with("///");
    let top: usize = (text.split_inclusive('\n').take_while(header))
        .map(str::len)
        .sum();
    let name = place.file.clone();
    one(place, &name, "use", number, &all, top, String::new())
}

/// The place of the clauses `word` among `all`; `empty` is where the first
/// would go.
fn one(
    mut place: Place,
    full: &str,
    word: &str,
    number: Option<usize>,
    all: &[Found],
    empty: usize,
    outer: String,
) -> Result<Place, String> {
    let at: Vec<usize> = (0..all.len()).filter(|i| all[*i].word == word).collect();
    let line = |i: usize| place.text[..all[i].from].matches('\n').count() + 1;
    let range = match (number, &at[..]) {
        (Some(n), _) => match n.checked_sub(1).and_then(|n| at.get(n)) {
            Some(i) => Some((*i, *i)),
            None => return Err(format!("`{full}` has {} `{word}`", at.len())),
        },
        (None, [first, .., last]) if last - first >= at.len() => {
            let each = at.iter().enumerate();
            let each = each.map(|(n, i)| format!("`{word}{}` (line {})", n + 1, line(*i)));
            return Err(format!(
                "`{full}` has `{word}` in several places: {}",
                each.collect::<Vec<_>>().join(", ")
            ));
        }
        (None, [first, .., last]) => Some((*first, *last)),
        (None, [one]) => Some((*one, *one)),
        (None, []) => None,
    };
    (place.from, place.to) = range.map_or((empty, empty), |(a, b)| (all[a].from, all[b].to));
    place.what = What::Clause {
        full: full.to_string(),
        word: word.to_string(),
        outer,
    };
    let start = line_start(&place.text, place.from);
    if range.is_some() && place.text[start..place.from].trim().is_empty() {
        place.from = start;
    }
    Ok(place)
}

/// The clauses of the signature in `from..to`, and where the first `word`
/// would go: they have an order.
fn in_signature<'a>(text: &str, from: usize, to: usize, word: &str) -> (Vec<Found<'a>>, usize) {
    let tokens = lex(text).tokens;
    let inside = |t: &&Token| (from..to).contains(&(t.span.start as usize));
    let tokens: Vec<&Token> = tokens
        .iter()
        .filter(inside)
        .filter(|t| t.kind != TokenKind::Newline)
        .collect();
    let mut all: Vec<Found> = Vec::new();
    let (mut depth, mut end) = (0, from);
    // `-> fn() uses Net`: the first `uses` is the type's.
    let result = tokens.iter().scan(0, |d, t| {
        *d += step(&t.kind);
        Some((*d, &t.kind))
    });
    let arrow = result.collect::<Vec<_>>();
    let arrow = arrow
        .iter()
        .position(|(d, k)| *d == 0 && **k == TokenKind::Arrow);
    let mut of_type = arrow.is_some_and(|i| {
        tokens
            .get(i + 1)
            .is_some_and(|t| t.kind == TokenKind::Keyword(Keyword::Fn))
    });
    let rank = |w: &str| OF_FN.iter().position(|o| *o == w);
    let mut slot = None;
    for t in tokens {
        let clause = match t.kind {
            TokenKind::Keyword(Keyword::Uses) => Some("uses"),
            TokenKind::Keyword(Keyword::Require) => Some("require"),
            TokenKind::Keyword(Keyword::Ensure) => Some("ensure"),
            TokenKind::Keyword(Keyword::Example) => Some("example"),
            _ => None,
        };
        if let Some(found) = clause.filter(|_| depth == 0) {
            if found == "uses" && of_type {
                of_type = false;
            } else {
                if rank(found) > rank(word) {
                    slot = slot.or(Some(end));
                }
                all.push(Found {
                    word: found,
                    from: t.span.start as usize,
                    to: 0,
                });
            }
        }
        depth += step(&t.kind);
        end = t.span.end as usize;
        if let Some(last) = all.last_mut() {
            last.to = end;
        }
    }
    (all, slot.unwrap_or(end))
}

/// The members of the body in `open..to`, by the word each starts with,
/// and where the first `word` would go.
fn in_body<'a>(text: &str, open: usize, to: usize, word: &str) -> (Vec<Found<'a>>, usize) {
    let tokens = lex(text).tokens;
    let inside = |t: &&Token| (open + 1..to - 1).contains(&(t.span.start as usize));
    let tokens: Vec<Token> = tokens.iter().filter(inside).cloned().collect();
    let mut all: Vec<Found> = Vec::new();
    let mut slot = open + 1;
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].kind == TokenKind::Newline {
            i += 1;
            continue;
        }
        let member = until(&tokens[i..], |t, d| {
            d == 0 && t.kind == TokenKind::Newline && !goes_on(text, &tokens, t)
        });
        let (from, end) = (member[0].span.start, member[member.len() - 1].span.end);
        let first = member[0].span.text(text);
        let known = OF_AGENT.iter().chain(&["invariant"]).find(|w| **w == first);
        // A method is the first of what comes after the fields.
        let head = (member.iter()).take_while(|t| {
            !matches!(
                t.kind,
                TokenKind::Colon | TokenKind::LParen | TokenKind::LBrace
            )
        });
        let method = (head.clone()).any(|t| t.kind == TokenKind::Keyword(Keyword::Fn));
        let doc = matches!(member[0].kind, TokenKind::DocComment(_));
        let before = match word {
            "invariant" => !method && !doc,
            _ => {
                let rank = |w: &str| OF_AGENT.iter().position(|o| *o == w);
                known.is_some_and(|k| rank(k) <= rank(word))
            }
        };
        if before {
            slot = end as usize;
        }
        all.push(Found {
            word: known.copied().unwrap_or(""),
            from: from as usize,
            to: end as usize,
        });
        i += member.len();
    }
    (all, slot)
}

/// Whether the code goes on after the line end `newline`: the next line
/// starts with an operator, or a word that no member starts with.
fn goes_on(text: &str, tokens: &[Token], newline: &Token) -> bool {
    let next =
        (tokens.iter()).find(|t| t.span.start >= newline.span.end && t.kind != TokenKind::Newline);
    next.is_some_and(|t| {
        let word = t.span.text(text);
        word.starts_with([
            '.', '?', '+', '-', '*', '/', '%', '<', '>', '=', '!', '&', '|',
        ]) && !word.starts_with("///")
            || ["and", "or", "is", "in", "by", "when", "within", "per"].contains(&word)
    })
}

/// The first of `tokens` up to the one that `ends`, given how deep in
/// brackets it is.
fn until(tokens: &[Token], ends: impl Fn(&Token, i32) -> bool) -> &[Token] {
    let mut depth = 0;
    let end = tokens.iter().position(|t| {
        let over = ends(t, depth);
        depth += step(&t.kind);
        over
    });
    &tokens[..end.unwrap_or(tokens.len())]
}

/// How much deeper in brackets the code is after this token.
fn step(kind: &TokenKind) -> i32 {
    match kind {
        TokenKind::LParen
        | TokenKind::LBracket
        | TokenKind::LBrace
        | TokenKind::InterpStart
        | TokenKind::StrStart => 1,
        TokenKind::RParen
        | TokenKind::RBracket
        | TokenKind::RBrace
        | TokenKind::InterpEnd
        | TokenKind::StrEnd => -1,
        _ => 0,
    }
}

fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |i| i + 1)
}

/// The change `op` of the clauses at `place`, each on lines of its own.
pub(crate) fn change(op: Op, place: &Place, code: &str) -> Result<Edit, String> {
    let What::Clause { full, word, outer } = &place.what else {
        unreachable!("only clauses are changed here")
    };
    let text = &place.text;
    let absent = place.from == place.to;
    let old = place.code();
    let from = place.from + (old.len() - old.trim_start().len());
    let to = place.to;
    let of_file = word == "use";
    let indent = match of_file {
        true => String::new(),
        false => format!("{outer}    "),
    };
    let new = indented(code.trim_end(), &indent);
    let starts = |w: &str| new.lines().any(|l| l.trim_start().starts_with(w));
    if op == Op::Replace && !starts(word) && !(of_file && starts("pub")) {
        return Err(format!("the new code has no `{word}`"));
    }
    if absent && of_file && op != Op::Delete {
        let blank = text[to..].starts_with('\n') || to == text.len();
        let after = if blank { "\n" } else { "\n\n" };
        return Ok(put(to, to, "", &new, after));
    }
    let start = line_start(text, from);
    let own_line = text[start..from].trim().is_empty();
    let line_end = text[to..].find('\n').map_or(text.len(), |i| to + i);
    let rest = text[to..line_end].trim();
    let last = rest.is_empty() || rest.starts_with("//");
    // The code after it on its line: the `{` of the body.
    let shared = line_end - text[to..line_end].trim_start().len();
    Ok(match op {
        Op::Delete if absent => return Err(format!("`{full}` has no `{word}`")),
        Op::Replace if !absent => put(from, to, "", &new, ""),
        Op::Before if !absent && own_line => put(from, from, "", &new, &format!("\n{indent}")),
        Op::Before if !absent => {
            let before = text[..from].trim_end().len();
            let (a, b) = (format!("\n{indent}"), format!("\n{indent}"));
            put(before, from, &a, &new, &b)
        }
        Op::Delete => match (own_line, last) {
            (true, true) => put(start, (line_end + 1).min(text.len()), "", "", ""),
            (true, false) => put(start, shared, outer, "", ""),
            (false, _) => put(text[..from].trim_end().len(), to, "", "", ""),
        },
        // After it, or where the first goes.
        _ if last => put(line_end, line_end, &format!("\n{indent}"), &new, ""),
        _ => {
            let (a, b) = (format!("\n{indent}"), format!("\n{outer}"));
            put(to, shared, &a, &new, &b)
        }
    })
}

/// `code` as the first or the last in the body at `place`.
pub(crate) fn in_braces(op: Op, place: &Place, code: &str) -> Result<Edit, String> {
    let text = &place.text;
    let old = place.code();
    let from = place.from + (old.len() - old.trim_start().len());
    let close = place.to - 1;
    if !text[from..place.to].starts_with('{') || close == from {
        return Err("it has no body in braces".into());
    }
    let line = &text[line_start(text, from)..];
    let outer = &line[..line.len() - line.trim_start().len()];
    let indent = format!("{outer}    ");
    let new = indented(code.trim_end(), &indent);
    let inner = text[from + 1..close].trim();
    let head = text[from + 1..close].find('\n');
    let Some(head) = head.map(|i| from + 1 + i) else {
        // `{ 1 }`
        let old = match inner {
            "" => String::new(),
            _ => format!("\n{indent}{inner}"),
        };
        let (before, after) = match op {
            Op::Before => (format!("\n{indent}"), format!("{old}\n{outer}")),
            _ => (format!("{old}\n{indent}"), format!("\n{outer}")),
        };
        return Ok(put(from + 1, close, &before, &new, &after));
    };
    let first = text[from + 1..head].trim();
    Ok(match op {
        // `{ x =>` or other code after the brace stays first.
        Op::Before if first.is_empty() || first.starts_with("//") => {
            put(head, head, &format!("\n{indent}"), &new, "")
        }
        Op::Before => return Err("its body has code after the `{`: change its lines".into()),
        _ => {
            let end = text[..close].trim_end().len();
            // A method or a handler stands apart.
            let apart = new.contains('\n') && !inner.is_empty() && declares(&new);
            let gap = if apart { "\n" } else { "" };
            put(
                end,
                close,
                &format!("\n{gap}{indent}"),
                &new,
                &format!("\n{outer}"),
            )
        }
    })
}

/// Whether `code` is a declaration, as a type's or an agent's parts are.
fn declares(code: &str) -> bool {
    let code = code.trim_start();
    ["fn ", "pub ", "pub(", "on ", "///"]
        .iter()
        .any(|w| code.starts_with(w))
}
