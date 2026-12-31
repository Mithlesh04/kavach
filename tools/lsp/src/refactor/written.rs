// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whole new texts for files (spec 13.13): checked together with every
//! program they are in, then saved together or not at all.

use super::saved::{self, Swap};
use super::{Program, Refused, compared, program, programs};
use crate::navigate::same_file;
use kavach_driver::{Layout, Options, Source};
use std::path::{Path, PathBuf};

/// A file's new text.
#[derive(Clone, Debug)]
pub struct NewText {
    /// From the current folder.
    pub path: String,
    /// What the file holds now; `None` for one that isn't there yet.
    pub before: Option<String>,
    pub text: String,
}

impl NewText {
    /// Whether byte `at` of the file at `path` is in what is new: between
    /// what its start and its end have in common with the text before.
    pub(super) fn is_new(&self, path: &str, at: usize) -> bool {
        let before = self.before.as_deref().unwrap_or("").as_bytes();
        let text = self.text.as_bytes();
        let same = |(a, b): &(&u8, &u8)| a == b;
        let start = before.iter().zip(text).take_while(same).count();
        let ends = before[start..].iter().rev().zip(text[start..].iter().rev());
        let end = text.len() - ends.take_while(same).count();
        same_file(&self.path, path) && (start..end).contains(&at)
    }
}

/// Checks `texts` with the programs of the project of `file`, or of the
/// current folder, and saves them when `save`: how many errors the
/// programs have, none of them new.
pub fn write(file: Option<&str>, texts: &[NewText], save: bool) -> Result<usize, Refused> {
    let top = top_folder(file)?;
    for t in texts {
        inside(&top, &t.path)?;
    }
    let mut left = 0;
    for p in programs_of(file, texts)? {
        let sources = with_texts(&p, texts);
        left += compared(&p, sources, texts)?.1;
    }
    if save {
        let swaps: Vec<Swap> = (texts.iter())
            .map(|t| Swap {
                path: really_at(Path::new(&t.path)),
                before: t.before.clone(),
                after: Some(t.text.clone()),
            })
            .collect();
        saved::save(&top, &swaps).map_err(Refused::Asked)?;
    }
    Ok(left)
}

/// The folder changes stay in: that of the project, with its workspace, or
/// in no project the file's own, or the current one.
pub fn top_folder(file: Option<&str>) -> Result<PathBuf, Refused> {
    let asked = |e: std::io::Error| Refused::Asked(e.to_string());
    let from = match file {
        Some(f) => {
            let full = std::fs::canonicalize(f);
            let full = full.map_err(|e| Refused::Asked(format!("can't read {f}: {e}")))?;
            full.parent().map(Path::to_path_buf).unwrap_or(full)
        }
        None => std::fs::canonicalize(".").map_err(asked)?,
    };
    let root = from.ancestors().find(|d| d.join("kavach.toml").is_file());
    match root {
        Some(root) => std::fs::canonicalize(kavach_driver::workspace::home(root)).map_err(asked),
        None => Ok(from),
    }
}

/// The file `path` names, links followed, so that they stay links.
pub(super) fn really_at(path: &Path) -> PathBuf {
    let full = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    std::fs::canonicalize(path).unwrap_or(full)
}

/// Whether `path` is a Kavach file really below `top`, links followed.
fn inside(top: &Path, path: &str) -> Result<(), Refused> {
    let refused = |why: &str| Err(Refused::Asked(format!("{path} {why}")));
    if !path.ends_with(".kav") {
        return refused("is no Kavach file: only `.kav` files are changed");
    }
    let mut there = Path::new(path);
    let mut new = Vec::new();
    while std::fs::symlink_metadata(there).is_err() {
        new.push(there.file_name().unwrap_or_default());
        there = match there.parent() {
            Some(p) if !p.as_os_str().is_empty() => p,
            _ => Path::new("."),
        };
    }
    let Ok(full) = std::fs::canonicalize(there) else {
        return refused("can't be read");
    };
    let out = new.iter().any(|n| n.is_empty() || *n == "..");
    let Ok(below) = full.strip_prefix(top) else {
        return refused("is outside the project: only its own files are changed");
    };
    let not_own =
        |n: &std::ffi::OsStr| n == "kavach_modules" || n.to_string_lossy().starts_with('.');
    if out || below.iter().chain(new).any(not_own) {
        return refused(
            "is no file of the project's own: dependencies and hidden folders are left alone",
        );
    }
    Ok(())
}

/// The programs `texts` are in; a file in none is one of its own.
fn programs_of(file: Option<&str>, texts: &[NewText]) -> Result<Vec<Program>, Refused> {
    let here = std::env::current_dir().unwrap_or_default();
    let in_project = |d: &Path| d.ancestors().any(|d| d.join("kavach.toml").is_file());
    let mut all = match file.is_some() || in_project(&here) {
        true => programs(file)?,
        false => Vec::new(),
    };
    for t in texts {
        let known = all.iter().any(|p| match &t.before {
            Some(_) => p.sources.iter().any(|s| same_file(&s.path, &t.path)),
            None => module_in(p, &t.path).is_some(),
        });
        if !known {
            let before = t.before.as_deref().unwrap_or("");
            let sources = vec![Source::single(&t.path, before)];
            all.push(program(sources, Options::default(), None));
        }
    }
    Ok(all)
}

/// The module a new file at `path` is in `p`, if it is in its folders.
fn module_in(p: &Program, path: &str) -> Option<String> {
    let root = p.root.as_ref()?;
    let full = std::path::absolute(path).ok()?;
    let root = std::path::absolute(root).ok()?;
    let layout = Layout::of(&root).ok()?;
    (layout.holds(&full) || layout.holds_story(&full)).then(|| layout.module_of(&full))
}

/// The files of `p` with their new texts, new files among them.
fn with_texts(p: &Program, texts: &[NewText]) -> Vec<Source> {
    let mut sources = p.sources.clone();
    for t in texts {
        if let Some(s) = sources.iter_mut().find(|s| same_file(&s.path, &t.path)) {
            s.text.clone_from(&t.text);
        } else if let Some(module) = module_in(p, &t.path) {
            kavach_driver::add_source(
                &mut sources,
                Source {
                    path: t.path.clone(),
                    module,
                    text: t.text.clone(),
                    package: String::new(),
                },
            );
        }
    }
    sources
}
