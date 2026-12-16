// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Embedded files (spec 10.16): each `embed`, `embed_text` and
//! `embed_dir` call's file read while compiling, from its package's root
//! (the folder with `kavach.toml`, or a lone file's own folder), never
//! from outside it. The interpreter and native code take the data from
//! here, by the call's span.

use kavach_ast::Span;
use kavach_checker::{EmbedKind, EmbedUse, LiteralUse};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What one call read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Embedded {
    Bytes(Arc<[u8]>),
    Text(Arc<str>),
    /// Each file's path inside the folder, with `/`, in order.
    Dir(Vec<(String, Arc<[u8]>)>),
}

/// Why a file can't be embedded: an `embedded-file` message (spec 13.6).
type Refused = String;

/// Past this many bytes, a call is warned about.
pub const LARGE: usize = 16 << 20;

/// Every call's data, the files read (which `kavach run --watch` looks
/// at), and the problems, by where each is shown.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) embedded: HashMap<(u32, u32), Embedded>,
    pub(crate) files: Vec<PathBuf>,
    /// Each path's span and the file or folder it names, for editors.
    pub(crate) links: Vec<(Span, PathBuf)>,
    pub(crate) errors: Vec<(Span, Refused)>,
    pub(crate) warnings: Vec<(Span, String)>,
}

/// Reads each call's file; `file_of` gives the path of the source file a
/// call is in.
pub(crate) fn read<'p>(uses: &[EmbedUse], file_of: impl Fn(u32) -> &'p str) -> Found {
    let mut found = Found::default();
    for u in uses {
        let root = root_of(Path::new(file_of(u.at.start)));
        match read_one(u, &root, &mut found.files) {
            Ok((data, real)) => {
                let size = match &data {
                    Embedded::Bytes(b) => b.len(),
                    Embedded::Text(t) => t.len(),
                    Embedded::Dir(files) => files.iter().map(|(_, b)| b.len()).sum(),
                };
                if size > LARGE {
                    found.warnings.push((u.at, large(&u.path, size)));
                }
                found.embedded.insert(u.call, data);
                found.links.push((u.at, real));
            }
            Err(why) => found.errors.push((u.at, why)),
        }
    }
    found
}

/// Each tag's `schema` file (spec 10.15), read as `embed_text` reads one,
/// from the root of the package each literal is in: once per file, and
/// noted with the embedded files, as a change to it changes the build. A
/// literal whose file can't be read isn't checked; the first such literal
/// of each file gets the error, and a path that may not be read is shown
/// where the tag names it. With `schema?`, a missing file is `""`, and
/// watched, so the build changes when it is made.
pub(crate) fn read_schemas<'p>(
    uses: &mut [LiteralUse],
    file_of: impl Fn(u32) -> &'p str,
    found: &mut Found,
) {
    let mut seen: HashMap<PathBuf, Option<Arc<str>>> = HashMap::new();
    let mut refused = Vec::new();
    for u in uses.iter_mut() {
        let Some((path, named)) = &u.schema else {
            continue;
        };
        let segments = match parts(path) {
            Ok(segments) => segments,
            Err(why) => {
                if !refused.contains(named) {
                    refused.push(*named);
                    found.errors.push((*named, why));
                }
                continue;
            }
        };
        let root = root_of(Path::new(file_of(u.span.start)));
        let target = segments.iter().fold(root.clone(), |p, s| p.join(s));
        if u.schema_optional && !target.exists() {
            if !found.files.contains(&target) {
                found.files.push(target);
            }
            u.schema_text = Some(Arc::from(""));
            continue;
        }
        let key = root.join(path);
        if let Some(text) = seen.get(&key) {
            u.schema_text = text.clone();
            continue;
        }
        let call = EmbedUse {
            kind: EmbedKind::Text,
            path: path.clone(),
            call: (u.span.start, u.span.end),
            at: u.span,
        };
        let text = match read_one(&call, &root, &mut found.files) {
            Ok((Embedded::Text(text), _)) => Some(text),
            Ok(_) => None,
            Err(why) => {
                let why = format!("`{}` checks its literals against a file: {why}", u.tag);
                found.errors.push((u.span, why));
                None
            }
        };
        u.schema_text = text.clone();
        seen.insert(key, text);
    }
}

/// The warning for `size` bytes read from `path`.
fn large(path: &str, size: usize) -> String {
    format!(
        "`{path}` puts {} MiB into the program: a large executable is slow to copy and start (spec 10.16)",
        size >> 20
    )
}

/// The root a file's paths start from: the folder with the `kavach.toml`
/// of its package, or the file's own folder.
pub fn root_of(file: &Path) -> PathBuf {
    // Not `canonicalize`: on Windows it gives paths that start `\\?\`,
    // which `kavach run --watch` shows.
    let full = std::path::absolute(file).unwrap_or_else(|_| file.to_path_buf());
    let folder = full.parent().unwrap_or(Path::new(".")).to_path_buf();
    (folder.ancestors())
        .find(|d| d.join("kavach.toml").is_file())
        .map_or(folder.clone(), Path::to_path_buf)
}

/// The parts of `path`, or why it may not be read: it must be written
/// with `/`, from the root, and stay inside it.
pub(crate) fn parts(path: &str) -> Result<Vec<&str>, Refused> {
    parts_for(path, "10.16")
}

