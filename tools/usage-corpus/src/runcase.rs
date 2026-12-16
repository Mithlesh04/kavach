// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A case as the runner needs it: every header of a `.kav` case read in
//! full (tests/usage/format.md), the blocks of `File:`, `Stdin:`, `Fix:`
//! and `Expect-file:` included, its `expect` lines, and the error and
//! warning codes its lines are marked with. A table's row and a matrix's
//! combination are first written as a `.kav` case (`show::expand`), so
//! every case is read here the same way.

use std::collections::BTreeMap;
use std::path::Path;

/// What a case expects (the conformance format's `expect` lines).
#[derive(Default, Debug)]
pub(super) struct Expect {
    pub(super) output: Vec<String>,
    pub(super) exit: Option<i32>,
    pub(super) panic: Option<String>,
    pub(super) compile_error: bool,
    pub(super) stderr: Vec<String>,
    pub(super) no_stderr: bool,
    /// `expect test pass` (true) or `expect test fail` (false).
    pub(super) test: Option<bool>,
    pub(super) args: Vec<String>,
}

impl Expect {
    /// Whether anything is expected of a plain run, not only of `kavach test`.
    pub(super) fn of_a_run(&self) -> bool {
        !self.output.is_empty()
            || self.exit.is_some()
            || self.panic.is_some()
            || !self.stderr.is_empty()
            || self.no_stderr
    }
}

/// A mark at the end of a line: `// error: <code>` (`# error:` in TOML),
/// with a count after the code (`x2`) when that many are meant.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Mark {
    pub(super) file: String,
    pub(super) line: usize,
    pub(super) severity: String,
    pub(super) code: String,
    /// Exactly this many on the line; `None` for at least one.
    pub(super) count: Option<usize>,
}

/// One case, ready to run.
#[derive(Default, Debug)]
pub(super) struct RunCase {
    pub(super) id: String,
    /// The case file, from the repository's folder.
    pub(super) file: String,
    /// The program's main file: a lone hand-written case whole, so its
    /// lines count from its first line; a project's `src/main.kav` and a
    /// table's or matrix's program without the headers (format.md).
    pub(super) text: String,
    /// The main file's path in the case's folder: a lone case is named
    /// after its file, as its `expect stderr` lines name it; a case with
    /// files is a project, with the case as `src/main.kav`, or where its
    /// `Main:` says.
    pub(super) main: String,
    pub(super) headers: BTreeMap<String, String>,
    pub(super) files: Vec<(String, String)>,
    pub(super) expect_files: Vec<(String, String)>,
    /// `Fix:` (no path: the case's own code) and `Fix: <path>`.
    pub(super) fixes: Vec<(Option<String>, String)>,
    pub(super) stdin: Option<String>,
    pub(super) commands: Vec<String>,
    pub(super) env: Vec<(String, String)>,
    pub(super) expect: Expect,
    /// The matrix's `[run]` axes: each core count (none: all), and repeats.
    pub(super) cores: Vec<Option<String>>,
    pub(super) repeat: usize,
    /// `Fixture:`: files of the corpus's `fixtures/` this case gets.
    pub(super) fixtures: Vec<String>,
    /// Files its corpus gives it (`corpus.rs`), which no line marks.
    pub(super) shared: Vec<(String, String)>,
    /// Its `trace` and hash lines are the runner's (`probe.rs`).
    pub(super) probe: bool,
    pub(super) notes: super::probe::Notes,
}

impl RunCase {
    pub(super) fn get(&self, name: &str) -> &str {
        self.headers.get(name).map_or("", |v| v.trim())
    }

    /// A list header's words: `Needs: net, files`.
    pub(super) fn list(&self, name: &str) -> Vec<String> {
        let words = self.get(name).split(',').map(|w| w.trim().to_lowercase());
        words.filter(|w| !w.is_empty()).collect()
    }

    pub(super) fn main_path(&self) -> &str {
        &self.main
    }

    /// The case's files in a new folder: its other files, then the self.
    pub(super) fn write(&self, proj: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(proj)?;
        for (path, text) in self.shared.iter().chain(&self.files) {
            let at = proj.join(path);
            if path.ends_with('/') {
                std::fs::create_dir_all(&at)?;
                continue;
            }
            if let Some(parent) = at.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(at, text)?;
        }
        let main = proj.join(self.main_path());
        if let Some(parent) = main.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(main, &self.text)
    }

    /// The errors and warnings the case's lines are marked with.
    pub(super) fn marks(&self) -> Vec<Mark> {
        let header_end = (self.text.lines())
            .take_while(|l| l.starts_with("//"))
            .count();
        let mut found = marks_in(self.main_path(), &self.text, "//", header_end);
        for (path, text) in &self.files {
            let comment = if path.ends_with(".toml") { "#" } else { "//" };
            found.extend(marks_in(path, text, comment, 0));
        }
        found.sort();
        found.dedup();
        found
    }
}

