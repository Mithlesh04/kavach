// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files a move or a delete takes (spec 13.13): only the project's
//! own, with the tests beside a module and its found cases.

use super::Refused;
use super::saved::Swap;
use kavach_driver::{Layout, real_path};
use std::path::{Path, PathBuf};

pub(super) fn refuse<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused::Asked(why.into()))
}

/// Every file at or below `path`.
pub(super) fn all_files(path: &Path) -> Vec<PathBuf> {
    if !path.is_dir() {
        return vec![path.to_path_buf()];
    }
    let entries = std::fs::read_dir(path).into_iter().flatten().flatten();
    let mut entries: Vec<PathBuf> = entries.map(|e| e.path()).collect();
    entries.sort();
    entries.iter().flat_map(|p| all_files(p)).collect()
}

/// Why the file or folder at `real`, shown as `shown`, isn't one of the
/// project's own that may be moved or deleted.
pub(super) fn not_own(top: &Path, real: &Path, shown: &str) -> Result<(), Refused> {
    let Ok(below) = real.strip_prefix(top) else {
        return refuse(format!(
            "{shown} is outside the project: only its own files are changed"
        ));
    };
    let kept = |n: &std::ffi::OsStr| {
        let n = n.to_string_lossy();
        n.starts_with('.') || ["kavach_modules", "kavach.toml", "kavach.lock"].contains(&&*n)
    };
    if below.as_os_str().is_empty() || below.iter().any(kept) {
        return refuse(format!(
            "{shown} isn't changed this way: settings, dependencies and hidden files are left alone"
        ));
    }
    Ok(())
}

/// Refused when what is at `real` holds what its project's layout names,
/// or a package.
pub(super) fn holds_more(real: &Path, layout: Option<&Layout>, shown: &str) -> Result<(), Refused> {
    let files = all_files(real);
    if files.iter().any(|f| f.ends_with("kavach.toml")) {
        return refuse(format!(
            "{shown} holds a package (a `kavach.toml`): other packages name it by its folder, so move or delete it by hand"
        ));
    }
    let Some(layout) = layout else {
        return Ok(());
    };
    let folder = [&layout.source, &layout.tests]
        .into_iter()
        .any(|f| f.starts_with(real));
    let file = [&layout.main, &layout.lib]
        .into_iter()
        .find(|f| files.contains(f));
    match (folder, file) {
        (true, _) => refuse(format!(
            "{shown} holds the project's source or tests: `[layout]` in `kavach.toml` names those folders (spec 10.3)"
        )),
        (_, Some(f)) => refuse(format!(
            "{} is the file the program or library starts at: `[layout]` in `kavach.toml` names it (spec 10.3)",
            layout.shown(f)
        )),
        _ => Ok(()),
    }
}

/// The test file beside the module at `path`: `orders.test.kav`.
pub(super) fn test_beside(path: &Path) -> Option<PathBuf> {
    let test = path.with_extension("test.kav");
    (!is_test(path) && path.extension().is_some_and(|x| x == "kav")).then_some(test)
}

pub(super) fn is_test(path: &Path) -> bool {
    path.to_string_lossy().ends_with(".test.kav")
}

pub(super) fn read(path: &Path) -> Result<String, Refused> {
    std::fs::read_to_string(path)
        .map_err(|e| Refused::Asked(format!("can't read {}: {e}", shown(path))))
}

/// `path` from the current folder when it is below it, with `/`.
pub(super) fn shown(path: &Path) -> String {
    let here = real_path(Path::new("."));
    let real = real_path(path);
    let below = real.strip_prefix(&here).unwrap_or(&real);
    let text = below.to_string_lossy().replace('\\', "/");
    text.trim_start_matches("//?/").to_string()
}

/// The found cases (spec 11.4) of the declaration `name`, out of the file
/// for the module at `from` and into the one for that at `to`.
pub(super) fn moved_found(
    layout: &Layout,
    from: &str,
    to: &str,
    name: &str,
) -> Result<Vec<Swap>, Refused> {
    let full = |p: &str| std::path::absolute(p).unwrap_or_else(|_| p.into());
    let (old, new) = (layout.found_file(&full(from)), layout.found_file(&full(to)));
    if !old.is_file() || old == new {
        return Ok(Vec::new());
    }
    let of_it = |line: &&str| {
        let rest = line.strip_prefix(name);
        rest.is_some_and(|r| r.starts_with(['(', '.']))
    };
    let text = read(&old)?;
    let (go, stay): (Vec<&str>, Vec<&str>) = text.lines().partition(of_it);
    if go.is_empty() {
        return Ok(Vec::new());
    }
    let is_note = |l: &&str| l.starts_with("//") || l.trim().is_empty();
    let joined = |lines: &[&str]| lines.iter().map(|l| format!("{l}\n")).collect::<String>();
    let there = new.is_file().then(|| read(&new)).transpose()?;
    let notes: Vec<&str> = text.lines().filter(|l| is_note(l)).collect();
    let first = there.clone().unwrap_or_else(|| joined(&notes));
    Ok(vec![
        Swap {
            path: old,
            before: Some(text.clone()),
            after: (!stay.iter().all(is_note)).then(|| joined(&stay)),
        },
        Swap {
            path: new,
            before: there,
            after: Some(first + &joined(&go)),
        },
    ])
}
