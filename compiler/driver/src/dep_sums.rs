// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The SHA-256 sum of a fetched dependency's files, which `kavach.lock`
//! records beside its commit (spec 10.12). The sum is taken over a list
//! of the folder's files, one line each, `<sha256>  <path>`, sorted by
//! path, with git's own `.git/` left out. The list is kept in the copy's
//! `.git/kavach-sums`, so a copy that no longer matches can name the file
//! that changed.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::Path;

/// Where the list of a copy's files and their sums is kept.
const KEPT: &str = ".git/kavach-sums";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The SHA-256 of `bytes`, in hex.
fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Each file under `dir` by its path from `top`, written with `/`, with
/// the SHA-256 of what it holds. A link counts as a file holding the path
/// it points to, as git writes it with `core.symlinks=false`, and is not
/// followed.
fn walk(top: &Path, dir: &Path, out: &mut BTreeMap<String, String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let rel = path.strip_prefix(top).unwrap_or(&path);
        let rel = rel.to_string_lossy().replace('\\', "/");
        if rel == ".git" {
            continue;
        }
        let kind = std::fs::symlink_metadata(&path)?.file_type();
        if kind.is_symlink() {
            let to = std::fs::read_link(&path)?;
            let to = to.to_string_lossy().replace('\\', "/");
            out.insert(rel, sha256(to.as_bytes()));
        } else if kind.is_dir() {
            walk(top, &path, out)?;
        } else {
            out.insert(rel, sha256(&std::fs::read(&path)?));
        }
    }
    Ok(())
}

/// The list of `dir`'s files with their sums, one line each.
pub(crate) fn list(dir: &Path) -> Result<String, String> {
    let mut files = BTreeMap::new();
    walk(dir, dir, &mut files).map_err(|e| format!("can't read {}: {e}", dir.display()))?;
    Ok(files
        .iter()
        .map(|(path, sum)| format!("{sum}  {path}\n"))
        .collect())
}

/// The sum `kavach.lock` records for a copy whose files are `list`.
pub(crate) fn sum_of(list: &str) -> String {
    sha256(list.as_bytes())
}

/// Keeps `list` in the copy `dir`, for naming a changed file later.
pub(crate) fn keep(dir: &Path, list: &str) {
    let file = dir.join(KEPT);
    if std::fs::read_to_string(&file).ok().as_deref() != Some(list) {
        let _ = std::fs::write(file, list);
    }
}

/// The files that differ between the list kept in `dir` and `now`, the
/// list of its files today: changed, added or missing. Empty when the
/// kept list is gone or doesn't match `locked`, the sum in the lock.
pub(crate) fn changed(dir: &Path, now: &str, locked: &str) -> Vec<String> {
    let Ok(kept) = std::fs::read_to_string(dir.join(KEPT)) else {
        return Vec::new();
    };
    if sum_of(&kept) != locked {
        return Vec::new();
    }
    let read = |text: &str| -> BTreeMap<String, String> {
        text.lines()
            .filter_map(|l| l.split_once("  "))
            .map(|(sum, path)| (path.to_string(), sum.to_string()))
            .collect()
    };
    let (was, is) = (read(&kept), read(now));
    let mut out: Vec<String> = Vec::new();
    for (path, sum) in &is {
        match was.get(path) {
            Some(old) if old == sum => {}
            Some(_) => out.push(format!("{path} (changed)")),
            None => out.push(format!("{path} (added)")),
        }
    }
    for path in was.keys().filter(|p| !is.contains_key(*p)) {
        out.push(format!("{path} (missing)"));
    }
    out.sort();
    out
}

/// The sum of the copy `dir` of dependency `name`, in the project or
/// workspace at `home`, checked against `locked`, the sum in the lock
/// (`None` for a copy just fetched, which is not in the lock yet). A copy
/// that no longer matches is refused, with the files that changed.
pub(crate) fn check(
    home: &Path,
    name: &str,
    dir: &Path,
    locked: Option<&str>,
) -> Result<String, String> {
    let now = list(dir)?;
    let sum = sum_of(&now);
    let copy = dir.strip_prefix(home).unwrap_or(dir);
    let copy = copy.to_string_lossy().replace('\\', "/");
    match locked {
        Some("") => Err(format!(
            "dependency `{name}`: kavach.lock has no sum of its files: run `kavach update`"
        )),
        Some(want) if want != sum => {
            let files = changed(dir, &now, want);
            let mut which: Vec<String> = files
                .iter()
                .take(5)
                .map(|f| format!("{copy}/{f}"))
                .collect();
            if files.len() > 5 {
                which.push(format!("{} more", files.len() - 5));
            }
            if which.is_empty() {
                which.push(format!("the files of {copy} differ"));
            }
            Err(format!(
                "dependency `{name}` no longer matches its sum in kavach.lock: {}. Delete {copy} to fetch it again at its locked commit (spec 10.12)",
                which.join(", ")
            ))
        }
        _ => {
            keep(dir, &now);
            Ok(sum)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_the_standard() {
        // FIPS 180-2's examples.
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn a_changed_file_is_named() {
        let dir = std::env::temp_dir().join(format!("kavach-sums-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join("kavach.toml"), "[package]\n").unwrap();
        std::fs::write(dir.join("src/lib.kav"), "pub fn one() -> Int {\n    1\n}\n").unwrap();
        std::fs::write(dir.join(".git/HEAD"), "abc\n").unwrap();

        let first = list(&dir).unwrap();
        // Paths are written with `/` on every system, sorted, and `.git/`
        // is left out.
        let paths: Vec<&str> = first.lines().map(|l| &l[66..]).collect();
        assert_eq!(paths, ["kavach.toml", "src/lib.kav"]);
        let locked = sum_of(&first);
        keep(&dir, &first);
        assert_eq!(sum_of(&list(&dir).unwrap()), locked);

        // git's own files may change: the sum stays.
        std::fs::write(dir.join(".git/HEAD"), "def\n").unwrap();
        assert_eq!(sum_of(&list(&dir).unwrap()), locked);

        std::fs::write(dir.join("src/lib.kav"), "pub fn one() -> Int {\n    2\n}\n").unwrap();
        std::fs::write(dir.join("src/extra.kav"), "\n").unwrap();
        std::fs::remove_file(dir.join("kavach.toml")).unwrap();
        let now = list(&dir).unwrap();
        assert_ne!(sum_of(&now), locked);
        assert_eq!(
            changed(&dir, &now, &locked),
            [
                "kavach.toml (missing)",
                "src/extra.kav (added)",
                "src/lib.kav (changed)"
            ]
        );
        // A kept list that doesn't match the lock names nothing.
        assert!(changed(&dir, &now, &sum_of("other")).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
