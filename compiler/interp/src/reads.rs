// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The files a program read while it ran, for `kavach run --watch` and
//! `--hot` (spec 10.5): a change to one runs the program again. A file
//! the program writes, and one in a folder it watches itself with
//! `fs.watch`, is *left* to it and never watched for it. Off until
//! [`start`]: a run that isn't watched pays one atomic load per read.
//! `--hot` asks [`watched`] in its own process; `--watch` runs the
//! program as a child, which appends each new path to a file the parent
//! reads with [`from_log`].

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

static ON: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<Seen> = Mutex::new(Seen {
    read: BTreeSet::new(),
    left: BTreeSet::new(),
    log: None,
});

struct Seen {
    read: BTreeSet<PathBuf>,
    left: BTreeSet<PathBuf>,
    log: Option<std::fs::File>,
}

/// Starts noting the files read and left, appending each new one to
/// `log` when given.
pub fn start(log: Option<&Path>) {
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    seen.log = log.and_then(|p| {
        (std::fs::OpenOptions::new().create(true).append(true))
            .open(p)
            .ok()
    });
    ON.store(true, Ordering::Release);
}

/// Forgets what an earlier run read and left, for a new run.
pub fn reset() {
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    seen.read.clear();
    seen.left.clear();
}

/// What a `std.fs` call does to its paths: `fs.read_text` and the other
/// reads note `path`; a write, a move, a copy or a removal leaves the
/// paths it changes to the program.
pub(crate) fn note(name: &str, path: &str, to: &str) {
    match name {
        "read_text" | "read_bytes" | "map_part" | "lines" | "chunks" => noted(path, false),
        "rename" | "copy" | "copy_all" | "symlink" => {
            if name == "rename" {
                noted(path, true);
            }
            noted(to, true);
        }
        "write_text" | "write_bytes" | "write_durable" | "append_text" | "remove"
        | "remove_all" => noted(path, true),
        _ => {}
    }
}

/// `path` read, or left to the program when `left`: a file it writes,
/// or a folder it watches.
pub(crate) fn noted(path: &str, left: bool) {
    if !ON.load(Ordering::Acquire) || path.is_empty() {
        return;
    }
    let Ok(full) = std::path::absolute(path) else {
        return;
    };
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let new = if left {
        seen.left.insert(full.clone())
    } else {
        seen.read.insert(full.clone())
    };
    if new && let Some(log) = seen.log.as_mut() {
        let kind = if left { "left" } else { "read" };
        let _ = writeln!(log, "{kind} {}", full.display());
        let _ = log.flush();
    }
}

/// The files read and not left to the program, as [`start`] noted them.
pub fn watched() -> Vec<PathBuf> {
    let seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    kept(&seen.read, &seen.left)
}

/// The files read and not left to the program, from the text of a log
/// [`start`] was given.
pub fn from_log(text: &str) -> Vec<PathBuf> {
    let (mut read, mut left) = (BTreeSet::new(), BTreeSet::new());
    for line in text.lines() {
        if let Some(p) = line.strip_prefix("read ") {
            read.insert(PathBuf::from(p));
        } else if let Some(p) = line.strip_prefix("left ") {
            left.insert(PathBuf::from(p));
        }
    }
    kept(&read, &left)
}

fn kept(read: &BTreeSet<PathBuf>, left: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
    (read.iter())
        .filter(|r| !left.iter().any(|l| r.starts_with(l)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::from_log;
    use std::path::PathBuf;

    #[test]
    fn written_and_watched_files_are_left_to_the_program() {
        let log = "read /p/assets/logo.png\nread /p/settings.json\nleft /p/settings.json\n\
                   read /p/live/level.txt\nleft /p/live\nread /p/assets/font.ttf\n";
        let want: Vec<PathBuf> = ["/p/assets/font.ttf", "/p/assets/logo.png"]
            .iter()
            .map(PathBuf::from)
            .collect();
        assert_eq!(from_log(log), want);
    }
}
