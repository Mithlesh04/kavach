// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Copying a file (`fs.copy`) and a folder with everything in it
//! (`fs.copy_all`, spec 14.3), for the interpreter and native code alike.
//! A file is copied beside its target and renamed over it, so a copy that
//! fails leaves the target as it was, and the source is never written.

use crate::file_info::make_link;
use crate::files::replace_with;
use crate::fs_error::at_fault;
use crate::fs_scope::resolve;
use std::io;
use std::path::{Path, PathBuf};

/// Copies the folder `from` with everything in it to `to`, or the file
/// `from` as `copy_file` does. Missing folders are made; a file or link
/// already there is replaced (a link inside `to` is never written
/// through), and what else is there is kept. Files keep their permissions;
/// a link is copied as a link. A `to` inside `from` is refused, as the
/// copy would never end, and so is one that would write into `from`.
pub fn copy_all(from: &str, to: &str) -> io::Result<()> {
    copy_all_to(from, to).map_err(|e| at_fault(from, to, e, || can_read(Path::new(from), false)))
}

fn copy_all_to(from: &str, to: &str) -> io::Result<()> {
    let (source, target) = (Path::new(from), Path::new(to));
    let m = std::fs::symlink_metadata(source)?;
    if m.is_symlink() {
        return copy_link(source, target);
    }
    if !m.is_dir() {
        return copy_file(source, target);
    }
    let (folder, end) = (std::fs::canonicalize(source)?, resolve(to));
    if is_inside(&end, &folder) {
        return Err(io::Error::other(
            "the copy would be inside the folder it copies",
        ));
    }
    // `outer/b` to `outer`: a folder `b` in it would be copied over it.
    if let Ok(rest) = folder.strip_prefix(&end)
        && std::fs::symlink_metadata(folder.join(rest)).is_ok_and(|m| m.is_dir())
    {
        return Err(io::Error::other(
            "the copy would write into the folder it copies",
        ));
    }
    copy_folder((&folder, from), (target, to))
}

/// Copies the file `from` to `to`, with its permissions. A link at `to` is
/// kept, and the file it leads to is replaced.
pub(crate) fn copy_file(from: &Path, to: &Path) -> io::Result<()> {
    if same_file(from, to) {
        return Err(same("file"));
    }
    let end = std::fs::canonicalize(to);
    replace_file(from, end.as_deref().unwrap_or(to))
}

/// Each path comes with how the program wrote it, for an error's path.
fn copy_folder((from, from_shown): (&Path, &str), (to, to_shown): (&Path, &str)) -> io::Result<()> {
    std::fs::create_dir_all(to).map_err(|e| match e.kind() {
        io::ErrorKind::AlreadyExists => over_a_file(),
        _ => e,
    })?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let (from, to) = (entry.path(), to.join(entry.file_name()));
        let name = entry.file_name().to_string_lossy().into_owned();
        let shown = (format!("{from_shown}/{name}"), format!("{to_shown}/{name}"));
        let m = std::fs::symlink_metadata(&from)?;
        if m.is_dir() {
            unlink(&to).and_then(|()| copy_folder((&from, &shown.0), (&to, &shown.1)))
        } else if m.is_symlink() {
            copy_link(&from, &to)
        } else {
            replace_file(&from, &to)
        }
        .map_err(|e| at_fault(&shown.0, &shown.1, e, || can_read(&from, false)))?;
    }
    Ok(())
}

/// The file `from` with its permissions, in place of a file or link at
/// `to`, which stays as it was until the copy is complete.
fn replace_file(from: &Path, to: &Path) -> io::Result<()> {
    match std::fs::symlink_metadata(to) {
        Ok(m) if m.is_dir() => return Err(io::ErrorKind::IsADirectory.into()),
        // A file that may not be written, such as a read-only one, is not
        // replaced either.
        Ok(m) if m.is_file() => {
            std::fs::OpenOptions::new().write(true).open(to)?;
        }
        // A device, such as `/dev/null`, is written, never replaced.
        Ok(m) if !m.is_symlink() => return std::fs::copy(from, to).map(|_| ()),
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    replace_with(to, |temp| {
        // Held while it is written, so another program's sweep leaves it
        // alone. Windows' own copy keeps others from removing it, and
        // macOS clones a file only to a path where there is none.
        #[cfg(target_os = "linux")]
        let held = std::fs::File::create(temp)?;
        #[cfg(target_os = "linux")]
        let _ = held.lock();
        std::fs::copy(from, temp)?;
        make_way(temp, to)
    })
}

/// The link `from` as a link, in place of a file or link at `to`, but
/// never of the file it leads to: that would be a link to itself.
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    if same_entry(from, to) || leads_to(from, to) {
        return Err(same("file"));
    }
    if std::fs::symlink_metadata(to).is_ok_and(|m| m.is_dir()) {
        return Err(io::ErrorKind::IsADirectory.into());
    }
    let target = std::fs::read_link(from)?;
    replace_with(to, |temp| {
        make_link(&target.to_string_lossy(), &temp.to_string_lossy())?;
        make_way(temp, to)
    })
}

