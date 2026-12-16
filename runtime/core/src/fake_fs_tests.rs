// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::Disk;
use crate::dry_disk::DryDisk;
use crate::file_info::{set_read_only, tests::scratch};
use crate::files::error_variant;
use crate::fs_error::error_path;

/// A `test` block's disk starts empty, keeps what is written, and
/// a writer's file holds its bytes only once finished.
#[test]
fn a_plain_disk_keeps_what_is_written() {
    let mut d = Disk::new(7, true);
    assert!(!d.exists("a.txt"));
    d.write("./a.txt", b"one\n".to_vec(), false).unwrap();
    d.write("a.txt", b"two\n".to_vec(), true).unwrap();
    assert_eq!(d.read_text("a.txt").unwrap(), "one\ntwo\n");
    d.create_dir("logs/old").unwrap();
    d.move_tree("copy", "a.txt", "logs/b.txt").unwrap();
    assert_eq!(d.list("logs").unwrap(), ["b.txt", "old"]);
    let w = d.writer_open("logs/c.txt").unwrap();
    d.writer_write(w, b"abc").unwrap();
    let r = d.reader_open("logs/c.txt").unwrap();
    assert_eq!(d.reader_size(r).unwrap(), 0);
    assert_eq!(d.writer_finish(w).unwrap(), 3);
    assert!(d.writer_write(w, b"d").is_err());
    assert_eq!(d.reader_read(r, 1, 5).unwrap(), b"bc");
    d.move_tree("remove_all", "logs", "").unwrap();
    assert!(!d.exists("logs/b.txt"));
    assert!(d.read("logs").is_err());
}

/// The disk keeps the permission bits set on a file, through renames and
/// copies; it has no owners; a link reads what its target holds now.
#[test]
fn permissions_owners_and_links() {
    let mut d = Disk::new(7, true);
    d.write("a.sh", b"echo\n".to_vec(), false).unwrap();
    // [kind, size, modified, read-only, bits, owner, group]
    assert_eq!(d.stat("a.sh").unwrap(), [0, 5, 0, 0, 0o644, -1, -1]);
    d.set_permissions("a.sh", 0o755).unwrap();
    assert_eq!(d.stat("a.sh").unwrap()[3..5], [0, 0o755]);
    d.set_read_only("a.sh", true).unwrap();
    assert_eq!(d.stat("a.sh").unwrap()[3..5], [1, 0o555]);
    d.set_read_only("a.sh", false).unwrap();
    assert_eq!(d.stat("a.sh").unwrap()[3..5], [0, 0o755]);
    assert!(d.set_permissions("a.sh", 0o10000).is_err());
    d.move_tree("copy", "a.sh", "b.sh").unwrap();
    d.move_tree("rename", "b.sh", "c.sh").unwrap();
    assert_eq!(d.stat("c.sh").unwrap()[4], 0o755);
    assert!(d.set_owner("c.sh", -1, -1).is_ok());
    assert!(d.set_owner("c.sh", 1000, -1).is_err());
    assert!(d.set_owner("none.sh", -1, -1).is_err());

    d.create_dir("notes").unwrap();
    d.symlink("../c.sh", "notes/run").unwrap();
    assert_eq!(d.stat("notes/run").unwrap()[0], 2);
    assert_eq!(d.read_text("notes/run").unwrap(), "echo\n");
    d.write("notes/run", b"ls\n".to_vec(), false).unwrap();
    assert_eq!(d.read_text("c.sh").unwrap(), "ls\n");
    assert_eq!(d.list("notes").unwrap(), ["run"]);
    assert!(d.symlink("c.sh", "notes/run").is_err());
    d.remove("notes/run").unwrap();
    assert!(d.exists("c.sh"));
    d.symlink("gone.txt", "dangling").unwrap();
    assert!(!d.exists("dangling"));
}

/// The disk refuses what the real one does when two paths meet, and the
/// source is kept (`copy_all_tests.rs`).
#[test]
fn meeting_paths_keep_the_source() {
    let mut d = Disk::new(7, true);
    d.write("a.txt", b"source".to_vec(), false).unwrap();
    d.create_dir("sub").unwrap();
    d.symlink("a.txt", "link").unwrap();
    let mut refused = |how: &str, from: &str, to: &str, reason: &str| {
        let e = d.move_tree(how, from, to).unwrap_err();
        assert_eq!(e.to_string(), reason, "{how} {from} {to}");
        assert_eq!(d.read_text("a.txt").unwrap(), "source");
        assert_eq!(d.read_text("link").unwrap(), "source");
    };
    let same = "the two paths name the same file";
    for how in ["copy", "copy_all", "rename"] {
        for to in ["a.txt", "./a.txt", "sub/../a.txt"] {
            refused(how, "a.txt", to, same);
            refused(how, "link", to, same);
        }
        refused(how, "a.txt", "sub", "is a directory");
        refused(how, "link", "link", same);
    }
    for to in ["a.txt", "link"] {
        refused("rename", "sub", to, "a folder can't replace a file");
    }
    refused("copy", "a.txt", "link", same);
    refused("copy_all", "a.txt", "link", same);
    refused(
        "rename",
        "sub",
        "sub/",
        "the two paths name the same folder",
    );
    refused(
        "rename",
        "sub",
        "sub/in",
        "the folder would be inside itself",
    );

    d.write("outer/b/x.txt", b"kept".to_vec(), false).unwrap();
    d.move_tree("copy_all", "outer/b", "outer").unwrap();
    assert_eq!(d.read_text("outer/x.txt").unwrap(), "kept");
    d.write("outer/b/b/x.txt", b"other".to_vec(), false)
        .unwrap();
    let e = d.move_tree("copy_all", "outer/b", "outer").unwrap_err();
    assert_eq!(
        e.to_string(),
        "the copy would write into the folder it copies"
    );
    assert_eq!(d.read_text("outer/b/x.txt").unwrap(), "kept");
}

