// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a dry run's `std.fs` calls do to its files (spec 8.5, 14.3), as
//! the real ones would to the disk: the calls by path, then moving and
//! copying folders.

use super::{DryDisk, Node, What, denied, is_folder, not_found, now_ms};
use crate::fake_fs::{How, Layer};
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;

impl Layer for DryDisk {
    fn unchanged(&self, path: &str) -> bool {
        if self.changed.is_empty() {
            return true;
        }
        match self.find(Path::new(path), true) {
            Ok((at, false)) => !self.changed.keys().any(|p| p.starts_with(&at)),
            _ => false,
        }
    }

    fn read(&self, path: &str) -> Result<Vec<u8>> {
        Self::bytes(&self.file(path)?)
    }

    fn read_part(&self, path: &str, at: i64, n: i64) -> Result<Vec<u8>> {
        use crate::files::readers::span;
        use std::io::{Read, Seek, SeekFrom};
        match self.file(path)? {
            What::Real(p) => {
                let mut f = std::fs::File::open(p)?;
                let (start, end) = span(f.metadata()?.len(), at, n);
                f.seek(SeekFrom::Start(start))?;
                let mut out = Vec::new();
                f.take(end - start).read_to_end(&mut out)?;
                Ok(out)
            }
            what => {
                let data = Self::bytes(&what)?;
                let (start, end) = span(data.len() as u64, at, n);
                Ok(data[start as usize..end as usize].to_vec())
            }
        }
    }

    fn size(&self, path: &str) -> Result<i64> {
        match self.file(path)? {
            What::Data(d) => Ok(d.len() as i64),
            What::Real(p) => Ok(std::fs::metadata(p)?.len() as i64),
            _ => Err(not_found()),
        }
    }

    fn write(&mut self, path: &str, data: Vec<u8>, how: How) -> Result<()> {
        // A whole-file write renames a new file over a link; the others
        // write what the link points to.
        let at = self.at(Path::new(path), how != How::Replace)?;
        let before = self.node(&at)?;
        if let Some(n) = &before {
            if let What::Folder(_) = n.what {
                return Err(is_folder());
            }
            if n.read_only() && (how != How::Replace || cfg!(windows)) {
                return Err(denied());
            }
        }
        match (how, before) {
            // In place when it can be: a log grows a line at a time.
            (How::Append, Some(_)) if self.grow(&at, &data) => {}
            (How::Append, Some(mut n)) => {
                let mut all = Self::bytes(&n.what)?;
                all.extend(data);
                n.what = What::Data(Arc::new(all));
                n.modified = now_ms();
                self.changed.insert(at, n);
            }
            (How::InPlace, Some(mut n)) => {
                n.what = What::Data(Arc::new(data));
                n.modified = now_ms();
                self.changed.insert(at, n);
            }
            _ => self.put(at, What::Data(Arc::new(data))),
        }
        Ok(())
    }

    fn exists(&self, path: &str) -> bool {
        let at = self.at(Path::new(path), true);
        at.is_ok_and(|at| self.node(&at).is_ok_and(|n| n.is_some()))
    }

    fn list(&self, path: &str) -> Result<Vec<String>> {
        self.names(&self.at(Path::new(path), true)?)
    }

    fn remove(&mut self, path: &str) -> Result<()> {
        let at = self.at(Path::new(path), false)?;
        match self.node(&at)?.map(|n| n.what) {
            None => return Err(not_found()),
            Some(What::Folder(_)) if !self.names(&at)?.is_empty() => {
                return Err(Error::from(ErrorKind::DirectoryNotEmpty));
            }
            _ => {}
        }
        self.drop_tree(&at);
        Ok(())
    }

    fn create_dir(&mut self, path: &str) -> Result<()> {
        self.make_folder(Path::new(path)).map(|_| ())
    }

