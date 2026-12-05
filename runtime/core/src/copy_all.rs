// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Copying a folder with everything in it (`fs.copy_all`, spec 14.3), for
//! the interpreter and native code alike.

use crate::file_info::symlink;
use std::io;
use std::path::Path;

/// Copies the folder `from` with everything in it to `to`, or the file
/// `from` as `copy` does. Missing folders are made; a file or link already
/// there is replaced (a link inside `to` is never written through), and
/// what else is there is kept. Files keep their permissions; a link is
/// copied as a link. A `to` inside `from` is refused: the copy would
/// never end.
pub fn copy_all(from: &str, to: &str) -> io::Result<()> {
    let (from, to) = (Path::new(from), Path::new(to));
    let m = std::fs::symlink_metadata(from)?;
    if !m.is_dir() {
        return copy_entry(from, to, &m);
    }
    if within(to, &std::fs::canonicalize(from)?)? {
        return Err(io::Error::other(
            "the copy would be inside the folder it copies",
        ));
    }
    copy_folder(from, to)
}

fn copy_folder(from: &Path, to: &Path) -> io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        unlink(&to)?;
        let m = std::fs::symlink_metadata(&from)?;
        if m.is_dir() {
            copy_folder(&from, &to)?;
        } else {
            copy_entry(&from, &to, &m)?;
        }
    }
    Ok(())
}

/// A file with its permissions, or a link as a link, in place of a file
/// or link at `to`.
fn copy_entry(from: &Path, to: &Path, m: &std::fs::Metadata) -> io::Result<()> {
    if !m.file_type().is_symlink() {
        return std::fs::copy(from, to).map(|_| ());
    }
    unlink(to)?;
    if to.is_file() {
        std::fs::remove_file(to)?;
    }
    let target = std::fs::read_link(from)?;
    symlink(&target.to_string_lossy(), &to.to_string_lossy())
}

/// Removes a link at `path`, so a copy never writes through it.
fn unlink(path: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => {
            // Windows removes a link to a folder as a folder.
            std::fs::remove_file(path).or_else(|_| std::fs::remove_dir(path))
        }
        _ => Ok(()),
    }
}

/// Whether `path`, which may not be there yet, is `folder` (a full path
/// with its links worked out) or inside it.
fn within(path: &Path, folder: &Path) -> io::Result<bool> {
    let full = std::path::absolute(path)?;
    let mut rest = Vec::new();
    let mut at = full.as_path();
    loop {
        if let Ok(real) = std::fs::canonicalize(at) {
            let whole = rest.iter().rev().fold(real, |p, name| p.join(name));
            return Ok(whole.starts_with(folder));
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                at = parent;
            }
            _ => return Ok(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_info::remove_all;
    use crate::file_info::tests::scratch;

    #[test]
    fn copy_all_merges_folders_and_refuses_itself() {
        let dir = scratch("copy-all");
        let at = |p: &str| dir.join(p).to_string_lossy().to_string();
        std::fs::create_dir_all(dir.join("src/sub")).unwrap();
        std::fs::create_dir_all(dir.join("src/empty")).unwrap();
        std::fs::create_dir_all(dir.join("to")).unwrap();
        std::fs::write(dir.join("src/a.txt"), "new").unwrap();
        std::fs::write(dir.join("src/sub/b.txt"), "deep").unwrap();
        std::fs::write(dir.join("to/a.txt"), "old and longer").unwrap();
        std::fs::write(dir.join("to/keep.txt"), "kept").unwrap();

        copy_all(&at("src"), &at("to")).unwrap();
        let read = |p: &str| std::fs::read_to_string(dir.join(p)).unwrap();
        assert_eq!(read("to/a.txt"), "new");
        assert_eq!(read("to/sub/b.txt"), "deep");
        assert_eq!(read("to/keep.txt"), "kept");
        assert!(dir.join("to/empty").is_dir());
        copy_all(&at("src/a.txt"), &at("one.txt")).unwrap();
        assert_eq!(read("one.txt"), "new");

        let e = copy_all(&at("src"), &at("src/sub/inner")).unwrap_err();
        assert_eq!(
            e.to_string(),
            "the copy would be inside the folder it copies"
        );
        assert!(!dir.join("src/sub/inner").exists());
        assert!(copy_all(&at("missing"), &at("x")).is_err());

        // A link is copied as a link, and a link at the target is replaced,
        // not written through. Windows makes links only with the rights to.
        std::fs::write(dir.join("outside.txt"), "outside").unwrap();
        if symlink("a.txt", &at("src/link.txt")).is_ok() {
            std::fs::remove_file(dir.join("to/sub/b.txt")).unwrap();
            symlink(&at("outside.txt"), &at("to/sub/b.txt")).unwrap();
            copy_all(&at("src"), &at("to")).unwrap();
            let link = std::fs::read_link(dir.join("to/link.txt")).unwrap();
            assert_eq!(link, std::path::Path::new("a.txt"));
            assert_eq!(read("to/link.txt"), "new");
            assert_eq!(read("outside.txt"), "outside");
            assert_eq!(read("to/sub/b.txt"), "deep");
            assert!(
                !std::fs::symlink_metadata(dir.join("to/sub/b.txt"))
                    .unwrap()
                    .is_symlink()
            );
        }
        remove_all(&dir.to_string_lossy()).unwrap();
    }
}
