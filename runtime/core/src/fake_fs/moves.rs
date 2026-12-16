// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Moving, copying and removing files and folders on the fake disk
//! (`fs.rename`, `fs.copy`, `fs.copy_all` and `fs.remove_all`, spec
//! 14.3), refused where the real disk refuses them.

use super::{Disk, Entry, clean, is_dir, not_found};
use crate::copy_all::{over_a_file, same};
use crate::fs_error::{at_fault, caused_by};
use std::io::{Error, ErrorKind, Result};

impl Disk {
    /// `rename`, `copy`, `copy_all` or `remove_all` (`how`) of `path` and
    /// everything under it, to `to`.
    pub fn move_tree(&mut self, how: &str, path: &str, to: &str) -> Result<()> {
        let moved = match &mut self.layer {
            Some(l) => l.move_tree(how, path, to),
            None => self.move_here(how, path, to),
        };
        // `remove_all` takes one path.
        match moved {
            Err(e) if how != "remove_all" => {
                let fine = self.can_read(path, how == "copy");
                Err(at_fault(path, to, e, || fine))
            }
            done => done,
        }
    }

    /// `copy_all::can_read`, on this disk.
    fn can_read(&mut self, path: &str, follow: bool) -> bool {
        match &self.layer {
            // 0 a file, 1 a folder, 2 a link (`file_info::stat`).
            Some(l) => match l.stat(path).map(|s| s[0]) {
                Ok(1) => l.list(path).is_ok(),
                Ok(2) if !follow => true,
                Ok(_) => l.read_part(path, 0, 1).is_ok(),
                Err(_) => false,
            },
            None => {
                let path = if follow {
                    self.followed(path)
                } else {
                    clean(path)
                };
                !matches!(self.entry(&path), Entry::Missing)
            }
        }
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
            if let Entry::File(_) = self.entry(&end) {
                return Err(over_a_file());
            }
            for (k, e) in &under[1..] {
                let rest = &k[path.len()..];
                let why = match (e, self.paths.get(&format!("{to}{rest}"))) {
                    (Entry::Folder, Some(Entry::File(_))) => over_a_file(),
                    (Entry::File(_), Some(Entry::Folder)) => is_dir(),
                    _ => continue,
                };
                return Err(caused_by(&format!("{shown}{rest}"), why));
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
}