    fn stat(&self, path: &str) -> Result<[i64; 7]> {
        let at = self.at(Path::new(path), false)?;
        let n = self.node(&at)?.ok_or_else(not_found)?;
        let (kind, size) = match &n.what {
            What::Data(d) => (0, d.len() as i64),
            What::Real(p) => (0, std::fs::metadata(p)?.len() as i64),
            What::Link(to) => (2, to.len() as i64),
            _ => (1, 0),
        };
        let read_only = i64::from(n.read_only());
        let [owner, group] = n.owner;
        Ok([kind, size, n.modified, read_only, n.mode, owner, group])
    }

    fn set_read_only(&mut self, path: &str, read_only: bool) -> Result<()> {
        self.change_mode(path, |n| match read_only {
            true => n.mode & !0o222,
            false if cfg!(windows) => n.mode | 0o222,
            false => n.mode | 0o200,
        })
    }

    fn set_permissions(&mut self, path: &str, mode: i64) -> Result<()> {
        if !(0..=0o7777).contains(&mode) {
            return Err(Error::other("permissions are 0o0 to 0o7777"));
        }
        if cfg!(windows) {
            return self.set_read_only(path, mode & 0o200 == 0);
        }
        self.change_mode(path, |_| mode)
    }

    fn set_owner(&mut self, path: &str, owner: i64, group: i64) -> Result<()> {
        if [owner, group]
            .iter()
            .any(|n| !(-1..=0xFFFF_FFFF).contains(n))
        {
            return Err(Error::other("owner and group ids are 0 to 4294967295"));
        }
        let at = self.at(Path::new(path), true)?;
        let mut node = self.node(&at)?.ok_or_else(not_found)?;
        if cfg!(windows) && (owner != -1 || group != -1) {
            return Err(Error::other(
                "owners and groups are Unix ids: Windows has none",
            ));
        }
        for (kept, new) in node.owner.iter_mut().zip([owner, group]) {
            if new != -1 {
                *kept = new;
            }
        }
        self.changed.insert(at, node);
        Ok(())
    }

    fn move_tree(&mut self, how: &str, path: &str, to: &str) -> Result<()> {
        let (from, to) = (Path::new(path), Path::new(to));
        match how {
            "rename" => self.rename(from, to),
            "copy" => self.copy(from, to),
            "copy_all" => self.copy_all(from, to),
            _ => {
                let at = self.at(from, false)?;
                self.node(&at)?.ok_or_else(not_found)?;
                self.drop_tree(&at);
                Ok(())
            }
        }
    }

    fn symlink(&mut self, target: &str, link: &str) -> Result<()> {
        let at = self.at(Path::new(link), false)?;
        if self.node(&at)?.is_some() {
            return Err(Error::from(ErrorKind::AlreadyExists));
        }
        self.put(at, What::Link(target.to_string()));
        Ok(())
    }
}

impl DryDisk {
    /// Adds `data` to a file already kept here: whether there is one.
    fn grow(&mut self, at: &Path, data: &[u8]) -> bool {
        let Some(n) = self.changed.get_mut(at) else {
            return false;
        };
        let What::Data(kept) = &mut n.what else {
            return false;
        };
        Arc::make_mut(kept).extend_from_slice(data);
        n.modified = now_ms();
        true
    }
}

impl DryDisk {
    fn make_folder(&mut self, path: &Path) -> Result<PathBuf> {
        match self.at(path, true) {
            Ok(at) => match self.node(&at)?.map(|n| n.what) {
                Some(What::Folder(_)) => Ok(at),
                Some(_) => Err(Error::from(ErrorKind::AlreadyExists)),
                // A link to nothing is in the way, as on the real disk.
                None if self.node(&self.at(path, false)?)?.is_some() => {
                    Err(Error::from(ErrorKind::AlreadyExists))
                }
                None => {
                    self.put(at.clone(), What::Folder(false));
                    Ok(at)
                }
            },
            Err(e) if e.kind() == ErrorKind::NotFound => {
                let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
                self.make_folder(parent.ok_or_else(not_found)?)?;
                let at = self.at(path, true)?;
                self.put(at.clone(), What::Folder(false));
                Ok(at)
            }
            Err(e) => Err(e),
        }
    }

