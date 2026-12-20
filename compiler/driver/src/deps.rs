// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Dependencies (spec 10.12): other Kavach packages a project uses, from a
//! folder (`path`) or a git repository (`git`, with a `tag`, `branch` or
//! `rev`). `kavach.lock` records the exact commit of each git dependency
//! and a sum of its files (`dep_sums`), so every build uses the same code
//! and refuses a copy changed after it was fetched; fetched repositories
//! are kept in `kavach_modules/<name>/` of the project, or of its
//! workspace (spec 10.14). Only fetching (`resolve` with `fetch`) uses the
//! network; compiling reads the lock and the folders.

use crate::dep_asked::{Above, Asked, From};
use crate::dep_sums;
use crate::fetch_checks::{is_commit, is_device_name, is_folder, unsafe_url};
use crate::git_fetch::{checkout, commit_of};
use crate::layout::Layout;
use crate::lock_file::{Locked, lock_text, plain, read_lock};
use crate::project::Source;
use crate::toml_places::{dependency, place as toml_place};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// A dependency as `kavach.toml` declares it.
struct Dep {
    name: String,
    from: From,
    allow_unsafe: bool,
    /// The capabilities its entry grants (`can`).
    can: Vec<String>,
}

/// A dependency found: its name, its folder, and whether it may use
/// `unsafe` (its own `unsafe = true`, allowed by the package using it).
#[derive(Clone, Debug)]
pub struct Package {
    pub name: String,
    pub root: PathBuf,
    pub allow_unsafe: bool,
    /// The capabilities it may use: what its entry grants, and for a
    /// dependency of a dependency no more than that one was granted.
    pub granted: Vec<String>,
    /// Its own `[capabilities] default`; `None` when left out (spec 8.1).
    pub defaults: Option<Vec<String>>,
    /// The repository, commit and sum of its files, for a git dependency.
    pub(crate) git: Option<Locked>,
}

/// Whether `name` can be used as a module name: `use name`.
fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn read_toml(root: &Path) -> Result<toml::Table, String> {
    let file = root.join("kavach.toml");
    let text = std::fs::read_to_string(&file)
        .map_err(|e| format!("can't read {}: {e}", file.display()))?;
    text.parse::<toml::Table>()
        .map_err(|e| format!("{}: {e}", file.display()))
}

/// The `[package] name` of the project at `root`, when it can name a
/// module: inside its own project too, a library's root module has that
/// name (spec 10.12).
pub(crate) fn own_name(root: &Path) -> Option<String> {
    let table = read_toml(root).ok()?;
    let name = table.get("package")?.get("name")?.as_str()?;
    is_name(name).then(|| name.to_string())
}

/// A library's root module has the package's name, so another module of
/// the package may not have it too: `use shop` would name either (spec
/// 10.12).
fn own_module(layout: &Layout) -> Result<(), String> {
    let Some(name) = own_name(&layout.root).filter(|_| layout.lib.is_file()) else {
        return Ok(());
    };
    let other = layout.source.join(format!("{name}.kav"));
    if other == layout.lib || !other.is_file() {
        return Ok(());
    }
    Err(format!(
        "`use {name}` names two modules: the package's `{}` and `{}`: rename one of them (spec 10.12){}",
        layout.shown(&layout.lib),
        layout.shown(&other),
        toml_place(&layout.root, "package", "name").unwrap_or_default()
    ))
}

/// The keys a dependency's entry may have (spec 10.11).
const ENTRY_KEYS: [&str; 8] = [
    "path", "git", "tag", "branch", "rev", "dir", "can", "unsafe",
];

