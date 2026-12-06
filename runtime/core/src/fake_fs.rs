// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Fs` fake of `kavach test` (spec 11.5), for the interpreter and
//! native code: files live in memory, so a test never touches the real
//! disk. A file the case didn't write is decided from its seed the first
//! time the case reaches it, and for some paths the disk is full. A
//! `test` block's disk (11.8) is plain: empty and never full. Readers and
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

    /// The file's bytes.
    pub fn read(&mut self, path: &str) -> Result<Vec<u8>> {
        match self.entry(&clean(path)) {
            Entry::File(d) => Ok(d),
            Entry::Folder => Err(is_dir()),
            Entry::Missing => Err(not_found()),
        }
    }

    /// The file's text, which must be UTF-8.
    pub fn read_text(&mut self, path: &str) -> Result<String> {
        String::from_utf8(self.read(path)?)
            .map_err(|_| Error::new(ErrorKind::InvalidData, "not UTF-8"))
    }

    /// Replaces the file with `data`, or adds it at the end (`append`).
    pub fn write(&mut self, path: &str, mut data: Vec<u8>, append: bool) -> Result<()> {
        let path = clean(path);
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
        !matches!(self.entry(&clean(path)), Entry::Missing)
    }

    /// The names in a folder, sorted.
    pub fn list(&mut self, path: &str) -> Result<Vec<String>> {
        let path = clean(path);
        match self.entry(&path) {
            Entry::Folder => {}
            Entry::File(_) => return Err(Error::other("not a folder")),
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
        self.paths.insert(path, Entry::Missing);
        Ok(())
    }

    /// Makes a folder and its missing parents.
    pub fn create_dir(&mut self, path: &str) -> Result<()> {
        let path = clean(path);
        let mut at = path.as_str();
        while !at.is_empty() {
            if let Entry::File(_) = self.entry(at) {
                return Err(Error::other("a file is in the way"));
            }
            self.paths.insert(at.to_string(), Entry::Folder);
            at = parent(at);
        }
        Ok(())
    }

    /// A file's details, as `file_info::stat` gives them: the case's
    /// files have no permissions or owners of their own, and never change
    /// by the clock.
    pub fn stat(&mut self, path: &str) -> Result<[i64; 7]> {
        let (kind, size, mode) = match self.entry(&clean(path)) {
            Entry::File(d) => (0, d.len() as i64, 0o644),
            Entry::Folder => (1, 0, 0o755),
            Entry::Missing => return Err(not_found()),
        };
        Ok([kind, size, 0, 0, mode, -1, -1])
    }

    /// A change of permissions or owner, which the case's files don't
    /// keep: it fails only when nothing is there.
    pub fn change(&mut self, path: &str) -> Result<()> {
        match self.entry(&clean(path)) {
            Entry::Missing => Err(not_found()),
            _ => Ok(()),
        }
    }

    /// `rename`, `copy`, `copy_all` or `remove_all` (`how`) of `path` and
    /// everything under it, to `to`.
    pub fn move_tree(&mut self, how: &str, path: &str, to: &str) -> Result<()> {
        let (path, to) = (clean(path), clean(to));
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
            if how == "rename" || how == "remove_all" {
                self.paths.insert(k.clone(), Entry::Missing);
            }
            if how != "remove_all" {
                self.paths.insert(format!("{to}{}", &k[path.len()..]), e);
            }
        }
        Ok(())
    }

    /// The fake disk has no links: the link reads as what its target
    /// holds now, a target relative to the link's folder.
    pub fn symlink(&mut self, target: &str, link: &str) -> Result<()> {
        let link = clean(link);
        let target = match link.rsplit_once('/') {
            Some((folder, _)) if !target.starts_with('/') => clean(&format!("{folder}/{target}")),
            _ => clean(target),
        };
        if let e @ Entry::File(_) = self.entry(&target) {
            self.paths.insert(link, e);
        }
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
mod tests {
    use super::Disk;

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
}