/// Every file the matrix below starts with; `empty` is a folder too, and
/// `fixed` is read-only.
const FILES: [&str; 8] = [
    "file",
    "other",
    "fixed",
    "dir/in",
    "deep/sub/x",
    "full/x",
    "clash/in/y",
    "clash/sub",
];

/// Files and folders moved and copied onto a file, a read-only one, an
/// empty folder, a full one, one whose names meet theirs, and into a folder
/// that isn't there: the real disk, a dry run's and the fake one give the
/// same `FsError`, if any, and hold the same files after. Its path is the
/// one that caused it. The fake disk makes folders as needed and only
/// notes the read-only bit (spec 11.5), so there it does more.
#[test]
fn every_disk_refuses_the_same_moves() {
    let mut refused = 0;
    for how in ["rename", "copy", "copy_all"] {
        for from in ["file", "dir", "deep", "nowhere"] {
            for to in [
                "other", "fixed", "empty", "full", "clash", "new", "gone/new",
            ] {
                let dir = scratch("disks");
                let at = |p: &str| format!("{}/{p}", dir.to_string_lossy());
                let mut fake = Disk::new(7, true);
                for p in FILES {
                    if let Some((folder, _)) = p.rsplit_once('/') {
                        fake.create_dir(folder).unwrap();
                        std::fs::create_dir_all(at(folder)).unwrap();
                    }
                    fake.write(p, p.into(), false).unwrap();
                    std::fs::write(at(p), p).unwrap();
                }
                fake.create_dir("empty").unwrap();
                std::fs::create_dir(at("empty")).unwrap();
                set_read_only(&at("fixed"), true).unwrap();
                // The `FsError` and the path it names, in the folder.
                let said = |r: std::io::Result<()>| {
                    r.map_err(|e| {
                        let path = error_path(from, &e).replace(&at(""), "");
                        (error_variant(&at(&path), &e), path)
                    })
                };
                // The dry run first: it changes nothing on the real disk.
                let mut dry = Disk::over(Box::new(DryDisk::default()));
                let of_dry = said(dry.move_tree(how, &at(from), &at(to)));
                let of_fake = said(fake.move_tree(how, from, to));
                let mut held = Vec::new();
                for p in FILES {
                    for name in [p.into(), p.replacen(from, to, 1), format!("{to}/{p}")] {
                        let in_dry = dry.read(&at(&name)).ok();
                        let in_fake = fake.read(&name).ok();
                        held.push((name, in_dry, in_fake));
                    }
                }
                let real = said(match how {
                    "rename" => crate::file_info::rename(&at(from), &at(to)),
                    "copy" => crate::file_info::copy(&at(from), &at(to)),
                    _ => crate::copy_all::copy_all(&at(from), &at(to)),
                });
                let what = format!("{how} {from} {to}");
                assert_eq!(of_dry, real, "dry: {what}");
                let does_more = matches!(&real, Err(("NotFound" | "Denied", p)) if p == to);
                assert!(of_fake == real || does_more, "fake: {what}: {of_fake:?}");
                if let Err((_, path)) = &real {
                    let is_from = from == "nowhere" || how == "copy" && from != "file";
                    let cause = if is_from { from } else { to };
                    let further_in = path.starts_with(&format!("{cause}/"));
                    assert!(path == cause || further_in, "{what} names {path}");
                    refused += 1;
                }
                for (name, in_dry, in_fake) in held {
                    let there = std::fs::read(at(&name)).ok();
                    assert_eq!(in_dry, there, "dry: {what}: {name}");
                    assert!(does_more || in_fake == there, "fake: {what}: {name}");
                }
                if std::path::Path::new(&at("fixed")).exists() {
                    set_read_only(&at("fixed"), false).unwrap();
                }
                std::fs::remove_dir_all(&dir).unwrap();
            }
        }
    }
    assert!(refused >= 40, "{refused}");
}

/// A link that can't be made is at fault itself, not what it leads to: on
/// a name already there, and in a folder that isn't (which the fake disk
/// makes).
#[test]
fn a_link_that_fails_names_the_link() {
    let dir = scratch("disk-links");
    let at = |p: &str| format!("{}/{p}", dir.to_string_lossy());
    std::fs::write(at("there"), "there").unwrap();
    let mut dry = Disk::over(Box::new(DryDisk::default()));
    let mut fake = Disk::new(7, true);
    fake.write(&at("there"), b"there".to_vec(), false).unwrap();
    for link in [at("there"), at("gone/link")] {
        let real = crate::file_info::symlink("a.txt", &link).unwrap_err();
        assert_eq!(error_path("a.txt", &real), link);
        let of_dry = dry.symlink("a.txt", &link).unwrap_err();
        assert_eq!(error_path("a.txt", &of_dry), link);
        if let Err(e) = fake.symlink("a.txt", &link) {
            assert_eq!(error_path("a.txt", &e), link);
        }
    }
    assert!(fake.symlink("a.txt", &at("there")).is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
