// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach outline` (spec 13.3): every declaration as written, with
//! function bodies replaced by `{ … }`. Doc comments, signatures,
//! contracts and examples stay: they are what callers need.

use crate::files::SourceFile;
use crate::places::{What, places};
use crate::read::BROKEN;
use kavach_ast::{AgentMember, Item, ItemKind, Span, TypeBody};

/// `kavach outline <place>…` (spec 13.3): files, folders and declarations,
/// from their syntax alone; several each under a line with its name. A
/// folder's files are `short`, as it may have many.
pub fn outline(files: &[SourceFile], asked: &[&str], short: bool) -> Result<String, String> {
    let mut found = Vec::new();
    for a in asked {
        let short = short || std::path::Path::new(a).is_dir();
        // A name that is a module's means the module here.
        let mut modules = files.iter().filter(|f| f.module == *a);
        let a = match (modules.next(), modules.next()) {
            (Some(one), None) => one.path.as_str(),
            _ => a,
        };
        found.extend(places(files, a)?.into_iter().map(|p| (p, short)));
    }
    let several = found.len() > 1;
    let mut out = String::new();
    let mut broken = false;
    for (place, short) in found {
        if crate::sections::has(&place.path) {
            if several {
                out += &format!("# {}\n", place.file);
            }
            out += &crate::sections::listed(&place.path, &place.text);
            continue;
        }
        let parsed = kavach_parser::parse(&place.text);
        broken |= !parsed.errors.is_empty();
        let items = &parsed.file.items;
        if several {
            out += &format!("# {}\n", place.file);
        }
        out += &match (&place.what, short) {
            (What::File, true) => crate::short::short(&place.text, items),
            (What::File, false) => whole(&place.text, items),
            _ => format!(
                "{}\n",
                without_bodies(&place.text, items, (place.from, place.to))
            ),
        };
    }
    if broken {
        out += BROKEN;
    }
    Ok(out)
}

/// A file's outline. Top-level statements are summarized.
fn whole(src: &str, items: &[Item]) -> String {
    let mut parts = Vec::new();
    let mut statements = 0;
    for item in items {
        match &item.kind {
            ItemKind::Stmt(s) if kavach_resolver::module_const(s).is_none() => statements += 1,
            _ => parts.push(outline_item(src, item)),
        }
    }
    if statements > 0 {
        parts.push(format!(
            "// {statements} top-level statement(s) run as `main`"
        ));
    }
    let mut out = parts.join("\n\n");
    out.push('\n');
    out
}

/// One declaration, with every function body inside it elided.
pub(crate) fn outline_item(src: &str, item: &Item) -> String {
    let range = (item.span.start as usize, item.span.end as usize);
    without_bodies(src, std::slice::from_ref(item), range)
}

/// The bytes `start..end` of `src`, without the function bodies of `items`
/// that are in them.
fn without_bodies(src: &str, items: &[Item], (start, end): (usize, usize)) -> String {
    let mut bodies = Vec::new();
    items.iter().for_each(|i| collect_bodies(i, &mut bodies));
    bodies.sort_by_key(|s| s.start);
    let mut out = String::new();
    let mut at = start;
    for body in bodies {
        let (b0, b1) = (body.start as usize, body.end as usize);
        if b0 < at || b1 > end {
            continue;
        }
        out.push_str(&src[at..b0]);
        out.push_str("{ … }");
        at = b1;
    }
    out.push_str(&src[at..end]);
    out.trim_end().to_string()
}

fn collect_bodies(item: &Item, out: &mut Vec<Span>) {
    let fn_body =
        |f: &kavach_ast::FnDecl, out: &mut Vec<Span>| out.extend(f.body.as_ref().map(|b| b.span));
    let methods = |items: &[Item], out: &mut Vec<Span>| {
        for m in items {
            collect_bodies(m, out);
        }
    };
    match &item.kind {
        ItemKind::Fn(f) => fn_body(f, out),
        ItemKind::Type(t) => {
            if let TypeBody::Record(r) = &t.body {
                methods(&r.methods, out);
            }
        }
        ItemKind::Extend(e) => methods(&e.methods, out),
        ItemKind::Interface(i) => methods(&i.methods, out),
        ItemKind::Capability(cap) => methods(&cap.methods, out),
        ItemKind::Agent(a) => {
            for m in &a.members {
                if let AgentMember::On(f) = m {
                    fn_body(f, out);
                }
            }
        }
        ItemKind::Test(t) => out.push(t.body.span),
        ItemKind::Use(_) | ItemKind::Stmt(_) | ItemKind::Literal(_) => {}
    }
}
