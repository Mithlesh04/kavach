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

/// Saves `swaps` below `top`. Nothing is changed when a file isn't as it
/// was `before`, or when one can't be written: the error then names it.
pub(crate) fn save(top: &Path, swaps: &[Swap]) -> std::result::Result<(), String> {
    let said = |e: Error| format!("can't save the change: {e}");
    let _turn = lock(top).map_err(said)?;
    put_back(top);
    for s in swaps {
        if now(&s.path) != s.before {
            return Err(format!(
                "{} changed while the change was checked: read it again",
                s.path.display()
            ));
        }
    }
    let undo = undo_file(top);
    // One file is swapped in whole, so it needs no note.
    if swaps.len() > 1 {
        let all: Vec<Value> = (swaps.iter())
            .map(|s| json!({"path": s.path, "before": s.before, "after": s.after}))
            .collect();
        write_whole(&undo, &Value::from(all).to_string()).map_err(said)?;
    }
    for s in swaps {
        if let Err(e) = put(&s.path, s.after.as_deref()) {
            for s in swaps {
                // What this can't put back, the next command tries again.
                let _ = put(&s.path, s.before.as_deref());
            }
            if swaps.iter().all(|s| now(&s.path) == s.before) {
                let _ = fs::remove_file(&undo);
            }
            return Err(format!("can't write {}: {e}", s.path.display()));
        }
    }
    if swaps.len() > 1 {
        fs::remove_file(&undo).map_err(said)?;
    }
    Ok(())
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
    let mut left = Vec::new();
    for s in all.as_array().into_iter().flatten() {
        let path = Path::new(s["path"].as_str()?);
        let (before, after) = (s["before"].as_str(), s["after"].as_str());
        let is = now(path);
        // One changed by somebody since keeps that change.
        if is.as_deref() != before && (is.as_deref() != after || put(path, before).is_err()) {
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
fn put(path: &Path, text: Option<&str>) -> Result<()> {
    match text {
        Some(text) => write_whole(path, text),
        None if path.exists() => {
            fs::remove_file(path)?;
            // A folder made for it, or left empty by it, goes too.
            let empty = |d: &&Path| fs::remove_dir(d).is_ok();
            path.ancestors().skip(1).take_while(empty).count();
            Ok(())
        }
        None => Ok(()),
    }
}

/// Writes `text` beside `path` and swaps it in, so `path` holds the old
/// text or the new one, never a part.
fn write_whole(path: &Path, text: &str) -> Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(folder)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let beside = folder.join(format!(".{name}.{}.new", std::process::id()));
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
                put(&s.path, s.before.as_deref()).unwrap();
            }
            let all: Vec<Value> = (swaps.iter())
                .map(|s| json!({"path": s.path, "before": s.before, "after": s.after}))
                .collect();
            write_whole(&undo_file(&top), &Value::from(all).to_string()).unwrap();
            for s in &swaps[..done] {
                put(&s.path, s.after.as_deref()).unwrap();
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

    #[test]
    fn what_somebody_changed_since_stays() {
        let top = folder("since");
        fs::write(top.join("a.kav"), "theirs").unwrap();
        fs::write(top.join("b.kav"), "B").unwrap();
        let a = json!({"path": top.join("a.kav"), "before": "a", "after": "A"});
        let b = json!({"path": top.join("b.kav"), "before": "b", "after": "B"});
        write_whole(&undo_file(&top), &json!([a, b]).to_string()).unwrap();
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
        assert!(save(&top, &swaps).unwrap_err().contains("read it again"));
        assert_eq!(now(&top.join("a.kav")).unwrap(), "a");
        assert!(save(&top, &swaps[..1]).is_ok());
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
                        let one = [swap(&top, "n.kav", Some(&was), Some(&next))];
                        left -= u32::from(save(&top, &one).is_ok());
                    }
                });
            }
        });
        assert_eq!(now(&top.join("n.kav")).unwrap(), "100");
        fs::remove_dir_all(top).unwrap();
    }
}