/// As `parts`, for a path the section `spec` is about.
pub(crate) fn parts_for<'p>(path: &'p str, spec: &str) -> Result<Vec<&'p str>, Refused> {
    let root = "the package's root, the folder with `kavach.toml`";
    if path.is_empty() {
        return Err(format!(
            "the path is empty: name a file from the package's root (spec {spec})"
        ));
    }
    if path.contains('\\') {
        return Err(format!(
            "`{path}` holds a `\\`: write paths with `/`, the same on every system (spec {spec})"
        ));
    }
    let drive = path.len() >= 2 && path.as_bytes()[1] == b':';
    if path.starts_with('/') || drive {
        return Err(format!(
            "`{path}` is an absolute path: write it from {root} (spec {spec})"
        ));
    }
    let mut out = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if out.pop().is_none() {
                    return Err(format!(
                        "`{path}` leaves the package: paths stay inside {root} (spec {spec})"
                    ));
                }
            }
            p => out.push(p),
        }
    }
    Ok(out)
}

/// A package's root, as found and as the system names it (links
/// followed), and the files read from it so far.
struct Package<'r> {
    root: &'r Path,
    real: PathBuf,
    read: &'r mut Vec<PathBuf>,
}

/// The call's data, and the file or folder it read.
fn read_one(
    u: &EmbedUse,
    root: &Path,
    read: &mut Vec<PathBuf>,
) -> Result<(Embedded, PathBuf), Refused> {
    let path = &u.path;
    let target = parts(path)?
        .iter()
        .fold(root.to_path_buf(), |p, s| p.join(s));
    let Ok(real) = std::fs::canonicalize(&target) else {
        let shown = match crate::display_path(&root.to_string_lossy()) {
            s if s.is_empty() => ".".to_string(),
            s => s,
        };
        return Err(format!(
            "there is no `{path}` in `{shown}`: paths start at the package's root, the folder with `kavach.toml` (spec 10.16)"
        ));
    };
    let real_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut p = Package {
        root,
        real: real_root,
        read,
    };
    p.inside(&real, path)?;
    let is_dir = real.is_dir();
    let data = match u.kind {
        EmbedKind::Dir if !is_dir => Err(format!(
            "`{path}` is a file: `embed_dir` takes a folder; read one file with `embed` (spec 10.16)"
        )),
        EmbedKind::Dir => {
            let mut files = Vec::new();
            p.walk(&real, "", &mut files)?;
            files.sort_by(|a, b| a.0.cmp(&b.0));
            Ok(Embedded::Dir(files))
        }
        _ if is_dir => Err(format!(
            "`{path}` is a folder: read a folder with `embed_dir` (spec 10.16)"
        )),
        EmbedKind::Bytes => Ok(Embedded::Bytes(p.file(&real, path)?.into())),
        EmbedKind::Text => match String::from_utf8(p.file(&real, path)?) {
            Ok(text) => Ok(Embedded::Text(text.into())),
            Err(e) => Err(format!(
                "`{path}` isn't UTF-8 text: its byte {} is wrong; read it as `Bytes` with `embed` (spec 10.16)",
                e.utf8_error().valid_up_to()
            )),
        },
    }?;
    // As written from the root: `canonicalize` gives `\\?\` paths on Windows.
    Ok((data, target))
}

impl Package<'_> {
    /// A refusal unless `real` is inside the root: a link may lead out.
    fn inside(&self, real: &Path, path: &str) -> Result<(), Refused> {
        match real.starts_with(&self.real) {
            true => Ok(()),
            false => Err(format!(
                "`{path}` leads outside the package, through a link: paths stay inside its root (spec 10.16)"
            )),
        }
    }

    /// The bytes of the file `real`, noted as read under the root as it
    /// was found, which is how `kavach run --watch` shows it.
    fn file(&mut self, real: &Path, path: &str) -> Result<Vec<u8>, Refused> {
        let shown = real.strip_prefix(&self.real).map(|r| self.root.join(r));
        self.read.push(shown.unwrap_or_else(|_| real.to_path_buf()));
        (std::fs::read(real)).map_err(|e| format!("can't read `{path}`: {e} (spec 10.16)"))
    }

    /// The files of `folder` and its folders, as `(key, bytes)`, `prefix`
    /// before each key; names that start with `.` are skipped.
    fn walk(
        &mut self,
        folder: &Path,
        prefix: &str,
        out: &mut Vec<(String, Arc<[u8]>)>,
    ) -> Result<(), Refused> {
        let shown = prefix.trim_end_matches('/');
        let entries = std::fs::read_dir(folder)
            .map_err(|e| format!("can't read the folder `{shown}`: {e} (spec 10.16)"))?;
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                let shown = name.to_string_lossy();
                return Err(format!(
                    "`{prefix}{shown}` has a name that isn't UTF-8 text, so it can't be a key (spec 10.16)"
                ));
            };
            if name.starts_with('.') {
                continue;
            }
            let key = format!("{prefix}{name}");
            let real = std::fs::canonicalize(entry.path())
                .map_err(|e| format!("can't read `{key}`: {e} (spec 10.16)"))?;
            self.inside(&real, &key)?;
            if folder.starts_with(&real) {
                return Err(format!(
                    "`{key}` is a link to a folder that holds it (spec 10.16)"
                ));
            }
            if real.is_dir() {
                self.walk(&real, &format!("{key}/"), out)?;
            } else {
                let bytes = self.file(&real, &key)?;
                out.push((key, bytes.into()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