/// Windows renames no link to a folder over anything, and nothing over
/// one: what is at `to` is removed just before the rename.
#[cfg(windows)]
fn make_way(temp: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::fs::FileTypeExt;
    let folder_link =
        |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink_dir());
    if folder_link(to) {
        return std::fs::remove_dir(to);
    }
    if folder_link(temp) && std::fs::symlink_metadata(to).is_ok() {
        return std::fs::remove_file(to);
    }
    Ok(())
}

#[cfg(not(windows))]
fn make_way(_: &Path, _: &Path) -> io::Result<()> {
    Ok(())
}

/// Removes a link at `path`, so a copy never writes through it.
fn unlink(path: &Path) -> io::Result<()> {
    if is_link(path) {
        // Windows removes a link to a folder as a folder.
        return std::fs::remove_file(path).or_else(|_| std::fs::remove_dir(path));
    }
    Ok(())
}

fn is_link(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|m| m.is_symlink())
}

/// The error of an operation whose two paths are one `what`.
pub(crate) fn same(what: &str) -> io::Error {
    io::Error::other(format!("the two paths name the same {what}"))
}

/// The error of a folder renamed or copied onto a file, which a rename on
/// Windows alone would replace, and lose (spec 14.3).
pub(crate) fn over_a_file() -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        "a folder can't replace a file",
    )
}

/// Whether the file or folder `from` can be read: a link itself, or with
/// `follow` what it leads to. Asked only after a copy of it failed.
pub(crate) fn can_read(from: &Path, follow: bool) -> bool {
    let m = match follow {
        true => std::fs::metadata(from),
        false => std::fs::symlink_metadata(from),
    };
    match m {
        Ok(m) if m.is_dir() => std::fs::read_dir(from).is_ok(),
        // Not a pipe, which would wait to be opened.
        Ok(m) if m.is_file() => std::fs::File::open(from).is_ok(),
        found => found.is_ok(),
    }
}

/// Whether two paths lead to one place, through links and in any
/// spelling. Another hard link to a file is another place.
fn same_file(a: &Path, b: &Path) -> bool {
    matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
}

/// Whether `from` is a link and `to` the file or folder itself that it
/// leads to.
pub(crate) fn leads_to(from: &Path, to: &Path) -> bool {
    is_link(from) && !is_link(to) && same_file(from, to)
}

/// Whether two paths are one name in one folder, with a link at the end
/// taken as itself. A name in another case is another name.
pub(crate) fn same_entry(a: &Path, b: &Path) -> bool {
    let entry = |path: &Path| -> Option<PathBuf> {
        let full = std::path::absolute(path).ok()?;
        let folder = std::fs::canonicalize(full.parent()?).ok()?;
        Some(folder.join(full.file_name()?))
    };
    matches!((entry(a), entry(b)), (Some(a), Some(b)) if a == b)
}

/// Whether `path` (`resolve`d, and perhaps not there yet) is the folder
/// `folder` or inside it.
pub(crate) fn is_inside(path: &Path, folder: &Path) -> bool {
    // By the folder's number on Unix: one mounted at a second place has a
    // second full path.
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let id = |p: &Path| std::fs::metadata(p).map(|m| (m.dev(), m.ino())).ok();
        let folder = id(folder);
        folder.is_some() && path.ancestors().any(|p| id(p) == folder)
    }
    #[cfg(not(unix))]
    {
        path.starts_with(folder)
    }
}

#[cfg(test)]
#[path = "copy_all_tests.rs"]
mod meeting_paths;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_info::remove_all;
    use crate::file_info::symlink;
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
