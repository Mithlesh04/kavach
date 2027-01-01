// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach move` and `kavach delete` (spec 13.13): what the names given
//! mean, and the answers.

use crate::edit::{Change, Op, edit};
use crate::files::{SourceFile, prefer_here, shown};
use crate::places::{What, places, text_of};
use kavach_driver::{Layout, root_of};
use std::path::Path;

/// Moves the file, folder or module `from` to `to`, or the declaration
/// `from` to the module `to`.
pub fn move_to(files: &[SourceFile], from: &str, to: &str, save: bool) -> Result<String, String> {
    let (old, by_module) = match named(files, from)? {
        Named::At(path, by_module) => (path, by_module),
        Named::Declared(full, path) => return declaration(files, (&full, &path), to, save),
    };
    let to = match by_module && !is_path(to) && !Path::new(to).is_dir() {
        true => path_for(&old, to)?,
        false => to.to_string(),
    };
    let done = kavach_lsp::move_files(&old, &to, save).map_err(|r| refused(&r))?;
    Ok(answer(&done, save))
}

fn answer(done: &kavach_lsp::Moved, save: bool) -> String {
    let word = if save { "moved" } else { "would move" };
    let mut out = String::new();
    for (from, to) in &done.moved {
        out += &format!("{word} {from} to {to}\n");
    }
    for (file, places) in &done.changed {
        let s = if *places == 1 { "" } else { "s" };
        out += &format!("{file}: {places} change{s}\n");
    }
    out
}

/// Moves the declaration `full`, in the file at `path`, to the module `to`.
fn declaration(
    files: &[SourceFile],
    (full, path): (&str, &str),
    to: &str,
    save: bool,
) -> Result<String, String> {
    let root = root_of(Path::new(path));
    let known = (files.iter()).find(|f| f.module == to && root_of(Path::new(&f.path)) == root);
    let to = match (known, is_path(to)) {
        (Some(f), _) => f.path.clone(),
        (None, true) => to.to_string(),
        (None, false) => path_for(path, to)?,
    };
    let done = kavach_lsp::move_declaration(full, path, &to, save);
    let (done, made_pub) = done.map_err(|r| refused(&r))?;
    let mut out = answer(&done, save);
    for name in made_pub {
        out += &format!("{name} is `pub` now: another module uses it\n");
    }
    Ok(out)
}

/// Deletes the file, folder, module or declaration `name`.
pub fn delete(files: &[SourceFile], name: &str, save: bool) -> Result<String, String> {
    let path = match named(files, name)? {
        Named::At(path, _) => path,
        Named::Declared(full, path) if is_param(files, &full, &path)? => {
            let done = kavach_lsp::remove_param(Some(&path), &full, save);
            return Ok(done.map_err(|r| refused(&r))?.shown());
        }
        Named::Declared(..) => {
            let change = Change {
                op: Op::Delete,
                place: name.to_string(),
                code: String::new(),
            };
            let done = edit(files, None, &[change], save);
            return done.map_err(|e| e.trim_start_matches("error: ").trim_end().to_string());
        }
    };
    let gone = kavach_lsp::delete_files(&path, save).map_err(|r| refused(&r))?;
    let word = if save { "deleted" } else { "would delete" };
    Ok(match &gone[..] {
        [] => format!("{word} {path}, an empty folder\n"),
        files => files.iter().map(|f| format!("{word} {f}\n")).collect(),
    })
}

/// Whether `full`, in the file at `path`, is a function's parameter.
fn is_param(files: &[SourceFile], full: &str, path: &str) -> Result<bool, String> {
    let Some(f) = files.iter().find(|f| f.path == path) else {
        return Ok(false);
    };
    let items = kavach_parser::parse(&text_of(f)?).file.items;
    let all = kavach_lsp::declared_in(&items, &f.module);
    Ok(all.iter().any(|d| d.full == full && d.is_param()))
}

fn refused(why: &kavach_lsp::Refused) -> String {
    let shown = why.shown();
    shown
        .strip_prefix("error: ")
        .unwrap_or(&shown)
        .trim_end()
        .to_string()
}

/// Whether `name` is written as a path, not as a module.
fn is_path(name: &str) -> bool {
    name.contains(['/', '\\']) || name.ends_with(".kav")
}

/// What a name to move or delete means.
enum Named {
    /// The path of a file or a folder, and whether it was written as `use`
    /// writes a module, not as a path.
    At(String, bool),
    /// A declaration, by its full name, and its file.
    Declared(String, String),
}

fn named(files: &[SourceFile], name: &str) -> Result<Named, String> {
    if Path::new(name).exists() {
        return Ok(Named::At(shown(Path::new(name)), false));
    }
    if is_path(name) {
        return Err(format!("there is no file or folder `{name}`"));
    }
    // A module wins: its declaration has a longer name of its own.
    let mut modules: Vec<&SourceFile> = files.iter().filter(|f| f.module == name).collect();
    prefer_here(&mut modules, |f| f.here);
    if let [one] = modules[..] {
        return Ok(Named::At(one.path.clone(), true));
    }
    let folders = folders(files, name);
    match &folders[..] {
        [one] => return Ok(Named::At(one.clone(), true)),
        [] => {}
        _ => return Err(format!("`{name}` could be several: {}", folders.join(", "))),
    }
    let found = places(files, name)?;
    match &found[..] {
        [one] => Ok(match &one.what {
            What::Named { full, .. } | What::Clause { full, .. } => {
                Named::Declared(full.clone(), one.path.clone())
            }
            _ => Named::At(one.path.clone(), true),
        }),
        _ => Err(format!("`{name}` could be several")),
    }
}

/// The folders whose modules are `name.…`.
fn folders(files: &[SourceFile], name: &str) -> Vec<String> {
    let below = format!("{name}.");
    let mut out: Vec<String> = (files.iter().filter(|f| f.module.starts_with(&below)))
        .filter_map(|f| {
            let rest = f.module.trim_end_matches(".test").strip_prefix(&below)?;
            let up = rest.split('.').count();
            let folder = Path::new(&f.path).ancestors().nth(up)?;
            Some(shown(folder))
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The path the module `to` has in the package of `old`: a file beside the
/// others, or a folder for a folder.
fn path_for(old: &str, to: &str) -> Result<String, String> {
    let root = root_of(Path::new(old));
    let source = match root.join("kavach.toml").is_file() {
        true => Layout::of(&root)?.source,
        false => root,
    };
    let path = source.join(to.replace('.', "/"));
    let end = if Path::new(old).is_dir() { "" } else { ".kav" };
    Ok(format!("{}{end}", shown(&path)))
}
