// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Naming styles (spec 1.5): `snake_case` for values, `PascalCase` for
//! types, and a warning for names that mix look-alike scripts. Also the
//! names fields have in JSON (spec 2.12), which must differ, and the near
//! name offered for a wrong one.

use kavach_ast::{Code, Field, Ident};

/// The `snake_case` spelling of `name`, if it isn't already snake_case.
pub fn snake_case_fix(name: &str) -> Option<String> {
    if !name.chars().any(char::is_uppercase) {
        return None;
    }
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !out.ends_with('_') {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    Some(out)
}

/// The `PascalCase` spelling of `name`, if it isn't already PascalCase.
/// Scripts without capital letters (such as Devanagari) are accepted.
pub fn pascal_case_fix(name: &str) -> Option<String> {
    let starts_lower = name.chars().next().is_some_and(char::is_lowercase);
    if !starts_lower && !name.contains('_') {
        return None;
    }
    let fixed: String = name
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            let first: String = chars
                .next()
                .map(|c| c.to_uppercase().collect())
                .unwrap_or_default();
            first + chars.as_str()
        })
        .collect();
    Some(fixed)
}

/// The one of `names` that is `name` but for capitals and `_`, however
/// long: `onClick` gives `on_click` (spec 1.5).
pub fn same_but_case<'n>(name: &str, names: impl IntoIterator<Item = &'n str>) -> Option<String> {
    let key = |s: &str| -> String {
        (s.chars().filter(|c| *c != '_'))
            .flat_map(char::to_lowercase)
            .collect()
    };
    let want = key(name);
    names
        .into_iter()
        .find(|n| *n != name && key(n) == want)
        .map(str::to_string)
}

/// The scripts of the letters in `name`, if it mixes more than one.
pub(crate) fn mixed_scripts(name: &str) -> Option<(&'static str, &'static str)> {
    let mut first: Option<&'static str> = None;
    for script in name.chars().filter_map(script) {
        match first {
            None => first = Some(script),
            Some(f) if f != script => return Some((f, script)),
            Some(_) => {}
        }
    }
    None
}

fn script(c: char) -> Option<&'static str> {
    if !c.is_alphabetic() {
        return None;
    }
    Some(match c as u32 {
        0x0000..=0x024F | 0x1E00..=0x1EFF => "Latin",
        0x0370..=0x03FF | 0x1F00..=0x1FFF => "Greek",
        0x0400..=0x052F => "Cyrillic",
        0x0530..=0x058F => "Armenian",
        0x0590..=0x05FF => "Hebrew",
        0x0600..=0x06FF => "Arabic",
        0x0900..=0x097F => "Devanagari",
        0x0980..=0x0DFF => "Indic",
        0x0E00..=0x0E7F => "Thai",
        // Japanese mixes kana and kanji in one word, so they count as one.
        0x3040..=0x30FF | 0x4E00..=0x9FFF => "CJK",
        0xAC00..=0xD7AF => "Hangul",
        _ => "other",
    })
}

impl crate::resolver::Resolver {
    /// `what` is the plural shown in the message: "variables", "functions"…
    pub(crate) fn check_snake(&mut self, ident: &Ident, what: &str) {
        // A lifecycle event, `agent.restarted`, is the checker's (8.11).
        if what == "handlers" && ident.name.starts_with("agent.") {
            return;
        }
        if let Some(fixed) = snake_case_fix(&ident.name) {
            let json = match what {
                "fields" => format!(
                    "; for JSON that has `{0}`, write `{fixed}: … as \"{0}\"` (spec 2.12)",
                    ident.name
                ),
                _ => String::new(),
            };
            self.error(
                ident.span,
                Code::Style,
                format!("{what} use snake_case: write `{fixed}`{json}"),
            );
            self.res.name_fixes.push((ident.span, fixed));
        }
    }

    pub(crate) fn check_pascal(&mut self, ident: &Ident, what: &str) {
        if let Some(fixed) = pascal_case_fix(&ident.name) {
            self.error(
                ident.span,
                Code::Style,
                format!("{what} use PascalCase: write `{fixed}`"),
            );
            self.res.name_fixes.push((ident.span, fixed));
        }
    }

    /// Two of `fields` that share a name in JSON are an error, and so is
    /// a name written twice for one field (spec 2.12).
    pub(crate) fn check_json_names(&mut self, fields: &[Field]) {
        for (i, f) in fields.iter().enumerate() {
            for (n, json) in f.json_names().iter().enumerate() {
                let name = &json.name;
                let has = |g: &&Field| g.json_names().iter().any(|j| j.name == *name);
                let first = fields[..i].iter().find(has);
                let message = if f.json_names()[..n].iter().any(|j| j.name == *name) {
                    format!(
                        "`{}` has the JSON name `{name}` twice: write it once (spec 2.12)",
                        f.name.name
                    )
                } else if let Some(g) = first.filter(|g| g.name.name != f.name.name) {
                    format!(
                        "`{}` and `{}` have the same JSON name, `{name}`: give one another with `as \"…\"` after its type (spec 2.12)",
                        g.name.name, f.name.name
                    )
                } else {
                    continue;
                };
                self.error(json.span, Code::Duplicate, message);
            }
        }
    }
}

/// A test's `with`, in parts (spec 11.8): `pay.Payments.refund` is the
/// module `pay`, the capability `Payments` and its method `refund`, a
/// fake of one method (decision 0317). The capability is the first part
/// that starts with a capital letter, as a module's name never does.
#[derive(Clone, Debug, PartialEq)]
pub struct WithParts {
    pub module: Vec<Ident>,
    pub capability: Ident,
    /// What comes after the capability, if anything.
    pub method: Option<Ident>,
}

