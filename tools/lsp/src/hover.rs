// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hover. A declared name shows its declaration as written, its `///`
//! docs, one line of facts (its module, how many places use it, a link to
//! where it is declared), then its contracts and examples. A variable
//! shows `name: type`, its uses, where its value is freed and whether it
//! is frozen. Anything else shows the type of the smallest expression
//! under the cursor. A built-in method or standard library function shows
//! its signature from the built-in catalog (decision 0168).

use crate::decl::{self, Index};
use crate::navigate::{def_at, file_text, global, local, uses_of};
use crate::position::position;
use kavach_checker::{Prim, Ty};
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind};
use serde_json::{Value, json};

/// `textDocument/hover` at `at` in `text`, the file at `path`, or `null`.
pub fn hover(c: &Compiled, path: &str, text: &str, at: &Value) -> Value {
    let Some(at) = global(c, path, text, at) else {
        return Value::Null;
    };
    if let Some((def, start)) = def_at(c, at) {
        let end = start + c.resolution.defs[def].name.len() as u32;
        if let Some(parts) = declared(c, def).or_else(|| variable(c, def, start)) {
            return answer(c, parts, start, end);
        }
    }
    if let Some((b, start, end)) = crate::builtins::at(c, at) {
        let link = match b.recv.starts_with(char::is_lowercase) {
            true => format!("[std.{}]({})", b.recv, decl::std_page(b.recv)),
            false => "[built in](https://kavachlang.com/docs/std/all-modules/)".to_string(),
        };
        let code = fenced(&crate::builtins::signature(b));
        return answer(c, vec![code, link], start, end);
    }
    let found = c
        .expr_types
        .iter()
        .filter(|((start, end), _)| *start <= at && at < *end)
        .min_by_key(|((start, end), _)| end - start);
    let Some(((start, end), ty)) = found else {
        return Value::Null;
    };
    let code = &c.src[*start as usize..*end as usize];
    let shown = show(c, ty);
    let is_name = !code.is_empty() && code.chars().all(|ch| ch.is_alphanumeric() || ch == '_');
    let value = if is_name {
        format!("{code}: {shown}")
    } else {
        shown
    };
    answer(c, vec![fenced(&value)], *start, *end)
}

fn answer(c: &Compiled, parts: Vec<String>, start: u32, end: u32) -> Value {
    let (text, from) = file_text(c, start);
    let parts: Vec<String> = parts.into_iter().filter(|p| !p.is_empty()).collect();
    json!({
        "contents": {"kind": "markdown", "value": parts.join("\n\n")},
        "range": {
            "start": position(text, (start - from) as usize),
            "end": position(text, (end - from) as usize),
        },
    })
}

fn fenced(code: &str) -> String {
    format!("```kavach\n{code}\n```")
}

fn uses(c: &Compiled, def: DefId) -> String {
    match uses_of(c, def).len() {
        1 => "1 use".to_string(),
        n => format!("{n} uses"),
    }
}

/// A declared name: a function, a type, a variant, an interface, a
/// capability, an agent, a literal tag, a module constant or a module.
fn declared(c: &Compiled, def: DefId) -> Option<Vec<String>> {
    let res = &c.resolution;
    let d = &res.defs[def];
    if d.kind == DefKind::Module {
        let module = module_name(c, def)?;
        let link = match res.module_defs.get(&def).map(|&m| &res.modules[m]) {
            _ if module.starts_with("std.") => format!("[docs]({})", decl::std_page(&module)),
            Some(m) => {
                let (file, _) = local(c, m.start)?;
                let name = std::path::Path::new(file).file_name()?.to_string_lossy();
                format!("[{name}]({})", crate::uri::from_path(file))
            }
            None => String::new(),
        };
        let facts = [uses(c, def), link].into_iter().filter(|f| !f.is_empty());
        let facts: Vec<String> = facts.collect();
        return Some(vec![fenced(&format!("module {module}")), facts.join(" · ")]);
    }
    let shown = decl::shown(c, &Index::new(c), def)?;
    let mut facts = vec![format!("module `{}`", decl::module_of(c, d.span?.start))];
    facts.push(uses(c, def));
    facts.extend(decl::link(c, def));
    let contracts = match shown.contracts.is_empty() {
        true => String::new(),
        false => fenced(&shown.contracts.join("\n")),
    };
    Some(vec![
        fenced(&shown.code),
        shown.docs,
        facts.join(" · "),
        contracts,
    ])
}

/// The module a module definition names: `billing.invoice`, or
/// `std.fs` from its `use` line.
pub(crate) fn module_name(c: &Compiled, def: DefId) -> Option<String> {
    let res = &c.resolution;
    if let Some(&m) = res.module_defs.get(&def) {
        return Some(res.modules[m].name.clone());
    }
    let at = res.defs[def].span?.start;
    c.file.items.iter().find_map(|i| match &i.kind {
        kavach_ast::ItemKind::Use(u) if u.path.span.start <= at && at < u.path.span.end => {
            let names: Vec<&str> = u.path.segments.iter().map(|s| s.name.as_str()).collect();
            Some(names.join("."))
        }
        _ => None,
    })
}

