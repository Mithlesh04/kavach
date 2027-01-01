// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach outline` (spec 13.3), and `kavach query` and `kavach context`
//! (13.2, 13.4), which answer from the program's index (13.9); inside a
//! project they need no file.

use kavach_ai::{Index, NoIndex};
use std::process::ExitCode;

/// `kavach outline <place>… [--short]` (spec 13.3).
pub(crate) fn outline(args: &[&str]) -> ExitCode {
    let short = args.contains(&"--short");
    let asked: Vec<&str> = (args.iter().copied()).filter(|a| *a != "--short").collect();
    if asked.is_empty() || asked.iter().any(|a| a.starts_with('-')) {
        return crate::help::wrong(&["outline".to_string()]);
    }
    answer(kavach_ai::files(None).and_then(|f| kavach_ai::outline(&f, &asked, short)))
}

/// `kavach query <kind> <name> [file or folder] [--all]`, and `find
/// --comments`.
pub(crate) fn query(args: &[&str]) -> ExitCode {
    let has = |option: &str| args.contains(&option);
    let (all, comments) = (has("--all"), has("--comments"));
    let args: Vec<&str> = (args.iter().copied())
        .filter(|a| !matches!(*a, "--all" | "--comments"))
        .collect();
    let (kind, name, path) = match args[..] {
        [kind, name] => (kind, name, None),
        [kind, name, path] => (kind, name, Some(path)),
        _ => ("", "", None),
    };
    // A question there isn't is a wrong command line (spec 10.5).
    if !matches!(kind, "callers" | "uses" | "fails" | "type" | "find")
        || (comments && kind != "find")
        || args.iter().any(|a| a.starts_with("--"))
    {
        // `find` and `callers` are commands of their own too.
        let asked = args.first().filter(|a| matches!(**a, "find" | "callers"));
        return crate::help::wrong(&[asked.unwrap_or(&"query").to_string()]);
    }
    match kind {
        "find" if comments => return answer(kavach_ai::find_comments(path, name, all)),
        "find" => return answer(kavach_ai::find(path, name, all)),
        "callers" => return answer(kavach_ai::callers(path, name, all)),
        _ => {}
    }
    // `type total:12` (a variable at a line) needs no index.
    let found = match name.contains(':') {
        true => Err(format!(
            "no variable `{name}`: write a variable's name and a line where it is declared or used, as `total:12`"
        )),
        false => match index(path) {
            Ok(index) => kavach_ai::query(&index, kind, name, path, all),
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
    let entry = entry(path).ok()?;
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
    let entry = entry(path).map_err(|e| {
        eprintln!("error: {e}");
        ExitCode::from(2)
    })?;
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

/// The file `path`, or the main file of the project that the folder `path`
/// or the current one is in.
fn entry(path: Option<&str>) -> Result<String, String> {
    let Some(given) = path else {
        let none = "no file given, and no kavach.toml in this folder or above it";
        return project_entry().ok_or_else(|| none.to_string());
    };
    let Some(folder) = (std::fs::canonicalize(given).ok()).filter(|p| p.is_dir()) else {
        return Ok(given.to_string());
    };
    let root = folder.ancestors().find(|d| d.join("kavach.toml").is_file());
    let root = root.ok_or_else(|| format!("the folder {given} is in no project: name a file"))?;
    let layout = crate::project::layout(root);
    Ok(kavach_driver::relative_path(layout.entry()).replace('\\', "/"))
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
