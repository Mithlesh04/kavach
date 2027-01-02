// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Fetching a git dependency (spec 10.12): the commit a tag, branch or
//! `rev` names in its repository, and that commit checked out into
//! `kavach_modules/<name>/`, one folder for all packages of a repository at
//! one commit. Only `kavach update` and a first build fetch.

use crate::dep_sums;
use crate::deps::Package;
use crate::fetch_checks::is_commit;
use crate::lock_file::Locked;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs git with `args`, giving what it prints, or why it failed. Files
/// are checked out as the repository holds them, with no line endings
/// changed and links as plain files, so their sum (`dep_sums`) is the same
/// on every system.
fn git(args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(["-c", "core.autocrlf=false", "-c", "core.eol=lf"])
        .args(["-c", "core.symlinks=false"])
        .args(args)
        .output()
        .map_err(|e| format!("can't run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// The commit that `want` (a tag, branch or commit; the default branch
/// without one) names in repository `url`.
fn commit_of(url: &str, want: &Option<(String, String)>) -> Result<String, String> {
    let wanted = match want {
        Some((kind, rev)) if kind == "rev" => return Ok(rev.clone()),
        Some((kind, name)) if kind == "tag" => format!("refs/tags/{name}"),
        Some((_, name)) => format!("refs/heads/{name}"),
        None => "HEAD".to_string(),
    };
    // A tag that points at a tag object is listed again with `^{}`: that
    // line names the commit.
    let listed = git(&["ls-remote", "--", url, &wanted, &format!("{wanted}^{{}}")])?;
    let lines: Vec<&str> = listed.lines().collect();
    let line = lines
        .iter()
        .find(|l| l.ends_with("^{}"))
        .or(lines.first())
        .ok_or_else(|| format!("{url} has no `{wanted}`"))?;
    Ok(line.split_whitespace().next().unwrap_or("").to_string())
}

/// The fetched repository, `kavach_modules/<name>/` of the project at `home`,
/// that the package at `root` is in.
pub(crate) fn repository(home: &Path, root: &Path) -> Option<PathBuf> {
    let all = home.join("kavach_modules");
    let name = root.strip_prefix(&all).ok()?.components().next()?;
    Some(all.join(name))
}

/// A git dependency asked for: its entry in the `kavach.toml` of a package
/// used by the project at `home`.
pub(crate) struct Ask<'a> {
    pub home: &'a Path,
    pub name: &'a str,
    pub url: &'a str,
    pub want: &'a Option<(String, String)>,
    pub dir: Option<&'a str>,
}

impl Ask<'_> {
    /// Its folder, fetched when `fetch` allows it, and what `kavach.lock`
    /// says of it. It shares the folder of one of `found` that is of the
    /// same repository and commit: fetching and summing a repository again
    /// for each of its packages takes most of a first build.
    pub(crate) fn get(
        &self,
        locked: &BTreeMap<String, Locked>,
        found: &[Package],
        fetch: bool,
    ) -> Result<(PathBuf, Locked), String> {
        let (home, name, url) = (self.home, self.name, self.url);
        let (commit, sum) = match locked.get(name) {
            Some(l) if l.url == url => (l.commit.clone(), Some(l.sha256.as_str())),
            _ if fetch => (commit_of(url, self.want)?, None),
            _ => {
                return Err(format!(
                    "dependency `{name}` is not in kavach.lock: run `kavach update`"
                ));
            }
        };
        let shared = found.iter().find_map(|p| {
            let git = p.git.as_ref()?;
            let same = git.url == url && git.commit == commit;
            let sums = sum.is_none_or(|s| s == git.sha256);
            (same && sums).then_some((repository(home, &p.root)?, git.sha256.clone()))
        });
        let (fetched, sha256) = match shared {
            Some(shared) => shared,
            None => {
                // Not in the lock yet: a copy already there is fetched
                // again, once, so its sum is the repository's.
                let fresh = sum.is_none() && !found.iter().any(|p| p.name == name);
                let fetched = checkout(home, name, url, &commit, fetch, fresh)?;
                let sha256 = dep_sums::check(home, name, &fetched, sum)?;
                (fetched, sha256)
            }
        };
        let root = match self.dir {
            Some(d) => fetched.join(d),
            None => fetched,
        };
        if !root.join("kavach.toml").is_file() {
            return Err(format!(
                "dependency `{name}`: {url} has no package at `{}`",
                self.dir.unwrap_or(".")
            ));
        }
        let lock = Locked {
            url: url.to_string(),
            commit,
            sha256,
        };
        Ok((root, lock))
    }
}

/// Fetches `commit` of `url` into the new folder `to`: that commit alone
/// where the server gives one by its name, as the big ones do, else the
/// repository with its history.
fn fetch_into(to: &str, url: &str, commit: &str) -> Result<(), String> {
    let alone = || {
        git(&["init", "--quiet", "--", to])?;
        git(&["-C", to, "fetch", "--quiet", "--depth=1", "--", url, commit])?;
        git(&["-C", to, "checkout", "--quiet", "--detach", "FETCH_HEAD"])
    };
    // A commit written short names none to the server.
    if commit.len() >= 40 && alone().is_ok() {
        return Ok(());
    }
    let _ = std::fs::remove_dir_all(to);
    git(&["clone", "--quiet", "--", url, to])?;
    git(&["-C", to, "checkout", "--quiet", commit, "--"])?;
    Ok(())
}

/// The folder holding `commit` of `url`: `kavach_modules/<name>/` of the
/// project at `top`, fetched (or moved to `commit`) when `fetch` allows it.
/// With `fresh`, a copy already at `commit` is fetched again too.
fn checkout(
    top: &Path,
    name: &str,
    url: &str,
    commit: &str,
    fetch: bool,
    fresh: bool,
) -> Result<PathBuf, String> {
    if !is_commit(commit) {
        return Err(format!(
            "dependency `{name}`: `{commit}` in kavach.lock is not a commit: run `kavach update`"
        ));
    }
    let dir = top.join("kavach_modules").join(name);
    // A checked-out commit leaves HEAD detached, holding the commit itself
    // (in full, where `rev` may give its start).
    let head = std::fs::read_to_string(dir.join(".git").join("HEAD")).unwrap_or_default();
    // A checkout is renamed into place only once it is whole, and the
    // package may be in a folder of it (`dir`), so the commit says enough.
    if !fresh && head.trim().starts_with(commit) {
        return Ok(dir);
    }
    if !fetch {
        let why = if dir.exists() {
            "is at another commit"
        } else {
            "is not fetched yet"
        };
        return Err(format!("dependency `{name}` {why}: run `kavach update`"));
    }
    let part = dir.with_extension("part");
    let _ = std::fs::remove_dir_all(&part);
    std::fs::create_dir_all(dir.parent().unwrap_or(top)).map_err(|e| e.to_string())?;
    let part_s = part.to_string_lossy().to_string();
    fetch_into(&part_s, url, commit)?;
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::rename(&part, &dir).map_err(|e| e.to_string())?;
    Ok(dir)
}