/// The dependencies `root/kavach.toml` declares.
fn declared(root: &Path) -> Result<Vec<Dep>, String> {
    let table = read_toml(root)?;
    let Some(deps) = table.get("dependencies").and_then(|d| d.as_table()) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (name, entry) in deps {
        // What is wrong, shown at `key` of the entry or at the entry.
        let wrong_at = |key: Option<&str>, why: &str| {
            format!(
                "dependency `{name}` in {}: {why}{}",
                root.join("kavach.toml").display(),
                dependency(root, name, key)
            )
        };
        let wrong = |why: &str| wrong_at(None, why);
        if !is_name(name) {
            return Err(wrong(
                "its name is used as a module name: lowercase letters, digits and `_`",
            ));
        }
        if is_device_name(name) {
            return Err(wrong(
                "Windows keeps this name for a device, so it can't be a folder",
            ));
        }
        let Some(t) = entry.as_table() else {
            return Err(wrong(
                "there is no package registry yet: give a `path` or `git` (spec 10.12)",
            ));
        };
        if let Some(key) = t.keys().find(|k| !ENTRY_KEYS.contains(&k.as_str())) {
            let known = ENTRY_KEYS.map(|k| format!("`{k}`")).join(", ");
            return Err(wrong_at(
                Some(key),
                &format!("an entry has no key `{key}`: its keys are {known} (spec 10.11)"),
            ));
        }
        let text = |key: &str| t.get(key).and_then(|v| v.as_str()).map(str::to_string);
        let from = match (text("path"), text("git")) {
            (Some(p), None) => From::Path(root.join(p)),
            (None, Some(url)) => {
                let wants: Vec<(String, String)> = ["tag", "branch", "rev"]
                    .iter()
                    .filter_map(|k| text(k).map(|v| (k.to_string(), v)))
                    .collect();
                if wants.len() > 1 {
                    return Err(wrong("give at most one of `tag`, `branch` and `rev`"));
                }
                if let Some(why) = unsafe_url(&url) {
                    return Err(wrong_at(
                        Some("git"),
                        &format!("can't fetch `{url}`: {why}"),
                    ));
                }
                if let Some((kind, v)) = wants.first() {
                    let bad = if kind == "rev" {
                        !is_commit(v)
                    } else {
                        v.starts_with('-') || v.chars().any(char::is_control)
                    };
                    if bad {
                        return Err(wrong_at(
                            Some(kind.as_str()),
                            &format!("`{kind} = \"{v}\"` is not a {kind} name"),
                        ));
                    }
                }
                let dir = text("dir");
                if let Some(d) = &dir
                    && (d.starts_with('/')
                        || d.starts_with('-')
                        || d.contains('\\')
                        || d.split('/').any(|p| p == ".." || is_device_name(p)))
                {
                    return Err(wrong_at(
                        Some("dir"),
                        &format!(
                            "`dir = \"{d}\"` must be a folder inside the repository, written with `/`"
                        ),
                    ));
                }
                From::Git(url, wants.into_iter().next(), dir)
            }
            _ => return Err(wrong("give either `path` or `git`")),
        };
        let allow_unsafe = t.get("unsafe").and_then(|v| v.as_bool()).unwrap_or(false);
        let can: Vec<String> = match t.get("can") {
            None => Vec::new(),
            Some(toml::Value::Array(items)) => items
                .iter()
                .map(|v| v.as_str().map(str::to_string))
                .collect::<Option<_>>()
                .ok_or_else(|| {
                    wrong_at(
                        Some("can"),
                        "`can` lists capability names as text, such as `can = [\"Net\"]`",
                    )
                })?,
            Some(_) => {
                return Err(wrong_at(
                    Some("can"),
                    "`can` is a list, such as `can = [\"Net\"]`",
                ));
            }
        };
        if let Some(bad) = can.iter().find(|c| {
            !kavach_resolver::CAPABILITIES.contains(&c.as_str())
                && !crate::grants::NARROW.contains(&c.as_str())
        }) {
            let known = kavach_resolver::CAPABILITIES.join(", ");
            return Err(wrong_at(
                Some("can"),
                &format!(
                    "`{bad}` in `can` is not a capability: they are {known}, and `Fs.read` or `Fs.write` for part of `Fs` (spec 8.1)"
                ),
            ));
        }
        out.push(Dep {
            name: name.clone(),
            from,
            allow_unsafe,
            can,
        });
    }
    Ok(out)
}

