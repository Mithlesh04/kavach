// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::DryDisk;
use crate::copy_all::copy_all;
use crate::fake_fs::{How, Layer};
use crate::file_info::{self, tests::scratch};
use crate::files::{error_variant, write_atomically};
use crate::seeded::split_mix;
use std::io::Result;
use std::path::Path;

/// Everything under `dir`: each path with its details and contents.
fn snapshot(dir: &Path) -> Vec<(String, [i64; 7], Vec<u8>)> {
    let mut out = Vec::new();
    let mut names: Vec<_> = (std::fs::read_dir(dir).unwrap())
        .map(|e| e.unwrap().path())
        .collect();
    names.sort();
    for p in names {
        let shown = p.to_string_lossy().into_owned();
        let stat = file_info::stat(&shown).unwrap();
        let data = match stat[0] {
            0 => std::fs::read(&p).unwrap(),
            2 => (std::fs::read_link(&p).unwrap().to_string_lossy())
                .as_bytes()
                .to_vec(),
            _ => Vec::new(),
        };
        out.push((shown, stat, data));
        if stat[0] == 1 {
            out.extend(snapshot(&p));
        }
    }
    out
}

/// A folder with files, folders and, where the system makes them, links.
fn filled(dir: &Path) {
    let at = |p: &str| dir.join(p);
    std::fs::create_dir_all(at("d/e")).unwrap();
    std::fs::create_dir_all(at("empty")).unwrap();
    for (p, text) in [
        ("a", "alpha"),
        ("b", "beta"),
        ("d/a", "deep"),
        ("d/e/b", ""),
    ] {
        std::fs::write(at(p), text).unwrap();
    }
    if cfg!(unix) {
        for (to, link) in [
            ("a", "la"),
            ("d", "ld"),
            ("nowhere", "lost"),
            ("../a", "d/up"),
        ] {
            file_info::symlink(to, &at(link).to_string_lossy()).unwrap();
        }
    }
}

/// One change of a disk, by its number, on two paths.
fn real(op: u64, p: &str, q: &str, data: &[u8]) -> Result<()> {
    use std::io::Write;
    match op {
        0 => write_atomically(p, data),
        1 => (std::fs::OpenOptions::new().create(true).append(true))
            .open(p)
            .and_then(|mut f| f.write_all(data)),
        2 => std::fs::write(p, data),
        3 if Path::new(p).is_dir() && !Path::new(p).is_symlink() => std::fs::remove_dir(p),
        3 => std::fs::remove_file(p),
        4 => std::fs::create_dir_all(p),
        5 => file_info::set_permissions(p, 0o700),
        6 => file_info::rename(p, q),
        7 => file_info::copy(p, q),
        8 => copy_all(p, q),
        9 => file_info::remove_all(p),
        _ => file_info::symlink("a", p),
    }
}

fn layered(d: &mut DryDisk, op: u64, p: &str, q: &str, data: &[u8]) -> Result<()> {
    match op {
        0 => d.write(p, data.to_vec(), How::Replace),
        1 => d.write(p, data.to_vec(), How::Append),
        2 => d.write(p, data.to_vec(), How::InPlace),
        3 => d.remove(p),
        4 => d.create_dir(p),
        5 => d.set_permissions(p, 0o700),
        6 => d.move_tree("rename", p, q),
        7 => d.move_tree("copy", p, q),
        8 => d.move_tree("copy_all", p, q),
        9 => d.move_tree("remove_all", p, ""),
        _ => d.symlink("a", p),
    }
}

const PATHS: [&str; 18] = [
    "a", "b", "c", "d", "d/a", "d/c", "d/e", "d/e/b", "d/e/c", "empty", "empty/a", "la", "ld",
    "ld/a", "ld/c", "lost", "d/up", "d/../b",
];

