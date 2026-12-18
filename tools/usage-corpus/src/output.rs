// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The folder a corpus outside this repository writes to, `[output]
//! root` or `--output`: never inside a repository, never on drive C:,
//! never another program's folder. Lines go in shards, `<kind>/<first
//! byte of the hash of the case's ID, as two hex digits>/<number>.jsonl`,
//! so no file or folder grows with the corpus.

use super::corpus::{Corpus, plain};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::Command;

/// The file that says a folder is this tool's, and the corpus's name. A
/// run holds it locked, so two never write in one folder.
const MARKER: &str = ".kavach-usage-corpus";

/// The SHA-256 of `bytes`, as hex digits.
pub(super) fn sum(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// A case's shard: the first byte of the hash of its ID.
pub(super) fn shard(id: &str) -> u8 {
    Sha256::digest(id.as_bytes())[0]
}

/// A corpus's output folder, held by this run.
#[derive(Debug)]
pub(super) struct Output {
    pub(super) dir: PathBuf,
    _lock: File,
}

impl Output {
    /// Opens the corpus's output folder, made if it isn't there.
    pub(super) fn open(corpus: &Corpus) -> Result<Output, String> {
        let dir = (corpus.output.as_deref()).ok_or(
            "no output folder: corpus.toml gives no [output] root; give one with --output <folder>",
        )?;
        let dir = std::path::absolute(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        allowed(&dir, &corpus.repo)?;
        let shown = dir.display().to_string();
        let marker = dir.join(MARKER);
        let used = std::fs::read_dir(&dir).is_ok_and(|mut d| d.next().is_some());
        if used && !marker.is_file() {
            return Err(format!(
                "{shown} has files this tool didn't make (no {MARKER} in it): name a new or empty folder"
            ));
        }
        let fail = |e: std::io::Error| format!("{shown}: {e}");
        std::fs::create_dir_all(&dir).map_err(fail)?;
        let mut lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&marker)
            .map_err(fail)?;
        (lock.try_lock()).map_err(|_| format!("{shown}: another run is using it"))?;
        // Read through the lock's own handle: on Windows no other can.
        let mut name = String::new();
        lock.read_to_string(&mut name).map_err(fail)?;
        if name.is_empty() {
            (lock.write_all(format!("{}\n", corpus.name).as_bytes())).map_err(fail)?;
        } else if name.trim() != corpus.name {
            return Err(format!(
                "{shown} holds the output of another corpus, {}",
                name.trim()
            ));
        }
        Ok(Output { dir, _lock: lock })
    }

    /// A folder of the output, made new: what it held is removed. Only
    /// ever called in a folder with the tool's marker.
    pub(super) fn cleared(&self, name: &str) -> Result<PathBuf, String> {
        let dir = self.dir.join(name);
        let fail = |e: std::io::Error| format!("{}: {e}", dir.display());
        if dir.exists() {
            std::fs::remove_dir_all(&dir).map_err(fail)?;
        }
        std::fs::create_dir_all(&dir).map_err(fail)?;
        Ok(dir)
    }

    /// Whether the disk keeps `min_free` bytes free after `more` are
    /// written; else the reason to stop.
    pub(super) fn room(&self, more: u64, min_free: u64) -> Result<(), String> {
        let free = free_space(&self.dir).ok_or(format!(
            "can't tell how much space is free at {}",
            self.dir.display()
        ))?;
        if free.saturating_sub(more) >= min_free {
            return Ok(());
        }
        Err(format!(
            "{} free at {}, and about {} to write: [output] min_free_gb keeps {} free",
            size(free),
            self.dir.display(),
            size(more),
            size(min_free)
        ))
    }
}

/// Refuses a folder in a repository or on Windows' drive C:.
fn allowed(dir: &Path, repo: &Path) -> Result<(), String> {
    // The part that exists, with its links followed.
    let real = (dir.ancestors()).find_map(|d| {
        let found = plain(&std::fs::canonicalize(d).ok()?);
        Some(found.join(dir.strip_prefix(d).ok()?))
    });
    for at in [Some(dir.to_path_buf()), real].into_iter().flatten() {
        let shown = at.display();
        if at.to_string_lossy().to_lowercase().starts_with("c:") {
            return Err(format!("the output folder {shown} is on drive C:"));
        }
        let git = at.ancestors().find(|d| d.join(".git").exists());
        if let Some(repo) = git.or_else(|| at.starts_with(repo).then_some(repo)) {
            return Err(format!(
                "the output folder {shown} is inside the repository {}",
                repo.display()
            ));
        }
    }
    Ok(())
}

/// Free bytes on the disk `dir` is on, as the system's own command says.
fn free_space(dir: &Path) -> Option<u64> {
    if cfg!(windows) {
        let drive = dir.to_string_lossy().chars().next()?;
        let script = format!("(Get-PSDrive -Name {drive}).Free");
        let out = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .ok()?;
        return String::from_utf8_lossy(&out.stdout).trim().parse().ok();
    }
    let out = Command::new("df").arg("-Pk").arg(dir).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let kilobytes = text.lines().nth(1)?.split_whitespace().nth(3)?;
    kilobytes.parse::<u64>().ok()?.checked_mul(1024)
}

/// Bytes as a person reads them: `1.4 GB`.
pub(super) fn size(bytes: u64) -> String {
    let (mut n, mut unit) = (bytes as f64, "B");
    for next in ["kB", "MB", "GB", "TB"] {
        if n < 1000.0 {
            break;
        }
        (n, unit) = (n / 1000.0, next);
    }
    match unit {
        "B" => format!("{bytes} B"),
        _ => format!("{n:.1} {unit}"),
    }
}

/// One kind of lines, in shards: `results`, `traces`, `hashes`,
/// `dataset`. Lines are only ever added; a case that ran again has two,
/// and the last one counts.
pub(super) struct Shards {
    dir: PathBuf,
    most: usize,
    /// Each shard's open file, with its number and how many lines it has.
    open: BTreeMap<u8, (File, usize, usize)>,
}

impl Shards {
    pub(super) fn new(dir: PathBuf, most: usize) -> Shards {
        Shards {
            dir,
            most,
            open: BTreeMap::new(),
        }
    }

    /// Adds a line, without its line break, for the case `id`.
    pub(super) fn add(&mut self, id: &str, line: &str) -> std::io::Result<()> {
        let byte = shard(id);
        let folder = self.dir.join(format!("{byte:02x}"));
        let (mut file, mut number, mut lines) = match self.open.remove(&byte) {
            Some(open) => open,
            None => last_file(&folder)?,
        };
        if lines >= self.most {
            number += 1;
            file = File::create(folder.join(format!("{number:04}.jsonl")))?;
            lines = 0;
        }
        file.write_all(format!("{line}\n").as_bytes())?;
        self.open.insert(byte, (file, number, lines + 1));
        Ok(())
    }
}

/// A shard's files, in order.
pub(super) fn shard_files(dir: &Path, byte: u8) -> Vec<PathBuf> {
    let folder = dir.join(format!("{byte:02x}"));
    let names = super::entries(&folder).0;
    names.into_iter().map(|name| folder.join(name)).collect()
}

/// A shard's last file, its number and its lines, ready to add to. A line
/// a stopped run left half written is taken off.
fn last_file(folder: &Path) -> std::io::Result<(File, usize, usize)> {
    std::fs::create_dir_all(folder)?;
    let number = super::entries(folder).0.len().saturating_sub(1);
    let path = folder.join(format!("{number:04}.jsonl"));
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let lines = whole_lines(&mut file)?;
    Ok((file, number, lines))
}

/// Cuts a file after its last whole line, and goes there; gives how many
/// lines it has.
pub(super) fn whole_lines(file: &mut File) -> std::io::Result<usize> {
    let (mut lines, mut at, mut end) = (0, 0, 0);
    let mut buffer = vec![0; 1 << 16];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        for (i, _) in buffer[..n].iter().enumerate().filter(|(_, b)| **b == b'\n') {
            lines += 1;
            end = at + i as u64 + 1;
        }
        at += n as u64;
    }
    file.set_len(end)?;
    file.seek(SeekFrom::Start(end))?;
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::tests::Temp;

    fn corpus(t: &Temp, output: &str) -> Corpus {
        Corpus {
            name: "shop".into(),
            repo: t.0.join("shop"),
            output: Some(t.0.join(output)),
            ..Corpus::default()
        }
    }

    /// Tests that open a folder leave out systems whose temporary folder
    /// is one the tool refuses.
    fn refused_here(t: &Temp) -> bool {
        allowed(&t.0, &t.0.join("shop")).is_err()
    }

    #[test]
    fn a_folder_that_isnt_the_tools_is_never_used() {
        let t = Temp::new("output");
        if refused_here(&t) {
            return;
        }
        t.write("theirs/notes.txt", "mine\n");
        let why = Output::open(&corpus(&t, "theirs")).unwrap_err();
        assert!(why.contains("this tool didn't make"), "{why}");
        assert!(t.0.join("theirs/notes.txt").is_file());
        let held = Output::open(&corpus(&t, "out")).unwrap();
        let why = Output::open(&corpus(&t, "out")).unwrap_err();
        assert!(why.contains("another run"), "{why}");
        drop(held);
        // A test on another thread may be starting a program, which holds
        // every open file, and its lock, until it runs.
        let again = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            Output::open(&corpus(&t, "out")).is_ok()
        });
        assert!(again, "its own, again");
        let other = Corpus {
            name: "other".into(),
            ..corpus(&t, "out")
        };
        let why = Output::open(&other).unwrap_err();
        assert!(why.contains("another corpus, shop"), "{why}");
        assert!(Output::open(&Corpus::default()).is_err(), "no folder given");
    }

    #[test]
    fn a_repository_and_drive_c_are_refused() {
        let t = Temp::new("refuse");
        let repo = t.0.join("shop");
        t.write("shop/a", "");
        t.write("clone/.git", "gitdir: elsewhere\n");
        for dir in ["shop/out", "clone/deep/out"] {
            let why = allowed(&t.0.join(dir), &repo).unwrap_err();
            assert!(why.contains("inside the repository") || why.contains("drive C:"));
        }
        assert!(allowed(Path::new("C:/out"), &repo).is_err());
    }

    #[test]
    fn lines_go_in_shards_and_a_stopped_run_goes_on() {
        let t = Temp::new("shards");
        let dir = t.0.join("results");
        let id = "a/b#seed=1";
        let mut shards = Shards::new(dir.clone(), 2);
        for n in 0..3 {
            shards.add(id, &format!("{{\"n\": {n}}}")).unwrap();
        }
        drop(shards);
        let files = shard_files(&dir, shard(id));
        assert_eq!(files.len(), 2, "two lines a file");
        // A line cut off by a stop is taken off before the next.
        let mut last = OpenOptions::new().append(true).open(&files[1]).unwrap();
        last.write_all(b"{\"n\": 3").unwrap();
        drop(last);
        let mut shards = Shards::new(dir.clone(), 2);
        shards.add(id, "{\"n\": 4}").unwrap();
        shards.add(id, "{\"n\": 5}").unwrap();
        let files = shard_files(&dir, shard(id));
        let all: String = files.iter().map(|f| crate::read(f)).collect();
        assert_eq!(
            all,
            "{\"n\": 0}\n{\"n\": 1}\n{\"n\": 2}\n{\"n\": 4}\n{\"n\": 5}\n"
        );
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn a_disk_that_would_get_too_full_is_refused() {
        let t = Temp::new("room");
        if refused_here(&t) {
            return;
        }
        let output = Output::open(&corpus(&t, "out")).unwrap();
        assert!(output.room(0, 0).is_ok());
        let why = output.room(5_000_000_000, u64::MAX).unwrap_err();
        assert!(why.contains("about 5.0 GB to write"), "{why}");
        assert_eq!((size(999), size(1_500)), ("999 B".into(), "1.5 kB".into()));
    }

    #[test]
    fn a_shard_is_the_first_byte_of_sha_256() {
        assert!(sum(b"abc").starts_with("ba7816bf"));
        assert_eq!(shard("abc"), 0xba);
    }
}
