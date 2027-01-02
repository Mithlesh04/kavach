// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The conformance runner (tests/conformance/README.md): checks, runs or
//! tests every conformance file and compares the result with its header.
//! Also runs the examples, which must succeed.

mod common;

use kavach_driver::Options;
use std::fs;
use std::path::{Path, PathBuf};

fn kav_files(dir: &Path, out: &mut Vec<PathBuf>) {
    // A project folder (with `kavach.toml` and `src/`) is one test: its
    // `src/main.kav`, compiled with the other files of `src/`.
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

/// What a test's header says should happen.
#[derive(Default)]
struct Expect {
    output: Vec<String>,
    exit: Option<i32>,
    compile_error: bool,
    warning: bool,
    panic: Option<String>,
    stderr: Vec<String>,
    /// `// expect no stderr`: standard error must be empty.
    no_stderr: bool,
    test: Option<bool>,
    args: Vec<String>,
}

fn expectations(src: &str) -> Expect {
    let mut e = Expect::default();
    for line in src.lines() {
        if let Some(text) = line.strip_prefix("// expect output: ") {
            e.output.push(text.to_string());
        } else if line == "// expect output:" {
            // An empty line of output: `kavach fmt` drops the space after
            // the colon, as it drops all trailing space.
            e.output.push(String::new());
        } else if let Some(code) = line.strip_prefix("// expect exit: ") {
            e.exit = code.trim().parse().ok();
        } else if line == "// expect compile error" {
            e.compile_error = true;
        } else if line == "// expect warning" {
            e.warning = true;
        } else if line == "// expect panic" {
            e.panic = Some(String::new());
        } else if let Some(text) = line.strip_prefix("// expect panic: ") {
            e.panic = Some(text.to_string());
        } else if let Some(text) = line.strip_prefix("// expect stderr: ") {
            e.stderr.push(text.to_string());
        } else if line == "// expect no stderr" {
            e.no_stderr = true;
        } else if line == "// expect test pass" || line == "// expect test fail" {
            e.test = Some(line.ends_with("pass"));
        } else if let Some(words) = line.strip_prefix("// args: ") {
            e.args = words.split_whitespace().map(String::from).collect();
        }
    }
    e
}

/// Runs one file and returns what went wrong, if anything. A project's
/// agents keep their files in `agents`, a folder of this run's own.
fn check_file(path: &Path, agents: &Path) -> Option<String> {
    let src = fs::read_to_string(path).unwrap();
    let e = expectations(&src);
    // A folder can set limits in its own kavach.toml (chapter 12).
    let options = kavach_pipeline::options(path).expect("a valid kavach.toml");
    // Tagged literals checked by their tags' checkers too, as `kavach`
    // does (spec 10.15).
    let mut compiled = kavach_pipeline::check(path, &src, options);
    // Not `agents/` in the source tree (spec 8.5): a checkout can be
    // read-only (a build server's), and a journal one run left there
    // would change what the next run does.
    compiled.config.agents.folder = Some(agents.to_string_lossy().into());
    if e.compile_error {
        return (!compiled.has_errors())
            .then(|| "expected a compile error, but it compiled".to_string());
    }
    if compiled.has_errors() {
        return Some(format!("unexpected compile errors:\n{}", compiled.render()));
    }
    if e.warning
        && let Some(wrong) = warnings_differ(&src, &compiled)
    {
        return Some(wrong);
    }
    // Made ready to run, as `kavach run` does.
    compiled.grow_in_place();
    if let Some(pass) = e.test {
        // Only `kavach test` gives the interpreter a GPU pipeline's
        // shaders (spec 15.3), as only `kavach run` does for `interpret`.
        let out = if compiled.gpu_pipelines.is_empty() {
            kavach_interp::test(&compiled, &Default::default())
        } else {
            let out = std::process::Command::new(env!("CARGO_BIN_EXE_kavach"))
                .arg("test")
                .arg(path)
                .output()
                .unwrap();
            kavach_interp::Output {
                stdout: String::from_utf8_lossy(&out.stdout).into(),
                stderr: String::from_utf8_lossy(&out.stderr).into(),
                exit_code: out.status.code().unwrap_or(-1),
            }
        };
        let ok = (out.exit_code == 0) == pass;
        return (!ok).then(|| {
            format!(
                "expected tests to {}:\n{}",
                if pass { "pass" } else { "fail" },
                out.stdout
            )
        });
    }
    let out = common::interpret(&compiled, path, &src, &e.args);
    let mut problems = Vec::new();
    // A place in the test file shows as its name alone: `name.kav:9`.
    let shown = kavach_driver::display_path(&path.to_string_lossy());
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let named = |text: &str| text.replace(&format!("{shown}:"), &format!("{name}:"));
    let stdout = named(&out.stdout);
    let got: Vec<&str> = stdout.lines().collect();
    if got != e.output {
        problems.push(format!("output\n  want: {:?}\n   got: {:?}", e.output, got));
    }
    let want_exit = e.exit.unwrap_or(if e.panic.is_some() { 101 } else { 0 });
    if out.exit_code != want_exit {
        problems.push(format!(
            "exit code: want {want_exit}, got {} (stderr: {:?})",
            out.exit_code, out.stderr
        ));
    }
    if let Some(text) = &e.panic
        && (!out.stderr.contains("panic:") || !out.stderr.contains(text.as_str()))
    {
        problems.push(format!(
            "expected a panic containing {text:?}, stderr was {:?}",
            out.stderr
        ));
    }
    // So does one in another file of the test's project.
    let folder = shown.strip_suffix(&*name).unwrap_or(&shown);
    let stderr: Vec<String> = (named(&out.stderr).lines())
        .map(|l| {
            match l
                .strip_prefix("  at ")
                .and_then(|at| at.strip_prefix(folder))
            {
                Some(at) => format!("  at {}", at.rsplit(['/', '\\']).next().unwrap_or(at)),
                None => l.to_string(),
            }
        })
        .collect();
    let got: Vec<&str> = stderr.iter().map(String::as_str).collect();
    if (e.no_stderr || !e.stderr.is_empty()) && got != e.stderr {
        problems.push(format!("stderr\n  want: {:?}\n   got: {:?}", e.stderr, got));
    }
    (!problems.is_empty()).then(|| problems.join("\n"))
}

/// With `// expect warning`: the lines that get a warning must be those
/// that end with `// warning: <why>`.
fn warnings_differ(src: &str, compiled: &kavach_driver::Compiled) -> Option<String> {
    let want: Vec<usize> = src
        .lines()
        .enumerate()
        .filter(|(_, l)| l.contains("// warning:"))
        .map(|(i, _)| i + 1)
        .collect();
    let mut got: Vec<usize> = compiled
        .messages
        .iter()
        .filter(|m| m.severity == kavach_driver::Severity::Warning)
        .map(|m| src[..m.span.start as usize].matches('\n').count() + 1)
        .collect();
    got.dedup();
    (got != want).then(|| {
        format!(
            "warnings on lines {got:?}, want {want:?}:\n{}",
            compiled.render()
        )
    })
}

#[test]
fn conformance_tests_pass() {
    // The compiler walks expressions recursively, and spec 1.8 sets no
    // limit on their depth (a test nests 300 parentheses): it runs on a
    // stack as deep as the CLI's, not a test thread's 2 MB.
    let deep = std::thread::Builder::new().stack_size(256 * 1024 * 1024);
    deep.spawn(conformance_tests_pass_on_a_deep_stack)
        .unwrap()
        .join()
        .unwrap();
}

fn conformance_tests_pass_on_a_deep_stack() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    kav_files(&root.join("tests/conformance"), &mut files);
    assert!(files.len() > 100, "found only {} tests", files.len());
    // A working folder of its own, as in `native.rs`, for the files
    // programs write: in the source tree, two runs of one checkout at
    // once would remove each other's files.
    let work = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-conformance-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    let home = std::env::current_dir().unwrap();
    std::env::set_current_dir(&work).unwrap();
    let running = common::Running::new(1);
    let failures: Vec<String> = std::thread::scope(|scope| {
        scope.spawn(|| running.watch());
        let _finishing = running.finishing();
        files
            .iter()
            .enumerate()
            .filter_map(|(n, f)| {
                let name = f.strip_prefix(&root).unwrap_or(f).display().to_string();
                running.set(0, Some(name.clone()));
                let agents = work.join(format!("agents-{n}"));
                check_file(f, &agents).map(|why| format!("{name}: {why}"))
            })
            .collect()
    });
    std::env::set_current_dir(home).unwrap();
    let _ = fs::remove_dir_all(&work);
    assert!(
        failures.is_empty(),
        "{} of {} conformance tests failed:\n{}",
        failures.len(),
        files.len(),
        failures.join("\n\n")
    );
}

/// Examples 01–04 run successfully, and their examples pass (roadmap Phase 1).
#[test]
fn examples_run() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    for name in [
        "01-hello/hello.kav",
        "02-basics/basics.kav",
        "03-errors/errors.kav",
        "04-contracts/bank.kav",
    ] {
        let path = root.join(name);
        let src = fs::read_to_string(&path).unwrap();
        let compiled = kavach_pipeline::check(Path::new(name), &src, Options::default());
        assert!(!compiled.has_errors(), "{name}:\n{}", compiled.render());
        let run = kavach_interp::run(&compiled);
        assert_eq!(run.exit_code, 0, "{name} failed: {}", run.stderr);
        let tests = kavach_interp::test(&compiled, &Default::default());
        assert_eq!(
            tests.exit_code, 0,
            "{name} examples failed:\n{}",
            tests.stdout
        );
    }
}
