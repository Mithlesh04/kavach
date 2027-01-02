// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whole new texts for files (spec 13.13): checked together with every
//! program they are in, then saved together or not at all.

use super::Refused;
use super::programs::{Found, compared, compiled, found_programs};
use super::saved::{self, Swap};
use crate::navigate::same_file;
use kavach_driver::{Layout, Severity, Source};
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
    let before = programs_of(file, texts)?;
    let with = |f: &Found| Found {
        sources: with_texts(f, texts),
        ..f.clone()
    };
    let after = compiled(before.iter().map(with).collect());
    let mut left = 0;
    for (before, after) in before.into_iter().zip(after) {
        let errors = after.compiled.messages.iter();
        let errors = errors.filter(|m| m.severity == Severity::Error).count();
        // Only errors make it matter what the program was before.
        if errors > 0 {
            compared(&before.compile().compiled, after.compiled, texts)?;
        }
        left = left.max(errors);
    }
    if save {
        let swaps: Vec<Swap> = (texts.iter())
            .map(|t| Swap {
                path: really_at(Path::new(&t.path)),
                before: t.before.clone(),
                after: Some(t.text.clone()),
            })
            .collect();
        let change = saved::Change {
            swaps,
            ..Default::default()
        };
        saved::save(&top, &change).map_err(Refused::Asked)?;
    }
    Ok(left)
}

/// The folder changes stay in: that of the project and the packages it goes with, or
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
        Some(root) => std::fs::canonicalize(kavach_driver::nearby::top(root)).map_err(asked),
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
fn programs_of(file: Option<&str>, texts: &[NewText]) -> Result<Vec<Found>, Refused> {
    let here = std::env::current_dir().unwrap_or_default();
    let in_project = here.ancestors().any(|d| d.join("kavach.toml").is_file());
    let has = |sources: &[Source], root: &Path| texts.iter().any(|t| is_part(t, sources, root));
    let mut all = match file.is_some() || in_project {
        true => found_programs(file, |_| true, has)?,
        false => Vec::new(),
    };
    for t in texts {
        let has = |f: &Found| {
            let root = f.root.as_deref().unwrap_or(Path::new(""));
            is_part(t, &f.sources, root)
        };
        if !all.iter().any(has) {
            let before = t.before.as_deref().unwrap_or("");
            all.push(Found::alone(vec![Source::single(&t.path, before)]));
        }
    }
    Ok(all)
}

/// Whether the program of `sources`, whose project is at `root`, has the
/// file of `t`, or will have it.
fn is_part(t: &NewText, sources: &[Source], root: &Path) -> bool {
    match &t.before {
        Some(_) => sources.iter().any(|s| is_of(s, t)),
        None => module_in(root, t).is_some(),
    }
}

/// Whether `s` is the file of `t`; the names first, as it is asked for
/// every file of a program.
fn is_of(s: &Source, t: &NewText) -> bool {
    let name = |p: &str| {
        Path::new(p)
            .file_name()
            .map(std::ffi::OsStr::to_ascii_lowercase)
    };
    name(&s.path) == name(&t.path) && same_file(&s.path, &t.path)
}

/// The module the new file of `t` is in the project at `root`, if it is in
/// its folders and no program of its own.
fn module_in(root: &Path, t: &NewText) -> Option<String> {
    let full = std::path::absolute(&t.path).ok()?;
    let root = std::path::absolute(root).ok()?;
    let layout = Layout::of(&root).ok()?;
    let story = layout.holds_story(&full) && !super::programs::has_main(&t.text);
    (layout.holds(&full) || story).then(|| layout.module_of(&full))
}

/// The files of `p` with their new texts, new files among them.
fn with_texts(p: &Found, texts: &[NewText]) -> Vec<Source> {
    let mut sources = p.sources.clone();
    for t in texts {
        if let Some(s) = sources.iter_mut().find(|s| is_of(s, t)) {
            s.text.clone_from(&t.text);
        } else if let Some(module) = p.root.as_ref().and_then(|r| module_in(r, t)) {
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
