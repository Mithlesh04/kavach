// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every conformance test and example must type-check as the spec says.

use kavach_driver::{Options, Severity, compile};
use std::fs;
use std::path::{Path, PathBuf};

fn kav_files(dir: &Path, out: &mut Vec<PathBuf>) {
    // Project folders (several modules) are checked by the conformance
    // runner, which compiles them together.
    if dir.join("kavach.toml").is_file() && dir.join("src").is_dir() {
        return;
    }
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            kav_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kav") {
            out.push(path);
        }
    }
}

/// Files without `// error:` markers must check cleanly. In every other
/// file, each marked line must have exactly one error, whose text holds
/// the marker's (one mistake, one message), and no other line may have
/// one.
#[test]
fn conformance_tests_and_examples_check() {
    // The compiler walks expressions recursively, and spec 1.8 sets no
    // limit on their depth (a test nests 300 parentheses): it runs on a
    // stack as deep as the CLI's, not a test thread's 2 MB.
    let deep = std::thread::Builder::new().stack_size(256 * 1024 * 1024);
    deep.spawn(conformance_tests_and_examples_check_on_a_deep_stack)
        .unwrap()
        .join()
        .unwrap();
}

/// Each line marked `// error: …`, with the marker's text.
fn markers(src: &str) -> Vec<(usize, &str)> {
    (src.lines().enumerate())
        .filter_map(|(i, l)| Some((i + 1, l.split_once("// error:")?.1.trim())))
        .collect()
}

/// What is wrong with `errors` (line, text) for a file with `marked`.
fn differences(marked: &[(usize, &str)], errors: &[(usize, String)]) -> Vec<String> {
    let mut wrong = Vec::new();
    for (line, want) in marked {
        let here: Vec<&String> = (errors.iter())
            .filter(|(l, _)| l == line)
            .map(|(_, t)| t)
            .collect();
        match here[..] {
            [] => wrong.push(format!("line {line}: no error, want {want:?}")),
            [got] if got.contains(want) => {}
            [got] => wrong.push(format!("line {line}: want {want:?}, got {got:?}")),
            _ => wrong.push(format!("line {line}: {} errors: {here:?}", here.len())),
        }
    }
    for (line, text) in errors {
        if !marked.iter().any(|(l, _)| l == line) {
            wrong.push(format!("line {line}, not marked: {text:?}"));
        }
    }
    wrong
}

fn conformance_tests_and_examples_check_on_a_deep_stack() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);

    let mut problems = Vec::new();
    for path in &files {
        let src = fs::read_to_string(path).unwrap();
        // An error a tag's checker or a model's provider finds comes
        // after this stage, when `kavach` runs Kavach code (spec 10.15,
        // 8.4), marked `// error: from …`; the conformance runner checks
        // those.
        if src.contains("// error: from ") {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        // Compiled as a program is, with the standard library modules
        // every program has; only this file's errors count.
        let c = compile(&src, &name, Options::default());
        let errors: Vec<(usize, String)> = c
            .messages
            .iter()
            .filter(|m| m.severity == Severity::Error && c.is_own(m.span.start))
            .map(|m| (c.location(m.span.start).1, m.text.clone()))
            .collect();
        let wrong = differences(&markers(&src), &errors);
        if !wrong.is_empty() {
            problems.push(format!("{name}:\n  {}", wrong.join("\n  ")));
        }
    }
    assert!(files.len() > 100, "found only {} files", files.len());
    assert!(
        problems.is_empty(),
        "{} files differ from their markers:\n{}",
        problems.len(),
        problems.join("\n")
    );
}
