// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Saving several files together or not at all, also when the command is
//! killed half way (spec 13.13). What the files held is written down first,
//! in `.kavach/undo.json`, and the next command puts it back.

use serde_json::{Value, json};
use std::fs::{self, File};
use std::io::{Error, Result, Write};
use std::path::{Path, PathBuf};

/// A change of several files.
#[derive(Default)]
pub(crate) struct Change {
    pub swaps: Vec<Swap>,
    /// Files and folders that get another path, after the swaps are made.
    pub moves: Vec<(PathBuf, PathBuf)>,
    /// Files and folders that go.
    pub gone: Vec<PathBuf>,
}

/// A file and what it holds before and after; `None` when there is none.
pub(crate) struct Swap {
    pub path: PathBuf,
    pub before: Option<String>,
    pub after: Option<String>,
}

fn undo_file(top: &Path) -> PathBuf {
    top.join(".kavach").join("undo.json")
}

/// Held while files are saved, so two commands take turns.
fn lock(top: &Path) -> Result<File> {
    let folder = top.join(".kavach");
    fs::create_dir_all(&folder)?;
    let file = File::create(folder.join("edit.lock"))?;
    file.lock()?;
    Ok(file)
}

fn now(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// Saves `change` below `top`. Nothing is changed when a file isn't as it
/// was `before`, or when one can't be written: the error then names it.
pub(crate) fn save(top: &Path, change: &Change) -> std::result::Result<(), String> {
    let said = |e: Error| format!("can't save the change: {e}");
    let _turn = lock(top).map_err(said)?;
    put_back(top);
    let Change { swaps, moves, gone } = change;
    for s in swaps {
        if now(&s.path) != s.before {
            return Err(format!(
                "{} changed while the change was checked: read it again",
                s.path.display()
            ));
        }
    }
    // What goes is set aside first, so it can be put back.
    let aside = aside(top);
    let _ = fs::remove_dir_all(&aside);
    let gone = gone.iter().enumerate();
    let gone = gone.map(|(i, p)| (p.clone(), aside.join(i.to_string())));
    let moves: Vec<(PathBuf, PathBuf)> = moves.iter().cloned().chain(gone).collect();
    let undo = undo_file(top);
    // One file is swapped in whole, so it needs no note.
    let noted = swaps.len() + moves.len() > 1;
    if noted {
        let swaps =
            (swaps.iter()).map(|s| json!({"path": s.path, "before": s.before, "after": s.after}));
        let moves = moves
            .iter()
            .map(|(from, to)| json!({"from": from, "to": to}));
        let all: Vec<Value> = swaps.chain(moves).collect();
        write_whole(top, &undo, &Value::from(all).to_string()).map_err(said)?;
    }
    let undone = |path: &Path, e: Error| {
        for (from, to) in moves.iter().rev() {
            let _ = move_back(from, to);
        }
        for s in swaps {
            // What this can't put back, the next command tries again.
            let _ = put(top, &s.path, s.before.as_deref());
        }
        let back = swaps.iter().all(|s| now(&s.path) == s.before);
        if back && moves.iter().all(|(from, _)| from.exists()) {
            let _ = fs::remove_file(&undo);
        }
        Err(format!("can't write {}: {e}", path.display()))
    };
    for s in swaps {
        if let Err(e) = put(top, &s.path, s.after.as_deref()) {
            return undone(&s.path, e);
        }
    }
    for (from, to) in &moves {
        let folder = to.parent().unwrap_or(top);
        if let Err(e) = fs::create_dir_all(folder).and_then(|()| fs::rename(from, to)) {
            return undone(from, e);
        }
    }
    if noted {
        fs::remove_file(&undo).map_err(said)?;
    }
    for (from, _) in &moves {
        remove_empty(from);
    }
    let _ = fs::remove_dir_all(&aside);
    Ok(())
}

/// Where what a change takes away waits until the change is saved.
fn aside(top: &Path) -> PathBuf {
    top.join(".kavach").join("gone")
}

/// Puts what is at `to` back at `from`, if it was moved.
fn move_back(from: &Path, to: &Path) -> Result<()> {
    if from.exists() || !to.exists() {
        return Ok(());
    }
    fs::create_dir_all(from.parent().unwrap_or(from))?;
    fs::rename(to, from)?;
    remove_empty(to);
    Ok(())
}

/// Takes away the folders above `path` that hold nothing any more.
fn remove_empty(path: &Path) {
    let empty = |d: &&Path| fs::remove_dir(d).is_ok();
    path.ancestors().skip(1).take_while(empty).count();
}

/// Puts back the files of a change below `top` that was cut off while it
/// was saved: a line that says so, or `None` when there was none.
pub fn undo_interrupted(top: &Path) -> Option<String> {
    if !undo_file(top).exists() {
        return None;
    }
    let _turn = lock(top).ok()?;
    put_back(top)
}

/// `undo_interrupted`, with the lock held.
fn put_back(top: &Path) -> Option<String> {
    let undo = undo_file(top);
    let text = now(&undo)?;
    let all: Value = serde_json::from_str(&text).unwrap_or_default();
    let all: Vec<&Value> = all.as_array().into_iter().flatten().collect();
    let mut left = Vec::new();
    // The moves came last, so they go back first.
    for m in all.iter().rev() {
        if let (Some(from), Some(to)) = (m["from"].as_str(), m["to"].as_str())
            && move_back(Path::new(from), Path::new(to)).is_err()
        {
            left.push(from.to_string());
        }
    }
    for s in all {
        let Some(path) = s["path"].as_str().map(Path::new) else {
            continue;
        };
        let (before, after) = (s["before"].as_str(), s["after"].as_str());
        let is = now(path);
        // One changed by somebody since keeps that change.
        if is.as_deref() != before && (is.as_deref() != after || put(top, path, before).is_err()) {
            left.push(path.display().to_string());
        }
    }
    let _ = fs::remove_file(&undo);
    let mut said =
        "a change was cut off while it was saved, so its files were put back".to_string();
    if !left.is_empty() {
        said += &format!(", but for these, changed since: {}", left.join(", "));
    }
    Some(said)
}

/// Makes the file at `path` hold `text`, or takes it away.
fn put(top: &Path, path: &Path, text: Option<&str>) -> Result<()> {
    match text {
        Some(text) => write_whole(top, path, text),
        None if path.exists() => {
            fs::remove_file(path)?;
            // A folder made for it, or left empty by it, goes too.
            remove_empty(path);
            Ok(())
        }
        None => Ok(()),
    }
}

/// Writes `text` beside the project's other kept files and swaps it in, so
/// `path` holds the old text or the new one, never a part. The lock is held,
/// so one name does: what a command that was stopped left there is written
/// over by the next.
fn write_whole(top: &Path, path: &Path, text: &str) -> Result<()> {
    fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    let beside = top.join(".kavach").join("saving");
    fs::create_dir_all(top.join(".kavach"))?;
    let written = (|| {
        let mut file = File::create(&beside)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        if let Ok(old) = fs::metadata(path) {
            fs::set_permissions(&beside, old.permissions())?;
        }
        fs::rename(&beside, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&beside);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("kavach-saved-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn swap(top: &Path, name: &str, before: Option<&str>, after: Option<&str>) -> Swap {
        Swap {
            path: top.join(name),
            before: before.map(str::to_string),
            after: after.map(str::to_string),
        }
    }

    /// What a command killed while it wrote a file leaves is in `.kavach`,
    /// not among the sources, and doesn't get into the next one's file.
    #[test]
    fn nothing_is_left_beside_the_sources() {
        let top = folder("beside");
        fs::create_dir_all(top.join(".kavach")).unwrap();
        fs::write(top.join(".kavach/saving"), "half of a much longer text").unwrap();
        let change = Change {
            swaps: vec![swap(&top, "a.kav", None, Some("A"))],
            ..Default::default()
        };
        save(&top, &change).unwrap();
        assert_eq!(now(&top.join("a.kav")).unwrap(), "A");
        assert!(!top.join(".kavach/saving").exists());
        let names = fs::read_dir(&top).unwrap();
        assert_eq!(names.count(), 2, "a.kav and .kavach");
        let _ = fs::remove_dir_all(&top);
    }

    /// Killed after any number of the files were written, the next command
    /// puts every one back.
    #[test]
    fn a_change_cut_off_anywhere_is_put_back() {
        let top = folder("cut");
        let swaps = [
            swap(&top, "a.kav", Some("a"), Some("A")),
            swap(&top, "new/b.kav", None, Some("B")),
            swap(&top, "c.kav", Some("c"), None),
        ];
        for done in 0..=swaps.len() {
            for s in &swaps {
                put(&top, &s.path, s.before.as_deref()).unwrap();
            }
            let all: Vec<Value> = (swaps.iter())
                .map(|s| json!({"path": s.path, "before": s.before, "after": s.after}))
                .collect();
            write_whole(&top, &undo_file(&top), &Value::from(all).to_string()).unwrap();
            for s in &swaps[..done] {
                put(&top, &s.path, s.after.as_deref()).unwrap();
            }
            let said = undo_interrupted(&top).unwrap();
            assert!(said.ends_with("put back"), "{said}");
            for s in &swaps {
                assert_eq!(now(&s.path), s.before, "after {done}");
            }
            assert!(!top.join("new").exists());
            assert_eq!(undo_interrupted(&top), None);
        }
        fs::remove_dir_all(top).unwrap();
    }

    /// A move and a delete cut off after any step leave every file where
    /// it was; one that is finished leaves nothing behind.
    #[test]
    fn moved_and_gone_files_come_back() {
        let top = folder("moved");
        let at = |name: &str| top.join(name);
        fs::create_dir_all(at("old/deep")).unwrap();
        fs::write(at("old/deep/a.bin"), [0_u8, 255]).unwrap();
        fs::write(at("b.kav"), "b").unwrap();
        fs::write(at("c.kav"), "c").unwrap();
        let moves = [
            (at("old"), at("new/place")),
            (at("b.kav"), aside(&top).join("0")),
        ];
        let note = || {
            let moved = (moves.iter()).map(|(from, to)| json!({"from": from, "to": to}));
            let swap = json!({"path": at("c.kav"), "before": "c", "after": "C"});
            let all: Vec<Value> = std::iter::once(swap).chain(moved).collect();
            write_whole(&top, &undo_file(&top), &Value::from(all).to_string()).unwrap();
        };
        for done in 0..=moves.len() {
            note();
            fs::write(at("c.kav"), "C").unwrap();
            for (from, to) in &moves[..done] {
                fs::create_dir_all(to.parent().unwrap()).unwrap();
                fs::rename(from, to).unwrap();
            }
            let said = undo_interrupted(&top).unwrap();
            assert!(said.ends_with("put back"), "{said}");
            assert_eq!(fs::read(at("old/deep/a.bin")).unwrap(), [0, 255]);
            assert_eq!(now(&at("b.kav")).unwrap(), "b");
            assert_eq!(now(&at("c.kav")).unwrap(), "c");
            assert!(!at("new").exists());
        }
        let change = Change {
            swaps: vec![swap(&top, "c.kav", Some("c"), Some("C"))],
            moves: vec![(at("old"), at("new/place"))],
            gone: vec![at("b.kav")],
        };
        save(&top, &change).unwrap();
        assert_eq!(fs::read(at("new/place/deep/a.bin")).unwrap(), [0, 255]);
        assert_eq!(now(&at("c.kav")).unwrap(), "C");
        assert!(!at("old").exists() && !at("b.kav").exists() && !aside(&top).exists());
        assert!(!undo_file(&top).exists());
        fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn what_somebody_changed_since_stays() {
        let top = folder("since");
        fs::write(top.join("a.kav"), "theirs").unwrap();
        fs::write(top.join("b.kav"), "B").unwrap();
        let a = json!({"path": top.join("a.kav"), "before": "a", "after": "A"});
        let b = json!({"path": top.join("b.kav"), "before": "b", "after": "B"});
        write_whole(&top, &undo_file(&top), &json!([a, b]).to_string()).unwrap();
        let said = undo_interrupted(&top).unwrap();
        assert!(
            said.contains("changed since") && said.contains("a.kav"),
            "{said}"
        );
        assert_eq!(now(&top.join("a.kav")).unwrap(), "theirs");
        assert_eq!(now(&top.join("b.kav")).unwrap(), "b");
        fs::remove_dir_all(top).unwrap();
    }

    #[test]
    fn a_file_that_changed_meanwhile_stops_it_all() {
        let top = folder("meanwhile");
        fs::write(top.join("a.kav"), "a").unwrap();
        fs::write(top.join("b.kav"), "theirs").unwrap();
        let swaps = [
            swap(&top, "a.kav", Some("a"), Some("A")),
            swap(&top, "b.kav", Some("b"), Some("B")),
        ];
        let mut change = Change {
            swaps: swaps.into(),
            ..Change::default()
        };
        assert!(save(&top, &change).unwrap_err().contains("read it again"));
        assert_eq!(now(&top.join("a.kav")).unwrap(), "a");
        change.swaps.pop();
        assert!(save(&top, &change).is_ok());
        assert_eq!(now(&top.join("a.kav")).unwrap(), "A");
        fs::remove_dir_all(top).unwrap();
    }

    /// Many commands at once: each change is there whole, none lost.
    #[test]
    fn commands_take_turns() {
        let top = folder("turns");
        fs::write(top.join("n.kav"), "0").unwrap();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let mut left = 25;
                    while left > 0 {
                        let was = now(&top.join("n.kav")).unwrap_or_default();
                        let Ok(n) = was.parse::<u32>() else { continue };
                        let next = (n + 1).to_string();
                        let one = Change {
                            swaps: vec![swap(&top, "n.kav", Some(&was), Some(&next))],
                            ..Change::default()
                        };
                        left -= u32::from(save(&top, &one).is_ok());
                    }
                });
            }
        });
        assert_eq!(now(&top.join("n.kav")).unwrap(), "100");
        fs::remove_dir_all(top).unwrap();
    }
}