/// Every dependency of the project at `top`, its dependencies' too, each
/// once. With `fetch`, git dependencies missing from the lock or the
/// folder are fetched and `kavach.lock` is written; without, they must
/// be there already.
pub fn resolve(top: &Path, fetch: bool) -> Result<Vec<Package>, String> {
    let top = &plain(&std::fs::canonicalize(top).unwrap_or_else(|_| top.to_path_buf()));
    // A workspace keeps one lock and one `kavach_modules/` (spec 10.14).
    let home = &crate::workspace::home(top);
    let locked = read_lock(home);
    let layout = Layout::of(top)?;
    let mut found: Vec<Package> = Vec::new();
    let mut asked: Vec<Asked> = Vec::new();
    // Each with the folder that names it, and what that one was granted
    // (`None` for the project itself, which may use anything). The
    // project's own come first: its entry decides for a package that a
    // dependency names too.
    let mut queue: VecDeque<(PathBuf, Dep, Option<Above>)> = declared(top)?
        .into_iter()
        .map(|d| (top.to_path_buf(), d, None))
        .collect();
    while let Some((from_root, dep, above)) = queue.pop_front() {
        let granted: Vec<String> = match &above {
            None => dep.can.clone(),
            Some(a) => dep
                .can
                .iter()
                .flat_map(|c| crate::grants::meet(c, &a.granted))
                .collect(),
        };
        let fetched = from_root.starts_with(home.join("kavach_modules"));
        if let From::Git(url, ..) = &dep.from {
            if fetched && is_folder(url) {
                return Err(format!(
                    "dependency `{}` of {} comes from a folder ({url}): a fetched package can't name one (spec 10.12)",
                    dep.name,
                    from_root.display()
                ));
            }
            if let Some(first) = asked.iter().find(|a| a.name == dep.name) {
                let by = above.as_ref().map_or("", |a| a.name.as_str());
                first.again(&dep.from, by).map_err(|why| {
                    let place = toml_place(top, "dependencies", &dep.name);
                    format!("{why}{}", place.unwrap_or_default())
                })?;
                continue;
            }
        }
        let (root, git) = match &dep.from {
            From::Path(p) => (
                plain(&std::fs::canonicalize(p).map_err(|_| {
                    format!("dependency `{}`: no folder {}", dep.name, p.display())
                })?),
                None,
            ),
            From::Git(url, want, dir) => {
                let (commit, sum) = match locked.get(&dep.name) {
                    Some(l) if l.url == *url => (l.commit.clone(), Some(l.sha256.as_str())),
                    _ if fetch => (commit_of(url, want)?, None),
                    _ => {
                        return Err(format!(
                            "dependency `{}` is not in kavach.lock: run `kavach update`",
                            dep.name
                        ));
                    }
                };
                // Not in the lock yet: a copy already there is fetched
                // again, once, so its sum is the repository's.
                let fresh = sum.is_none() && !found.iter().any(|p| p.name == dep.name);
                let fetched = checkout(home, &dep.name, url, &commit, fetch, fresh)?;
                let sha256 = dep_sums::check(home, &dep.name, &fetched, sum)?;
                let root = match dir {
                    Some(d) => fetched.join(d),
                    None => fetched,
                };
                if !root.join("kavach.toml").is_file() {
                    return Err(format!(
                        "dependency `{}`: {url} has no package at `{}`",
                        dep.name,
                        dir.as_deref().unwrap_or(".")
                    ));
                }
                let lock = Locked {
                    url: url.clone(),
                    commit,
                    sha256,
                };
                (root, Some(lock))
            }
        };
        // A fetched package reads nothing outside its own folder.
        if fetched && git.is_none() && !root.starts_with(&from_root) {
            return Err(format!(
                "dependency `{}` of {} is a folder outside it ({}): a fetched package can't name one. Name a package of the same repository with `git` and `dir` (spec 10.12)",
                dep.name,
                from_root.display(),
                root.display()
            ));
        }
        let local = layout.source.join(&dep.name);
        let file = local.with_extension("kav");
        // A file in the folder stands for the folder: with `source = "."`,
        // a member's folder beside it is no module.
        let module = file.is_file() && file != layout.lib
            || local.is_dir() && layout.holds(&local.join("x.kav"));
        if from_root == *top && module {
            let folder = match layout.shown(&layout.source) {
                folder if folder.is_empty() => "beside kavach.toml".to_string(),
                folder => format!("in {folder}/"),
            };
            return Err(format!(
                "the module `{0}` {folder} has the name of the dependency `{0}`: rename one of them (spec 10.2){1}",
                dep.name,
                toml_place(top, "dependencies", &dep.name).unwrap_or_default()
            ));
        }
        if let Some(seen) = found.iter().find(|p| p.name == dep.name) {
            if seen.root != root {
                // Shown where the project names it, if it does.
                let place = toml_place(top, "dependencies", &dep.name)
                    .or_else(|| toml_place(&from_root, "dependencies", &dep.name));
                return Err(format!(
                    "two packages are named `{}` ({} and {}): rename one in its `[dependencies]`{}",
                    dep.name,
                    seen.root.display(),
                    root.display(),
                    place.unwrap_or_default()
                ));
            }
            continue;
        }
        let its = Layout::of(&root)?;
        if !its.lib.is_file() {
            return Err(format!(
                "dependency `{}` is not a library: {} has no {}",
                dep.name,
                root.display(),
                its.shown(&its.lib)
            ));
        }
        let own = read_toml(&root)?;
        let defaults = crate::default_caps::of_table(&own, &dep.name)?;
        let own_unsafe = own
            .get("package")
            .and_then(|p| p.get("unsafe"))
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if own_unsafe && !dep.allow_unsafe {
            return Err(format!(
                "dependency `{}` uses `unsafe` code: write `unsafe = true` in its entry in {} to allow it (spec 10.12){}",
                dep.name,
                from_root.join("kavach.toml").display(),
                toml_place(&from_root, "dependencies", &dep.name).unwrap_or_default()
            ));
        }
        // No `unsafe` code comes in through a fetched package that the
        // project didn't allow it.
        if let Some(a) = &above
            && own_unsafe
            && fetched
            && !a.allow_unsafe
        {
            return Err(format!(
                "dependency `{}` of `{}` uses `unsafe` code, which `{1}` isn't allowed: write `unsafe = true` in the entry of `{1}` to allow it (spec 10.12)",
                dep.name, a.name
            ));
        }
        let this = Above {
            name: dep.name.clone(),
            granted: granted.clone(),
            allow_unsafe: dep.allow_unsafe
                && (!fetched || above.as_ref().is_some_and(|a| a.allow_unsafe)),
        };
        queue.extend(
            declared(&root)?
                .into_iter()
                .map(|d| (root.clone(), d, Some(this.clone()))),
        );
        asked.push(Asked {
            name: dep.name.clone(),
            from: dep.from,
            by: above.map(|a| a.name),
        });
        found.push(Package {
            name: dep.name,
            root,
            allow_unsafe: own_unsafe,
            granted,
            defaults,
            git,
        });
    }
    own_module(&layout)?;
    if fetch && !found.is_empty() {
        let shared = crate::workspace::is_root(home);
        let text = lock_text(home, &found, shared.then_some(&locked));
        let lock = home.join("kavach.lock");
        let empty = !text.contains("[[package]]") && !lock.exists();
        if !empty && std::fs::read_to_string(&lock).ok().as_deref() != Some(text.as_str()) {
            std::fs::write(&lock, text)
                .map_err(|e| format!("can't write {}: {e}", lock.display()))?;
        }
    }
    Ok(found)
}

