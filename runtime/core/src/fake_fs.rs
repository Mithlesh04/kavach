// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Fs` fake of `kavach test` (spec 11.5), for the interpreter and
//! native code: files live in memory, so a test never touches the real
//! disk. A file the case didn't write is decided from its seed the first
//! time the case reaches it, and for some paths the disk is full. A
//! `test` block's disk (11.8) is plain: empty and never full. It keeps
//! the permission bits set on a file, and links to other paths; it has
//! no owners, as Windows has none. Readers and
//! writers (`fs.open`, `fs.create_writer`) are kept by number, below 0,
//! apart from real ones (`opened.rs`). A dry run's disk (8.5) is the real
//! one with its changes over it (`layer.rs`).

use crate::copy_all::{over_a_file, same};
use crate::fs_error::in_the_way;
use std::collections::{BTreeMap, HashMap};
use std::io::{Error, ErrorKind, Result};

mod layer;
mod opened;

pub use layer::{How, Layer};
use opened::Writer;

/// What a file the case didn't write holds, when it is there.
const CONTENTS: [&str; 5] = ["", "hello\nworld\n", "สวัสดี", "{\"a\": 1}", "1,2,3\n"];

/// A path as the case sees it.
#[derive(Clone, Debug)]
enum Entry {
    File(Vec<u8>),
    Folder,
    Missing,
    /// A link, and the path it points to.
    Link(String),
}

/// The case's files.
#[derive(Debug, Default)]
pub struct Disk {
    seed: u64,
    /// A `test` block's disk (11.8): empty at the start and never full.
    pub plain: bool,
    paths: BTreeMap<String, Entry>,
    /// The permission bits set on a path; others have the defaults.
    modes: BTreeMap<String, i64>,
    readers: HashMap<i64, String>,
    writers: HashMap<i64, Writer>,
    /// The number the last reader or writer got.
    last: i64,
    /// A dry run's files, which every call by path goes to instead.
    layer: Option<Box<dyn Layer>>,
}

/// `./a/b/`, `a/c/../b` and `a/b` are the same path.
fn clean(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "." | "" => {}
            ".." if parts.last().is_some_and(|p| *p != "..") => {
                parts.pop();
            }
            ".." if path.starts_with('/') => {}
            part => parts.push(part),
        }
    }
    let root = path.starts_with('/') && !parts.is_empty();
    format!("{}{}", if root { "/" } else { "" }, parts.join("/"))
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

fn not_found() -> Error {
    Error::from(ErrorKind::NotFound)
}

fn is_dir() -> Error {
    Error::from(ErrorKind::IsADirectory)
}

impl Disk {
    pub fn new(seed: u64, plain: bool) -> Disk {
        Disk {
            seed,
            plain,
            ..Disk::default()
        }
    }

    /// The disk of a dry run (spec 8.5): `layer`, with the readers and
    /// writers by number kept here. A program that never makes one links
    /// none of its code (decision 0024).
    pub fn over(layer: Box<dyn Layer>) -> Disk {
        Disk {
            plain: true,
            layer: Some(layer),
            ..Disk::default()
        }
    }

    /// Whether `path` is as on the real disk, so a dry run may read it
    /// there.
    pub fn unchanged(&self, path: &str) -> bool {
        self.layer.as_ref().is_some_and(|l| l.unchanged(path))
    }

    /// Whether writing to `path` fails as on a full disk: decided from
    /// the path, so the case finds the same again.
    fn full_at(&self, path: &str) -> bool {
        if self.plain {
            return false;
        }
        let h = path.bytes().fold(self.seed ^ 0xD15C_F011, |h, b| {
            h.wrapping_mul(0x100_0000_01B3).wrapping_add(u64::from(b))
        });
        (h >> 7) % 6 == 0
    }

