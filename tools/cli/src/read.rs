// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach read` and `kavach count` (spec 13.13): parts of a program,
//! named by place.

use kavach_ai::SourceFile;
use std::path::Path;
use std::process::ExitCode;

pub(crate) fn read(asked: &[&str]) -> ExitCode {
    crate::context::answer(files().and_then(|f| kavach_ai::read(&f, asked)))
}

pub(crate) fn count(asked: &[&str]) -> ExitCode {
    crate::context::answer(files().and_then(|f| kavach_ai::count(&f, asked)))
}

/// The files places are looked for in: those of the project and of its
/// workspace's members; in no project, those of the current folder.
fn files() -> Result<Vec<SourceFile>, String> {
    let here = std::env::current_dir().unwrap_or_default();
    let Some(root) = crate::project::root() else {
        let entries = std::fs::read_dir(".").into_iter().flatten().flatten();
        let mut names: Vec<String> = (entries.map(|e| e.file_name().to_string_lossy().to_string()))
            .filter(|n| n.ends_with(".kav"))
            .collect();
        names.sort();
        let file = |path: String| SourceFile {
            module: path.trim_end_matches(".kav").to_string(),
            path,
        };
        return Ok(names.into_iter().map(file).collect());
    };
    let mut roots = vec![root.clone()];
    roots.extend(kavach_driver::workspace::members(&root)?);
    let mut out = Vec::new();
    for root in roots {
        let layout = crate::project::layout(&root);
        for f in layout.files() {
            let test = match f.to_string_lossy().ends_with(".test.kav") {
                true => ".test",
                false => "",
            };
            out.push(SourceFile {
                module: format!("{}{test}", layout.module_of(&f)),
                path: kavach_ai::shown(&from_here(&f, &here)),
            });
        }
    }
    Ok(out)
}

/// `path` from the folder `here`, when it is in it.
fn from_here(path: &Path, here: &Path) -> std::path::PathBuf {
    path.strip_prefix(here).unwrap_or(path).to_path_buf()
}