    /// Changes the bits of what `path` names, through its links.
    fn change_mode(&mut self, path: &str, new: impl FnOnce(&Node) -> i64) -> Result<()> {
        let at = self.at(Path::new(path), true)?;
        let mut node = self.node(&at)?.ok_or_else(not_found)?;
        node.mode = new(&node);
        self.changed.insert(at, node);
        Ok(())
    }

    fn rename(&mut self, from: &Path, to: &Path) -> Result<()> {
        let (from, to) = (self.at(from, false)?, self.at(to, false)?);
        let mut all = Vec::new();
        self.tree(&from, &mut all)?;
        if from == to {
            return Ok(());
        }
        if to.starts_with(&from) {
            return Err(Error::from(ErrorKind::InvalidInput));
        }
        let folder = matches!(all[0].1.what, What::Folder(_));
        match self.node(&to)?.map(|n| n.what) {
            Some(What::Folder(_)) if !folder => return Err(is_folder()),
            Some(What::Folder(_)) if !self.names(&to)?.is_empty() => {
                return Err(Error::from(ErrorKind::DirectoryNotEmpty));
            }
            Some(What::Folder(_)) | None => {}
            Some(_) if folder => return Err(Error::from(ErrorKind::NotADirectory)),
            Some(_) => {}
        }
        self.drop_tree(&from);
        self.drop_tree(&to);
        for (p, node) in all {
            let under = p.strip_prefix(&from).unwrap_or(Path::new(""));
            let new = match under.as_os_str().is_empty() {
                true => to.clone(),
                false => to.join(under),
            };
            self.changed.insert(new, node);
        }
        Ok(())
    }

    /// Copies a file, with its permissions, into what `to` names.
    fn copy(&mut self, from: &Path, to: &Path) -> Result<()> {
        let from = self.at(from, true)?;
        let node = self.node(&from)?.ok_or_else(not_found)?;
        if let What::Folder(_) = node.what {
            return Err(Error::other("a folder: copy its files one by one"));
        }
        let to = self.at(to, true)?;
        match self.node(&to)? {
            Some(n) if matches!(n.what, What::Folder(_)) => return Err(is_folder()),
            Some(n) if n.read_only() => return Err(denied()),
            _ => {}
        }
        self.put(to.clone(), node.what);
        if let Some(n) = self.changed.get_mut(&to) {
            n.mode = node.mode;
        }
        Ok(())
    }

    /// `fs.copy_all`, as `copy_all.rs` does it: links are copied as links,
    /// and folders are merged.
    fn copy_all(&mut self, from: &Path, to: &Path) -> Result<()> {
        let from = self.at(from, false)?;
        match self.node(&from)?.ok_or_else(not_found)?.what {
            What::Link(target) => {
                let to = self.at(to, false)?;
                if let Some(What::Folder(_)) = self.node(&to)?.map(|n| n.what) {
                    return Err(Error::from(ErrorKind::AlreadyExists));
                }
                self.put(to, What::Link(target));
                Ok(())
            }
            What::Folder(_) => {
                if self.would_be(to)?.starts_with(&from) {
                    return Err(Error::other(
                        "the copy would be inside the folder it copies",
                    ));
                }
                let to = self.make_folder(to)?;
                for name in self.names(&from)? {
                    let new = to.join(&name);
                    // A link where the copy writes is replaced.
                    if let Some(What::Link(_)) = self.node(&new)?.map(|n| n.what) {
                        self.put(new.clone(), What::Gone);
                    }
                    self.copy_all(&from.join(&name), &new)?;
                }
                Ok(())
            }
            _ => self.copy(&from, to),
        }
    }
}
