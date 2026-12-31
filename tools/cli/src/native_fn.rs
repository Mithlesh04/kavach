// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --native file --fn name` (spec 10.9): one function run as
//! native code instead of `main`. The program is the developer's own files
//! without `main` and top-level statements, and with a new `main` that
//! calls the function and prints what it gave, as the interpreter does.

use crate::test_source::own_sources;
use kavach_ast::{FnDecl, ItemKind};
use kavach_driver::{Compiled, Ty};
use std::process::ExitCode;

/// The function written at the end of `name`'s file, that calls it.
const CALLER: &str = "kavach_run_fn";

pub(crate) fn native_fn(path: &str, name: &str) -> ExitCode {
    // `main` run as itself.
    if name == "main" {
        return crate::native::native(path, &[]);
    }
    kavach_driver::set_error_trace();
    let compiled = match crate::load(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let refuse = |why: String| crate::problem(&format!("kavach run --fn: {why}"));
    let Some(f) = own_fn(&compiled, name, compiled.asked_module(path)) else {
        return refuse(format!("the program declares no function `{name}`"));
    };
    if !f.params.is_empty() {
        return refuse(format!(
            "{name} takes arguments; it runs a function that takes none"
        ));
    }
    let (compiled, written) = with_caller(&compiled, f);
    // The developer's own messages are shown already.
    if compiled.has_errors() {
        eprint!("{}", compiled.render());
        return ExitCode::from(3);
    }
    match crate::native::lowered(&compiled, path) {
        Ok(mut program) => {
            program.path = hiding(&compiled, &program.path, &written);
            crate::native::start(path, compiled, program, &[])
        }
        Err(code) => code,
    }
}

/// The program's files as KIR lists them, with the lines this module wrote
/// as the standard library's, which no panic's and no error's calls list:
/// `written` holds the files they are in, and how many lines come before.
fn hiding(c: &Compiled, files: &str, written: &[(String, usize)]) -> String {
    let mut lines: Vec<(usize, String)> = (files.lines())
        .map(|l| {
            let first = l.split('\t').next().and_then(|n| n.parse().ok());
            (first.unwrap_or(0), l.to_string())
        })
        .collect();
    for (path, before) in written {
        if let Some(f) = c.files.iter().find(|f| f.path == *path) {
            let first = f.first_line + before;
            lines.push((first, format!("{first}\tkavach run --fn\tstd")));
        }
    }
    lines.sort_by_key(|(first, _)| *first);
    let lines: Vec<String> = lines.into_iter().map(|(_, l)| l).collect();
    lines.join("\n")
}

/// The program's own function `name`: of `module` only, when one is given.
fn own_fn<'a>(c: &'a Compiled, name: &str, module: Option<usize>) -> Option<&'a FnDecl> {
    c.own_items().iter().find_map(|item| match &item.kind {
        ItemKind::Fn(f) if f.name.name == name => {
            let here = c.resolution.module_at(item.span.start);
            module.is_none_or(|m| m == here).then_some(f)
        }
        _ => None,
    })
}

/// The program that calls `f` and prints what it gave, and where the
/// lines that do begin: a file, and how many lines come before them.
fn with_caller(c: &Compiled, f: &FnDecl) -> (Compiled, Vec<(String, usize)>) {
    let at = f.name.span;
    let def = (c.resolution.defs.iter()).position(|d| {
        d.span
            .is_some_and(|s| s.start == at.start && s.end == at.end)
    });
    let result = def.and_then(|d| c.fn_results.get(&d));
    let err = result.is_some_and(|(_, e)| e.is_some());
    let nothing = result.is_some_and(|(r, _)| matches!(r, Ty::Unit));
    let name = &f.name.name;
    let call = match err {
        true => format!("try {name}()"),
        false => format!("{name}()"),
    };
    let body = match nothing {
        true => call,
        // A secret shows as `<secret>` (spec 8.7).
        false if f.ret_secret => format!("const _ = {call}\n    print(\"<secret>\")"),
        false => format!("print({call})"),
    };
    let fails = if err { " ! Error" } else { "" };
    let mut sources = own_sources(c);
    let file = sources
        .iter()
        .rposition(|(_, start)| *start <= at.start)
        .unwrap_or(0);
    let before = |s: &kavach_driver::Source| (s.path.clone(), s.text.matches('\n').count() + 1);
    let mut written = vec![before(&sources[file].0)];
    let module = |i: usize| c.resolution.module_at(sources[i].1);
    if module(file) == module(0) {
        let main = format!("\nfn main(){fails} {{\n    {body}\n}}\n");
        sources[file].0.text.push_str(&main);
    } else {
        // Another module's function need not be `pub`: one beside it
        // calls it, with the capabilities it uses.
        let mut uses = def
            .and_then(|d| c.uses.get(&d))
            .cloned()
            .unwrap_or_default();
        if !uses.iter().any(|u| u == "Console") {
            uses.push("Console".into());
        }
        let uses = uses.join(", ");
        let caller = format!("\npub fn {CALLER}(){fails} uses {uses} {{\n    {body}\n}}\n");
        let call = if err { "try " } else { "" };
        written.push(before(&sources[0].0));
        let from = sources[file].0.module.clone();
        let main =
            format!("\nuse {from}.{{{CALLER}}}\n\nfn main(){fails} {{\n    {call}{CALLER}()\n}}\n");
        sources[file].0.text.push_str(&caller);
        sources[0].0.text.push_str(&main);
    }
    let sources = sources.into_iter().map(|(s, _)| s).collect();
    let program = kavach_pipeline::check_sources(sources, c.config.options());
    (program, written)
}
