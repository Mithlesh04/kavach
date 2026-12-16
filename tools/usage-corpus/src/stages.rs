// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One case through the stages its header names (tests/usage/format.md,
//! "Stages"): `check` compares error and warning codes and lines, never
//! wording; `run` and `build` (and `release`, once `kavach build
//! --release` exists) compare the output, exit code, panic and standard
//! error; `fmt`, `fix` and `test` run those commands. A case with
//! `Command:` runs its commands instead.

use super::compare::{
    as_marked, compare, counted, first, first_difference, has_tests, holds, message, shown,
};
use super::proc::{self, Ran};
use super::runcase::{Mark, RunCase};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// What the whole run shares.
pub(super) struct Ctx {
    pub(super) kavach: PathBuf,
    pub(super) timeout: Duration,
    pub(super) container_ok: bool,
    /// Whether this `kavach` has `build --release` (spec 10.5).
    pub(super) release: bool,
    /// `--layouts`: each positive case's layout variants run too.
    pub(super) layouts: bool,
    /// `--stages`: only these, of the stages each case runs in.
    pub(super) only: Vec<String>,
    /// Where `kavach` puts its temporary files, for a corpus outside this
    /// repository; its programs get their case's own folder.
    pub(super) temp: Option<PathBuf>,
    /// The folders of the C libraries `Needs: c` asks for.
    pub(super) c_libs: Vec<PathBuf>,
}

/// One stage's result.
pub(super) enum Stage {
    Pass,
    Fail(String),
    Skip(String),
}

pub(super) const ALL: [&str; 7] = ["check", "run", "build", "release", "fmt", "fix", "test"];

/// Every stage of one case, in order, or why the case can't run here.
pub(super) fn run_case(
    ctx: &Ctx,
    case: &RunCase,
    dir: &Path,
) -> Result<Vec<(String, Stage)>, String> {
    let only = case.list("Only");
    let systems: Vec<&String> = (only.iter())
        .filter(|w| ["linux", "windows", "macos"].contains(&w.as_str()))
        .collect();
    if !systems.is_empty() && !systems.iter().any(|s| s.as_str() == std::env::consts::OS) {
        return Err(format!("only on {}", case.get("Only")));
    }
    let needs = case.get("Needs");
    if !needs.is_empty() && !ctx.container_ok {
        return Err(format!("needs {needs}: runs only with --container-ok"));
    }
    let (proj, io) = (dir.join("case"), dir.join("io"));
    case.write(&proj)
        .map_err(|e| format!("can't write the case: {e}"))?;
    std::fs::create_dir_all(&io).map_err(|e| e.to_string())?;
    let mut run = Runner {
        ctx,
        case,
        proj: &proj,
        io: &io,
    };
    if !case.commands.is_empty() {
        return Ok(vec![("command".into(), run.commands())]);
    }
    let named = case.list("Stages");
    let asked = |list: &[String], s: &str| list.is_empty() || list.iter().any(|n| n == s);
    let wanted = |s: &str| asked(&named, s) && asked(&ctx.only, s);
    let engine = |e: &str| {
        !only.iter().any(|w| w == "interp" || w == "native") || only.iter().any(|w| w == e)
    };
    let e = &case.expect;
    let runs = !e.compile_error && (e.of_a_run() || e.test.is_none());
    let mut out = Vec::new();
    let mut safe_fix = false;
    for stage in ALL.iter().filter(|s| wanted(s)) {
        let result = match *stage {
            "check" => {
                let (result, safe) = run.check();
                safe_fix = safe;
                result
            }
            "run" | "build" | "release" if !runs => Stage::Skip("nothing to run".into()),
            "run" if !engine("interp") => Stage::Skip("only native".into()),
            "build" | "release" if !engine("native") => Stage::Skip("only interp".into()),
            "release" if !ctx.release => Stage::Skip("kavach build --release not built".into()),
            "run" => run.interp(),
            "build" => run.native(false),
            "release" => run.native(true),
            "fmt" if case.get("Category") == "layout" => Stage::Skip("a layout case".into()),
            "fmt" if case.marks().iter().any(|m| m.code == "syntax") => {
                Stage::Skip("syntax error".into())
            }
            "fmt" => run.fmt(),
            "fix" if case.fixes.is_empty() => Stage::Skip("no Fix:".into()),
            "fix" => {
                if !wanted("check") {
                    safe_fix = run.check().1;
                }
                // A case that names the stage may say that `kavach fix`
                // leaves the code: then its `Fix:` is the code itself.
                match safe_fix || !named.is_empty() {
                    true => run.fix(),
                    false => Stage::Skip("no fix marked safe".into()),
                }
            }
            "test" => run.test(),
            _ => continue,
        };
        out.push((stage.to_string(), result));
    }
    let positive = runs && e.panic.is_none() && e.exit.unwrap_or(0) == 0;
    let lines_named = !e.stderr.is_empty() || e.no_stderr;
    // Variants of a case whose own run fails would only fail the same way.
    let ran = (out.iter()).any(|(name, s)| name == "run" && matches!(s, Stage::Pass));
    if ctx.layouts
        && ran
        && positive
        && engine("interp")
        && !lines_named
        && case.get("Category") != "layout"
        && !limits_lines(case)
    {
        out.extend(run.layouts());
    }
    Ok(out)
}

