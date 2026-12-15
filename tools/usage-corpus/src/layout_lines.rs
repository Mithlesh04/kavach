// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The layout variants that break brackets over lines. A bracket is
//! broken when it opens and closes on one line and holds something: a
//! call's or a definition's `(…)` (after a name that isn't a keyword),
//! a list literal's `[…]` (not an index: no name or `)` before it) and a
//! dict or set literal's `{…}` (after `=`, `(`, `,`, `[` or `:`, holding
//! a `,` or `:`). Brackets that hold only type names are types and stay.
//!
//! - `lines`: each item on its own line, with a trailing comma.
//! - `lines-bare`: the same with no trailing comma.
//! - `open-close`: the items on one line of their own between the
//!   brackets, the closing one on its own line.
//! - `params`: definitions only, each parameter (with its default) on its
//!   own line; the return type stays after the `)`.
//! - `nested`: `lines`, and again inside each item.

use super::layout::{Kind, Tok};

/// Words before a `(` or `[` that make it not a call or an index.
pub(super) const KEYWORDS: [&str; 33] = [
    "fn",
    "let",
    "const",
    "var",
    "if",
    "else",
    "for",
    "in",
    "while",
    "match",
    "return",
    "and",
    "or",
    "not",
    "is",
    "as",
    "use",
    "pub",
    "type",
    "spawn",
    "catch",
    "try",
    "fail",
    "assert",
    "with",
    "where",
    "test",
    "example",
    "require",
    "ensure",
    "invariant",
    "uses",
    "on",
];

/// The variant `name` of the tokens, or none for a name it doesn't know.
pub(super) fn lines(toks: &[Tok], name: &str) -> Option<Vec<Tok>> {
    if !["lines", "lines-bare", "open-close", "params", "nested"].contains(&name) {
        return None;
    }
    let mut out = Vec::new();
    walk(toks, name, None, &mut out);
    Some(out)
}

/// The tokens, each bracket that may break broken. `ind` is the
/// indentation of the line the tokens are on, when it isn't their own.
fn walk(toks: &[Tok], name: &str, ind: Option<&str>, out: &mut Vec<Tok>) {
    let mut i = 0;
    while i < toks.len() {
        if let Some(close) = breakable(toks, i, name) {
            let own = ind.map_or_else(|| indentation(toks, i), str::to_string);
            let items = items(&toks[i + 1..close]);
            let inner = format!("{own}    ");
            let nl = || Tok::new(Kind::Newline, "\n");
            out.push(toks[i].clone());
            if name == "open-close" {
                out.push(nl());
                out.push(Tok::new(Kind::Space, &inner));
                out.extend(trim(&toks[i + 1..close]).iter().cloned());
            } else {
                for (n, item) in items.iter().enumerate() {
                    out.push(nl());
                    out.push(Tok::new(Kind::Space, &inner));
                    if name == "nested" {
                        walk(item, name, Some(&inner), out);
                    } else {
                        out.extend(item.iter().cloned());
                    }
                    if n + 1 < items.len() || name != "lines-bare" {
                        out.push(Tok::new(Kind::Punct, ","));
                    }
                }
            }
            out.push(nl());
            if !own.is_empty() {
                out.push(Tok::new(Kind::Space, &own));
            }
            out.push(toks[close].clone());
            i = close + 1;
            continue;
        }
        out.push(toks[i].clone());
        i += 1;
    }
}

/// The indentation of the line token `i` is on.
fn indentation(toks: &[Tok], i: usize) -> String {
    let start = toks[..i]
        .iter()
        .rposition(|t| t.kind == Kind::Newline)
        .map_or(0, |n| n + 1);
    match toks.get(start) {
        Some(t) if t.kind == Kind::Space => t.text.clone(),
        _ => String::new(),
    }
}

/// The last token before `i` that isn't a space.
fn before(toks: &[Tok], i: usize) -> Option<&Tok> {
    toks[..i].iter().rev().find(|t| t.kind != Kind::Space)
}

/// Where the bracket opening at `i` closes, when the variant breaks it.
fn breakable(toks: &[Tok], i: usize, name: &str) -> Option<usize> {
    let open = &toks[i];
    let shut = match open.text.as_str() {
        "(" => ")",
        "[" => "]",
        "{" => "}",
        _ => return None,
    };
    if open.kind != Kind::Punct {
        return None;
    }
    let close = closing(toks, i)?;
    let inside = &toks[i + 1..close];
    debug_assert!(toks[close].is(shut));
    if inside
        .iter()
        .any(|t| matches!(t.kind, Kind::Newline | Kind::Comment))
        || trim(inside).is_empty()
    {
        return None;
    }
    let prev = before(toks, i);
    let name_before =
        prev.is_some_and(|p| p.kind == Kind::Word && !KEYWORDS.contains(&p.text.as_str()));
    let definition = name_before && {
        let at = toks[..i]
            .iter()
            .rposition(|t| t.kind != Kind::Space)
            .unwrap_or(0);
        before(toks, at).is_some_and(|t| t.kind == Kind::Word && t.text == "fn")
    };
    let fits = match open.text.as_str() {
        "(" => name_before,
        "[" => !prev.is_some_and(|p| {
            (p.kind == Kind::Word && !KEYWORDS.contains(&p.text.as_str())) || p.is(")") || p.is("]")
        }),
        _ => {
            prev.is_some_and(|p| ["=", "(", ",", "[", ":"].iter().any(|x| p.is(x)))
                && items(inside).len() + usize::from(inside.iter().any(|t| t.is(":"))) > 1
        }
    };
    // A type: only type names outside its `<…>` parameters.
    let mut angle = 0;
    let only_types = inside.iter().all(|t| {
        match t.text.as_str() {
            "<" if t.kind == Kind::Punct => angle += 1,
            ">" if t.kind == Kind::Punct => angle -= 1,
            _ => {}
        }
        match t.kind {
            _ if angle > 0 => true,
            Kind::Word => t.text.starts_with(char::is_uppercase),
            Kind::Str => false,
            _ => true,
        }
    });
    (fits && !only_types && (name != "params" || definition)).then_some(close)
}

