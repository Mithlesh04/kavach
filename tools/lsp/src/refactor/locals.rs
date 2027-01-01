// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Variables by name (spec 13.5): `total.sum` is the variable `sum` of the
//! function `total`, and `total.sum:12` the one declared on line 12.

use super::declared::{self, Declared};
use super::{Refused, place};
use kavach_driver::Compiled;
use kavach_resolver::DefKind;

/// `name` without a line after it, and the line.
pub(super) fn with_line(name: &str) -> (&str, Option<usize>) {
    match name.rsplit_once(':').map(|(n, line)| (n, line.parse())) {
        Some((n, Ok(line))) => (n, Some(line)),
        _ => (name, None),
    }
}

/// The variable `name` names among those of the program's own functions;
/// `None` for none, and refused for several.
pub(super) fn find(c: &Compiled, name: &str) -> Result<Option<Declared>, Refused> {
    let (name, line) = with_line(name);
    let all = declared::all(c);
    let simple = name.rsplit('.').next().unwrap_or(name);
    let mut found = Vec::new();
    for (id, d) in c.resolution.defs.iter().enumerate() {
        let local = matches!(d.kind, DefKind::Local { .. } | DefKind::Param);
        let Some(span) = d.span.filter(|_| local && d.name == simple) else {
            continue;
        };
        if c.resolution.module_consts.contains(&id)
            || !c.is_own(span.start)
            || span.text(&c.src) != simple
            || all.iter().any(|d| d.name == span)
        {
            continue;
        }
        let inside = |d: &&Declared| {
            d.item
                .is_some_and(|i| i.start <= span.start && span.end <= i.end)
        };
        // The innermost: a method, not its type.
        let owner = all
            .iter()
            .filter(inside)
            .max_by_key(|d| d.item.map(|i| i.start));
        let owner = match owner {
            Some(d) => &d.full,
            None => &c.resolution.modules[c.resolution.module_at(span.start)].name,
        };
        let one = Declared::variable(format!("{owner}.{simple}"), span);
        let (_, at) = place(c, span);
        let text = crate::navigate::file_text(c, span.start).0;
        let on = text[..at].matches('\n').count() + 1;
        if one.is_named(name) && line.is_none_or(|l| l == on) {
            found.push((one, on));
        }
    }
    match found.len() {
        0 | 1 => Ok(found.pop().map(|(d, _)| d)),
        _ => {
            let each: Vec<String> = (found.iter())
                .map(|(d, on)| format!("`{}:{on}`", d.full))
                .collect();
            Err(Refused::Asked(format!(
                "`{name}` is several variables: write {}",
                each.join(" or ")
            )))
        }
    }
}
