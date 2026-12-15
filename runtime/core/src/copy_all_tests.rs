// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Copies, moves and writes whose paths meet: the same file twice, a link
//! and what it leads to, a folder and one inside it, and work that fails
//! halfway. Whatever happens, the source is never lost (spec 14.3).

use super::copy_all;
use crate::file_info::tests::scratch;
use crate::file_info::{copy, rename, symlink};
use crate::files::write_atomically;
use crate::writers;
use std::path::{Path, PathBuf};

/// A folder for one test, with `a.txt` holding "source" and a folder `sub`.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = scratch(name);
        std::fs::write(dir.join("a.txt"), "source").unwrap();
        std::fs::create_dir(dir.join("sub")).unwrap();
        Folder(dir)
    }

    /// `path` in the folder, written with `/` as a program writes it.
    fn at(&self, path: &str) -> String {
        format!("{}/{path}", self.0.to_string_lossy())
    }

    fn write(&self, path: &str, text: &str) {
        std::fs::create_dir_all(Path::new(&self.at(path)).parent().unwrap()).unwrap();
        std::fs::write(self.at(path), text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at(path)).unwrap()
    }

    /// A link at `link` to `target`; `false` on a Windows that refuses.
    fn link(&self, target: &str, link: &str) -> bool {
        let made = symlink(target, &self.at(link));
        assert!(made.is_ok() || cfg!(windows), "{made:?}");
        made.is_ok()
    }

    fn is_link(&self, path: &str) -> bool {
        std::fs::symlink_metadata(self.at(path)).is_ok_and(|m| m.is_symlink())
    }

    /// No temporary file is left.
    fn no_temps(&self) {
        for entry in std::fs::read_dir(&self.0).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(!name.ends_with(".tmp"), "{name}");
        }
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const SAME: &str = "the two paths name the same file";

fn fails(done: std::io::Result<()>, reason: &str) {
    assert_eq!(done.unwrap_err().to_string(), reason);
}

#[test]
fn a_file_copied_onto_itself_is_kept() {
    let f = Folder::new("copy-same");
    let mut names = vec!["a.txt", "./a.txt", "sub/../a.txt"];
    if cfg!(windows) {
        names.push("A.TXT");
    }
    if f.link("a.txt", "link.txt") {
        names.push("link.txt");
    }
    for name in names {
        for (from, to) in [("a.txt", name), (name, "a.txt")] {
            fails(copy(&f.at(from), &f.at(to)), SAME);
            assert_eq!(f.read("a.txt"), "source", "{from} to {to}");
        }
        fails(copy_all(&f.at("a.txt"), &f.at(name)), SAME);
        assert_eq!(f.read("a.txt"), "source", "copy_all to {name}");
    }
    let _ = copy(&f.at("a.txt"), &f.at("a.txt/"));
    assert_eq!(f.read("a.txt"), "source");
}

/// Another hard link is another name: it gets a file of its own.
#[test]
fn a_copy_onto_a_hard_link_keeps_both() {
    let f = Folder::new("copy-hard");
    std::fs::hard_link(f.at("a.txt"), f.at("b.txt")).unwrap();
    copy(&f.at("a.txt"), &f.at("b.txt")).unwrap();
    assert_eq!(
        (f.read("a.txt"), f.read("b.txt")),
        ("source".into(), "source".into())
    );
    f.write("b.txt", "changed");
    assert_eq!(f.read("a.txt"), "source");

    // A backup made of hard links, copied over again.
    f.write("site/x.txt", "page");
    std::fs::create_dir(f.at("backup")).unwrap();
    std::fs::hard_link(f.at("site/x.txt"), f.at("backup/x.txt")).unwrap();
    copy_all(&f.at("site"), &f.at("backup")).unwrap();
    assert_eq!(
        (f.read("site/x.txt"), f.read("backup/x.txt")),
        ("page".into(), "page".into())
    );
}

#[test]
fn a_copy_to_a_link_changes_the_file_it_leads_to() {
    let f = Folder::new("copy-through");
    f.write("sub/b.txt", "old");
    if f.link("sub/b.txt", "link.txt") {
        copy(&f.at("a.txt"), &f.at("link.txt")).unwrap();
        assert!(f.is_link("link.txt"));
        assert_eq!(f.read("sub/b.txt"), "source");
    }
}