/// A variable or a parameter: `name: type`, its uses, and for a local,
/// where its value is freed and whether it is frozen.
fn variable(c: &Compiled, def: DefId, start: u32) -> Option<Vec<String>> {
    let d = &c.resolution.defs[def];
    if !matches!(d.kind, DefKind::Local { .. } | DefKind::Param) {
        return None;
    }
    let end = start + d.name.len() as u32;
    let ty = (c.local_types.get(&def)).or_else(|| c.expr_types.get(&(start, end)))?;
    let mut facts = vec![uses(c, def)];
    let mut frozen = String::new();
    let mut shown = show(c, ty);
    if let (DefKind::Local { .. }, Some(span)) = (d.kind, d.span) {
        // The checker's types of locals leave out `Frozen`: it is found
        // from the declaration, its `.freeze()` or its written type.
        let (inner, written) = match ty {
            Ty::Frozen(inner, ..) => (inner.as_ref(), true),
            t => (t, declaration(c, span.start).contains("Frozen<")),
        };
        let at = freeze_line(c, span.start);
        if written || at.is_some() {
            frozen = match at {
                Some(n) => format!("frozen at line {n}: {NEVER_CHANGES}"),
                None => format!("frozen: {NEVER_CHANGES}"),
            };
            if !shown.starts_with("Frozen<") {
                shown = format!("Frozen<{shown}>");
            }
        }
        let plain =
            matches!(inner, Ty::Prim(p) if !matches!(p, Prim::String | Prim::Bytes | Prim::BigInt));
        if !plain {
            let drops = matches!(inner, Ty::Adt(t, _) if c.drop_types.contains(t));
            facts.extend(crate::freed::freed(c, def, span.start, drops));
        }
    }
    Some(vec![
        fenced(&format!("{}: {shown}", d.name)),
        facts.join(" · "),
        frozen,
    ])
}

const NEVER_CHANGES: &str = "it never changes; `unfreeze()` gives a copy that can";

/// The line of the `.freeze()` in the declaration of a variable at byte
/// `at`.
fn freeze_line(c: &Compiled, at: u32) -> Option<usize> {
    let (text, from) = file_text(c, at);
    let line_start = text[..(at - from) as usize]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let first = text[..line_start].matches('\n').count() + 1;
    let i = declaration(c, at)
        .lines()
        .position(|l| l.contains(".freeze("))?;
    Some(first + i)
}

/// The declaration of a variable at byte `at`: its line, and the more
/// indented lines after it.
fn declaration(c: &Compiled, at: u32) -> &str {
    let (text, from) = file_text(c, at);
    let line_start = text[..(at - from) as usize]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let rest = &text[line_start..];
    let indent = |l: &str| l.len() - l.trim_start().len();
    let own = rest.lines().next().map_or(0, indent);
    let mut end = 0;
    for (i, l) in rest.split_inclusive('\n').enumerate() {
        if i > 0 && indent(l.trim_end_matches(['\r', '\n'])) <= own {
            break;
        }
        end += l.len();
    }
    &rest[..end]
}

/// A type as people write it: `[Int]`, `Order?`, `Receipt ! PaymentError`.
/// The checker's display, so messages, hovers and `kavach query type`
/// show a type alike; a call that can fail shows its error too.
pub fn show(c: &Compiled, ty: &Ty) -> String {
    match ty {
        Ty::Result(ok, err) => format!("{} ! {}", show(c, ok), show(c, err)),
        _ => kavach_driver::show_type(ty, &c.resolution),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    /// A hover shows a type as the checker's messages do: an optional
    /// function type in parentheses, the way code writes it.
    #[test]
    fn a_hover_shows_an_optional_function_as_code_writes_it() {
        let text = "fn one() -> Int {\n    1\n}\n\nfn main() {\n    const f: (fn() -> Int)? = one\n    if let g = f {\n        print(g())\n    }\n}\n";
        let c = kavach_driver::compile(text, "hover.kav", Default::default());
        // `f` in `if let g = f`.
        let at = json!({"line": 6, "character": 15});
        let hover = super::hover(&c, "hover.kav", text, &at);
        let value = hover["contents"]["value"].as_str().unwrap();
        assert!(
            value.starts_with("```kavach\nf: (fn() -> Int)?\n```"),
            "{value}"
        );
    }

    /// A hover shows a field's JSON names (spec 2.12): a declared type as
    /// it is written, and a type made from it.
    #[test]
    fn a_hover_shows_every_json_name() {
        let text = "type User {\n    user_id: Int as \"userId\" | \"user_id\"\n    age: Int\n}\n\nfn main() {\n    const u = User(user_id: 1, age: 2).only(user_id)\n    print(u)\n}\n";
        let c = kavach_driver::compile(text, "hover.kav", Default::default());
        for at in [(6, 15), (7, 10)] {
            let at = json!({"line": at.0, "character": at.1});
            let hover = super::hover(&c, "hover.kav", text, &at);
            let value = hover["contents"]["value"].as_str().unwrap();
            assert!(value.contains("as \"userId\" | \"user_id\""), "{value}");
        }
    }
}
