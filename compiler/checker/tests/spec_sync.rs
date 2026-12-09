// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every conformance test and example must type-check as the spec says.

use kavach_driver::{Config, Options, Severity, compile, compile_sources, project_sources};
use std::fs;
use std::path::{Path, PathBuf};

fn kav_files(dir: &Path, out: &mut Vec<PathBuf>) {
    // A project folder (with `kavach.toml` and `src/`) is one program: its
    // `src/main.kav`, compiled with its other files and dependencies.
    if dir.join("kavach.toml").is_file() && dir.join("src").is_dir() {
        out.push(dir.join("src").join("main.kav"));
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
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    kav_files(&root.join("examples"), &mut files);

    // Each program on its own, on every core; in the files' order.
    let problems: Vec<String> = in_parallel(&files, |path| check_program(path))
        .into_iter()
        .flatten()
        .collect();
    assert!(files.len() > 100, "found only {} files", files.len());
    assert!(
        problems.is_empty(),
        "{} files differ from their markers:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

/// `f` of each of `items`, in their order, worked out on as many threads
/// as the machine has (`RUST_TEST_THREADS` at most, when it is set).
fn in_parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let limit = std::env::var("RUST_TEST_THREADS")
        .ok()
        .and_then(|n| n.parse().ok());
    let threads = limit.map_or(cores, |n: usize| cores.min(n.max(1)));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads)
            .map(|_| {
                // The compiler walks expressions recursively, and spec 1.8
                // sets no limit on their depth (a test nests 300
                // parentheses): it runs on a stack as deep as the CLI's,
                // not a test thread's 2 MB.
                let deep = std::thread::Builder::new().stack_size(256 * 1024 * 1024);
                deep.spawn_scoped(s, || {
                    let mut done = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(item) = items.get(i) else {
                            return done;
                        };
                        done.push((i, f(item)));
                    }
                })
                .unwrap()
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|w| w.join().unwrap())
            .collect()
    });
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, r)| r).collect()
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

/// What differs from the markers in the program `path`: a single file, or
/// a project's files (its dependencies' too) checked together, each file
/// against its own markers.
fn check_program(path: &Path) -> Vec<String> {
    let src = fs::read_to_string(path).unwrap();
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    // An error a tag's checker or a model's provider finds comes after
    // this stage, when `kavach` runs Kavach code (spec 10.15, 8.4), marked
    // `// error: from …`; the conformance runner checks those.
    let later = |text: &str| text.contains("// error: from ");
    let Some(sources) = project_sources(path) else {
        if later(&src) {
            return Vec::new();
        }
        // Compiled as a program is, with the standard library modules
        // every program has; only this file's errors count. By its path,
        // so its embedded files are found beside it (spec 10.16).
        let c = compile(&src, &path.to_string_lossy(), Options::default());
        let errors: Vec<(usize, String)> = c
            .messages
            .iter()
            .filter(|m| m.severity == Severity::Error && c.is_own(m.span.start))
            .map(|m| (c.location(m.span.start).1, m.text.clone()))
            .collect();
        return report(&name, &src, &errors).into_iter().collect();
    };
    if sources.iter().any(|s| later(&s.text)) {
        return Vec::new();
    }
    // With the project's own settings (`[capabilities]`, `unsafe`).
    let options = Config::for_file(path).unwrap().options_for(path);
    let c = compile_sources(sources.clone(), options);
    let errors: Vec<(&str, usize, String)> = c
        .messages
        .iter()
        .filter(|m| m.severity == Severity::Error && !c.in_std(m.span.start))
        .map(|m| {
            let (file, line) = c.location(m.span.start);
            (file, line, m.text.clone())
        })
        .collect();
    let project = path.parent().and_then(Path::parent).unwrap_or(path);
    let project = project.file_name().unwrap().to_string_lossy();
    let mut problems = Vec::new();
    for s in &sources {
        let here: Vec<(usize, String)> = (errors.iter())
            .filter(|(f, ..)| *f == s.path)
            .map(|(_, l, t)| (*l, t.clone()))
            .collect();
        // The file's path in the project folder: `mid/src/lib.kav`.
        let path = s.path.replace('\\', "/");
        let inside = path
            .rsplit_once(&format!("{project}/"))
            .map_or(&*path, |(_, p)| p);
        problems.extend(report(&format!("{project}/{inside}"), &s.text, &here));
    }
    problems
}

/// The differences in the file `name`, if any, as one problem.
fn report(name: &str, src: &str, errors: &[(usize, String)]) -> Option<String> {
    let wrong = differences(&markers(src), errors);
    (!wrong.is_empty()).then(|| format!("{name}:\n  {}", wrong.join("\n  ")))
}