/// The marked lines of one file, after its first `skip` lines.
fn marks_in(file: &str, text: &str, comment: &str, skip: usize) -> Vec<Mark> {
    let mut found = Vec::new();
    for (n, line) in text.lines().enumerate().skip(skip) {
        for severity in ["error", "warning"] {
            let mark = format!("{comment} {severity}:");
            if let Some(at) = line.find(&mark) {
                let rest = line[at + mark.len()..].trim_start();
                let code: String = (rest.chars())
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                    .collect();
                // ` x2`: a word of its own, right after the code.
                let count = (rest[code.len()..].split_whitespace().next())
                    .and_then(|w| w.strip_prefix('x')?.parse().ok());
                found.push(Mark {
                    file: file.to_string(),
                    line: n + 1,
                    severity: severity.to_string(),
                    code,
                    count,
                });
            }
        }
    }
    found
}

/// A block's header: its kind and the path it names.
enum Block {
    File(String),
    ExpectFile(String),
    Fix(Option<String>),
    Stdin,
}

/// Reads a `.kav` case; `generated` when a table or matrix made it.
pub(super) fn parse(id: &str, file: &str, text: &str, generated: bool) -> RunCase {
    let mut case = read(id, file, text);
    let placed = case.headers.get("Main").cloned();
    if generated || placed.is_some() || !case.files.is_empty() {
        let lines: Vec<&str> = text.lines().skip_while(|l| l.starts_with("//")).collect();
        let lines = lines.iter().skip_while(|l| l.trim().is_empty());
        case.text = lines.map(|l| format!("{l}\n")).collect();
        case.main = "src/main.kav".into();
    }
    if let Some(path) = placed {
        case.main = path;
    } else if case.files.is_empty() {
        let base = id.split('#').next().unwrap_or(id);
        let name = base.rsplit('/').next().unwrap_or("main");
        case.main = format!("{name}.kav");
    }
    case
}

fn read(id: &str, file: &str, text: &str) -> RunCase {
    let mut case = RunCase {
        id: id.to_string(),
        file: file.to_string(),
        text: text.to_string(),
        repeat: 1,
        cores: vec![None],
        ..RunCase::default()
    };
    let mut open: Option<(Block, Vec<String>)> = None;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("//") else {
            break;
        };
        if open.is_some() && (rest.is_empty() || rest.starts_with("     ")) {
            let body = rest.get(5..).unwrap_or("");
            if let Some((_, lines)) = open.as_mut() {
                lines.push(body.to_string());
            }
            continue;
        }
        if let Some((block, lines)) = open.take() {
            close(&mut case, block, lines);
        }
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        if let Some(e) = rest.strip_prefix("expect ") {
            expect_line(&mut case.expect, e);
            continue;
        }
        if let Some(args) = rest.strip_prefix("args:") {
            case.expect.args = args.split_whitespace().map(str::to_string).collect();
            continue;
        }
        let Some((name, value)) = rest.split_once(':') else {
            continue;
        };
        if !super::case::is_header_name(name) {
            continue;
        }
        let value = value.trim();
        let path = (!value.is_empty()).then(|| value.to_string());
        let block = match name {
            "File" => Some(Block::File(value.to_string())),
            "Expect-file" => Some(Block::ExpectFile(value.to_string())),
            "Fix" => Some(Block::Fix(path)),
            "Stdin" => Some(Block::Stdin),
            "Command" => {
                case.commands.push(value.to_string());
                None
            }
            "Fixture" => {
                case.fixtures.push(value.to_string());
                None
            }
            "Env" => {
                case.env.extend(env_pairs(value));
                None
            }
            _ => {
                case.headers
                    .entry(name.to_string())
                    .or_insert_with(|| value.to_string());
                None
            }
        };
        if let Some(block) = block {
            open = Some((block, Vec::new()));
        }
    }
    if let Some((block, lines)) = open.take() {
        close(&mut case, block, lines);
    }
    case
}

