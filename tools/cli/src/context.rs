// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach outline` (spec 13.3), and `kavach query` and `kavach context`
//! (13.2, 13.4), which answer from the program's index (13.9); inside a
//! project they need no file.

use kavach_ai::{Index, NoIndex};
use std::process::ExitCode;

/// `kavach outline <file or module>` (spec 13.3).
pub(crate) fn outline(given: &str) -> ExitCode {
    let path = &module_file(given).unwrap_or_else(|| given.to_string());
    let c = match crate::load(path) {
        Ok(c) => c,
        Err(code) => return code,
    };
    let text = kavach_ai::outline(&c, path);
    print!("{text}");
    let src = std::fs::read_to_string(path).unwrap_or_default();
    let (short, full) = (text.chars().count(), src.chars().count().max(1));
    eprintln!(
        "outline: {short} of {full} characters ({}%)",
        short * 100 / full
    );
    ExitCode::SUCCESS
}

/// The file of the current project's module `name`, `billing.invoice`.
fn module_file(name: &str) -> Option<String> {
    let root = crate::project::root().filter(|_| !name.ends_with(".kav"))?;
    let layout = crate::project::layout(&root);
    let file = (layout.sources().into_iter()).find(|f| layout.module_of(f) == name)?;
    Some(file.to_string_lossy().to_string())
}

/// `kavach query <kind> <name> [file]`.
pub(crate) fn query(kind: &str, name: &str, path: Option<&str>) -> ExitCode {
    // A question there isn't is a wrong command line (spec 10.5).
    if !matches!(kind, "callers" | "uses" | "fails" | "type" | "find") {
        return crate::help::wrong(&["query".to_string()]);
    }
    // `type total:12` (a variable at a line) needs no index.
    let found = match name.contains(':') {
        true => Err(format!(
            "no variable `{name}`: write a variable's name and a line where it is declared or used, as `total:12`"
        )),
        false => match index(path) {
            Ok(index) => kavach_ai::query(&index, kind, name),
            Err(code) => return code,
        },
    };
    match found {
        Err(e) if kind == "type" => answer(type_answer(name, path).ok_or(e)),
        found => answer(found),
    }
}

/// `kavach query tokens [--format json] <files or folders>…`: the semantic
/// marks of each file (spec 13.2), one JSON line each, for tools that color
/// Kavach outside an editor, as the docs site does.
pub(crate) fn query_tokens(args: &[&str]) -> ExitCode {
    let paths: Vec<&str> = args
        .iter()
        .copied()
        .filter(|a| !matches!(*a, "--format" | "json"))
        .collect();
    if paths.is_empty() {
        eprintln!("error: give files or folders: `kavach query tokens src/main.kav`");
        return ExitCode::from(2);
    }
    let mut files = Vec::new();
    for p in paths {
        crate::kav_files(std::path::Path::new(p), &mut files);
    }
    for f in files {
        println!("{}", kavach_lsp::tokens_json_line(&f));
    }
    ExitCode::SUCCESS
}

/// `kavach query type` for a built-in type or a variable at a line,
/// which the index doesn't hold (spec 13.2).
fn type_answer(name: &str, path: Option<&str>) -> Option<String> {
    let entry = path.map(str::to_string).or_else(project_entry)?;
    let compiled = kavach_pipeline::check_file(&entry, false).ok()?;
    kavach_ai::type_answer(&compiled, &entry, name)
}

/// `kavach context <name> [file] [--budget N]`.
pub(crate) fn context(name: &str, path: Option<&str>, budget: &str) -> ExitCode {
    let Ok(budget) = budget.parse() else {
        eprintln!("error: the budget must be a number of tokens, like `--budget 2000`");
        return ExitCode::from(2);
    };
    match index(path) {
        Ok(index) => answer(kavach_ai::context(&index, name, budget)),
        Err(code) => code,
    }
}

pub(crate) fn answer(result: Result<String, String>) -> ExitCode {
    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    }
}

/// The index of `path`'s program, or of the current project's.
fn index(path: Option<&str>) -> Result<Index, ExitCode> {
    let entry = match path {
        Some(p) => p.to_string(),
        None => match project_entry() {
            Some(entry) => entry,
            None => {
                eprintln!("error: no file given, and no kavach.toml in this folder or above it");
                return Err(ExitCode::from(2));
            }
        },
    };
    if path.is_none()
        && let Some(root) = crate::project::root()
        && let Some(why) = crate::project::no_entry(&root, crate::project::layout(&root).entry())
    {
        return Err(crate::problem(&why));
    }
    kavach_ai::index_for(&entry).map_err(|e| match e {
        NoIndex::Errors(messages) => {
            eprint!("{messages}");
            ExitCode::from(1)
        }
        NoIndex::Failed(e) => {
            eprintln!("error: {e}");
            ExitCode::from(1)
        }
    })
}

/// The project's main file (or a library's root), relative to the current
/// folder, so answers show short paths.
fn project_entry() -> Option<String> {
    let root = crate::project::root()?;
    let here = std::env::current_dir().ok()?;
    let depth = here.strip_prefix(&root).ok()?.components().count();
    let layout = crate::project::layout(&root);
    Some(format!(
        "{}{}",
        "../".repeat(depth),
        layout.shown(layout.entry())
    ))
}
