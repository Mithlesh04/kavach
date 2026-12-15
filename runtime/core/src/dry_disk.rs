// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files of `kavach run --dry-run` (spec 8.5, decision 0276): the
//! real disk is read, and every change is kept here, in memory, over it.
//! What the program changed it reads back changed; nothing reaches the
//! disk. This module only ever reads: it never opens a file to write.
//!
//! A path is found part by part, through the links on the disk and those
//! made here, so a file is the same one by each of its names. A file
//! moved or copied is kept as the real file it came from, not its bytes.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ffi::OsString;
use std::io::{Error, ErrorKind, Result};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

mod changes;
mod moves;

/// What is at a path.
#[derive(Clone, Debug)]
enum What {
    /// A file whose contents the program wrote.
    Data(Arc<Vec<u8>>),
    /// A file with the contents of the real one at this path.
    Real(PathBuf),
    /// A folder. On the disk (`true`), its files are the real ones but for
    /// the changes; one made here holds only what is kept here.
    Folder(bool),
    /// A link to this path, as written.
    Link(String),
    /// Nothing: removed.
    Gone,
}

/// What is at a path, and its details: when it changed (milliseconds
/// since 1970), its permission bits and the ids of its owner and group.
#[derive(Clone, Debug)]
struct Node {
    what: What,
    modified: i64,
    mode: i64,
    owner: [i64; 2],
}

/// Every path the program changed, by its full path with no links in it.
#[derive(Debug, Default)]
pub struct DryDisk {
    changed: BTreeMap<PathBuf, Node>,
}

fn not_found() -> Error {
    Error::from(ErrorKind::NotFound)
}

fn denied() -> Error {
    Error::from(ErrorKind::PermissionDenied)
}

fn is_folder() -> Error {
    Error::from(ErrorKind::IsADirectory)
}

fn now_ms() -> i64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_millis() as i64)
}

/// The bits a new file or folder has.
const fn new_mode(folder: bool) -> i64 {
    match (folder, cfg!(windows)) {
        (false, false) => 0o644,
        (true, false) => 0o755,
        (false, true) => 0o666,
        (true, true) => 0o777,
    }
}

impl Node {
    fn read_only(&self) -> bool {
        self.mode & 0o222 == 0
    }
}

impl DryDisk {
    /// What is at `at`, a path with no links before its last part, and
    /// whether a change of the program decided it.
    fn look(&self, at: &Path) -> Result<(Option<Node>, bool)> {
        if let Some(n) = self.changed.get(at) {
            let there = !matches!(n.what, What::Gone);
            return Ok((there.then(|| n.clone()), true));
        }
        // Under a folder made, moved or removed here, nothing is real.
        let above = at.ancestors().skip(1).find_map(|a| self.changed.get(a));
        if above.is_some_and(|n| !matches!(n.what, What::Folder(true))) {
            return Ok((None, true));
        }
        let shown = at.to_string_lossy();
        let [kind, _, modified, _, mode, owner, group] = match crate::file_info::stat(&shown) {
            Ok(s) => s,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok((None, false)),
            Err(e) => return Err(e),
        };
        let what = match kind {
            0 => What::Real(at.to_path_buf()),
            1 => What::Folder(true),
            _ => What::Link(std::fs::read_link(at)?.to_string_lossy().into_owned()),
        };
        let node = Node {
            what,
            modified,
            mode,
            owner: [owner, group],
        };
        Ok((Some(node), false))
    }

    fn node(&self, at: &Path) -> Result<Option<Node>> {
        self.look(at).map(|(n, _)| n)
    }

    /// The full path of `path` with no links in it, but for its last part
    /// unless `follow`, and whether a change of the program decided any
    /// part of it. The folders before the last part must be there.
    fn find(&self, path: &Path, follow: bool) -> Result<(PathBuf, bool)> {
        if path.as_os_str().is_empty() {
            return Err(not_found());
        }
        let mut at = PathBuf::new();
        let mut rest: VecDeque<OsString> = VecDeque::new();
        let split = |p: &Path, at: &mut PathBuf| -> Vec<OsString> {
            let mut names = Vec::new();
            for c in p.components() {
                match c {
                    Component::Prefix(_) | Component::RootDir => at.push(c.as_os_str()),
                    Component::CurDir => {}
                    Component::ParentDir | Component::Normal(_) => names.push(c.as_os_str().into()),
                }
            }
            names
        };
        rest.extend(split(&std::path::absolute(path)?, &mut at));
        let (mut touched, mut links) = (false, 0);
        while let Some(name) = rest.pop_front() {
            if name == ".." {
                at.pop();
                continue;
            }
            let next = at.join(&name);
            let (node, by_change) = self.look(&next)?;
            touched |= by_change;
            match node.map(|n| n.what) {
                Some(What::Link(to)) if follow || !rest.is_empty() => {
                    links += 1;
                    if links > 40 {
                        return Err(Error::other("too many levels of symbolic links"));
                    }
                    let names = split(Path::new(&to), &mut at);
                    for n in names.into_iter().rev() {
                        rest.push_front(n);
                    }
                    continue;
                }
                None if !rest.is_empty() => return Err(not_found()),
                Some(What::Data(_) | What::Real(_)) if !rest.is_empty() => {
                    return Err(Error::from(ErrorKind::NotADirectory));
                }
                _ => {}
            }
            at = next;
        }
        Ok((at, touched))
    }