    /// What `path` is: decided the first time the case reaches it.
    fn entry(&mut self, path: &str) -> Entry {
        if let Some(e) = self.paths.get(path) {
            return e.clone();
        }
        let has_children = self.paths.keys().any(|k| parent(k) == path);
        let h = path.bytes().fold(self.seed, |h, b| {
            h.wrapping_mul(0x100_0000_01B3).wrapping_add(u64::from(b))
        });
        let e = match h % 3 {
            _ if has_children => Entry::Folder,
            _ if self.plain => Entry::Missing,
            0 => Entry::Missing,
            n => Entry::File(CONTENTS[(h / 3 + n) as usize % CONTENTS.len()].into()),
        };
        self.paths.insert(path.to_string(), e.clone());
        e
    }

    /// `path`, or the path its links lead to.
    fn followed(&mut self, path: &str) -> String {
        let mut path = clean(path);
        for _ in 0..40 {
            match self.entry(&path) {
                Entry::Link(to) => path = to,
                _ => break,
            }
        }
        path
    }

    /// The file's bytes.
    pub fn read(&mut self, path: &str) -> Result<Vec<u8>> {
        if let Some(l) = &self.layer {
            return l.read(path);
        }
        let path = self.followed(path);
        match self.entry(&path) {
            Entry::File(d) => Ok(d),
            Entry::Folder => Err(is_dir()),
            Entry::Missing | Entry::Link(_) => Err(not_found()),
        }
    }

    /// The file's text, which must be UTF-8.
    pub fn read_text(&mut self, path: &str) -> Result<String> {
        String::from_utf8(self.read(path)?)
            .map_err(|_| Error::new(ErrorKind::InvalidData, "not UTF-8"))
    }

