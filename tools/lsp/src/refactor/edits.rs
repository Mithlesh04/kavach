// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach rename` and `kavach edit` write, and where (spec 13.5).

use super::Edit;
use super::declared::Declared;
use kavach_ast::{Item, ItemKind, Span, TypeBody};
use kavach_driver::Compiled;

/// Where the declaration named `old` at `at` is written, in the combined
/// source: how many bytes go, and what comes there. In `{ amount }`, where
/// the name is also the variable's, `total: ` comes before it.
pub(crate) fn renames(c: &Compiled, at: u32, old: &str, new: &str) -> Vec<(u32, usize, String)> {
    let also = super::related::related(c, at, old);
    let name = Span::new(at as usize, at as usize + old.len());
    let wanted: Vec<(Span, String)> = (std::iter::once(name).chain(also.declared))
        .map(|span| (span, new.to_string()))
        .collect();
    let mut out = Vec::new();
    let mut plain = also.places;
    for g in crate::names::places(c, &wanted) {
        plain.extend(g.at.iter().map(|at| *at as u32));
        let both = g.both.iter().map(|at| (*at as u32, 0, format!("{new}: ")));
        out.extend(both);
    }
    let written = |at: usize| c.src.get(at..at + old.len()) == Some(old);
    let plain = plain.into_iter().filter(|at| written(*at as usize));
    out.extend(plain.map(|at| (at, old.len(), new.to_string())));
    out.sort();
    out.dedup_by_key(|(at, ..)| *at);
    out
}

/// The field written at byte `at`, declared there or used: where its name
/// is declared, and where the one at `at` starts.
pub(crate) fn field_at(c: &Compiled, at: u32) -> Option<(Span, u32)> {
    let wanted: Vec<(Span, String)> = (super::declared::all(c).into_iter())
        .filter(|d| d.is_field)
        .map(|d| (d.name, String::new()))
        .collect();
    let places = crate::names::places(c, &wanted);
    (places.iter().zip(&wanted)).find_map(|(g, (declared, _))| {
        let mut all = g.at.iter().chain(&g.both).map(|a| *a as u32);
        let start = all.find(|a| *a <= at && at < *a + g.old.len() as u32)?;
        Some((*declared, start))
    })
}

/// `code` in place of the whole declaration `d`, as far in as it is. Its
/// doc comment stays, unless `code` has one of its own.
pub(super) fn replacement(c: &Compiled, d: &Declared, code: &str) -> Result<Edit, String> {
    let name = d.simple();
    let Some(item) = d.item else {
        return Err(format!(
            "`{}` is a part of a declaration: `kavach edit replace` takes a function, a method, a type or another whole declaration",
            d.full
        ));
    };
    if code.trim().is_empty() {
        return Err("no code to put there: give the new declaration on standard input".into());
    }
    let mut from = item.start as usize;
    let line = c.src[..from].rfind('\n').map_or(0, |i| i + 1);
    let indent = c.src[line..from].to_string();
    // A declaration's text starts at its doc comment, if it has one.
    if !code.trim_start().starts_with("///") {
        while c.src[from..item.end as usize].starts_with("///") {
            let rest = &c.src[from..];
            let next = rest.find('\n').map_or(rest.len(), |i| i + 1);
            from += next + rest[next..].len() - rest[next..].trim_start().len();
        }
    }
    let text = indented(code, &indent);
    if !declares(&text, name) {
        return Err(format!(
            "the new code doesn't declare `{name}`: to give it another name, use `kavach rename`"
        ));
    }
    Ok(Edit {
        from,
        to: item.end as usize,
        text,
    })
}

/// `code` with its own indent taken away and `indent` put before every
/// line but the first. Lines inside a `"""` text move with the others, as
/// its indent is counted from its end (spec 1.7).
fn indented(code: &str, indent: &str) -> String {
    let lines: Vec<&str> = code.trim_end().lines().collect();
    let lines: Vec<&str> = (lines.into_iter())
        .skip_while(|l| l.trim().is_empty())
        .collect();
    let depth = |l: &str| l.len() - l.trim_start().len();
    let own = (lines.iter().filter(|l| !l.trim().is_empty()))
        .map(|l| depth(l))
        .min()
        .unwrap_or(0);
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let l = l.get(own..).unwrap_or("");
        if i > 0 && !l.is_empty() {
            out.push_str(indent);
        }
        out.push_str(l);
    }
    out
}

