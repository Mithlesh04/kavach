// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Runs one program in the three engines, the interpreter (`kavach
//! run`), Cranelift and LLVM (`kavach build`, then the executable), each
//! with a time limit, and compares what they did: the output, the exit
//! code and the panic's message and line, as the native suite does
//! (`tools/cli/tests/native.rs`).

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What one engine did with a program.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub code: Option<i32>,
    pub stdout: String,
    /// The first `panic:` line, and the line number its `at` names.
    pub panic: Option<String>,
}

/// What comparing the engines found.
pub enum Verdict {
    /// All three did the same.
    Same,
    /// The program doesn't compile: the first error's line.
    Rejected(String),
    /// Native code doesn't build it yet (exit 3), or LLVM left it to
    /// Cranelift: why.
    Unsupported(String),
    /// An engine ran out of time.
    Timeout(&'static str),
    /// The engines differ, or a build crashed: which engines, and how.
    Differs { kind: String, report: String },
}

pub struct Engines {
    pub kavach: PathBuf,
    pub limit: Duration,
}

/// The engines' names, in the order `check` runs them.
pub const NAMES: [&str; 3] = ["interpreter", "cranelift", "llvm"];

impl Engines {
    /// Runs `file` (in `dir`, its working folder) in every engine.
    pub fn check(&self, dir: &Path, file: &str) -> Verdict {
        let interp = match self.run(dir, self.cmd(&["run", file], &[]), "interp") {
            Some((o, err)) if o.code == Some(1) && o.panic.is_none() && has_error(&err) => {
                return Verdict::Rejected(first_error(&err));
            }
            Some((o, _)) => o,
            None => return Verdict::Timeout("interpreter"),
        };
        let mut outcomes = vec![interp];
        let mut llvm_note = None;
        for (i, backend) in ["cranelift", "llvm"].into_iter().enumerate() {
            let exe = dir.join(format!("{backend}{}", std::env::consts::EXE_SUFFIX));
            let _ = std::fs::remove_file(&exe);
            let env: &[(&str, &str)] = if backend == "cranelift" {
                &[("KAVACH_BACKEND", "cranelift")]
            } else {
                &[("KAVACH_LLVM_IR", "1")]
            };
            let args = ["build", file, "-o", exe.to_str().unwrap()];
            let built = self.run(dir, self.cmd(&args, env), "build");
            let Some((b, err)) = built else {
                return Verdict::Timeout(if i == 0 {
                    "cranelift build"
                } else {
                    "llvm build"
                });
            };
            if b.code == Some(3) {
                return Verdict::Unsupported(first_error(&err));
            }
            if b.code != Some(0) || !exe.is_file() {
                let what = format!("{backend} build exited {:?}", b.code);
                let report = format!("{what}\n{}", tail(&err));
                return Verdict::Differs {
                    kind: format!("{backend} build"),
                    report,
                };
            }
            if let Some(why) = err.lines().find(|l| l.starts_with("LLVM backend: not for")) {
                llvm_note = Some(why.to_string());
            }
            match self.run(dir, Command::new(&exe), backend) {
                Some((o, _)) => outcomes.push(o),
                None => return Verdict::Timeout(NAMES[i + 1]),
            }
        }
        let differ: Vec<&str> = (1..3)
            .filter(|i| outcomes[*i] != outcomes[0])
            .map(|i| NAMES[i])
            .collect();
        if differ.is_empty() {
            return match llvm_note {
                Some(why) => Verdict::Unsupported(why),
                None => Verdict::Same,
            };
        }
        let report = NAMES
            .iter()
            .zip(&outcomes)
            .map(|(n, o)| format!("{n}: exit {:?}, panic {:?}\n{}", o.code, o.panic, o.stdout))
            .collect::<Vec<_>>()
            .join("---\n");
        Verdict::Differs {
            kind: differ.join("+"),
            report,
        }
    }

    /// Runs `file` (in `dir`) in the interpreter alone: what it did and
    /// its stderr, or `None` when it ran out of time.
    pub fn interpret(&self, dir: &Path, file: &str) -> Option<(Outcome, String)> {
        self.run(dir, self.cmd(&["run", file], &[]), "interp")
    }

    fn cmd(&self, args: &[&str], env: &[(&str, &str)]) -> Command {
        let mut c = Command::new(&self.kavach);
        c.args(args).env_remove("KAVACH_BACKEND");
        for (k, v) in env {
            c.env(k, v);
        }
        c
    }

    /// Runs `c` in `dir` with the time limit, its output in files (so a
    /// big one never blocks a pipe): what it did and its stderr, or
    /// `None` when it ran out of time.
    fn run(&self, dir: &Path, mut c: Command, tag: &str) -> Option<(Outcome, String)> {
        let (out, err) = (
            dir.join(format!("{tag}.out")),
            dir.join(format!("{tag}.err")),
        );
        c.current_dir(dir)
            .stdin(Stdio::null())
            .stdout(File::create(&out).ok()?)
            .stderr(File::create(&err).ok()?);
        let mut child = c.spawn().ok()?;
        let start = Instant::now();
        let status = loop {
            if let Ok(Some(s)) = child.try_wait() {
                break s;
            }
            if start.elapsed() > self.limit {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        let read =
            |p: &Path| String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default()).into_owned();
        let stderr = read(&err);
        let outcome = Outcome {
            code: status.code(),
            stdout: read(&out),
            panic: panic_line(&stderr),
        };
        Some((outcome, stderr))
    }
}

fn has_error(stderr: &str) -> bool {
    stderr.lines().any(|l| l.starts_with("error"))
}

fn first_error(stderr: &str) -> String {
    let line = stderr
        .lines()
        .find(|l| l.starts_with("error"))
        .unwrap_or("");
    line.chars().take(160).collect()
}

/// The last lines of a build's messages, without the IR LLVM printed.
fn tail(stderr: &str) -> String {
    let lines: Vec<&str> = stderr.lines().collect();
    lines[lines.len().saturating_sub(30)..].join("\n")
}

/// The first `panic:` line, with the line number of the `at` after it. A
/// failed contract's values, ` (n = 7)`, are left out: only `kavach run`
/// prints them (spec 7.4).
pub fn panic_line(stderr: &str) -> Option<String> {
    let mut lines = stderr.lines();
    let first = lines.find(|l| l.starts_with("panic:"))?;
    let first = match first.find(" = ") {
        Some(value) if first.starts_with("panic: contract failed: ") => first[..value]
            .rfind(" (")
            .map_or(first, |from| &first[..from]),
        _ => first,
    };
    let at = lines.next().filter(|l| l.trim_start().starts_with("at "));
    let at = at.and_then(|l| l.rsplit(':').next()).unwrap_or("?");
    Some(format!("{first} (line {at})"))
}

#[cfg(test)]
mod tests {
    use super::panic_line;

    #[test]
    fn a_panic_is_its_message_and_line() {
        let err = "warning: x\npanic: integer overflow\n  at /tmp/a/case.kav:12\n";
        assert_eq!(
            panic_line(err).unwrap(),
            "panic: integer overflow (line 12)"
        );
        assert_eq!(panic_line("warning: x\n"), None);
        let rule = "panic: contract failed: require half(n) == (n / 2)";
        let (shown, built) = (format!("{rule} (n = 7)\n"), format!("{rule}\n"));
        assert_eq!(panic_line(&shown), panic_line(&built));
    }
}
