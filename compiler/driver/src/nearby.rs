// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The packages a command that changes code looks at together (spec 13.5):
//! a project's workspace, and the packages of its folder that a `path`
//! dependency joins to it, which `[workspace]` need not list.

use crate::workspace::{home, members};
use crate::{Layout, lock_file::plain};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The folders of these packages for the project at `project`. The first
/// is the outermost, which holds all the others.
pub fn together(project: &Path) -> Result<Vec<PathBuf>, String> {
    let mut links = Links::default();
    let mut top = home(project);
    let mut all = vec![top.clone()];
    all.extend(members(&top)?);
    if !all.iter().any(|r| r == project) {
        all.push(project.to_path_buf());
    }
    // Outwards: a project this one is a part of.
    let dirs: Vec<PathBuf> = top.ancestors().skip(1).map(Path::to_path_buf).collect();
    for dir in dirs.iter().filter(|d| d.join("kavach.toml").is_file()) {
        let mut group = vec![dir.clone()];
        group.extend(members(dir).unwrap_or_default());
        if links.join(&group, &all) {
            top.clone_from(dir);
            group.extend(std::mem::take(&mut all));
            all = group;
        }
    }
    // Inwards: packages that use these, or that these use.
    let mut inner = Vec::new();
    packages_below(&top, &mut inner);
    inner.retain(|p| !all.contains(p));
    while let Some(i) = inner
        .iter()
        .position(|p| links.join(std::slice::from_ref(p), &all))
    {
        all.push(inner.remove(i));
    }
    Ok(all)
}

/// The outermost folder of [`together`].
pub fn top(project: &Path) -> PathBuf {
    let all = together(project).unwrap_or_default();
    (all.into_iter().next()).unwrap_or_else(|| home(project))
}

/// The real path of each package asked for, and of those its `path`
/// dependencies name.
#[derive(Default)]
struct Links(HashMap<PathBuf, (PathBuf, HashSet<PathBuf>)>);

impl Links {
    fn of(&mut self, root: &Path) -> &(PathBuf, HashSet<PathBuf>) {
        self.0.entry(root.to_path_buf()).or_insert_with(|| {
            let real = |p: &Path| std::fs::canonicalize(p).map(|p| plain(&p)).ok();
            let table = (std::fs::read_to_string(root.join("kavach.toml")).ok())
                .and_then(|t| t.parse::<toml::Table>().ok())
                .unwrap_or_default();
            let named = (table.get("dependencies").and_then(|d| d.as_table()))
                .into_iter()
                .flat_map(|d| d.values())
                .filter_map(|d| real(&root.join(d.get("path")?.as_str()?)))
                .collect();
            (real(root).unwrap_or_else(|| root.to_path_buf()), named)
        })
    }

    /// Whether a package of `a` depends on one of `b`, or the other way.
    fn join(&mut self, a: &[PathBuf], b: &[PathBuf]) -> bool {
        a.iter().any(|x| {
            let (x, uses) = self.of(x).clone();
            b.iter().any(|y| {
                let (y, used) = self.of(y);
                uses.contains(y) || used.contains(&x)
            })
        })
    }
}

/// The folders below `dir` with a `kavach.toml`. Left out are those with no
/// package to change: a package's sources and tests, fetched
/// packages, build output and hidden folders.
fn packages_below(dir: &Path, out: &mut Vec<PathBuf>) {
    let own = (dir.join("kavach.toml").is_file())
        .then(|| Layout::of(dir).ok())
        .flatten();
    let mut names: Vec<PathBuf> = (std::fs::read_dir(dir).into_iter().flatten().flatten())
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            !name.starts_with('.')
                && !matches!(&*name, "kavach_modules" | "node_modules" | "target")
        })
        .map(|e| e.path())
        .filter(|p| {
            !own.as_ref()
                .is_some_and(|l| *p == l.source || *p == l.tests)
        })
        .collect();
    names.sort();
    for path in names {
        if path.join("kavach.toml").is_file() {
            out.push(path.clone());
        }
        packages_below(&path, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_dependency_joins_the_packages_of_one_folder() {
        let top = std::env::temp_dir().join(format!("kavach-nearby-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        let package = |dir: &str, needs: &[&str]| {
            let dir = top.join(dir);
            std::fs::create_dir_all(&dir).unwrap();
            let needs: Vec<String> = (needs.iter().enumerate())
                .map(|(i, p)| format!("d{i} = {{ path = \"{p}\" }}\n"))
                .collect();
            let text = format!(
                "[package]\nname = \"p\"\n[dependencies]\n{}",
                needs.concat()
            );
            std::fs::write(dir.join("kavach.toml"), text).unwrap();
        };
        package("ui", &[]);
        package("ui/media", &[".."]);
        package("ui/media/sample", &[".."]);
        package("ui/alone", &[]);
        package("ui/kavach_modules/copy", &["../.."]);
        package("ui/src/inner", &["../.."]);
        package("beside", &["../ui"]);
        let (ui, media) = (top.join("ui"), top.join("ui").join("media"));
        let all = vec![ui.clone(), media.clone(), media.join("sample")];
        assert_eq!(together(&ui).unwrap(), all);
        // From within, the outermost is still the first.
        let mut from_media = together(&media).unwrap();
        assert_eq!(from_media[0], ui);
        from_media.sort();
        assert_eq!(from_media, all);
        assert_eq!(super::top(&media.join("sample")), ui);
        let alone = ui.join("alone");
        assert_eq!(together(&alone).unwrap(), vec![alone]);
        let _ = std::fs::remove_dir_all(&top);
    }
}
