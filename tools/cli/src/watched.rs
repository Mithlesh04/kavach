// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach run --watch` and `--hot` look at (spec 10.5), and what
//! changed: the files the program is built from (its source, its
//! `kavach.toml`, the files it embeds), and the files inside the project
//! it read while it ran, as the interpreter and native code note them
//! (`kavach_runtime_core::reads`). Paths are shown from the project's
//! root.

use kavach_driver::Layout;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

type Times = BTreeMap<PathBuf, SystemTime>;

/// The files watched for one run, and when each last changed.
pub(crate) struct Looker {
    /// The project's root, or the one file's folder: paths are shown from
    /// it, and only files read inside it are watched.
    home: PathBuf,
    /// The source folders and files, `kavach.toml` and the embedded files.
    build: Vec<PathBuf>,
    /// Where the project's source folder ends, when one is in `build`.
    layout: Option<Layout>,
    /// The log a program run as a child writes its reads to; `None` for
    /// one run in this process.
    log: Option<PathBuf>,
    read: Vec<PathBuf>,
    seen_build: Times,
    seen_read: Times,
}

/// The files that changed, as shown, and whether one was only read by the
/// program, not built from.
#[derive(Default)]
pub(crate) struct Changes {
    pub names: Vec<String>,
    pub read: bool,
}

impl Changes {
    /// Adds `more`, which came later.
    pub(crate) fn add(&mut self, more: Changes) {
        for n in more.names {
            if !self.names.contains(&n) {
                self.names.push(n);
            }
        }
        self.read |= more.read;
    }

    /// "a.kav", "a.kav and b.png", "a.kav, b.png and c.ttf".
    pub(crate) fn shown(&self) -> String {
        match self.names.split_last() {
            None => String::new(),
            Some((last, [])) => last.clone(),
            Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        }
    }
}

impl Looker {
    /// For a first run, built from `build`.
    pub(crate) fn new(home: PathBuf, build: Vec<PathBuf>, log: Option<PathBuf>) -> Self {
        let mut looker = Looker {
            home,
            build: Vec::new(),
            layout: None,
            log,
            read: Vec::new(),
            seen_build: Times::new(),
            seen_read: Times::new(),
        };
        looker.restart(build);
        looker
    }

    /// For a new run: the files it is built from now, and none read yet.
    pub(crate) fn restart(&mut self, build: Vec<PathBuf>) {
        let full = |p: PathBuf| std::path::absolute(&p).unwrap_or(p);
        self.build = build.into_iter().map(full).collect();
        self.layout = (self.build.iter()).find_map(|p| {
            let root = p.ancestors().find(|d| d.join("kavach.toml").is_file())?;
            Layout::of(root).ok().filter(|l| l.source == *p)
        });
        self.seen_build = self.built();
        self.read.clear();
        self.seen_read.clear();
        match &self.log {
            Some(log) => {
                let _ = std::fs::write(log, "");
            }
            None => kavach_runtime_core::reads::reset(),
        }
    }

    /// The files that changed since the last look, if any did.
    pub(crate) fn poll(&mut self) -> Option<Changes> {
        let now_build = self.built();
        let now_read = times(&self.read, false);
        // Read after looking: a file the program writes is noted as its
        // own before it is written, so a write seen above is known here.
        let reads = self.reads();
        let mut changed: Vec<&PathBuf> = Vec::new();
        for (p, t) in &now_build {
            if self.seen_build.get(p) != Some(t) {
                changed.push(p);
            }
        }
        changed.extend(
            self.seen_build
                .keys()
                .filter(|p| !now_build.contains_key(*p)),
        );
        let built = changed.len();
        for (p, t) in &self.seen_read {
            let still = reads.contains(p) && !now_build.contains_key(p);
            if still && now_read.get(p) != Some(t) {
                changed.push(p);
            }
        }
        let mut out = Changes::default();
        for p in &changed {
            let name = shown(p, &self.home);
            if !out.names.contains(&name) {
                out.names.push(name);
            }
        }
        out.read = changed.len() > built;
        self.seen_build = now_build;
        self.seen_read = now_read;
        self.read = reads;
        (!out.names.is_empty()).then_some(out)
    }

