// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Rename: a declaration and every place it is written, in every file of
//! the program, found as `kavach fix` finds them (`names.rs`). The new
//! name must be one name, not a keyword, in the style of spec 1.5, and not
//! taken where the old one is declared.

use crate::navigate::{Place, def_at, global, place};
use kavach_driver::Compiled;
use kavach_lexer::TokenKind;
use kavach_resolver::{DefId, DefKind, pascal_case_fix, snake_case_fix};
use serde_json::{Value, json};

/// The definition named at `at`, if the program may rename it: not a
/// built-in, a module, or a name of the standard library or a package.
fn target(c: &Compiled, path: &str, text: &str, at: &Value) -> Option<(DefId, u32)> {
    let (def, start) = def_at(c, global(c, path, text, at)?)?;
    let d = &c.resolution.defs[def];
    let fixed = matches!(
        d.kind,
        DefKind::Builtin | DefKind::Module | DefKind::Import | DefKind::Result
    );
    // A refusal nobody wrote (spec 8.2) has no place of its own to rename.
    let span = d.span?;
    (!fixed && span.start < span.end && c.is_own(span.start)).then_some((def, start))
}

/// `textDocument/prepareRename`: the name under the cursor, or `null`
/// when it can't be renamed.
pub fn prepare(c: &Compiled, path: &str, text: &str, at: &Value) -> Value {
    let Some((def, start)) = target(c, path, text, at) else {
        return Value::Null;
    };
    let name = &c.resolution.defs[def].name;
    match place(c, start, start + name.len() as u32) {
        Some((_, range)) => json!({"range": range, "placeholder": name}),
        None => Value::Null,
    }
}

/// `textDocument/rename` to `new`: every place to write it, or why not.
pub fn rename(
    c: &Compiled,
    path: &str,
    text: &str,
    at: &Value,
    new: &str,
) -> Result<Vec<Place>, String> {
    let (def, _) = target(c, path, text, at)
        .ok_or("this name can't be renamed: it is built in, or not the program's own")?;
    let d = &c.resolution.defs[def];
    let span = d.span.ok_or("this name has no declaration to rename")?;
    let lexed = kavach_lexer::lex(new);
    let one = lexed
        .tokens
        .first()
        .is_some_and(|t| t.kind == TokenKind::Ident)
        && lexed.tokens.first().map(|t| t.span.text(new)) == Some(new);
    if !one {
        return Err(format!(
            "`{new}` isn't a name: it is a keyword, or more than one word"
        ));
    }
    let types = matches!(
        d.kind,
        DefKind::Type
            | DefKind::Variant { .. }
            | DefKind::Interface
            | DefKind::Capability
            | DefKind::Agent
            | DefKind::GenericParam
    );
    let fix = if types {
        pascal_case_fix(new)
    } else {
        snake_case_fix(new)
    };
    if let Some(fixed) = fix {
        let style = if types { "PascalCase" } else { "snake_case" };
        return Err(format!(
            "this name uses {style} (spec 1.5): write `{fixed}`"
        ));
    }
    if taken(c, def, new) {
        return Err(format!(
            "`{new}` is already declared here: pick another name"
        ));
    }
    let old = d.name.len() as u32;
    let groups = crate::names::places(c, &[(span, new.to_string())]);
    let mut at: Vec<u32> = (groups.iter().flat_map(|g| g.at.iter()))
        .map(|&a| a as u32)
        .filter(|&a| c.src.get(a as usize..(a + old) as usize) == Some(d.name.as_str()))
        .collect();
    at.sort_unstable();
    at.dedup();
    Ok(at
        .into_iter()
        .filter_map(|a| place(c, a, a + old))
        .collect())
}

/// Whether `new` is declared where definition `def` is: in its function,
/// for a variable or a parameter; in its module, or brought into it, for
/// anything else.
fn taken(c: &Compiled, def: DefId, new: &str) -> bool {
    let res = &c.resolution;
    let Some(span) = res.defs[def].span else {
        return false;
    };
    let local = |d: DefId| {
        matches!(res.defs[d].kind, DefKind::Local { .. } | DefKind::Param)
            && !res.module_consts.contains(&d)
    };
    let module = res.module_at(span.start);
    let imported = crate::imports::imported(c, module);
    let around = crate::decl::Index::new(c)
        .fns()
        .map(|(_, i)| i.span)
        .filter(|s| s.start <= span.start && span.start < s.end)
        .min_by_key(|s| s.end - s.start);
    (res.defs.iter().enumerate()).any(|(id, d)| {
        let Some(s) = d.span.filter(|_| d.name == new) else {
            return false;
        };
        match local(def) {
            true => local(id) && around.is_some_and(|f| f.start <= s.start && s.start < f.end),
            false => !local(id) && (res.module_at(s.start) == module || imported.contains(&id)),
        }
    })
}
