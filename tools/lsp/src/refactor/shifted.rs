// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Edits of files that may get another path, and the check that every name
//! still means what it did (spec 13.13).

use crate::navigate::same_file;
use kavach_ast::{ItemKind, Span};
use kavach_driver::{Compiled, Source};
use kavach_resolver::DefKind;
use std::collections::{BTreeMap, HashMap};
use std::ops::Range;

/// New text for bytes of a file.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Edit {
    pub from: usize,
    pub to: usize,
    pub text: String,
    /// A name in the old text, by its byte in the file, and where the same
    /// one is in the new text.
    pub name: Option<(usize, usize)>,
}

/// A declaration that goes from the bytes `at` of the file `from` into the
/// file `to`.
pub(super) struct Relocated {
    pub from: String,
    pub at: (usize, usize),
    pub to: String,
    /// Its new text, with the line ends of `from`, and the edits that made
    /// it.
    pub code: String,
    pub inner: Vec<Edit>,
    /// The edit of `to` that has it: where that starts, and where it is in
    /// that edit's text.
    pub edit: (usize, usize),
    /// Whether `to` has the line ends of Windows.
    pub windows: bool,
}

impl Relocated {
    /// Where byte `at` of its old text is in the file `to`, whose edits
    /// are `list`.
    fn moved(&self, list: &[Edit], at: usize) -> Option<usize> {
        let inside = Edit::moved(&self.inner, at)?;
        let before = with_ends(&self.code[..inside], self.windows).len();
        let (from, offset) = self.edit;
        let others = list.iter().filter(|e| e.from < from);
        let came: usize = others.clone().map(|e| e.text.len()).sum();
        let went: usize = others.map(|e| e.to - e.from).sum();
        Some(from + came - went + offset + before)
    }
}

/// `text` with the line ends of Windows, or without them.
pub(super) fn with_ends(text: &str, windows: bool) -> String {
    let text = text.replace("\r\n", "\n");
    match windows {
        true => text.replace('\n', "\r\n"),
        false => text,
    }
}

/// The edits of each file, by its path as the messages name it.
pub(super) type Edits = BTreeMap<String, Vec<Edit>>;

impl Edit {
    /// Adds the edit of the bytes `at` of `c`'s combined source; `name` is
    /// a byte there, and one of `text`.
    pub fn add(
        edits: &mut Edits,
        c: &Compiled,
        at: Range<usize>,
        text: String,
        name: Option<(usize, usize)>,
    ) {
        let (path, from) = super::place(c, Span::new(at.start, at.start));
        let base = at.start - from;
        // Two programs may have the file, each by a path of its own.
        let known = match edits.contains_key(&path) {
            true => None,
            false => edits.keys().find(|known| same_file(known, &path)).cloned(),
        };
        edits.entry(known.unwrap_or(path)).or_default().push(Edit {
            from,
            to: at.end - base,
            text,
            name: name.map(|(old, new)| (old - base, new)),
        });
    }

    /// Puts `list` in order, each once; where two take bytes away, they may
    /// share some, and become one. Of lines taken away around a place where
    /// text comes in, only those before it go.
    pub fn in_order(list: &mut Vec<Edit>) {
        list.sort();
        list.dedup();
        for i in 1..list.len() {
            let comes_in = list[i].from == list[i].to;
            let (e, at) = (&list[i - 1], list[i].from);
            if comes_in && e.text.is_empty() && e.from < at && at < e.to {
                list[i - 1].to = at;
            }
        }
        list.dedup_by(|next, e| {
            let both = next.from < e.to && next.text.is_empty() && e.text.is_empty();
            if both {
                e.to = e.to.max(next.to);
                e.name = Some((usize::MAX, 0));
            }
            both
        });
    }

    pub fn apply(text: &str, list: &[Edit]) -> String {
        let mut out = text.to_string();
        for e in list.iter().rev() {
            out.replace_range(e.from..e.to, &e.text);
        }
        out
    }

    /// Where byte `at` of the file is once `list`, in order, is made;
    /// `None` for one that is gone.
    fn moved(list: &[Edit], at: usize) -> Option<usize> {
        // All that came and went before `at`.
        let (mut came, mut went) = (0, 0);
        for e in list.iter().take_while(|e| e.from <= at) {
            if let Some((_, new)) = e.name.filter(|(old, _)| *old == at) {
                return Some(e.from + came - went + new);
            }
            if at >= e.to {
                came += e.text.len();
                went += e.to - e.from;
            } else if e.name.is_some() || e.from < at {
                return None;
            }
        }
        Some(at + came - went)
    }
}