    /// When each file the program is built from last changed.
    fn built(&self) -> Times {
        let Some(layout) = &self.layout else {
            return times(&self.build, true);
        };
        let mut others = self.build.clone();
        others.retain(|p| *p != layout.source);
        let mut out = times(&others, true);
        out.extend(times(&layout.sources(), false));
        out
    }

    /// The files inside the project the program read and kept for itself.
    fn reads(&self) -> Vec<PathBuf> {
        let all = match &self.log {
            Some(log) => kavach_runtime_core::reads::from_log(
                &std::fs::read_to_string(log).unwrap_or_default(),
            ),
            None => kavach_runtime_core::reads::watched(),
        };
        let inside = |p: &PathBuf| from_home(p, &self.home).is_some();
        all.into_iter().filter(inside).collect()
    }
}

/// The project's root, the folder with `kavach.toml` above `file` (or
/// above the current folder); else the file's own folder.
pub(crate) fn home(file: Option<&str>) -> PathBuf {
    let here = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let start = match file {
        Some(f) => std::path::absolute(f)
            .ok()
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or(here),
        None => here,
    };
    (start.ancestors())
        .find(|d| d.join("kavach.toml").is_file())
        .map_or(start.clone(), Path::to_path_buf)
}

/// `p` from `home`, if it is inside it, as written or as the system
/// names both.
fn from_home(p: &Path, home: &Path) -> Option<PathBuf> {
    if let Ok(rest) = p.strip_prefix(home) {
        return Some(rest.to_path_buf());
    }
    let real = |p: &Path| {
        let full = std::fs::canonicalize(p).ok()?;
        let text = full.display().to_string();
        Some(PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text)))
    };
    // A file removed has no real path: its folder has.
    let real_p = real(p).or_else(|| Some(real(p.parent()?)?.join(p.file_name()?)))?;
    real_p.strip_prefix(real(home)?).ok().map(Path::to_path_buf)
}

/// `p` as a message shows it: from the project's root, with `/`.
pub(crate) fn shown(p: &Path, home: &Path) -> String {
    let rest = from_home(p, home).unwrap_or_else(|| p.to_path_buf());
    rest.to_string_lossy().replace('\\', "/")
}

/// When each file last changed: in `paths`' folders, the `.kav` files
/// and `kavach.toml` when `folders`.
fn times(paths: &[PathBuf], folders: bool) -> Times {
    let mut out = Times::new();
    for p in paths {
        add(p, folders, &mut out);
    }
    out
}

fn add(p: &Path, folders: bool, out: &mut Times) {
    if folders && p.is_dir() {
        let Ok(entries) = std::fs::read_dir(p) else {
            return;
        };
        for e in entries.flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            let folder = path.is_dir() && !name.starts_with('.');
            if folder || name.ends_with(".kav") || name == "kavach.toml" {
                add(&path, folders, out);
            }
        }
        return;
    }
    if let Ok(t) = std::fs::metadata(p).and_then(|m| m.modified()) {
        out.insert(p.to_path_buf(), t);
    }
}

#[cfg(test)]
mod tests {
    use super::Changes;

    #[test]
    fn changed_files_are_listed_in_plain_english() {
        let list = |names: &[&str]| Changes {
            names: names.iter().map(|n| n.to_string()).collect(),
            read: false,
        };
        assert_eq!(list(&["a.kav"]).shown(), "a.kav");
        assert_eq!(list(&["a.kav", "b.png"]).shown(), "a.kav and b.png");
        assert_eq!(list(&["a", "b", "c"]).shown(), "a, b and c");
    }
}
