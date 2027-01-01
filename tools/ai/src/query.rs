// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query` (spec 13.2): exact answers from the compiler, one line
//! per hit, instead of text search and reading files.

use crate::index::{Decl, Index};

const KINDS: &str = "callers, uses, fails, type or find";

/// Answers `kind` about `name`, but for `callers` and `find`, which need no
/// index (`find.rs`), in the file or folder `given` or in the whole program.
/// Errors explain what went wrong.
pub fn query(
    index: &Index,
    kind: &str,
    name: &str,
    given: Option<&str>,
    all: bool,
) -> Result<String, String> {
    let there = |d: &Decl| crate::find::is_in(&d.file, given);
    let lines = match kind {
        "uses" => functions(index, |d| there(d) && d.uses.iter().any(|u| u == name)),
        "fails" => {
            let failing = fails_with(index, name);
            functions(index, |d| {
                there(d) && failing.iter().any(|f| std::ptr::eq(*f, d))
            })
        }
        "type" => return type_outline(index, name),
        _ => return Err(format!("unknown query `{kind}`: use {KINDS}")),
    };
    let none = format!("no results for `{kind} {name}`\n");
    Ok(crate::find::limited(lines, all, none))
}

fn functions(index: &Index, keep: impl Fn(&Decl) -> bool) -> Vec<String> {
    index
        .decls
        .iter()
        .filter(|d| !d.signature.is_empty() && keep(d))
        .map(|d| format!("{}:{}  {}", d.file, d.line, d.signature))
        .collect()
}

/// The functions that can fail with `error` (spec 13.2): those whose
/// signature says `! error`, and those whose signature says `! Error`
/// (any error, spec 5.5) and pass one on with `try` from a call to such
/// a function.
fn fails_with<'i>(index: &'i Index, error: &str) -> Vec<&'i Decl> {
    let mut found: Vec<&Decl> = index
        .decls
        .iter()
        .filter(|d| d.fails.as_deref() == Some(error))
        .collect();
    loop {
        let passes_on = |d: &Decl| {
            index.refs.iter().any(|r| {
                r.within == d.name
                    && r.text.contains("try ")
                    && found
                        .iter()
                        .any(|f| f.name == r.name && f.module == r.module)
            })
        };
        let more: Vec<&Decl> = index
            .decls
            .iter()
            .filter(|d| d.fails.as_deref() == Some("Error"))
            .filter(|d| !found.iter().any(|f| std::ptr::eq(*f, *d)) && passes_on(d))
            .collect();
        if more.is_empty() {
            return found;
        }
        found.extend(more);
    }
}

fn type_outline(index: &Index, name: &str) -> Result<String, String> {
    let found = index.decls.iter().find(|d| {
        matches!(
            d.kind.as_str(),
            "type" | "interface" | "capability" | "agent"
        ) && d.is_named(name)
    });
    match found {
        Some(d) => Ok(format!("{}:{}\n{}\n", d.file, d.line, d.outline)),
        None => Err(format!(
            "no type, interface, capability or agent named `{name}` in {}",
            index.entry
        )),
    }
}