/// `NAME=value` pairs separated by spaces; a word that isn't `NAME=…`
/// belongs to the value before it, as in `KAVACH_FAKE_GPUS=Iris Xe;…`.
fn env_pairs(text: &str) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for word in text.split(' ') {
        let named = word.split_once('=').filter(|(name, _)| {
            let mut chars = name.chars();
            chars
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
                && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
        match (named, pairs.last_mut()) {
            (Some((name, value)), _) => pairs.push((name.to_string(), value.to_string())),
            (None, Some((_, value))) => {
                value.push(' ');
                value.push_str(word);
            }
            (None, None) => {}
        }
    }
    pairs
}

/// A finished block: its lines as a file's text, ending with one line break.
fn close(case: &mut RunCase, block: Block, mut lines: Vec<String>) {
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let text = if lines.is_empty() {
        String::new()
    } else {
        lines.join("\n") + "\n"
    };
    match block {
        Block::File(path) => case.files.push((path, text)),
        Block::ExpectFile(path) => case.expect_files.push((path, text)),
        Block::Fix(path) => case.fixes.push((path, text)),
        Block::Stdin => case.stdin = Some(text),
    }
}

/// One `// expect …` line, without its `// expect `. Spaces at the end
/// count in an output or stderr line: a program may print them.
fn expect_line(e: &mut Expect, line: &str) {
    if let Some(out) = line.strip_prefix("output:") {
        e.output
            .push(out.strip_prefix(' ').unwrap_or(out).to_string());
        return;
    }
    if let Some(err) = line.strip_prefix("stderr:") {
        e.stderr
            .push(err.strip_prefix(' ').unwrap_or(err).to_string());
        return;
    }
    let line = line.trim_end();
    if let Some(code) = line.strip_prefix("exit:") {
        e.exit = code.trim().parse().ok();
    } else if line == "panic" {
        e.panic = Some(String::new());
    } else if let Some(text) = line.strip_prefix("panic:") {
        e.panic = Some(text.trim().to_string());
    } else if line == "compile error" {
        e.compile_error = true;
    } else if line == "no stderr" {
        e.no_stderr = true;
    } else if line == "test pass" {
        e.test = Some(true);
    } else if line == "test fail" {
        e.test = Some(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASE: &str = "// Item: kavach-toml.run.cores
// Category: misuse
// Only: interp, linux
// Env: KAVACH_CORES=2 TZ=UTC
// Command: kavach check
// File: kavach.toml
//     [package]
//
//     name = \"shop\" # error: settings
// Stdin:
//     two words
// Fix:
//     let count = 1
// expect output: 2
// expect output:
// expect panic: index 3
// expect compile error
// args: a b

fn main() {
    count = 2               // error: cannot-change
    print(1) // warning: unwrap
}
";

    #[test]
    fn an_env_value_may_hold_spaces() {
        assert_eq!(
            env_pairs("KAVACH_FAKE_GPUS=Iris Xe;RTX 4090 TZ=UTC"),
            [
                ("KAVACH_FAKE_GPUS".into(), "Iris Xe;RTX 4090".into()),
                ("TZ".into(), "UTC".into())
            ]
        );
    }

    #[test]
    fn an_output_line_keeps_its_spaces_at_the_end() {
        let text =
            "// Item: print\n// expect output: /search | \n// expect panic \n\nfn main() {}\n";
        let case = parse("print/edges#a", "x", text, true);
        assert_eq!(case.expect.output, ["/search | "]);
        assert_eq!(case.expect.panic.as_deref(), Some(""));
    }

    #[test]
    fn every_header_and_block_is_read() {
        let case = parse("x/y", "tests/usage/x/y.kav", CASE, false);
        assert_eq!(case.list("Only"), ["interp", "linux"]);
        assert_eq!(
            case.env,
            [
                ("KAVACH_CORES".into(), "2".into()),
                ("TZ".into(), "UTC".into())
            ]
        );
        assert_eq!(case.commands, ["kavach check"]);
        assert_eq!(
            case.files,
            [(
                "kavach.toml".into(),
                "[package]\n\nname = \"shop\" # error: settings\n".into()
            )]
        );
        assert_eq!(case.stdin.as_deref(), Some("two words\n"));
        assert_eq!(case.fixes, [(None, "let count = 1\n".into())]);
        assert_eq!(case.expect.output, ["2", ""]);
        assert_eq!(case.expect.panic.as_deref(), Some("index 3"));
        assert!(case.expect.compile_error);
        assert_eq!(case.expect.args, ["a", "b"]);
        assert_eq!(case.main_path(), "src/main.kav");
        assert!(case.text.starts_with("fn main() {\n"), "{}", case.text);
        let lone = parse(
            "int/abs/basic-one",
            "x",
            "// Item: int.abs\n\nfn main() {}\n",
            false,
        );
        assert_eq!(
            (lone.main_path(), lone.text.as_str()),
            ("basic-one.kav", "// Item: int.abs\n\nfn main() {}\n")
        );
        let row = parse(
            "int/abs/edges#Int8",
            "x",
            "// Item: int.abs\n\nfn main() {}\n",
            true,
        );
        assert_eq!(
            (row.main_path(), row.text.as_str()),
            ("edges.kav", "fn main() {}\n")
        );
        // `Main:` puts the case where the project's `[layout]` looks for it.
        for generated in [false, true] {
            let text = "// Main: app/start.kav\n\nfn main() {} // error: syntax\n";
            let placed = parse("a/b/forms-x", "x", text, generated);
            assert_eq!(
                (placed.main_path(), placed.text.as_str()),
                ("app/start.kav", "fn main() {} // error: syntax\n")
            );
            let mark = &placed.marks()[0];
            assert_eq!((mark.file.as_str(), mark.line), ("app/start.kav", 1));
        }
        let marks: Vec<(String, usize, String)> = (case.marks().into_iter())
            .map(|m| (m.file, m.line, m.code))
            .collect();
        assert_eq!(
            marks,
            [
                ("kavach.toml".into(), 3, "settings".into()),
                ("src/main.kav".into(), 2, "cannot-change".into()),
                ("src/main.kav".into(), 3, "unwrap".into()),
            ]
        );
    }
}
