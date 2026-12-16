// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus`: questions about the usage cases in `tests/usage`
//! (decision 0189, docs/architecture/usage-tests.md). A tool for the Kavach
//! repository only, not part of the `kavach` command that developers use:
//! `cargo run -p kavach-usage-corpus -- <command>`. These commands only
//! read the cases, except `run`, which runs the cases one feature names;
//! `index` writes the README tables the tool keeps. One line per fact, so answers stay short; `map` gives
//! JSON, for the docs site.

/// `println!` that stops quietly when the reader has gone, as when the
/// output is piped into `head`: the answer was read, so it is no error.
macro_rules! println {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if writeln!(std::io::stdout().lock(), $($arg)*).is_err() {
            std::process::exit(0);
        }
    }};
}

/// `print!` that stops quietly when the reader has gone, as `println!` above.
macro_rules! print {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        if write!(std::io::stdout().lock(), $($arg)*).is_err() {
            std::process::exit(0);
        }
    }};
}

mod case;
mod check;
mod compare;
mod covering;
mod find;
mod gaps;
mod index;
mod known;
mod layout;
mod layout_lines;
mod map;
mod matrix;
mod proc;
mod run;
mod runcase;
mod show;
mod spec_gaps;
mod spec_names;
mod stages;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// The categories of format.md, in its order.
const CATEGORIES: [&str; 14] = [
    "basic", "forms", "layout", "inputs", "types", "nest", "chain", "places", "mix", "edges",
    "misuse", "fails", "recipes", "stages",
];

/// The dimensions of format.md, for the types a program stores.
const DIMENSIONS: [&str; 6] = ["limits", "literals", "declare", "convert", "ops", "shapes"];

const USAGE: &str = "usage: kavach-usage-corpus check | index [--check] | gaps [spec | group/item] | find <item> | find <Header>: <value> | show <id> | map | run [--spec N.N,…] [--find <item>] [<id or folder>…] [--container-ok] [--layouts] [--jobs N] [--timeout S] [--kavach PATH] [--out DIR]";

/// `kavach-usage-corpus <command> …`, from inside the Kavach repository.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some(root) = corpus_root() else {
        eprintln!(
            "error: no tests/usage/format.md in this folder or above it: run it inside the Kavach repository"
        );
        return ExitCode::from(2);
    };
    match args.as_slice() {
        ["check"] => check::check(&root),
        ["index"] => index::index(&root, false),
        ["index", "--check"] => index::index(&root, true),
        ["gaps"] => gaps::gaps(&root, None),
        ["gaps", only] => gaps::gaps(&root, Some(only)),
        ["find", query @ ..] if !query.is_empty() => find::find(&root, &query.join(" ")),
        ["show", id] => show::show(&root, id),
        ["map"] => map::map(&root),
        ["run", rest @ ..] => run::run(&root, rest),
        _ => {
            eprintln!("error: {USAGE}");
            ExitCode::from(2)
        }
    }
}

/// `tests/usage` of the repository the current folder is in.
fn corpus_root() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    here.ancestors()
        .map(|dir| dir.join("tests").join("usage"))
        .find(|dir| dir.join("format.md").is_file())
}

/// A folder's files and its folders, each sorted by name.
fn entries(dir: &Path) -> (Vec<String>, Vec<String>) {
    let (mut files, mut dirs) = (Vec::new(), Vec::new());
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.path().is_dir() {
            dirs.push(name);
        } else {
            files.push(name);
        }
    }
    files.sort();
    dirs.sort();
    (files, dirs)
}

/// `dir` and every folder below it, in order.
fn folders(dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![dir.to_path_buf()];
    for sub in entries(dir).1 {
        out.extend(folders(&dir.join(sub)));
    }
    out
}

/// Every file below `dir`, in order.
fn files(dir: &Path) -> Vec<PathBuf> {
    folders(dir)
        .iter()
        .flat_map(|d| entries(d).0.into_iter().map(move |f| d.join(f)))
        .collect()
}

/// `path` from the corpus's folder, with `/` on every system: a case's ID
/// with its extension.
fn rel(root: &Path, path: &Path) -> String {
    let inside = path.strip_prefix(root).unwrap_or(path);
    inside.to_string_lossy().replace('\\', "/")
}

/// A file's text, or nothing when it can't be read.
fn read(path: &Path) -> String {
    std::fs::read(path)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default()
}

/// A file name's first word: its category or dimension (format.md).
fn first_word(name: &str) -> &str {
    name.split(['-', '.']).next().unwrap_or(name)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_first_word_ends_at_a_dash_or_a_dot() {
        for (name, word) in [
            ("chain-then-min.kav", "chain"),
            ("edges.cases.toml", "edges"),
            ("limits-past.cases.toml", "limits"),
            ("basic", "basic"),
        ] {
            assert_eq!(super::first_word(name), word, "{name}");
        }
    }

    #[test]
    fn a_path_is_shown_from_the_corpus_with_slashes() {
        let root = std::path::Path::new("repo/tests/usage");
        let case = root.join("int/abs/basic.kav");
        assert_eq!(super::rel(root, &case), "int/abs/basic.kav");
    }
}