/// Whether `code` declares `name`: alone, or as a method.
fn declares(code: &str, name: &str) -> bool {
    let in_type = format!("type Holder {{\n{code}\n}}\n");
    let named = |item: &Item| match &item.kind {
        ItemKind::Fn(f) => f.name.name == name,
        ItemKind::Type(t) => t.name.name == name,
        ItemKind::Interface(i) => i.name.name == name,
        ItemKind::Capability(k) => k.name.name == name,
        ItemKind::Agent(a) => a.name.name == name,
        ItemKind::Literal(l) => l.name.name == name,
        ItemKind::Stmt(s) => kavach_resolver::module_const(s).is_some_and(|n| n.name == name),
        _ => false,
    };
    let alone = kavach_parser::parse(code).file;
    let method = kavach_parser::parse(&in_type).file;
    alone.items.iter().any(named)
        || method.items.first().is_some_and(|i| match &i.kind {
            ItemKind::Type(t) => match &t.body {
                TypeBody::Record(r) => r.methods.iter().any(named),
                _ => false,
            },
            _ => false,
        })
}

/// `field` after the last field of the type `d`, before its invariants and
/// methods.
pub(super) fn new_field(c: &Compiled, d: &Declared, field: &str) -> Result<Edit, String> {
    let field = field.trim();
    let whole = d.item.and_then(|span| {
        let mut items = c.own_items().iter();
        items.find(|i| i.span == span && matches!(i.kind, ItemKind::Type(_)))
    });
    let record = whole.and_then(|i| match &i.kind {
        ItemKind::Type(t) => match &t.body {
            TypeBody::Record(r) if !r.distinct => Some((i.span, t, r)),
            _ => None,
        },
        _ => None,
    });
    let Some((span, decl, record)) = record else {
        return Err(format!("`{}` is not a type with fields", d.full));
    };
    let fits = kavach_parser::parse(&format!("type Holder {{\n    {field}\n}}\n"));
    let one = fits.file.items.first().and_then(|i| match &i.kind {
        ItemKind::Type(t) => match &t.body {
            TypeBody::Record(r) => Some(r.fields.len()),
            _ => None,
        },
        _ => None,
    });
    if one != Some(1) || !fits.errors.is_empty() {
        return Err(format!(
            "`{field}` is not a field: write its name, its type and a default, as `discount: Decimal = 0` (spec 2.4)"
        ));
    }
    let text = &c.src[span.start as usize..span.end as usize];
    let after = record.fields.last().map_or(decl.name.span.start, field_end);
    let from = after as usize - span.start as usize;
    // The end of the line the last field, or the `{`, is on.
    if let Some(line) = text[from..].lines().next()
        && from + line.len() < text.len()
    {
        let at = after as usize + line.len();
        return Ok(Edit {
            from: at,
            to: at,
            text: format!("\n    {field}"),
        });
    }
    // All on one line: `type Receipt { amount: Decimal }`.
    let close = span.end as usize - 1;
    let open = decl.name.span.start as usize
        + c.src[decl.name.span.start as usize..close]
            .find('{')
            .ok_or("the type has no `{`")?
        + 1;
    let inside = c.src[open..close].trim();
    let before = match inside.is_empty() {
        true => String::new(),
        false => format!("\n    {inside}"),
    };
    Ok(Edit {
        from: open,
        to: close,
        text: format!("{before}\n    {field}\n"),
    })
}

/// Where a field ends: after its default, its names in JSON or its type.
pub(super) fn field_end(f: &kavach_ast::Field) -> u32 {
    let json = f.json.last().map_or(0, |n| n.span.end);
    let default = f.default.as_ref().map_or(0, |e| e.span.end);
    f.ty.span.end.max(json).max(default)
}
