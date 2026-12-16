// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus machines <folder> <folder>…`: the check
//! `same-on-every-machine` over the machines. Each run writes a line per
//! case that asks for it, `{"id", "hash", "machine"}`, in `hashes/` of its
//! output folder; that folder is copied from each machine, and this
//! compares them shard by shard, so it holds one shard at a time.

use super::output::shard_files;
use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

pub(super) fn machines(folders: &[&str]) -> ExitCode {
    let mut dirs: Vec<PathBuf> = Vec::new();
    for folder in folders {
        let dir = Path::new(folder).join("hashes");
        if !dir.is_dir() {
            eprintln!(
                "error: no folder {}: name each run's output folder",
                dir.display()
            );
            return ExitCode::from(2);
        }
        dirs.push(dir);
    }
    let (same, differ, alone) = compared(&dirs, |line| println!("{line}"));
    println!("{same} cases the same on every machine, {differ} differ, {alone} ran on only some");
    ExitCode::from(u8::from(differ > 0))
}

/// How many cases gave the same hash in every folder, how many didn't
/// (each told), and how many some folder doesn't have.
fn compared(dirs: &[PathBuf], mut tell: impl FnMut(String)) -> (usize, usize, usize) {
    let (mut same, mut differ, mut alone) = (0, 0, 0);
    for byte in 0..=255 {
        let mut cases: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for dir in dirs {
            for (id, found) in hashes(dir, byte) {
                cases.entry(id).or_default().push(found);
            }
        }
        for (id, found) in cases {
            if found.iter().any(|(hash, _)| *hash != found[0].0) {
                differ += 1;
                let all: Vec<String> = found.iter().map(|(h, m)| format!("{m} {h}")).collect();
                tell(format!("DIFFERS {id}  {}", all.join(", ")));
            } else if found.len() < dirs.len() {
                alone += 1;
            } else {
                same += 1;
            }
        }
    }
    (same, differ, alone)
}

/// One shard's cases: each ID's last hash, and its machine.
fn hashes(dir: &Path, byte: u8) -> BTreeMap<String, (String, String)> {
    let mut found = BTreeMap::new();
    for path in shard_files(dir, byte) {
        let Ok(file) = std::fs::File::open(path) else {
            continue;
        };
        for line in BufReader::new(file).lines().map_while(Result::ok) {
            let text = |key: &str| super::compare::json_text(&line, key);
            if let (Some(id), Some(hash), Some(machine)) =
                (text("id"), text("hash"), text("machine"))
            {
                found.insert(id, (hash, machine));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::tests::Temp;
    use crate::output::Shards;

    #[test]
    fn the_same_case_on_two_machines_is_compared() {
        let t = Temp::new("machines");
        let dirs = ["linux", "windows"].map(|machine| {
            let dir = t.0.join(machine).join("hashes");
            let mut shards = Shards::new(dir.clone(), 100);
            let mut add = |id: &str, hash: &str| {
                let line =
                    format!("{{\"id\":\"{id}\",\"hash\":\"{hash}\",\"machine\":\"{machine}\"}}");
                shards.add(id, &line).unwrap();
            };
            add("a#seed=1", "00");
            // Ran again: the last line counts.
            add("a#seed=2", "old");
            add("a#seed=2", "11");
            add("a#seed=3", machine);
            if machine == "linux" {
                add("a#seed=4", "22");
            }
            dir
        });
        let mut told = Vec::new();
        let found = compared(&dirs, |line| told.push(line));
        assert_eq!(found, (2, 1, 1));
        assert_eq!(told, ["DIFFERS a#seed=3  linux linux, windows windows"]);
    }
}
