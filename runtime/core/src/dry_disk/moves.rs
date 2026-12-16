// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Moving and copying in a dry run (spec 8.5), with the rules of the real
//! disk (spec 14.3, `file_info.rs` and `copy_all.rs`): the same file
//! twice, a link over what it leads to and a folder into itself are
//! refused, and a refused call changes nothing.

use super::{DryDisk, What, denied, is_folder, not_found};
use crate::copy_all::{over_a_file, same};
use crate::fs_error::at_fault;
use std::io::{Error, ErrorKind, Result};
use std::path::{Path, PathBuf};

impl DryDisk {
    /// Whether two full paths, with no links before their last parts, are
    /// one place: also in another spelling that the disk takes as the
    /// same, such as another case on Windows.
    fn one_place(&self, a: &Path, b: &Path) -> bool {
        let real = |p: &Path| matches!(self.look(p), Ok((Some(_), false)));
        a == b
            || real(a)
                && real(b)
                && matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)), (Ok(a), Ok(b)) if a == b)
    }

    fn what(&self, at: &Path) -> Result<Option<What>> {
        Ok(self.node(at)?.map(|n| n.what))
    }

    /// Where `path` leads, through its links, when something is there.
    fn end(&self, path: &Path) -> Option<PathBuf> {
        let at = self.at(path, true).ok()?;
        self.node(&at).ok()??;
        Some(at)
    }

    /// Whether `from` is a link and `to` the file or folder itself that it
    /// leads to: one moved or copied over it would lose it.
    fn over_its_target(&self, from: &Path, to: &Path) -> bool {
        matches!(self.what(from), Ok(Some(What::Link(_))))
            && !matches!(self.what(to), Ok(Some(What::Link(_))))
            && matches!((self.end(from), self.end(to)), (Some(a), Some(b)) if self.one_place(&a, &b))
    }

    /// Whether `from` and `to` are one name in one folder. A name in
    /// another case is another name.
    fn same_entry(&self, from: &Path, to: &Path) -> bool {
        from.file_name() == to.file_name()
            && matches!((from.parent(), to.parent()), (Some(a), Some(b)) if self.one_place(a, b))
    }

    pub(super) fn rename(&mut self, from: &Path, to: &Path) -> Result<()> {
        let from = self.at(from, false)?;
        let mut all = Vec::new();
        self.tree(&from, &mut all)?;
        let folder = matches!(all[0].1.what, What::Folder(_));
        let at = self.at(to, false);
        if let Ok(to) = &at
            && (self.same_entry(&from, to) || self.over_its_target(&from, to))
        {
            return Err(same(if folder { "folder" } else { "file" }));
        }
        // The folder `to` goes in: `to` itself may be `from` in another case.
        if folder
            && let Ok(end) = self.would_be(to)
            && end.ancestors().skip(1).any(|p| self.one_place(p, &from))
        {
            return Err(Error::other("the folder would be inside itself"));
        }
        let to = at?;
        match self.what(&to)? {
            Some(What::Folder(_)) if !folder => return Err(is_folder()),
            // The folder itself, in another case.
            Some(What::Folder(_)) if self.one_place(&from, &to) => {}
            Some(What::Folder(_)) if !self.names(&to)?.is_empty() => {
                return Err(Error::from(ErrorKind::DirectoryNotEmpty));
            }
            Some(What::Folder(_)) | None => {}
            Some(_) if folder => return Err(over_a_file()),
            // Windows keeps a read-only file; elsewhere a rename replaces it.
            Some(What::Data(_) | What::Real(_))
                if cfg!(windows) && self.node(&to)?.is_some_and(|n| n.read_only()) =>
            {
                return Err(denied());
            }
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

    /// Copies a file, with its permissions, over the file `to` leads to. A
    /// link that leads nowhere is replaced itself.
    pub(super) fn copy(&mut self, from: &Path, to: &Path) -> Result<()> {
        let from = self.at(from, true)?;
        let node = self.node(&from)?.ok_or_else(not_found)?;
        if let What::Folder(_) = node.what {
            return Err(Error::other("a folder: copy its files one by one"));
        }
        let to = match self.end(to) {
            Some(end) if self.one_place(&from, &end) => return Err(same("file")),
            Some(end) => end,
            None => self.at(to, false)?,
        };
        match self.node(&to)? {
            Some(n) if matches!(n.what, What::Folder(_)) => return Err(is_folder()),
            Some(n) if !matches!(n.what, What::Link(_)) && n.read_only() => return Err(denied()),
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
    pub(super) fn copy_all(&mut self, from: &Path, to: &Path) -> Result<()> {
        let shown = from;
        let from = self.at(from, false)?;
        match self.what(&from)?.ok_or_else(not_found)? {
            What::Folder(_) => {
                let end = self.would_be(to)?;
                if end.ancestors().any(|p| self.one_place(p, &from)) {
                    return Err(Error::other(
                        "the copy would be inside the folder it copies",
                    ));
                }
                // `outer/b` to `outer`: a folder `b` in it would be copied
                // over it.
                if let Some(outer) = from.ancestors().find(|p| self.one_place(p, &end))
                    && let Ok(rest) = from.strip_prefix(outer)
                    && let Ok(Some(What::Folder(_))) = self.what(&from.join(rest))
                {
                    return Err(Error::other(
                        "the copy would write into the folder it copies",
                    ));
                }
                let shown = (&*shown.to_string_lossy(), &*to.to_string_lossy());
                self.copy_folder(&from, to, shown)
            }
            What::Link(target) => self.copy_link(&from, target, to),
            _ => self.copy(&from, to),
        }
    }

    /// `shown`: `from` and `to` as the program wrote them, for an error's
    /// path.
    fn copy_folder(&mut self, from: &Path, to: &Path, shown: (&str, &str)) -> Result<()> {
        let to = self.make_folder(to).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => over_a_file(),
            _ => e,
        })?;
        for name in self.names(from)? {
            let (from, new) = (from.join(&name), to.join(&name));
            let shown = (format!("{}/{name}", shown.0), format!("{}/{name}", shown.1));
            let copied = self.copy_entry(&from, &new, (&shown.0, &shown.1));
            copied.map_err(|e| at_fault(&shown.0, &shown.1, e, || self.can_read(&from)))?;
        }
        Ok(())
    }

    /// What is at `from`, a file, a folder or a link, copied to `to`.
    fn copy_entry(&mut self, from: &Path, to: &Path, shown: (&str, &str)) -> Result<()> {
        let what = self.what(from)?.ok_or_else(not_found)?;
        if let What::Link(target) = what {
            return self.copy_link(from, target, to);
        }
        // A link where the copy writes is replaced.
        if let Some(What::Link(_)) = self.what(to)? {
            self.put(to.to_path_buf(), What::Gone);
        }
        match what {
            What::Folder(_) => self.copy_folder(from, to, shown),
            _ => self.copy(from, to),
        }
    }

    /// `copy_all::can_read`, of a path with no links before its last part.
    fn can_read(&self, from: &Path) -> bool {
        match self.what(from) {
            Ok(Some(What::Folder(_))) => self.names(from).is_ok(),
            Ok(Some(What::Real(p))) => std::fs::File::open(p).is_ok(),
            found => matches!(found, Ok(Some(_))),
        }
    }

    /// The link `from`, to `target`, in place of a file or link at `to`.
    fn copy_link(&mut self, from: &Path, target: String, to: &Path) -> Result<()> {
        let to = self.at(to, false)?;
        if self.same_entry(from, &to) || self.over_its_target(from, &to) {
            return Err(same("file"));
        }
        if let Some(What::Folder(_)) = self.what(&to)? {
            return Err(is_folder());
        }
        self.put(to, What::Link(target));
        Ok(())
    }
}
