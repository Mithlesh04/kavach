// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every conformance test, example and whole program in the spec must
//! type-check as the spec says.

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

/// Every conformance test names the spec section it tests, `// Spec: 2.9`:
/// the docs site lists the tests by it.
#[test]
fn conformance_tests_name_their_section() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let mut files = Vec::new();
    kav_files(&root, &mut files);
    let mut wrong = Vec::new();
    for path in files {
        let src = std::fs::read_to_string(&path).unwrap();
        let section = src.lines().find_map(|l| l.strip_prefix("// Spec: "));
        if section.is_some_and(|s| !s.starts_with(|c: char| c.is_ascii_digit())) {
            wrong.push(format!("{}: {}", path.display(), section.unwrap()));
        }
    }
    assert!(wrong.is_empty(), "no section number:\n{}", wrong.join("\n"));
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
        // By its path, so its embedded files are found beside it (spec 10.16).
        return check_file(&name, &src, &path.to_string_lossy())
            .into_iter()
            .collect();
    };
    if sources.iter().any(|s| later(&s.text)) {
        return Vec::new();
    }
    // With the project's own settings (`[capabilities]`, `unsafe`).
    let options = Config::for_file(path).unwrap().options();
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

/// What differs from the markers in the one file `src`, compiled as a
/// program is: see `errors`.
fn check_file(name: &str, src: &str, path: &str) -> Option<String> {
    report(name, src, &errors(src, path))
}

/// The errors (line, text) in the one file `src` at `path`, compiled as a
/// program is, with the standard library modules every program has; only
/// this file's errors count.
fn errors(src: &str, path: &str) -> Vec<(usize, String)> {
    let c = compile(src, path, Options::default());
    (c.messages.iter())
        .filter(|m| m.severity == Severity::Error && c.is_own(m.span.start))
        .map(|m| (c.location(m.span.start).1, m.text.clone()))
        .collect()
}

/// Errors that show a program leans on what its block doesn't show: a
/// name defined in another block, a module of its project, an embedded
/// file or a package setting. Such a block is a piece, and isn't checked.
const PIECE: [&str; 5] = [
    "is not defined",
    "is not a known type",
    "there is no module",
    "paths start at the package's root",
    "doesn't allow `unsafe`",
];

/// The same for a block without `fn main`, which shows a few lines of a
/// program.
const LINES: [&str; 11] = [
    // A value on a line of its own: `total([1, 2])   // 3`.
    "is unused",
    // A signature, a clause of an agent or a contract, alone.
    "expected the end of the statement",
    "each field goes on a line of its own",
    "expected `{`",
    "goes in the function's signature",
    // A type shown without all its methods.
    "so it needs the method",
    // Code of a library.
    "offers a name to other packages",
    // A line of a function, where a script's is a module constant.
    "is a module constant",
    // A type the page declares in another block.
    "`User` has no field",
    "`partial User`",
    "`Key` has no field",
];

/// Programs the spec shows that the compiler doesn't take yet, as their
/// section says (*Not built yet*): the page, and a line of the program.
const NOT_BUILT: [(&str, &str); 1] = [
    // In a script, what a `const` takes from a `let` list isn't known.
    ("02-types/02-collections.md", "const late = queue.remove(5)"),
];

/// Blocks whose error is inside text of several lines, with its marker on
/// another line: the page, and a line of the block.
const MARKED_APART: [(&str, &str); 2] = [
    ("12-maintainability.md", "const q = sql"),
    ("01-basics/07-literals.md", "// error at `second`"),
];

