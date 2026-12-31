// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files places are looked for in (spec 13.13).

use kavach_driver::Layout;
use std::path::{Path, PathBuf};

/// A file places are looked for in.
#[derive(Clone, Debug)]
pub struct SourceFile {
    /// `billing.invoice`; `billing.invoice.test` for a test file.
    pub module: String,
    /// As shown: from the current folder, with `/`.
    pub path: String,
}

impl SourceFile {
    /// The file at `path`, in no project: its module is its name.
    fn alone(path: &str) -> SourceFile {
        let name = path.rsplit('/').next().unwrap_or(path);
        SourceFile {
            module: name.trim_end_matches(".kav").to_string(),
            path: path.to_string(),
        }
    }
}

/// The files of the project of `file`, or of the current folder, and of its
/// workspace's members; in no project `file` alone, or the current folder's.
pub fn files(file: Option<&str>) -> Result<Vec<SourceFile>, String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let full = match file {
        Some(f) => std::path::absolute(f).map_err(|e| format!("can't read {f}: {e}"))?,
        None => here.clone(),
    };
    let root = full.ancestors().find(|d| d.join("kavach.toml").is_file());
    let Some(root) = root else {
        if let Some(f) = file {
            return Ok(vec![SourceFile::alone(&shown(Path::new(f)))]);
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
    for root in roots {
        // `kavach check` says what is wrong with a `[layout]`.
        let layout = Layout::of(&root).unwrap_or_else(|_| Layout::usual(&root));
        for f in layout.files() {
            let test = match f.to_string_lossy().ends_with(".test.kav") {
                true => ".test",
                false => "",
            };
            let from_here: PathBuf = f.strip_prefix(&here).unwrap_or(&f).to_path_buf();
            out.push(SourceFile {
                module: format!("{}{test}", layout.module_of(&f)),
                path: shown(&from_here),
            });
        }
    }
    // A file beside the project's source folder is a program of its own.
    if let Some(f) = file {
        let given = shown(Path::new(f));
        let known = |o: &SourceFile| std::path::absolute(&o.path).is_ok_and(|p| p == full);
        if !out.iter().any(known) {
            return Ok(vec![SourceFile::alone(&given)]);
        }
    }
    Ok(out)
}

/// `path` with `/` between folders, and no `./` before it.
pub(crate) fn shown(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("./").unwrap_or(&text).to_string()
}