/// The files of each dependency of the project at `top`, as modules of
/// their package, where its own `[layout]` says (spec 10.3): `src/lib.kav`
/// is the module named after the dependency, `src/shapes.kav` is
/// `<name>.shapes`. Their test files are left out.
pub fn sources(top: &Path) -> Vec<Source> {
    let mut out = Vec::new();
    for p in resolve(top, false).unwrap_or_default() {
        let Ok(layout) = Layout::of(&p.root) else {
            continue;
        };
        for f in layout.sources() {
            if f == layout.main || f.to_string_lossy().ends_with(".test.kav") {
                continue;
            }
            let module = match f == layout.lib {
                true => p.name.clone(),
                false => format!("{}.{}", p.name, layout.module_of(&f)),
            };
            let Ok(text) = std::fs::read_to_string(&f) else {
                continue;
            };
            out.push(Source {
                path: f.to_string_lossy().replace('\\', "/"),
                module,
                text,
                package: p.name.clone(),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    /// A dependency that asks for two of `tag`, `branch` and `rev`, or
    /// whose name is not in lowercase, is an error naming the entry
    /// (spec 10.12).
    #[test]
    fn a_wrong_entry_is_an_error_naming_it() {
        let dir = std::env::temp_dir().join(format!("kavach-deps-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let entries = [
            (
                "pay = { git = \"https://example.com/pay\", tag = \"v1\", branch = \"main\" }",
                "dependency `pay`",
                "give at most one of",
            ),
            (
                "Pay = { path = \"../pay\" }",
                "dependency `Pay`",
                "lowercase",
            ),
        ];
        for (entry, named, why) in entries {
            let toml = format!("[package]\nname = \"app\"\n\n[dependencies]\n{entry}\n");
            std::fs::write(dir.join("kavach.toml"), toml).unwrap();
            let err = super::declared(&dir).err().unwrap_or_default();
            assert!(err.starts_with(named) && err.contains(why), "{err}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
