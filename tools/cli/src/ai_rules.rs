// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The rules for AI tools in a project (spec 13.16): `AGENTS.md`, and a
//! `CLAUDE.md` that reads it. `kavach new` writes both; `kavach ai-rules`
//! adds them to a project that is already there.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const RULES: &str = include_str!("ai_rules.md");
/// What an `AGENTS.md` with the rules has: their heading.
const HEADING: &str = "# Kavach: rules for AI tools";
const IMPORT: &str = "@AGENTS.md";

/// Each file with its text, and what shows that a file has the rules.
fn files() -> [(&'static str, &'static str, &'static str); 2] {
    [
        ("AGENTS.md", RULES, HEADING),
        ("CLAUDE.md", "@AGENTS.md\n", IMPORT),
    ]
}

/// What `kavach new` writes: nothing inside another project or workspace,
/// whose top has the rules.
pub(crate) fn for_new_project() -> Vec<(&'static str, String)> {
    if project_root().is_some() {
        return Vec::new();
    }
    let files = files().into_iter();
    files.map(|(name, text, _)| (name, text.into())).collect()
}

/// The folder of the nearest `kavach.toml`, here or above.
fn project_root() -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
    let root = here.ancestors().find(|d| d.join("kavach.toml").is_file())?;
    Some(root.to_path_buf())
}

/// `kavach ai-rules [--append]`.
pub(crate) fn ai_rules(args: &[&str]) -> ExitCode {
    let append = match args {
        [] => false,
        ["--append"] => true,
        _ => return crate::help::wrong(&["ai-rules".to_string()]),
    };
    let Some(root) = project_root() else {
        return crate::problem(
            "there is no `kavach.toml` here or in a folder above: run `kavach ai-rules` in a project; `kavach new my-app` makes one, with these rules",
        );
    };
    let mut left = false;
    for (name, text, mark) in files() {
        match write(&root.join(name), text, mark, append) {
            Ok(Done::Wrote) => println!("wrote {name}"),
            Ok(Done::Added) => println!("added to {name}"),
            Ok(Done::HasThem) => println!("{name} has them already"),
            Ok(Done::Left) => {
                left = true;
                println!(
                    "{name} is yours, so it was left as it is: `kavach ai-rules --append` adds {} at its end",
                    if mark == IMPORT {
                        "the line `@AGENTS.md`"
                    } else {
                        "the rules"
                    }
                );
            }
            Err(e) => return crate::problem(&format!("can't write {name}: {e}")),
        }
    }
    if left {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

enum Done {
    Wrote,
    Added,
    HasThem,
    Left,
}

/// Writes `text` to `path`, or at its end with `append`. The file is only
/// ever added to, so nothing it held can be lost.
fn write(path: &Path, text: &str, mark: &str, append: bool) -> std::io::Result<Done> {
    let old = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut file = std::fs::File::create_new(path)?;
            file.write_all(text.as_bytes())?;
            return Ok(Done::Wrote);
        }
        Err(e) => return Err(e),
    };
    let Ok(old) = String::from_utf8(old) else {
        return Err(std::io::Error::other("it isn't UTF-8 text"));
    };
    if old.lines().any(|line| has(line, mark)) {
        return Ok(Done::HasThem);
    }
    if !append {
        return Ok(Done::Left);
    }
    // After a blank line, with the line ends the file uses.
    let gap = match old.as_str() {
        "" => "",
        o if o.ends_with("\n\n") || o.ends_with("\n\r\n") => "",
        o if o.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    let mut added = format!("{gap}{text}");
    if old.contains("\r\n") {
        added = added.replace('\n', "\r\n");
    }
    let mut file = std::fs::OpenOptions::new().append(true).open(path)?;
    file.write_all(added.as_bytes())?;
    Ok(Done::Added)
}

/// Whether a line of a file is the rules' heading, or names the import.
fn has(line: &str, mark: &str) -> bool {
    if mark == IMPORT {
        line.split_whitespace().any(|word| word == IMPORT)
    } else {
        line.trim_end() == mark
    }
}
