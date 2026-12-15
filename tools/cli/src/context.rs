// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query` and `kavach context` (spec 13.2, 13.4). They answer
//! from the program's index (13.9); inside a project they need no file.

use kavach_ai::{Index, NoIndex};
use std::process::ExitCode;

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

/// `kavach query type` for a built-in type or a variable at a line,
/// which the index doesn't hold (spec 13.2).
fn type_answer(name: &str, path: Option<&str>) -> Option<String> {
    let entry = path.map(str::to_string).or_else(project_entry)?;
    let compiled = kavach_pipeline::check_file(&entry, false).ok()?;
    kavach_ai::type_answer(&compiled, name)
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

fn answer(result: Result<String, String>) -> ExitCode {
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
        None => project_entry().ok_or_else(|| {
            eprintln!("error: no file given, and no kavach.toml in this folder or above it");
            ExitCode::from(2)
        })?,
    };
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

/// The project's `src/main.kav` (or `src/lib.kav`), relative to the
/// current folder, so answers show short paths.
fn project_entry() -> Option<String> {
    let root = crate::project::root()?;
    let here = std::env::current_dir().ok()?;
    let depth = here.strip_prefix(&root).ok()?.components().count();
    let file = ["main.kav", "lib.kav"]
        .into_iter()
        .find(|f| root.join("src").join(f).is_file())?;
    Some(format!("{}src/{file}", "../".repeat(depth)))
}
