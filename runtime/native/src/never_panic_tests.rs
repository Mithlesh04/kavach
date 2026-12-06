// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The runtime calls KIR lists as never panicking
//! (`compiler/kir/src/rt_op/never_panic.rs`, decision 0160), checked
//! against their code here: each entry's function, and the code after
//! each mention of a listed op up to the next op, holds no panic. The
//! check reads one level deep; what those lines call was read by hand
//! when the list was made (2026-12-02): `heap::alloc*`, `new_text` and
//! `unique` make objects, and running out of memory ends the program
//! (`rt_memory.rs`), never a panic; `release` queues a `drop` rather than
//! running it; `call_line` and the task flags only read or set a cell.

use kavach_kir::RtOp;

/// What starts a panic in the runtime's code.
const PANICS: &[&str] = &[
    "panic_with",
    "panic!(",
    ".unwrap()",
    ".expect(",
    "unreachable!",
    "assert!",
    "kv_bad_index",
];

fn sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    let mut folders = vec![dir.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("the source folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                // Within `src`: the folder above may have "tests" in its
                // name (a worktree called `flaky-tests`).
                let inside = path.strip_prefix(&dir).unwrap_or(&path);
                let name = path.display().to_string();
                if !inside.to_string_lossy().contains("tests") {
                    out.push((name, std::fs::read_to_string(&path).expect("a file")));
                }
            }
        }
    }
    out
}

fn panics(code: &str) -> Option<&'static str> {
    PANICS.iter().copied().find(|p| code.contains(p))
}

#[test]
fn the_calls_listed_as_never_panicking_hold_no_panic() {
    let files = sources();
    for name in RtOp::ENTRIES_THAT_NEVER_PANIC {
        let start = format!("fn {name}(");
        let (file, text) = (files.iter())
            .find(|(_, t)| t.contains(&start))
            .unwrap_or_else(|| panic!("`{name}` is not in the runtime"));
        let body = &text[text.find(&start).expect("its start")..];
        let body = &body[..body.find("\n}\n").expect("its end")];
        assert_eq!(panics(body), None, "`{name}` in {file} may panic");
    }
    for op in RtOp::ALL.iter().filter(|o| o.never_panics()) {
        let mention = format!("RtOp::{op:?}");
        let mut seen = false;
        for (file, text) in &files {
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                if !line.contains(&mention) || line.trim_start().starts_with("//") {
                    continue;
                }
                seen = true;
                let after = (lines[i + 1..].iter())
                    .take(12)
                    .take_while(|l| !l.contains("RtOp::"));
                let code: String = std::iter::once(*line).chain(after.copied()).collect();
                assert_eq!(panics(&code), None, "`{mention}` in {file} may panic");
            }
        }
        assert!(seen, "`{mention}` is not in the runtime");
    }
}