/// The bracket that closes the one opening at `i`, on any line.
fn closing(toks: &[Tok], i: usize) -> Option<usize> {
    let mut depth = 0;
    for (j, t) in toks.iter().enumerate().skip(i) {
        if t.kind != Kind::Punct {
            continue;
        }
        match t.text.as_str() {
            "(" | "[" | "{" => depth += 1,
            ")" | "]" | "}" => {
                depth -= 1;
                if depth == 0 {
                    return Some(j);
                }
            }
            _ => {}
        }
    }
    None
}

/// The items between a bracket's commas, each without spaces at its
/// ends; a trailing comma gives no empty item.
fn items(inside: &[Tok]) -> Vec<Vec<Tok>> {
    let mut found = vec![Vec::new()];
    let mut depth = 0;
    for t in inside {
        if t.kind == Kind::Punct {
            match t.text.as_str() {
                "(" | "[" | "{" => depth += 1,
                ")" | "]" | "}" => depth -= 1,
                "," if depth == 0 => {
                    found.push(Vec::new());
                    continue;
                }
                _ => {}
            }
        }
        if let Some(last) = found.last_mut() {
            last.push(t.clone());
        }
    }
    let found: Vec<Vec<Tok>> = found.iter().map(|item| trim(item).to_vec()).collect();
    found.into_iter().filter(|item| !item.is_empty()).collect()
}

fn trim(toks: &[Tok]) -> &[Tok] {
    let start = toks
        .iter()
        .position(|t| t.kind != Kind::Space)
        .unwrap_or(toks.len());
    let end = toks
        .iter()
        .rposition(|t| t.kind != Kind::Space)
        .map_or(start, |e| e + 1);
    &toks[start..end]
}

#[cfg(test)]
mod tests {
    use super::super::layout::variant;

    const PROGRAM: &str = "fn add(a: Int, b: Int = 2) -> Int {\n    a + b\n}\n\nfn main() {\n    const m: [[Int<bits: 12>]] = []\n    const xs: [Int] = [1, add(2, 3)]\n    print(xs[0], add(a: 1))\n    const d = {\"a\": 1, \"b\": 2}\n    print(d)\n}\n";

    #[test]
    fn each_variant_breaks_what_it_names() {
        let lines = variant(PROGRAM, "lines").unwrap();
        assert!(
            lines.contains("fn add(\n    a: Int,\n    b: Int = 2,\n) -> Int {"),
            "{lines}"
        );
        assert!(
            lines.contains("const xs: [Int] = [\n        1,\n        add(2, 3),\n    ]"),
            "{lines}"
        );
        assert!(
            lines.contains("print(\n        xs[0],\n        add(a: 1),\n    )"),
            "{lines}"
        );
        assert!(
            lines.contains("const d = {\n        \"a\": 1,\n        \"b\": 2,\n    }"),
            "{lines}"
        );
        let bare = variant(PROGRAM, "lines-bare").unwrap();
        assert!(
            bare.contains("    a: Int,\n    b: Int = 2\n) -> Int {"),
            "{bare}"
        );
        let open_close = variant(PROGRAM, "open-close").unwrap();
        assert!(
            open_close.contains("print(\n        xs[0], add(a: 1)\n    )"),
            "{open_close}"
        );
        let params = variant(PROGRAM, "params").unwrap();
        assert!(
            params.contains("fn add(\n    a: Int,\n    b: Int = 2,\n) -> Int {"),
            "{params}"
        );
        assert!(params.contains("    print(xs[0], add(a: 1))\n"), "{params}");
        let nested = variant(PROGRAM, "nested").unwrap();
        assert!(
            nested.contains(
                "[\n        1,\n        add(\n            2,\n            3,\n        ),\n    ]"
            ),
            "{nested}"
        );
        assert!(lines.contains("const m: [[Int<bits: 12>]] = []"), "{lines}");
        assert!(variant("fn main() {\n    print()\n}\n", "lines").is_none());
        // A `(` after a keyword groups a value: it is no call.
        let grouped = "test \"t\" {\n    assert (try job.wait()).unwrap() == 90\n}\n";
        assert!(variant(grouped, "lines").is_none());
    }
}