/// The same random changes to a real folder and, through a dry run's
/// disk, to its twin: after each, both read the same at every path, and
/// the twin on the disk never changes.
#[test]
fn a_dry_runs_disk_acts_as_the_real_one_and_changes_nothing() {
    let mut state = 2026;
    let rounds = (0..60).map(|round| twins(round, &mut state));
    let wrong: Vec<String> = rounds.filter_map(|r| r.err()).take(5).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// Whether an error says that its two paths meet.
fn meets(e: &std::io::Error) -> bool {
    let e = e.to_string();
    ["the two paths name", "would be inside", "would write into"]
        .iter()
        .any(|why| e.contains(why))
}

/// A copy, a rename and a whole copy onto itself, in each spelling and
/// through links, of a file on the disk and of one the run made: refused
/// in the words of the real disk, with nothing changed.
#[test]
fn a_path_onto_itself_is_refused_as_on_the_real_disk() {
    let (real_dir, twin) = (scratch("dry-same-real"), scratch("dry-same-twin"));
    filled(&real_dir);
    filled(&twin);
    std::fs::create_dir_all(real_dir.join("d/e/e")).unwrap();
    std::fs::create_dir_all(twin.join("d/e/e")).unwrap();
    let before = snapshot(&twin);
    let full = |dir: &Path, p: &str| format!("{}/{p}", dir.to_string_lossy());
    let mut d = DryDisk::default();
    std::fs::write(full(&real_dir, "new"), "made").unwrap();
    d.write(&full(&twin, "new"), b"made".to_vec(), How::Replace)
        .unwrap();
    let mut pairs = vec![
        ("a", "a"),
        ("a", "./a"),
        ("a", "d/../a"),
        ("new", "new"),
        ("new", "d/../new"),
        ("d", "d"),
        ("d", "d/inside"),
        ("d/e", "d"),
    ];
    if cfg!(unix) {
        pairs.extend([("a", "la"), ("la", "a"), ("la", "la"), ("ld", "d")]);
        pairs.extend([("d/a", "ld/a"), ("ld/a", "d/a"), ("d/up", "a")]);
    }
    if cfg!(windows) {
        pairs.extend([("a", "A"), ("d/a", "D/a")]);
    }
    let mut refused = 0;
    for (p, q) in pairs {
        for op in [6, 7, 8] {
            // These two are no refusal: the link is replaced by the file,
            // and the file gets its name in another case.
            if op == 6 && [("a", "la"), ("a", "A")].contains(&(p, q)) {
                continue;
            }
            let want = real(op, &full(&real_dir, p), &full(&real_dir, q), b"");
            let got = layered(&mut d, op, &full(&twin, p), &full(&twin, q), b"");
            let (want, got) = (want.unwrap_err(), got.unwrap_err());
            if meets(&want) || meets(&got) {
                assert_eq!(want.to_string(), got.to_string(), "{op} {p} {q}");
                refused += 1;
            }
            assert_eq!(d.read(&full(&twin, "a")).unwrap(), b"alpha", "{op} {p} {q}");
            assert_eq!(d.read(&full(&twin, "new")).unwrap(), b"made");
            assert_eq!(std::fs::read(real_dir.join("a")).unwrap(), b"alpha");
        }
    }
    assert!(refused >= 18, "{refused} refused");
    assert_eq!(d.changed.len(), 1, "only `new`: {:?}", d.changed);
    assert!(before == snapshot(&twin));
    std::fs::remove_dir_all(&real_dir).unwrap();
    std::fs::remove_dir_all(&twin).unwrap();
}

/// A writer let go before `finish`, on a link: the file it leads to is
/// deleted, as on the real disk.
#[cfg(unix)]
#[test]
fn a_writer_let_go_on_a_link_deletes_the_file() {
    let dir = scratch("dry-writer");
    filled(&dir);
    let at = |p: &str| format!("{}/{p}", dir.to_string_lossy());
    let mut disk = crate::fake_fs::Disk::over(Box::new(DryDisk::default()));
    let id = disk.writer_open(&at("la")).unwrap();
    disk.writer_close(id);
    assert!(disk.stat(&at("la")).is_ok() && disk.read(&at("a")).is_err());
    assert_eq!(std::fs::read(dir.join("a")).unwrap(), b"alpha");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// One round: 12 changes, or the changes up to the first difference.
fn twins(round: u64, state: &mut u64) -> std::result::Result<(), String> {
    let ops = if cfg!(unix) { 11 } else { 10 };
    let (real_dir, twin) = (scratch("dry-real"), scratch("dry-twin"));
    filled(&real_dir);
    filled(&twin);
    let before = snapshot(&twin);
    let mut d = DryDisk::default();
    let mut done = Vec::new();
    for step in 0..12 {
        let op = split_mix(state) % ops;
        let p = PATHS[(split_mix(state) % 18) as usize];
        let q = PATHS[(split_mix(state) % 18) as usize];
        let data = format!("{round}.{step}");
        let full = |dir: &Path, p: &str| format!("{}/{p}", dir.to_string_lossy());
        let (rp, rq) = (full(&real_dir, p), full(&real_dir, q));
        let (tp, tq) = (full(&twin, p), full(&twin, q));
        let want = real(op, &rp, &rq, data.as_bytes());
        let got = layered(&mut d, op, &tp, &tq, data.as_bytes());
        done.push(format!("{op} {p} {q}: {want:?}, layered {got:?}"));
        let wrong = |what: String| Err(format!("{what} after\n  {}", done.join("\n  ")));
        if want.is_ok() != got.is_ok() {
            return wrong("another outcome".into());
        }
        if let (Err(w), Err(g)) = (&want, &got)
            && cfg!(unix)
            && [0, 1, 2, 3, 5].contains(&op)
            && error_variant(&rp, w) != error_variant(&tp, g)
        {
            return wrong("another error".into());
        }
        // Why two paths that meet are refused (spec 14.3), word for word.
        if let (Err(w), Err(g)) = (&want, &got)
            && [6, 7, 8].contains(&op)
            && (meets(w) || meets(g))
            && w.to_string() != g.to_string()
        {
            return wrong("another reason".into());
        }
        // A copy that fails partway may stop elsewhere.
        if op == 8 && want.is_err() {
            break;
        }
        for p in PATHS {
            let (r, t) = (full(&real_dir, p), full(&twin, p));
            let mut names: Vec<String> = (std::fs::read_dir(&r).into_iter().flatten())
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            let kind = |s: Result<[i64; 7]>| s.ok().map(|s| (s[0], s[1], s[4], s[5]));
            let there = (
                Path::new(&r).exists(),
                std::fs::read(&r).ok(),
                names,
                kind(file_info::stat(&r)),
            );
            let layered = (
                d.exists(&t),
                d.read(&t).ok(),
                d.list(&t).unwrap_or_default(),
                kind(d.stat(&t)),
            );
            if there != layered {
                return wrong(format!("{p} is {there:?}, layered {layered:?}"));
            }
        }
    }
    if before != snapshot(&twin) {
        return Err(format!("the disk changed after\n  {}", done.join("\n  ")));
    }
    std::fs::remove_dir_all(&real_dir).unwrap();
    std::fs::remove_dir_all(&twin).unwrap();
    Ok(())
}

/// Parts of a file, and whether a path may still be read from the disk.
#[test]
fn parts_are_read_and_changes_are_known() {
    let dir = scratch("dry-parts");
    std::fs::create_dir_all(dir.join("d")).unwrap();
    std::fs::write(dir.join("a"), "0123456789").unwrap();
    let at = |p: &str| format!("{}/{p}", dir.to_string_lossy());
    let mut d = DryDisk::default();
    assert_eq!(d.read_part(&at("a"), 2, 3).unwrap(), b"234");
    assert!(d.unchanged(&at("a")) && d.unchanged(&at("d")));
    d.write(&at("d/b"), b"new".to_vec(), How::Replace).unwrap();
    assert!(d.unchanged(&at("a")) && !d.unchanged(&at("d")) && !d.unchanged(&at("d/b")));
    d.write(&at("a"), b"ab".to_vec(), How::Append).unwrap();
    assert_eq!(d.read_part(&at("a"), 8, 9).unwrap(), b"89ab");
    assert_eq!(d.size(&at("a")).unwrap(), 12);
    assert!(!d.unchanged(&at("a")));
    d.set_read_only(&at("a"), true).unwrap();
    assert!(d.write(&at("a"), Vec::new(), How::Append).is_err());
    assert_eq!(std::fs::read(dir.join("a")).unwrap(), b"0123456789");
    std::fs::remove_dir_all(&dir).unwrap();
}