/// `s` with its edits made.
pub(super) fn edited(s: &Source, edits: &Edits) -> Source {
    let mut out = s.clone();
    if let Some((_, list)) = edits.iter().find(|(path, _)| same_file(path, &s.path)) {
        let mut list = list.clone();
        Edit::in_order(&mut list);
        out.text = Edit::apply(&s.text, &list);
    }
    out
}

/// The first name of `before` that means something else in `after`, where
/// `edits` are made and each file has the path `to` gives it.
pub(super) fn same_meaning(
    before: &Compiled,
    after: &Compiled,
    edits: &Edits,
    to: impl Fn(&str) -> String,
    relocated: Option<&Relocated>,
) -> Option<String> {
    let starts: HashMap<&str, u32> = (after.files.iter())
        .filter(|f| !f.only_counted)
        .map(|f| (f.path.as_str(), f.start))
        .collect();
    // Each file of `before`: where it starts, its edits, and its new start.
    let list_of = |path: &str| {
        let found = (edits.get(path))
            .or_else(|| Some(edits.iter().find(|(known, _)| same_file(known, path))?.1));
        let mut list = found.cloned().unwrap_or_default();
        Edit::in_order(&mut list);
        list
    };
    let arrives = relocated.map(|r| list_of(&r.to)).unwrap_or_default();
    let files: Vec<(u32, Vec<Edit>, Option<u32>)> = (before.files.iter())
        .map(|f| {
            let list = list_of(&f.path);
            (f.start, list, starts.get(to(&f.path).as_str()).copied())
        })
        .collect();
    let leaves = relocated.and_then(|r| {
        let mut files = before.files.iter();
        files.position(|f| !f.only_counted && same_file(&f.path, &r.from))
    });
    let moved = |at: u32| -> Option<u32> {
        let i = files
            .partition_point(|(start, ..)| *start <= at)
            .checked_sub(1)?;
        let (start, list, new) = &files[i];
        if let Some(r) = relocated
            && Some(i) == leaves
            && (r.at.0..r.at.1).contains(&((at - start) as usize))
        {
            let inside = r.moved(&arrives, (at - start) as usize - r.at.0)?;
            return Some(starts.get(r.to.as_str())? + inside as u32);
        }
        Some((*new)? + Edit::moved(list, (at - start) as usize)? as u32)
    };
    let word = |at: u32| {
        let rest = before.src.get(at as usize..).unwrap_or("");
        let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
        rest[..end.unwrap_or(rest.len())].to_string()
    };
    let (was, now) = (&before.resolution, &after.resolution);
    // The file of the module a name brings in, or nothing for the standard
    // library's.
    let module = |c: &Compiled, def: usize| {
        let of = &c.resolution.modules[*c.resolution.module_defs.get(&def)?];
        let file = c
            .files
            .iter()
            .find(|f| f.start == of.start && !f.only_counted);
        file.map(|f| f.path.clone())
    };
    let same = |a: usize, b: Option<&usize>| {
        let Some(&b) = b else { return false };
        if was.defs[a].kind == DefKind::Module && now.defs[b].kind == DefKind::Module {
            // Each file's `use` declares it anew.
            return module(before, a).map(|p| to(&p)) == module(after, b);
        }
        if was.defs[a].kind == DefKind::Import && now.defs[b].kind == DefKind::Import {
            return imported(before, a) == imported(after, b);
        }
        let (a, b) = (&was.defs[a], &now.defs[b]);
        match (a.span, b.span) {
            (Some(x), Some(y)) => moved(x.start).is_none_or(|x| x == y.start),
            (None, None) => a.name == b.name,
            _ => false,
        }
    };
    let tables = [
        (&was.uses, &now.uses),
        (&was.variant_uses, &now.variant_uses),
        (&before.method_calls, &after.method_calls),
    ];
    for (was, now) in tables {
        let mut wrong: Vec<u32> = (was.iter())
            .filter(|(at, def)| moved(**at).is_some_and(|at| !same(**def, now.get(&at))))
            .map(|(at, _)| *at)
            .collect();
        wrong.sort_unstable();
        if let Some(at) = wrong.first() {
            return Some(word(*at));
        }
    }
    None
}

/// What the `use` that declares `def` names: `std.json`, `std.math.sqrt`.
fn imported(c: &Compiled, def: usize) -> Option<String> {
    let at = c.resolution.defs[def].span?.start;
    c.file.items.iter().find_map(|item| match &item.kind {
        ItemKind::Use(u) if (item.span.start..item.span.end).contains(&at) => {
            let listed = u.names.iter().find(|n| n.span.start == at);
            let names = u.path.segments.iter().chain(listed);
            Some(names.map(|n| n.name.as_str()).collect::<Vec<_>>().join("."))
        }
        _ => None,
    })
}
