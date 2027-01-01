// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a fix must keep (spec 12.7): it changes what its message names
//! and nothing else. Its text is checked for comments it would lose, and
//! the code after it is compiled to see that every number it doesn't
//! touch is still the type it was: in `(match k { _ => 5, 2 => price }) /
//! 2`, taking out the dead arm with the `Decimal` would make the 5 an
//! `Int`, and 2.5 a 2.

use crate::fixes::Edit;
use crate::navigate::same_file;
use kavach_checker::{Prim, Ty};
use kavach_driver::Compiled;
use kavach_resolver::DefKind;
use std::collections::HashMap;

/// Whether every comment in the text `e` replaces is in its new text too.
pub(crate) fn comments(text: &str, e: &Edit) -> bool {
    let old = &text[e.from..e.to];
    let mut at = 0;
    let tokens = kavach_lexer::lex(old).tokens;
    (tokens
        .iter()
        .map(|t| (t.span.start as usize, t.span.end as usize)))
    .chain([(old.len(), old.len())])
    .all(|(start, end)| {
        let between = old.get(at..start).unwrap_or("").trim();
        at = end.max(at);
        // The end of a line is a token of its own.
        between.is_empty() || e.text.contains(between)
    })
}

/// The file at `path` with `e` made in its text `text`, compiled.
pub(crate) fn after(path: &str, text: &str, e: &Edit) -> Compiled {
    let mut fixed = text.to_string();
    fixed.replace_range(e.from..e.to, &e.text);
    let open = |p: &str| same_file(p, path).then(|| fixed.clone());
    crate::diagnostics::check(path, &fixed, open, None).0
}

/// Where byte `at` of the source is once `e` is made in the file that
/// starts at `base`; `None` for a byte `e` replaces.
pub(crate) fn moved(base: usize, e: &Edit, at: u32) -> Option<u32> {
    let place = at as usize;
    if place < base + e.from {
        return Some(at);
    }
    (place >= base + e.to).then(|| (place + e.text.len() - (e.to - e.from)) as u32)
}

/// Whether each written number `e` doesn't touch, in the file that starts
/// at `base`, has in `after` the type it has in `c`.
pub(crate) fn numbers(c: &Compiled, base: usize, e: &Edit, after: &Compiled) -> bool {
    c.literal_types.iter().all(|(at, was)| {
        let now = moved(base, e, *at).and_then(|at| after.literal_types.get(&at));
        now.is_none_or(|now| now == was)
    })
}

/// Whether every name of the file at `path` still means in `after`, where
/// `edits` are made, what it means in `c`. A new name may be one that an
/// inner lambda or block already has, which would take its uses with no
/// error.
pub(crate) fn same_names(
    c: &Compiled,
    path: &str,
    edits: Vec<(usize, String, String)>,
    after: &Compiled,
) -> bool {
    let Some(i) = c.files.iter().position(|f| same_file(&f.path, path)) else {
        return true;
    };
    let base = c.files[i].start as usize;
    let end = c.files.get(i + 1).map_or(c.src.len(), |f| f.start as usize);
    let mut edits: Vec<_> = (edits.into_iter())
        .filter(|(at, old, _)| c.src.get(base + at..base + at + old.len()) == Some(old))
        .map(|(at, old, new)| (base + at, old.len(), new.len()))
        .collect();
    edits.sort_unstable();
    edits.dedup();
    same_between(c, base..end, &edits, after)
}

/// As `same_names`, in every file: `edits` are places in the combined
/// source, in order, with the length of the old text and of the new.
pub(crate) fn same_everywhere(
    c: &Compiled,
    edits: &[(usize, usize, usize)],
    after: &Compiled,
) -> bool {
    same_between(c, 0..c.src.len(), edits, after)
}

fn same_between(
    c: &Compiled,
    range: std::ops::Range<usize>,
    edits: &[(usize, usize, usize)],
    after: &Compiled,
) -> bool {
    // Each file by itself: other words in a program may bring other standard
    // modules in, before or after it.
    let starts: HashMap<&str, u32> = (after.files.iter())
        .filter(|f| !f.only_counted)
        .map(|f| (f.path.as_str(), f.start))
        .collect();
    let files: Vec<_> = c.files.iter().filter(|f| !f.only_counted).collect();
    let moved = |at: u32| -> Option<u32> {
        let file = files[files.partition_point(|f| f.start <= at).checked_sub(1)?];
        // Text put in before a name moves it; its own new text doesn't.
        let before = (edits.iter())
            .filter(|(e, ..)| *e >= file.start as usize)
            .take_while(|(e, old, _)| *e < at as usize || (*e == at as usize && *old == 0));
        let inside = before.fold((at - file.start) as usize, |at, (_, old, new)| {
            at + new - old
        });
        Some(starts.get(file.path.as_str())? + inside as u32)
    };
    (c.resolution.uses.iter())
        .filter(|(at, _)| range.contains(&(**at as usize)) && c.is_own(**at))
        .all(|(at, &d)| {
            let was = &c.resolution.defs[d];
            let Some(now) = moved(*at).and_then(|at| after.resolution.uses.get(&at)) else {
                return false;
            };
            let now = &after.resolution.defs[*now];
            match (was.span, now.span) {
                (Some(was), Some(now)) => moved(was.start) == Some(now.start),
                // A field in its type's `invariant`, and a parameter in an
                // agent's rule, have no place of their own.
                (None, None) => {
                    let part = matches!(was.kind, DefKind::Field | DefKind::Param);
                    was.name == now.name || (part && was.kind == now.kind)
                }
                _ => false,
            }
        })
}

/// The number types in `t`, in order: what tells a list of `Decimal`s
/// from one of `Int`s.
pub(crate) fn number_types(t: &Ty) -> Vec<Prim> {
    let all = |ts: &[Ty]| ts.iter().flat_map(number_types).collect();
    match t {
        Ty::Prim(p) if p.is_numeric() => vec![*p],
        Ty::List(t) | Ty::Set(t) | Ty::Optional(t) | Ty::Range(t) => number_types(t),
        Ty::Map(k, v) | Ty::Result(k, v) => all(&[(**k).clone(), (**v).clone()]),
        Ty::Tuple(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => all(ts),
        Ty::Sized(t, ..) | Ty::Frozen(t, ..) => number_types(t),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::comments;
    use crate::fixes::Edit;

    #[test]
    fn a_comment_the_new_text_leaves_out_is_seen() {
        let cases = [
            ("half(10)", "10 / 2", true),
            ("half(\n    10,\n)", "10 / 2", true),
            ("half(\"a // b\")", "0", true),
            ("half(\n    10, // ten\n)", "10 / 2", false),
            ("half(10 /* ten */)", "10 / 2", false),
            (
                "mean([1, // one\n 2])",
                "[1, // one\n 2].mean(x => x)",
                true,
            ),
        ];
        for (old, new, want) in cases {
            let text = format!("print({old}) // after");
            let e = Edit {
                title: String::new(),
                from: 6,
                to: 6 + old.len(),
                text: new.to_string(),
                safe: true,
            };
            assert_eq!(comments(&text, &e), want, "{old}");
        }
    }
}
