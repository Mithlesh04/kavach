// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The editor's rename: a declaration and every place it is written, in
//! every file of the program, found as `kavach rename` finds them
//! (`refactor`). The new name must be one name, not a keyword, in the
//! style of spec 1.5, and not taken where the old one is declared.

use crate::navigate::{Place, def_at, global, place};
use crate::refactor::field_at;
use kavach_ast::Span;
use kavach_driver::Compiled;
use kavach_lexer::TokenKind;
use kavach_resolver::{DefId, DefKind, pascal_case_fix, snake_case_fix};
use serde_json::{Value, json};

/// What the program may rename.
struct Target {
    /// Its definition; `None` for a field, which the resolver has none for.
    def: Option<DefId>,
    /// Where its name is declared.
    declared: Span,
    /// Where the name under the cursor starts.
    start: u32,
}

/// The declaration named at `at`, if the program may rename it: not a
/// built-in, a module, or a name of the standard library or a package.
fn target(c: &Compiled, path: &str, text: &str, at: &Value) -> Option<Target> {
    let at = global(c, path, text, at)?;
    let Some((def, start)) = def_at(c, at) else {
        let (declared, start) = field_at(c, at)?;
        return Some(Target {
            def: None,
            declared,
            start,
        });
    };
    let d = &c.resolution.defs[def];
    let fixed = matches!(
        d.kind,
        DefKind::Builtin | DefKind::Module | DefKind::Import | DefKind::Result
    );
    // A refusal nobody wrote (spec 8.2) has no place of its own to rename.
    let declared = d.span?;
    let own = !fixed && declared.start < declared.end && c.is_own(declared.start);
    own.then_some(Target {
        def: Some(def),
        declared,
        start,
    })
}

/// `textDocument/prepareRename`: the name under the cursor, or `null`
/// when it can't be renamed.
pub fn prepare(c: &Compiled, path: &str, text: &str, at: &Value) -> Value {
    let Some(t) = target(c, path, text, at) else {
        return Value::Null;
    };
    let name = t.declared.text(&c.src);
    match place(c, t.start, t.start + name.len() as u32) {
        Some((_, range)) => json!({"range": range, "placeholder": name}),
        None => Value::Null,
    }
}

/// `textDocument/rename` to `new`: every place to change, with its new
/// text, or why not.
pub fn rename(
    c: &Compiled,
    path: &str,
    text: &str,
    at: &Value,
    new: &str,
) -> Result<Vec<(Place, String)>, String> {
    let t = target(c, path, text, at)
        .ok_or("this name can't be renamed: it is built in, or not the program's own")?;
    let types = t.def.is_some_and(|def| {
        matches!(
            c.resolution.defs[def].kind,
            DefKind::Type
                | DefKind::Variant { .. }
                | DefKind::Interface
                | DefKind::Capability
                | DefKind::Agent
                | DefKind::GenericParam
        )
    });
    if let Some(why) = unfit(new, types) {
        return Err(why);
    }
    let captured = crate::refactor::captured(c, t.declared.start, new);
    if captured || t.def.is_some_and(|def| taken(c, def, new)) {
        return Err(format!(
            "`{new}` is already declared here: pick another name"
        ));
    }
    let old = t.declared.text(&c.src);
    let found = crate::refactor::renames(c, t.declared.start, old, new);
    Ok((found.into_iter())
        .filter_map(|(at, gone, text)| Some((place(c, at, at + gone as u32)?, text)))
        .collect())
}

/// Why `new` can't name a type (`types`) or anything else: it isn't one
/// name, or not in the style of spec 1.5.
pub(crate) fn unfit(new: &str, types: bool) -> Option<String> {
    let lexed = kavach_lexer::lex(new);
    let first = lexed.tokens.first();
    if !first.is_some_and(|t| t.kind == TokenKind::Ident && t.span.text(new) == new) {
        return Some(format!(
            "`{new}` isn't a name: it is a keyword, or more than one word"
        ));
    }
    let (fix, style) = match types {
        true => (pascal_case_fix(new), "PascalCase"),
        false => (snake_case_fix(new), "snake_case"),
    };
    fix.map(|fixed| format!("this name uses {style} (spec 1.5): write `{fixed}`"))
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