/// Whether the case's `kavach.toml` sets `[limits]` (spec 12.1): a
/// variant has more lines than the case, so it would pass the limit.
fn limits_lines(case: &RunCase) -> bool {
    (case.files.iter()).any(|(path, text)| path == "kavach.toml" && text.contains("limits"))
}

struct Runner<'a> {
    ctx: &'a Ctx,
    case: &'a RunCase,
    proj: &'a Path,
    io: &'a Path,
}

impl Runner<'_> {
    /// A program of the case, with its `Env:` and the core count asked.
    fn exec(
        &self,
        program: &Path,
        args: &[String],
        cores: Option<&str>,
        stdin: Option<&str>,
        limit: u32,
    ) -> Ran {
        let mut cmd = Command::new(program);
        cmd.args(args);
        // A case's settings are its own: none of Kavach's variables comes
        // from the runner's environment, but `KAVACH_GPU`, which gives a
        // container its software GPU, and not even that for a case whose
        // `kavach.toml` chooses the GPU itself (`[run] gpu`).
        let chooses_gpu = (self.case.files.iter())
            .any(|(_, text)| text.lines().any(|l| l.trim_start().starts_with("gpu =")));
        for (k, _) in std::env::vars_os() {
            let name = k.to_string_lossy();
            if name.starts_with("KAVACH_") && (name != "KAVACH_GPU" || chooses_gpu) {
                cmd.env_remove(&k);
            }
        }
        for (k, v) in &self.case.env {
            cmd.env(k, v);
        }
        if let Some(n) = cores {
            cmd.env("KAVACH_CORES", n);
        }
        let temp = match program == self.ctx.kavach {
            true => self.ctx.temp.clone(),
            false => self.ctx.temp.as_ref().map(|_| self.io.join("tmp")),
        };
        proc::surround(&mut cmd, temp.as_deref(), &self.ctx.c_libs);
        let start = std::time::Instant::now();
        let ran = proc::run(cmd, self.proj, self.io, stdin, self.ctx.timeout * limit);
        let took = start.elapsed();
        (self.case).note(program, &self.ctx.kavach, args, (&ran, took));
        ran
    }

    fn kavach(&self, args: &[&str], limit: u32) -> Ran {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        self.exec(
            &self.ctx.kavach,
            &args,
            None,
            self.case.stdin.as_deref(),
            limit,
        )
    }

    /// `kavach check --format json`: the codes and lines must be the
    /// marked ones. Also whether a fix marked safe is offered.
    fn check(&mut self) -> (Stage, bool) {
        let ran = self.kavach(&["check", "--format", "json", self.case.main_path()], 2);
        if ran.timed_out {
            return (Stage::Fail("check: timed out".into()), false);
        }
        let messages = ran.stdout.lines().filter_map(|l| message(l, self.case));
        let got = counted(messages.collect());
        let safe = ran.stdout.contains("\"safe\":true");
        let want = self.case.marks();
        let errors = |m: &Vec<Mark>| {
            m.iter()
                .filter(|m| m.severity == "error")
                .cloned()
                .collect::<Vec<_>>()
        };
        let compile_error = self.case.expect.compile_error;
        let wrong = if compile_error && errors(&got).is_empty() {
            Some("compiles, but a compile error is expected".to_string())
        } else if !compile_error && !errors(&got).is_empty() {
            Some(format!("compile errors: {}", shown(&errors(&got))))
        } else if compile_error {
            (!as_marked(&errors(&got), &errors(&want))).then(|| {
                format!(
                    "errors {}, want {}",
                    shown(&errors(&got)),
                    shown(&errors(&want))
                )
            })
        } else {
            (!as_marked(&got, &want))
                .then(|| format!("warnings {}, want {}", shown(&got), shown(&want)))
        };
        let stage = match wrong {
            Some(why) if ran.stdout.trim().is_empty() => {
                Stage::Fail(format!("{why}; {}", first(&ran.stderr)))
            }
            Some(why) => Stage::Fail(why),
            None => Stage::Pass,
        };
        (stage, safe)
    }

    /// `kavach run`, once per core count and repeat.
    fn interp(&self) -> Stage {
        let args = self.run_args();
        self.each_run(|cores| {
            self.exec(
                &self.ctx.kavach,
                &args,
                cores,
                self.case.stdin.as_deref(),
                1,
            )
        })
    }

    /// `kavach build [--release]`, then the program it made.
    fn native(&self, release: bool) -> Stage {
        let program = self.io.join(if release {
            "program-release"
        } else {
            "program"
        });
        let program = program.with_extension(std::env::consts::EXE_EXTENSION);
        let shown = program.to_string_lossy().into_owned();
        let mut args = vec!["build"];
        if release {
            args.push("--release");
        }
        args.extend([self.case.main_path(), "-o", &shown]);
        let built = self.kavach(&args, 4);
        // A release build stops on a warning (spec 12.7, decision 0258),
        // unless `[build.release]` allows them.
        let warned = self.case.marks().iter().any(|m| m.severity == "warning");
        let allowed =
            (self.case.files.iter()).any(|(_, text)| text.contains("warnings = \"allow\""));
        if release && warned && !allowed {
            return match built.exit() {
                0 => Stage::Fail("kavach build --release built a program with a warning".into()),
                _ => Stage::Pass,
            };
        }
        if built.exit() != 0 || !program.is_file() {
            let why = if built.timed_out {
                "timed out".to_string()
            } else {
                first(&built.stderr)
            };
            return Stage::Fail(format!(
                "kavach {} failed: {why}",
                args[..args.len() - 3].join(" ")
            ));
        }
        self.each_run(|cores| {
            self.exec(
                &program,
                &self.case.expect.args,
                cores,
                self.case.stdin.as_deref(),
                1,
            )
        })
    }

    fn each_run(&self, mut once: impl FnMut(Option<&str>) -> Ran) -> Stage {
        for cores in &self.case.cores {
            for _ in 0..self.case.repeat.max(1) {
                if let Err(why) = compare(self.case, &once(cores.as_deref()), false) {
                    let at = cores
                        .as_deref()
                        .map(|n| format!(" (KAVACH_CORES={n})"))
                        .unwrap_or_default();
                    return Stage::Fail(format!("{why}{at}"));
                }
            }
        }
        Stage::Pass
    }

    /// Each layout variant must print what the case prints, and `kavach
    /// fmt` must accept it: it sets only the layout of lines, never what
    /// is on them (spec 12.7), so it may change only the indentation and
    /// blank lines of a variant (`layout.rs`).
    fn layouts(&self) -> Vec<(String, Stage)> {
        let main = self.proj.join(self.case.main_path());
        let mut out = Vec::new();
        for name in super::layout::VARIANTS {
            let Some(text) = super::layout::variant(&self.case.text, name) else {
                continue;
            };
            if let Err(e) = std::fs::write(&main, &text) {
                out.push((format!("layout~{name}"), Stage::Fail(e.to_string())));
                continue;
            }
            let result = match compare(self.case, &self.ran_interp(), false) {
                Err(why) => Stage::Fail(format!("variant {name}: {why}")),
                Ok(()) => {
                    let ran = self.kavach(&["fmt", self.case.main_path()], 1);
                    let back = super::read(&main);
                    let content = |t: &str| -> String {
                        let lines = t.lines().map(str::trim).filter(|l| !l.is_empty());
                        lines.collect::<Vec<_>>().join("\n")
                    };
                    if ran.exit() != 0 {
                        Stage::Fail(format!(
                            "variant {name}: kavach fmt failed: {}",
                            first(&ran.stderr)
                        ))
                    } else if let Some(at) = first_difference(&content(&back), &content(&text)) {
                        Stage::Fail(format!(
                            "variant {name}: kavach fmt changed what is on a line: {at}"
                        ))
                    } else {
                        Stage::Pass
                    }
                }
            };
            out.push((format!("layout~{name}"), result));
        }
        let _ = std::fs::write(&main, &self.case.text);
        out
    }

    /// `kavach run <main> -- <args>`.
    fn run_args(&self) -> Vec<String> {
        let mut args = vec!["run".to_string(), self.case.main_path().to_string()];
        if !self.case.expect.args.is_empty() {
            args.push("--".into());
            args.extend(self.case.expect.args.iter().cloned());
        }
        args
    }

    fn ran_interp(&self) -> Ran {
        let args = self.run_args();
        let cores = self.case.cores.first().cloned().flatten();
        self.exec(
            &self.ctx.kavach,
            &args,
            cores.as_deref(),
            self.case.stdin.as_deref(),
            1,
        )
    }

    fn fmt(&self) -> Stage {
        let main = self.case.main_path();
        let ran = self.kavach(&["fmt", "--check", main], 1);
        let code = ran.exit();
        let said = ran.stdout + &ran.stderr;
        // `fmt` reads the file first: a marked error the parser finds,
        // whatever its code, stops it as a syntax error does.
        let unread = said.starts_with("error: ")
            && (self.case.marks().iter())
                .any(|m| m.file == main && said.contains(&format!(": line {}: ", m.line)));
        match code {
            0 => Stage::Pass,
            _ if unread => Stage::Skip("an error the parser finds".into()),
            _ => Stage::Fail(format!("not formatted: {}", first(&said))),
        }
    }

    /// `kavach fix` on each file with a `Fix:`: it must become that code.
    fn fix(&self) -> Stage {
        let main = self.case.main_path();
        let paths = (self.case.fixes.iter()).map(|(path, _)| path.as_deref().unwrap_or(main));
        let args: Vec<&str> = std::iter::once("fix").chain(paths).collect();
        let ran = self.kavach(&args, 1);
        if ran.timed_out {
            return Stage::Fail("fix: timed out".into());
        }
        for (path, want) in &self.case.fixes {
            let path = path.as_deref().unwrap_or(self.case.main_path());
            let have = super::read(&self.proj.join(path));
            if !holds(&have, want) {
                return Stage::Fail(format!(
                    "{path} after kavach fix doesn't hold its Fix: code"
                ));
            }
        }
        self.expect_files().map_or(Stage::Pass, Stage::Fail)
    }

    /// `kavach test`: as `expect test` says, else it must pass when the
    /// case has tests, examples or contracts.
    fn test(&self) -> Stage {
        let want = match self.case.expect.test {
            Some(pass) => pass,
            None if self.case.expect.compile_error => return Stage::Skip("a compile error".into()),
            None if !has_tests(&self.case.text) => return Stage::Skip("nothing to test".into()),
            None => true,
        };
        let ran = self.kavach(&["test", self.case.main_path()], 3);
        let passed = ran.exit() == 0 && !ran.timed_out;
        match (passed, want) {
            (a, b) if a == b => Stage::Pass,
            (true, _) => Stage::Fail("the tests pass; expect test fail".into()),
            (false, _) => {
                // What a test prints comes before what went wrong.
                let said = ran.stdout + &ran.stderr;
                let wrong = said.lines().find(|l| l.starts_with('✗'));
                Stage::Fail(format!("the tests fail: {}", first(wrong.unwrap_or(&said))))
            }
        }
    }

    /// The `Command:` lines in order; the `expect` lines check the last.
    fn commands(&mut self) -> Stage {
        let mut last = None;
        for line in &self.case.commands {
            let mut words = proc::words(line);
            let mut stdin = self.case.stdin.clone();
            if let Some(at) = words.iter().position(|w| w == "<") {
                stdin = words.get(at + 1).map(|f| super::read(&self.proj.join(f)));
                words.truncate(at);
            }
            let Some(first) = words.first().cloned() else {
                continue;
            };
            let program = match first.as_str() {
                "kavach" | "kv" => self.ctx.kavach.clone(),
                other => PathBuf::from(other),
            };
            last = Some(self.exec(&program, &words[1..], None, stdin.as_deref(), 4));
        }
        let Some(ran) = last else {
            return Stage::Fail("no command".into());
        };
        if let Err(why) = compare(self.case, &ran, true) {
            return Stage::Fail(why);
        }
        self.expect_files().map_or(Stage::Pass, Stage::Fail)
    }

    fn expect_files(&self) -> Option<String> {
        (self.case.expect_files.iter())
            .find(|(path, want)| super::read(&self.proj.join(path)).replace("\r\n", "\n") != *want)
            .map(|(path, _)| format!("{path} doesn't hold its Expect-file: text"))
    }
}
