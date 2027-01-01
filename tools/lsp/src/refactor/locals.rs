// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Variables by name (spec 13.5): `total.sum` is the variable `sum` of the
//! function `total`, `total.sum:12` the one declared on line 12, and
//! `total.sum:12:20` the one at its column 20.

use super::declared::{self, Declared};
use super::{Refused, is_called, place};
use kavach_driver::Compiled;
use kavach_resolver::DefKind;

/// `name` without a line and a column after it, and those.
pub(super) fn with_line(name: &str) -> (&str, Option<usize>, Option<usize>) {
    let cut = |name| {
        let (before, number) = str::rsplit_once(name, ':')?;
        Some((before, number.parse::<usize>().ok()?))
    };
    let Some((first, last)) = cut(name) else {
        return (name, None, None);
    };
    match cut(first) {
        Some((name, line)) => (name, Some(line), Some(last)),
        None => (first, Some(last), None),
    }
}

/// The variable `name` names among those of the program's own functions;
/// `None` for none, and refused for several.
pub(super) fn find(c: &Compiled, name: &str) -> Result<Option<Declared>, Refused> {
    let (name, line, column) = with_line(name);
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
        let start = text[..at].rfind('\n').map_or(0, |i| i + 1);
        let col = text[start..at].chars().count() + 1;
        let there = line.is_none_or(|l| l == on) && column.is_none_or(|c| c == col);
        if there && is_called(c, &one, name) {
            found.push((one, on, col));
        }
    }
    match found.len() {
        0 | 1 => Ok(found.pop().map(|(d, ..)| d)),
        _ => {
            let each: Vec<String> = (found.iter())
                .map(|(d, on, col)| {
                    let same = found.iter().filter(|f| f.1 == *on).count();
                    let column = if same > 1 {
                        format!(":{col}")
                    } else {
                        String::new()
                    };
                    format!("`{}:{on}{column}`", d.full)
                })
                .collect();
            Err(Refused::Asked(format!(
                "`{name}` is several variables: write {}",
                each.join(" or ")
            )))
        }
    }
}