/// `/proc/self/mem` opens, and its first read fails.
#[cfg(target_os = "linux")]
#[test]
fn a_copy_that_fails_keeps_the_target() {
    let f = Folder::new("copy-fails");
    for copy in [copy, copy_all] {
        assert!(copy("/proc/self/mem", &f.at("a.txt")).is_err());
        assert_eq!(f.read("a.txt"), "source");
        assert!(copy("/proc/self/mem", &f.at("new.txt")).is_err());
        assert!(!Path::new(&f.at("new.txt")).exists());
        f.no_temps();
    }
}

#[test]
fn a_copy_onto_a_folder_fails() {
    let f = Folder::new("copy-onto-folder");
    for copy in [copy, copy_all, |a: &str, b: &str| {
        write_atomically(b, a.as_bytes())
    }] {
        assert!(copy(&f.at("a.txt"), &f.at("sub")).is_err());
        assert!(Path::new(&f.at("sub")).is_dir());
        f.no_temps();
    }
}

#[test]
fn a_link_copied_onto_itself_is_kept() {
    let f = Folder::new("link-same");
    if !f.link("a.txt", "link.txt") {
        return;
    }
    for to in ["link.txt", "./link.txt", "sub/../link.txt"] {
        fails(copy_all(&f.at("link.txt"), &f.at(to)), SAME);
        assert!(f.is_link("link.txt"), "{to}");
    }
    // A link that leads nowhere is kept too.
    f.link("gone.txt", "dangling");
    fails(copy_all(&f.at("dangling"), &f.at("dangling")), SAME);
    assert!(f.is_link("dangling"));
}

/// The file would become a link to itself.
#[test]
fn a_link_never_replaces_the_file_it_leads_to() {
    let f = Folder::new("link-over");
    if !f.link("a.txt", "link.txt") {
        return;
    }
    fails(copy_all(&f.at("link.txt"), &f.at("a.txt")), SAME);
    assert_eq!(f.read("a.txt"), "source");
    fails(rename(&f.at("link.txt"), &f.at("a.txt")), SAME);
    assert_eq!(f.read("a.txt"), "source");
    // The same inside a folder: `site/x.txt` leads to `backup/x.txt`.
    f.write("backup/x.txt", "only copy");
    f.write("site/y.txt", "page");
    f.link(&f.at("backup/x.txt"), "site/x.txt");
    fails(copy_all(&f.at("site"), &f.at("backup")), SAME);
    assert_eq!(f.read("backup/x.txt"), "only copy");
}

#[test]
fn a_link_replaces_a_file_and_another_link() {
    let f = Folder::new("link-replaces");
    f.write("old.txt", "old");
    if !f.link("a.txt", "link.txt") || !f.link("sub", "folder") {
        return;
    }
    for to in ["old.txt", "folder"] {
        copy_all(&f.at("link.txt"), &f.at(to)).unwrap();
        assert!(f.is_link(to), "{to}");
        assert_eq!(f.read(to), "source");
    }
    // A link to a folder, over a file and over a link to a file.
    f.write("old2.txt", "old");
    f.link("sub", "folder2");
    for to in ["old2.txt", "old.txt"] {
        copy_all(&f.at("folder2"), &f.at(to)).unwrap();
        assert!(f.is_link(to) && Path::new(&f.at(to)).is_dir(), "{to}");
    }
    f.no_temps();
}

#[test]
fn a_folder_is_never_copied_into_itself() {
    const INSIDE: &str = "the copy would be inside the folder it copies";
    let f = Folder::new("folder-inside");
    f.write("site/x.txt", "page");
    let mut inside = vec![
        "site",
        "./site/",
        "site/new",
        "site/new/../inner",
        "sub/../site/new",
    ];
    if cfg!(windows) {
        inside.push("SITE/new");
    }
    if f.link("site", "way") {
        inside.extend(["way", "way/new"]);
    }
    for to in inside {
        fails(copy_all(&f.at("site"), &f.at(to)), INSIDE);
        assert_eq!(std::fs::read_dir(f.at("site")).unwrap().count(), 1, "{to}");
    }
}