pub fn with_parts(with: &Ident) -> WithParts {
    let mut parts = Vec::new();
    let mut at = with.span.start as usize;
    for name in with.name.split('.') {
        let span = kavach_ast::Span::new(at, at + name.len());
        parts.push(Ident {
            name: name.to_string(),
            span,
        });
        at += name.len() + 1;
    }
    let upper = |p: &Ident| p.name.starts_with(|c: char| c.is_ascii_uppercase());
    let cap = parts.iter().position(upper).unwrap_or(0);
    let mut rest = parts.split_off(cap);
    let capability = rest.remove(0);
    let method = rest.first().map(|first| Ident {
        name: (rest.iter().map(|r| r.name.as_str()))
            .collect::<Vec<_>>()
            .join("."),
        span: kavach_ast::Span::new(first.span.start as usize, with.span.end as usize),
    });
    WithParts {
        module: parts,
        capability,
        method,
    }
}

impl crate::resolver::Resolver {
    /// For a module that isn't there: `use models.User` where
    /// `models/user.kav` has the type, `use src.orders`, `use Orders`, or a
    /// typo.
    pub(crate) fn meant_module(&self, shown: &str) -> Option<String> {
        let shown = shown.strip_prefix("src.").unwrap_or(shown);
        let ours = || {
            (self.modules.names.iter().enumerate())
                .filter(|(i, n)| *i != self.modules.current && !n.starts_with("std."))
        };
        let (folder, name) = shown.rsplit_once('.').unwrap_or(("", shown));
        let with_item = ours().find(|(i, n)| {
            let inside = n.strip_prefix(folder);
            inside.is_some_and(|rest| folder.is_empty() || rest.starts_with('.'))
                && self.modules.own[*i].contains_key(name)
        });
        if let Some((_, module)) = with_item {
            return Some(format!(
                "`{name}` is in `{module}`, so write `use {module}.{name}` (spec 10.2)"
            ));
        }
        let small = shown.to_lowercase();
        let near = match ours().find(|(_, n)| **n == small) {
            Some((_, n)) => n.clone(),
            None => closest(&small, ours().map(|(_, n)| n))?,
        };
        Some(format!("did you mean `use {near}`? (spec 10.1)"))
    }

    /// For a name nothing in the file declares: the `use` that brings it
    /// in, when one of the program's modules is named so, or has a `pub`
    /// name like it (spec 10.2).
    pub(crate) fn missing_use(&self, name: &str) -> Option<String> {
        let here = self.modules.current;
        let of = |m: usize| self.res.modules.get(m).map(|m| m.package.as_str());
        let others = || {
            (self.modules.names.iter().enumerate()).filter(|(i, n)| {
                *i != here && !matches!(n.as_str(), "" | "main") && !n.starts_with("std.")
            })
        };
        let ours = || others().filter(|(i, _)| of(*i) == of(here));
        let at_top = "at the top of the file (spec 10.2)";
        let last = |n: &str| n.rsplit('.').next() == Some(name);
        let module = others().find(|(_, n)| *n == name);
        if let Some((_, module)) = module.or_else(|| ours().find(|(_, n)| last(n))) {
            return Some(format!("for the module, write `use {module}` {at_top}"));
        }
        let has = |i: usize| {
            let def = self.modules.own[i].get(name);
            def.is_some_and(|d| self.modules.public.contains(d))
        };
        let having: Vec<&String> = ours().filter(|(i, _)| has(*i)).map(|(_, n)| n).collect();
        let lines = |n: &[&String]| {
            let each = n.iter().map(|n| format!("`use {n}.{{{name}}}`"));
            each.collect::<Vec<_>>().join(" or ")
        };
        match having[..] {
            [] => None,
            [one] => Some(format!(
                "module `{one}` has it, so write {} {at_top}",
                lines(&having)
            )),
            _ => Some(format!(
                "more than one module has it: write {} {at_top}",
                lines(&having)
            )),
        }
    }
}

/// The one of `names` closest to `name`, if it is close enough to be a
/// typo: one edit in a name of up to 5 letters, two in a longer one, so
/// `last` isn't offered `ask`.
pub(crate) fn closest<'n>(name: &str, names: impl Iterator<Item = &'n String>) -> Option<String> {
    let most = (name.chars().count() / 3).clamp(1, 2);
    let names: Vec<&String> = names.collect();
    // `handleClickNow` is `handle_click_now`, however many edits apart.
    let same = names.iter().map(|n| n.as_str());
    let same = same.filter(|c| starts_upper(c) == starts_upper(name));
    if let Some(c) = same_but_case(name, same) {
        return Some(c);
    }
    names
        .into_iter()
        .map(|c| (edit_distance(name, c), c))
        .filter(|(d, c)| *d <= most && c.as_str() != name)
        // A value's name is never a type's (spec 1.5): `low` isn't `Pow`.
        .filter(|(_, c)| starts_upper(c) == starts_upper(name))
        .min()
        .map(|(_, c)| c.clone())
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cur = row[j + 1];
            row[j + 1] = if ca == *cb {
                prev
            } else {
                1 + prev.min(row[j]).min(cur)
            };
            prev = cur;
        }
    }
    row[b.len()]
}

/// Whether `name` starts with a capital letter, as types and variants do.
fn starts_upper(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase)
}
