// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files places are looked for in (spec 13.13).

use kavach_driver::Layout;
use kavach_lsp::each;
use std::path::{Path, PathBuf};

/// How many files are read at once.
pub(crate) const FILES: usize = 16;

/// A file places are looked for in.
#[derive(Clone, Debug)]
pub struct SourceFile {
    /// `billing.invoice`; `billing.invoice.test` for a test file.
    pub module: String,
    /// As shown: from the current folder, with `/`.
    pub path: String,
    /// Whether it is of the package the current folder is in, whose names
    /// win over those of the workspace's others.
    pub here: bool,
}

/// Keeps what is of the package the current folder is in, when `all` has
/// several and some are.
pub(crate) fn prefer_here<T>(all: &mut Vec<T>, here: impl Fn(&T) -> bool) {
    if all.len() > 1 && all.iter().any(&here) {
        all.retain(here);
    }
}

impl SourceFile {
    /// The file at `path`, in no project: its module is its name.
    pub(crate) fn alone(path: &str) -> SourceFile {
        let name = path.rsplit('/').next().unwrap_or(path);
        SourceFile {
            module: name.trim_end_matches(".kav").to_string(),
            path: path.to_string(),
            here: true,
        }
    }
}

/// The files of the project of `file`, or of the current folder, and of its
/// workspace's members; in no project `file` alone, or the current folder's.
/// A library's root has its package's name, as in `use shapes`.
/// `file` may be a folder too: in no project, every file in it.
pub fn files(file: Option<&str>) -> Result<Vec<SourceFile>, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let full = match file {
        Some(f) => std::path::absolute(f).map_err(|e| format!("can't read {f}: {e}"))?,
        None => here.clone(),
    };
    let root = full.ancestors().find(|d| d.join("kavach.toml").is_file());
    let Some(root) = root else {
        if let Some(f) = file.map(Path::new) {
            if f.is_dir() {
                let mut all = Vec::new();
                walk(f, &mut all);
                return Ok(all.iter().map(|p| SourceFile::alone(&shown(p))).collect());
            }
            return Ok(vec![SourceFile::alone(&shown(f))]);
        }
        let entries = std::fs::read_dir(".").into_iter().flatten().flatten();
        let mut names: Vec<String> = (entries.map(|e| e.file_name().to_string_lossy().to_string()))
            .filter(|n| n.ends_with(".kav"))
            .collect();
        names.sort();
        return Ok(names.iter().map(|n| SourceFile::alone(n)).collect());
    };
    let home = kavach_driver::workspace::home(root);
    let mut roots = vec![home.clone()];
    roots.extend(kavach_driver::workspace::members(&home)?);
    if !roots.iter().any(|r| r == root) {
        roots.push(root.to_path_buf());
    }
    let mut out: Vec<SourceFile> = Vec::new();
    let mine = here.ancestors().find(|d| d.join("kavach.toml").is_file());
    let of_root = |root: &PathBuf| -> Result<Vec<SourceFile>, String> {
        let is_mine = mine.is_some_and(|m| m == root);
        let layout = Layout::of(root)?;
        let name = kavach_driver::deps::own_name(root);
        let mut out = Vec::new();
        for f in layout.files() {
            let test = match f.to_string_lossy().ends_with(".test.kav") {
                true => ".test",
                false => "",
            };
            let module = match &name {
                Some(name) if f == layout.lib => name.clone(),
                _ => layout.module_of(&f),
            };
            out.push(SourceFile {
                module: format!("{module}{test}"),
                path: shown(&from_here(&f, &here)),
                here: is_mine,
            });
        }
        Ok(out)
    };
    for found in each(&roots, FILES, of_root) {
        out.extend(found?);
    }
    // A file beside the project's source folder is a program of its own.
    if let Some(f) = file.filter(|_| !full.is_dir()) {
        let given = shown(Path::new(f));
        let known = |o: &SourceFile| std::path::absolute(&o.path).is_ok_and(|p| p == full);
        if !out.iter().any(known) {
            return Ok(vec![SourceFile::alone(&given)]);
        }
    }
    Ok(out)
}

/// `path` from the folder `here`, up with `..` where it must.
fn from_here(path: &Path, here: &Path) -> PathBuf {
    for (up, folder) in here.ancestors().enumerate() {
        // Nothing in common but the drive: the path itself says more.
        if let Ok(rest) = path.strip_prefix(folder)
            && (up == 0 || folder.parent().is_some())
        {
            return Path::new(&"../".repeat(up)).join(rest);
        }
    }
    path.to_path_buf()
}

/// `path` with `/` between folders, and no `./` before it.
pub(crate) fn shown(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("./").unwrap_or(&text).to_string()
}

/// Every `.kav` file under `folder`, in order; hidden folders are left out.
pub(crate) fn walk(folder: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut entries: Vec<PathBuf> = entries.map(|e| e.path()).collect();
    entries.sort();
    for p in entries {
        let hidden = (p.file_name()).is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if p.is_dir() && !hidden {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "kav") {
            out.push(p);
        }
    }
}