/// `outer/b` to `outer` would put `outer/b/b/x.txt` over `outer/b/x.txt`.
#[test]
fn a_folder_is_never_copied_over_its_own_files() {
    let f = Folder::new("folder-over");
    f.write("outer/b/x.txt", "kept");
    f.write("outer/b/b/x.txt", "other");
    fails(
        copy_all(&f.at("outer/b"), &f.at("outer")),
        "the copy would write into the folder it copies",
    );
    assert_eq!(f.read("outer/b/x.txt"), "kept");
    // Without a `b` in it, the copy goes beside it.
    std::fs::remove_dir_all(f.at("outer/b/b")).unwrap();
    copy_all(&f.at("outer/b"), &f.at("outer")).unwrap();
    assert_eq!(
        (f.read("outer/x.txt"), f.read("outer/b/x.txt")),
        ("kept".into(), "kept".into())
    );
}

#[test]
fn a_rename_onto_itself_fails_and_keeps_it() {
    let f = Folder::new("rename-same");
    for to in ["a.txt", "./a.txt", "sub/../a.txt"] {
        fails(rename(&f.at("a.txt"), &f.at(to)), SAME);
        assert_eq!(f.read("a.txt"), "source");
    }
    fails(
        rename(&f.at("sub"), &f.at("sub/")),
        "the two paths name the same folder",
    );
    f.write("sub/b.txt", "b");
    for to in ["sub/in", "sub/../sub/in"] {
        fails(
            rename(&f.at("sub"), &f.at(to)),
            "the folder would be inside itself",
        );
        assert_eq!(f.read("sub/b.txt"), "b");
    }
    // A new case is a new name, also where the two open the same file.
    rename(&f.at("a.txt"), &f.at("A.txt")).unwrap();
    rename(&f.at("sub"), &f.at("SUB")).unwrap();
    let mut names: Vec<_> = (std::fs::read_dir(&f.0).unwrap())
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["A.txt", "SUB"]);
    // A file takes the place of a link to it.
    if f.link("A.txt", "link.txt") {
        rename(&f.at("A.txt"), &f.at("link.txt")).unwrap();
        assert!(!f.is_link("link.txt"));
        assert_eq!(f.read("link.txt"), "source");
    }
}

/// Windows itself would replace the file with the folder.
#[test]
fn a_folder_renamed_onto_a_file_fails_and_keeps_both() {
    let f = Folder::new("rename-over");
    f.write("sub/b.txt", "b");
    let mut onto = vec!["a.txt"];
    if f.link("a.txt", "link.txt") {
        onto.push("link.txt");
    }
    for to in onto {
        fails(
            rename(&f.at("sub"), &f.at(to)),
            "a folder can't replace a file",
        );
        assert_eq!(
            (f.read(to), f.read("sub/b.txt")),
            ("source".into(), "b".into())
        );
    }
}

/// The temporary file's name fits where the file's own does.
#[test]
fn a_file_with_a_long_name_is_written_and_copied() {
    let f = Folder::new("long");
    let (one, two) = ("é".repeat(120), "b".repeat(250));
    write_atomically(&f.at(&one), b"text").unwrap();
    copy(&f.at(&one), &f.at(&two)).unwrap();
    assert_eq!(f.read(&two), "text");
}

/// `/dev/full` takes no byte: `finish` must not say the file is whole the
/// second time.
#[cfg(target_os = "linux")]
#[test]
fn a_writer_whose_finish_failed_is_not_finished() {
    let f = Folder::new("writer-full");
    f.link("/dev/full", "full");
    let id = writers::open(&f.at("full")).unwrap();
    writers::write(id, b"abc").unwrap();
    assert!(writers::finish(id, false).is_err());
    assert!(writers::finish(id, false).is_err());
    writers::close(id);
}

/// The half file goes, not the link to it.
#[test]
fn a_writer_let_go_deletes_the_file_behind_a_link() {
    let f = Folder::new("writer-link");
    f.write("sub/b.txt", "old");
    if f.link("sub/b.txt", "link.txt") {
        let id = writers::open(&f.at("link.txt")).unwrap();
        writers::write(id, b"half").unwrap();
        writers::close(id);
        assert!(f.is_link("link.txt"));
        assert!(!Path::new(&f.at("sub/b.txt")).exists());
    }
}