    fn at(&self, path: &Path, follow: bool) -> Result<PathBuf> {
        self.find(path, follow).map(|(at, _)| at)
    }

    /// The file at `path`, through its links.
    fn file(&self, path: &str) -> Result<What> {
        let at = self.at(Path::new(path), true)?;
        match self.node(&at)?.map(|n| n.what) {
            None => Err(not_found()),
            Some(What::Folder(_)) => Err(is_folder()),
            Some(what) => Ok(what),
        }
    }

    fn bytes(what: &What) -> Result<Vec<u8>> {
        match what {
            What::Data(d) => Ok(d.to_vec()),
            What::Real(p) => std::fs::read(p),
            _ => Err(not_found()),
        }
    }

    /// The names in the folder `at`, sorted.
    fn names(&self, at: &Path) -> Result<Vec<String>> {
        let Some(folder) = self.node(at)? else {
            return Err(not_found());
        };
        let mut names = BTreeSet::new();
        match folder.what {
            What::Folder(true) => {
                for e in std::fs::read_dir(at)?.flatten() {
                    names.insert(e.file_name().to_string_lossy().into_owned());
                }
            }
            What::Folder(false) => {}
            _ => return Err(Error::from(ErrorKind::NotADirectory)),
        }
        for (p, n) in self.changed.iter().filter(|(p, _)| p.parent() == Some(at)) {
            let name = p.file_name().unwrap_or_default();
            let name = name.to_string_lossy().into_owned();
            match n.what {
                What::Gone => names.remove(&name),
                _ => names.insert(name),
            };
        }
        Ok(names.into_iter().collect())
    }

    /// The owner of something new at `at`: its folder's, as a new file is
    /// mostly its folder's owner's.
    fn owner_at(&self, at: &Path) -> [i64; 2] {
        let folder = at.parent().and_then(|p| self.node(p).ok().flatten());
        folder.map_or([-1, -1], |n| n.owner)
    }

    /// Puts `what` at `at`, as something new there.
    fn put(&mut self, at: PathBuf, what: What) {
        let mode = match what {
            What::Link(_) => 0o777,
            What::Folder(_) => new_mode(true),
            _ => new_mode(false),
        };
        let node = Node {
            what,
            modified: now_ms(),
            mode,
            owner: self.owner_at(&at),
        };
        self.changed.insert(at, node);
    }

    /// Nothing is at `at` any more, nor under it.
    fn drop_tree(&mut self, at: &Path) {
        self.changed.retain(|p, _| !p.starts_with(at));
        self.put(at.to_path_buf(), What::Gone);
    }

    /// `at` and everything under it.
    fn tree(&self, at: &Path, out: &mut Vec<(PathBuf, Node)>) -> Result<()> {
        let Some(mut node) = self.node(at)? else {
            return Err(not_found());
        };
        if let What::Folder(_) = node.what {
            node.what = What::Folder(false);
            out.push((at.to_path_buf(), node));
            for name in self.names(at)? {
                self.tree(&at.join(name), out)?;
            }
        } else {
            out.push((at.to_path_buf(), node));
        }
        Ok(())
    }

    /// The full path `path` names, or would once its folders are made.
    fn would_be(&self, path: &Path) -> Result<PathBuf> {
        let path = std::path::absolute(path)?;
        match (self.at(&path, true), path.parent(), path.file_name()) {
            (Err(e), Some(parent), Some(name)) if e.kind() == ErrorKind::NotFound => {
                Ok(self.would_be(parent)?.join(name))
            }
            (at, ..) => at,
        }
    }
}

#[cfg(test)]
mod tests;
