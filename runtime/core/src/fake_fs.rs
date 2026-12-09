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
//! apart from real ones.

use crate::files::readers::span;
use std::collections::{BTreeMap, HashMap};
use std::io::{Error, ErrorKind, Result};

/// What a file the case didn't write holds, when it is there.
const CONTENTS: [&str; 5] = ["", "hello\nworld\n", "नमस्ते", "{\"a\": 1}", "1,2,3\n"];

/// A path as the case sees it.
#[derive(Clone, Debug)]
enum Entry {
    File(Vec<u8>),
    Folder,
    Missing,
    /// A link, and the path it points to.
    Link(String),
}

/// A writer's file, the bytes it gathered, and whether it is finished.
#[derive(Debug)]
struct Writer {
    path: String,
    data: Vec<u8>,
    finished: bool,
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
}

/// `./a/b/` and `a/b` are the same path.
fn clean(path: &str) -> String {
    path.trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

fn parent(path: &str) -> &str {
    path.rfind('/').map_or("", |i| &path[..i])
}

fn not_found() -> Error {
    Error::from(ErrorKind::NotFound)
}

fn is_dir() -> Error {
    Error::other("is a folder")
}

impl Disk {
    pub fn new(seed: u64, plain: bool) -> Disk {
        Disk {
            seed,
            plain,
            ..Disk::default()
        }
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
        let path = self.followed(path);
        !matches!(self.entry(&path), Entry::Missing | Entry::Link(_))
    }

    /// The names in a folder, sorted.
    pub fn list(&mut self, path: &str) -> Result<Vec<String>> {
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
        let (mut path, to) = (clean(path), clean(to));
        // A copy copies what a link points to, as a real one does.
        if how == "copy" {
            path = self.followed(&path);
        }
        if let Entry::Missing = self.entry(&path) {
            return Err(not_found());
        }
        let under: Vec<(String, Entry)> = (self.paths.iter())
            .filter(|(k, _)| *k == &path || k.starts_with(&format!("{path}/")))
            .map(|(k, e)| (k.clone(), e.clone()))
            .collect();
        if how == "copy" && !matches!(self.entry(&path), Entry::File(_)) {
            return Err(Error::other("a folder: copy its files one by one"));
        }
        let into_itself = to == path || to.starts_with(&format!("{path}/"));
        if how == "copy_all" && into_itself && matches!(self.entry(&path), Entry::Folder) {
            return Err(Error::other(
                "the copy would be inside the folder it copies",
            ));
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
        let link = clean(link);
        let target = match link.rsplit_once('/') {
            Some((folder, _)) if !target.starts_with('/') => format!("{folder}/{target}"),
            _ => target.to_string(),
        };
        // `notes/../c.sh` is `c.sh`.
        let mut parts: Vec<&str> = Vec::new();
        for part in target.split('/') {
            match part {
                "." | "" => {}
                ".." => {
                    parts.pop();
                }
                part => parts.push(part),
            }
        }
        let root = if target.starts_with('/') { "/" } else { "" };
        let target = format!("{root}{}", parts.join("/"));
        if !matches!(self.entry(&link), Entry::Missing) {
            return Err(Error::from(ErrorKind::AlreadyExists));
        }
        self.paths.insert(link, Entry::Link(target));
        Ok(())
    }

    fn number(&mut self) -> i64 {
        self.last -= 1;
        self.last
    }

    /// Opens the file at `path` to read: its reader's number.
    pub fn reader_open(&mut self, path: &str) -> Result<i64> {
        self.read(path)?;
        let n = self.number();
        self.readers.insert(n, path.to_string());
        Ok(n)
    }

    /// The path reader `id` reads.
    pub fn reader_path(&self, id: i64) -> String {
        self.readers.get(&id).cloned().unwrap_or_default()
    }

    /// The bytes `at..at + n` of the file reader `id` reads, as it is now.
    pub fn reader_read(&mut self, id: i64, at: i64, n: i64) -> Result<Vec<u8>> {
        let path = self.reader_path(id);
        let data = self.read(&path)?;
        let (start, end) = span(data.len() as u64, at, n);
        Ok(data[start as usize..end as usize].to_vec())
    }

    /// The size of the file reader `id` reads, now.
    pub fn reader_size(&mut self, id: i64) -> Result<i64> {
        let path = self.reader_path(id);
        Ok(self.read(&path)?.len() as i64)
    }

    pub fn reader_close(&mut self, id: i64) {
        self.readers.remove(&id);
    }

    /// Makes the file at `path` empty, as a real writer does, and gives
    /// its writer's number.
    pub fn writer_open(&mut self, path: &str) -> Result<i64> {
        self.write(path, Vec::new(), false)?;
        let n = self.number();
        let path = path.to_string();
        let w = Writer {
            path,
            data: Vec::new(),
            finished: false,
        };
        self.writers.insert(n, w);
        Ok(n)
    }

    /// The path writer `id` writes.
    pub fn writer_path(&self, id: i64) -> String {
        self.writers
            .get(&id)
            .map(|w| w.path.clone())
            .unwrap_or_default()
    }

    /// Gathers `data`: it reaches the file at `finish`.
    pub fn writer_write(&mut self, id: i64, data: &[u8]) -> Result<()> {
        match self.writers.get_mut(&id) {
            Some(w) if !w.finished => {
                w.data.extend_from_slice(data);
                Ok(())
            }
            _ => Err(Error::other("finished")),
        }
    }

    /// Writes what writer `id` gathered, the first time, and gives how
    /// many bytes the file holds.
    pub fn writer_finish(&mut self, id: i64) -> Result<i64> {
        let Some(w) = self.writers.get_mut(&id) else {
            return Err(Error::other("finished"));
        };
        let first = !w.finished;
        w.finished = true;
        let (path, data) = (w.path.clone(), w.data.clone());
        let n = data.len() as i64;
        if first {
            self.write(&path, data, false)?;
        }
        Ok(n)
    }

    /// Closes writer `id`: a file never finished is removed.
    pub fn writer_close(&mut self, id: i64) {
        if let Some(w) = self.writers.remove(&id)
            && !w.finished
        {
            let _ = self.remove(&w.path);
        }
    }
}

#[cfg(test)]
#[path = "fake_fs_tests.rs"]
mod tests;