/// Every `kavach` block in the spec compiles, but on the lines marked
/// `// error` or `// compile error`, each of which has an error (the
/// spec's words for it may differ from the compiler's). A block without
/// `fn main` is compiled as a script, as `kavach run` takes it (spec
/// 1.3). One that leans on code it doesn't show (`PIECE`, `LINES`), or
/// that leaves code out with `…`, is skipped.
#[test]
fn spec_programs_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/spec");
    let mut pages = Vec::new();
    md_files(&root, &mut pages);
    let mut programs = Vec::new();
    for page in &pages {
        let text = fs::read_to_string(page).unwrap();
        let name = page.strip_prefix(&root).unwrap().to_string_lossy();
        let name = name.replace('\\', "/");
        for (line, src) in kavach_blocks(&text) {
            let not_built =
                (NOT_BUILT.iter().chain(&MARKED_APART)).any(|(p, l)| *p == name && src.contains(l));
            let left_out = |l: &str| l.split("//").next().is_some_and(|code| code.contains('…'));
            if !src.lines().any(left_out) && !not_built {
                programs.push((format!("{name}:{line}"), src));
            }
        }
    }
    let path = root.join("program.kav").to_string_lossy().to_string();
    let checked = in_parallel(&programs, |(name, src)| {
        let errors = errors(src, &path);
        let whole = src.lines().any(|l| l.starts_with("fn main("));
        let alone = |t: &str| {
            PIECE.iter().any(|p| t.contains(p)) || !whole && LINES.iter().any(|p| t.contains(p))
        };
        if errors.iter().any(|(_, t)| alone(t)) {
            return None;
        }
        let marked: Vec<usize> = (src.lines().enumerate())
            // `// error on a board` is the `no_heap` profile's (10.19), which
            // a desktop check doesn't apply.
            .filter(|(_, l)| l.contains("// error") || l.contains("// compile error"))
            .filter(|(_, l)| !l.contains("// error on a board"))
            .map(|(i, _)| i + 1)
            .collect();
        // A list of mistakes: one may stop the compiler before the next.
        let hidden = !whole && errors.iter().any(|(l, _)| marked.contains(l));
        // Some are found once the program is checked, by running what a
        // contract calls (spec 7.7): `kavach check` shows them.
        let later = |l: usize| {
            let line = src.lines().nth(l - 1).unwrap_or_default();
            line.contains("`invariant ")
                || line.contains("always-fails")
                || line.contains("= Cors(")
        };
        let mut wrong: Vec<String> = (marked.iter())
            .filter(|l| !hidden && !later(**l) && !errors.iter().any(|(e, _)| e == *l))
            .map(|l| format!("line {l}: no error"))
            .collect();
        wrong.extend(
            (errors.iter())
                .filter(|(l, _)| !marked.contains(l))
                .map(|(l, t)| format!("line {l}, not marked: {t:?}")),
        );
        Some((!wrong.is_empty()).then(|| format!("{name}:\n  {}", wrong.join("\n  "))))
    });
    let whole = checked.iter().flatten().count();
    let problems: Vec<String> = checked.into_iter().flatten().flatten().collect();
    assert!(whole > 320, "only {whole} blocks checked");
    assert!(
        problems.is_empty(),
        "{} spec programs differ from their markers:\n{}",
        problems.len(),
        problems.join("\n")
    );
}

fn md_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            md_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// Each ` ```kavach ` block in the Markdown `text`: the line its fence is
/// on, and its code, without the fence's indent (a block in a list).
fn kavach_blocks(text: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut open: Option<(usize, usize, String)> = None;
    for (i, line) in text.lines().enumerate() {
        match &mut open {
            None if line.trim_start() == "```kavach" => {
                let indent = line.len() - line.trim_start().len();
                open = Some((i + 1, indent, String::new()));
            }
            None => {}
            Some(_) if line.trim() == "```" => blocks.extend(open.take().map(|(l, _, s)| (l, s))),
            Some((_, indent, src)) => {
                let cut = line.len() - line.trim_start().len();
                src.push_str(&line[cut.min(*indent)..]);
                src.push('\n');
            }
        }
    }
    blocks
}

/// The differences in the file `name`, if any, as one problem.
fn report(name: &str, src: &str, errors: &[(usize, String)]) -> Option<String> {
    let wrong = differences(&markers(src), errors);
    (!wrong.is_empty()).then(|| format!("{name}:\n  {}", wrong.join("\n  ")))
}