    /// Replaces the file with `data`, or adds it at the end (`append`).
    pub fn write(&mut self, path: &str, mut data: Vec<u8>, append: bool) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.write(path, data, if append { How::Append } else { How::Replace });
        }
        let path = self.followed(path);
        if self.full_at(&path) {
            return Err(Error::other("no space left on device"));
        }
        match self.entry(&path) {
            Entry::Folder => return Err(is_dir()),
            Entry::File(mut before) if append => {
                before.extend(data);
                data = before;
            }
            _ => {}
        }
        self.paths.insert(path, Entry::File(data));
        Ok(())
    }

    pub fn exists(&mut self, path: &str) -> bool {
        if let Some(l) = &self.layer {
            return l.exists(path);
        }
        let path = self.followed(path);
        !matches!(self.entry(&path), Entry::Missing | Entry::Link(_))
    }

    /// The names in a folder, sorted.
    pub fn list(&mut self, path: &str) -> Result<Vec<String>> {
        if let Some(l) = &self.layer {
            return l.list(path);
        }
        let path = self.followed(path);
        match self.entry(&path) {
            Entry::Folder => {}
            Entry::File(_) | Entry::Link(_) => return Err(Error::other("not a folder")),
            Entry::Missing => return Err(not_found()),
        }
        Ok((self.paths.iter())
            .filter(|(k, e)| parent(k) == path && !matches!(e, Entry::Missing))
            .map(|(k, _)| k.rsplit('/').next().unwrap_or(k).to_string())
            .collect())
    }

    /// Removes a file or an empty folder.
    pub fn remove(&mut self, path: &str) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.remove(path);
        }
        let path = clean(path);
        if let Entry::Missing = self.entry(&path) {
            return Err(not_found());
        }
        if self.paths.keys().any(|k| parent(k) == path) {
            return Err(Error::other("folder not empty"));
        }
        self.modes.remove(&path);
        self.paths.insert(path, Entry::Missing);
        Ok(())
    }

    /// Makes a folder and its missing parents.
    pub fn create_dir(&mut self, path: &str) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.create_dir(path);
        }
        let path = clean(path);
        let mut at = path.as_str();
        while !at.is_empty() {
            if let Entry::File(_) | Entry::Link(_) = self.entry(at) {
                return Err(Error::other("a file is in the way"));
            }
            self.paths.insert(at.to_string(), Entry::Folder);
            at = parent(at);
        }
        Ok(())
    }

    /// A file's details, as `file_info::stat` gives them: a link is
    /// described itself. The case's files have no owners, as on Windows,
    /// and never change by the clock.
    pub fn stat(&mut self, path: &str) -> Result<[i64; 7]> {
        if let Some(l) = &self.layer {
            return l.stat(path);
        }
        let path = clean(path);
        let (kind, size) = match self.entry(&path) {
            Entry::File(d) => (0, d.len() as i64),
            Entry::Folder => (1, 0),
            Entry::Link(to) => (2, to.len() as i64),
            Entry::Missing => return Err(not_found()),
        };
        let mode = self.mode(&path);
        Ok([kind, size, 0, i64::from(mode & 0o222 == 0), mode, -1, -1])
    }

    /// The permission bits of `path`: those set on it, or the defaults.
    fn mode(&mut self, path: &str) -> i64 {
        if let Some(m) = self.modes.get(path) {
            return *m;
        }
        match self.entry(path) {
            Entry::Folder => 0o755,
            Entry::Link(_) => 0o777,
            _ => 0o644,
        }
    }

    /// Makes the file read-only, or the owner may write it again.
    pub fn set_read_only(&mut self, path: &str, read_only: bool) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.set_read_only(path, read_only);
        }
        let path = self.existing(path)?;
        let mode = self.mode(&path);
        let mode = if read_only {
            mode & !0o222
        } else {
            mode | 0o200
        };
        self.modes.insert(path, mode);
        Ok(())
    }

    /// Sets the permission bits, `0o0` to `0o7777`.
    pub fn set_permissions(&mut self, path: &str, mode: i64) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.set_permissions(path, mode);
        }
        if !(0..=0o7777).contains(&mode) {
            return Err(Error::other("permissions are 0o0 to 0o7777"));
        }
        let path = self.existing(path)?;
        self.modes.insert(path, mode);
        Ok(())
    }

    /// The disk in memory has no owners, as Windows has none: keeping
    /// both (-1) does nothing, and giving one fails.
    pub fn set_owner(&mut self, path: &str, owner: i64, group: i64) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.set_owner(path, owner, group);
        }
        self.existing(path)?;
        if owner != -1 || group != -1 {
            return Err(Error::other(
                "owners and groups are Unix ids: the disk in memory has none",
            ));
        }
        Ok(())
    }

    /// The path a change of `path` changes, through its links, when
    /// something is there.
    fn existing(&mut self, path: &str) -> Result<String> {
        let path = self.followed(path);
        match self.entry(&path) {
            Entry::Missing | Entry::Link(_) => Err(not_found()),
            _ => Ok(path),
        }
    }

    /// `rename`, `copy`, `copy_all` or `remove_all` (`how`) of `path` and
    /// everything under it, to `to`.
    pub fn move_tree(&mut self, how: &str, path: &str, to: &str) -> Result<()> {
        let moved = match &mut self.layer {
            Some(l) => l.move_tree(how, path, to),
            None => self.move_here(how, path, to),
        };
        moved.map_err(|e| in_the_way(to, e))
    }

    fn move_here(&mut self, how: &str, path: &str, to: &str) -> Result<()> {
        let shown = to;
        let (mut path, mut to) = (clean(path), clean(to));
        // A copy copies what a link points to, as a real one does.
        if how == "copy" {
            path = self.followed(&path);
        }
        let entry = self.entry(&path);
        if let Entry::Missing = entry {
            return Err(not_found());
        }
        let folder = matches!(entry, Entry::Folder);
        // The copy of a file changes the file a link at `to` points to.
        if how.starts_with("copy") && matches!(entry, Entry::File(_)) {
            let end = self.followed(&to);
            if !matches!(self.entry(&end), Entry::Missing) {
                to = end;
            }
        }
        // Onto itself, or a link over what it points to.
        if how != "remove_all"
            && !(how == "copy_all" && folder)
            && (path == to || self.followed(&path) == to)
        {
            return Err(same(if folder { "folder" } else { "file" }));
        }
        if how != "remove_all" && !folder && matches!(self.entry(&to), Entry::Folder) {
            return Err(is_dir());
        }
        let under: Vec<(String, Entry)> = (self.paths.iter())
            .filter(|(k, _)| *k == &path || k.starts_with(&format!("{path}/")))
            .map(|(k, e)| (k.clone(), e.clone()))
            .collect();
        if how == "copy" && folder {
            return Err(Error::other("a folder: copy its files one by one"));
        }
        let into_itself = to == path || to.starts_with(&format!("{path}/"));
        if how == "copy_all" && into_itself && folder {
            return Err(Error::other(
                "the copy would be inside the folder it copies",
            ));
        }
        if how == "rename" && into_itself {
            return Err(Error::other("the folder would be inside itself"));
        }
        if how == "rename" && folder && matches!(self.entry(&to), Entry::File(_) | Entry::Link(_)) {
            return Err(over_a_file());
        }
        if how == "rename" && folder && self.list(&to).is_ok_and(|l| !l.is_empty()) {
            return Err(Error::from(ErrorKind::DirectoryNotEmpty));
        }
        // `outer/b` to `outer`: a folder `b` in it would be copied over it.
        if how == "copy_all"
            && let Some(rest) = path.strip_prefix(&format!("{to}/"))
            && under
                .iter()
                .any(|(k, _)| k.starts_with(&format!("{path}/{rest}/")))
        {
            return Err(Error::other(
                "the copy would write into the folder it copies",
            ));
        }
        // A folder never takes a file's place, nor a file a folder's. Only
        // `to` itself is decided here, not what may be in it.
        if how == "copy_all" && folder {
            let end = self.followed(&to);
            let mut meets = matches!(self.entry(&end), Entry::File(_));
            for (k, e) in &under[1..] {
                match (e, self.paths.get(&format!("{to}{}", &k[path.len()..]))) {
                    (Entry::Folder, Some(Entry::File(_))) => meets = true,
                    (Entry::File(_), Some(Entry::Folder)) => {
                        return Err(in_the_way(
                            &format!("{shown}{}", &k[path.len()..]),
                            is_dir(),
                        ));
                    }
                    _ => {}
                }
            }
            if meets {
                return Err(Error::from(ErrorKind::AlreadyExists));
            }
        }
        for (k, e) in under {
            // Each file keeps its permissions (spec 14.3).
            let mode = self.modes.get(&k).copied();
            if how == "rename" || how == "remove_all" {
                self.paths.insert(k.clone(), Entry::Missing);
                self.modes.remove(&k);
            }
            if how != "remove_all" {
                let new = format!("{to}{}", &k[path.len()..]);
                match mode {
                    Some(m) => self.modes.insert(new.clone(), m),
                    None => self.modes.remove(&new),
                };
                self.paths.insert(new, e);
            }
        }
        Ok(())
    }

    /// A link at `link` to `target`, relative to the link's folder: it
    /// reads what the target holds then, and the target need not exist.
    pub fn symlink(&mut self, target: &str, link: &str) -> Result<()> {
        if let Some(l) = &mut self.layer {
            return l.symlink(target, link);
        }
        let link = clean(link);
        let target = match link.rsplit_once('/') {
            Some((folder, _)) if !target.starts_with('/') => format!("{folder}/{target}"),
            _ => target.to_string(),
        };
        if !matches!(self.entry(&link), Entry::Missing) {
            return Err(Error::from(ErrorKind::AlreadyExists));
        }
        self.paths.insert(link, Entry::Link(clean(&target)));
        Ok(())
    }
}

#[cfg(test)]
#[path = "fake_fs_tests.rs"]
mod tests;
