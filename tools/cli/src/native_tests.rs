// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test` for tests that reach C (spec 11.2): they are built as
//! one native program, as `kavach build` builds, and each runs in a
//! process of its own, so a panic or a crash inside C stops only that
//! test. Native code has the `Env`, `Clock`, `Fs` and `Net` fakes
//! (`with Env = fake`, or the empty environment of a test that says
//! nothing of it; an example's clock is always the fake one), a
//! `test` block's `Window` and `Input` fakes with the events it scripted,
//! the implementations it gives the program's own capabilities, and
//! `time.freeze`, and seeds random numbers as the interpreter does, so a
//! test that uses another capability but `Console` isn't run. Only one
//! with `with Ai = real`, under `--real-ai`, asks a model (11.8).

use crate::test_source::{self, MARK};
use kavach_driver::{Compiled, Severity, Source};
use kavach_interp::{NativeKind, NativeOutcome, NativeRunner, NativeTest, REAL_ENV};
use kavach_runtime_core::env_file::{self, EMPTY_ENV};
use std::path::Path;
use std::time::{Duration, Instant};

/// The fakes of 11.5 native code has: a test given one with `with`
/// gets it, named to its process in `KAVACH_TEST_FAKES`.
const NATIVE_FAKES: [&str; 6] = ["Env", "Clock", "Fs", "Net", "Window", "Input"];

/// The fakes every `test` block gets, as the machine's devices are never
/// reached (spec 11.8), that native code has.
const DEVICES: [&str; 2] = ["Window", "Input"];

/// What every native test may use: its output is captured, and its
/// random numbers come from its seed, given in `KAVACH_TEST_SEED`.
pub(crate) const ALWAYS: [&str; 2] = ["Console", "Random"];

/// Why a test that reaches C isn't run when native code can't be built.
const NOT_BUILT: &str = "reaches C or raw memory, and native code can't be built here";

/// The runner `kavach test` gives the interpreter: each test stopped
/// after `limit`.
pub(crate) fn runner(limit: Duration) -> NativeRunner {
    NativeRunner(std::sync::Arc::new(
        move |c: &Compiled, tests: &[NativeTest]| run(c, tests, limit),
    ))
}

fn run(c: &Compiled, tests: &[NativeTest], limit: Duration) -> Vec<NativeOutcome> {
    let mut outcomes: Vec<Option<NativeOutcome>> = vec![None; tests.len()];
    // A test given a capability with `with` needs that fake.
    for (o, t) in outcomes.iter_mut().zip(tests) {
        if let Some(cap) = fakes(t)
            .into_iter()
            .find(|c| !NATIVE_FAKES.contains(c) && !(*c == "Ai" && real_ai(t)))
        {
            *o = Some(NativeOutcome::NotRun(no_fake(cap)));
        }
    }
    let sources = test_source::own_sources(c);
    let options = c.config.options_for(Path::new(&c.files[0].path));
    let todo = |o: &[Option<NativeOutcome>]| -> Vec<usize> {
        (0..tests.len()).filter(|i| o[*i].is_none()).collect()
    };
    // First the bodies alone: what each uses, and whether it compiles.
    // An error in a test's own body leaves out that test only.
    let checked = loop {
        let texts = test_source::texts(c, &sources, tests, &todo(&outcomes), false);
        let checked = compile(&sources, texts, options.clone());
        match first_error(&checked) {
            None => break checked,
            Some((Some(i), why)) if outcomes[i].is_none() => {
                outcomes[i] = Some(NativeOutcome::NotRun(not_built(&why)));
            }
            Some((_, why)) => return all_not_run(outcomes, &not_built(&why)),
        }
    };
    for (i, span) in fns_named(&checked, "kavach_native_body_") {
        let def = (checked.resolution.defs.iter()).position(|d| {
            d.name == format!("kavach_native_body_{i}")
                && d.span
                    .is_some_and(|s| span.start <= s.start && s.end <= span.end)
        });
        let uses = def
            .and_then(|d| checked.uses.get(&d))
            .cloned()
            .unwrap_or_default();
        // What `with` fakes is no real capability, and a test that
        // freezes the clock reads a fake one from then on (14.4).
        let mut given = fakes(&tests[i]);
        given.extend(implemented(&tests[i]));
        if freezes(c, &tests[i]) {
            given.push("Clock");
        }
        let cap = uses
            .iter()
            .map(|u| u.split('.').next().unwrap_or(u))
            .find(|u| !ALWAYS.contains(u) && !given.contains(u));
        // Reading the clock needs no capability, but a native test may
        // read only the fake one (11.5).
        let clock =
            def.is_some_and(|d| checked.reads_clock.contains(&d)) && !given.contains(&"Clock");
        if let Some(cap) = cap.or(clock.then_some("Clock")) {
            let why = if NATIVE_FAKES.contains(&cap) {
                let ask = format!("give it `with {cap} = fake`");
                format!("uses the real {cap}, which a native test may not reach: {ask}")
            } else {
                no_fake(cap)
            };
            outcomes[i] = Some(NativeOutcome::NotRun(why));
        }
    }
    // Then the whole program: bodies, wrappers and `main`, without the
    // tests the native compiler can't build yet.
    let (mut program, todo) = loop {
        let todo = todo(&outcomes);
        if todo.is_empty() {
            return finish(outcomes);
        }
        let texts = test_source::texts(c, &sources, tests, &todo, true);
        let checked = compile(&sources, texts, options.clone());
        if let Some((_, why)) = first_error(&checked) {
            return all_not_run(outcomes, &not_built(&why));
        }
        let u = match kavach_pipeline::lower(&checked, &[]) {
            Ok(program) => break (program, todo),
            Err(u) => u,
        };
        let why = format!(
            "{NOT_BUILT}: the native compiler doesn't support {} yet",
            u.feature
        );
        let line = u.line as usize;
        let mut mine = fns_named(&checked, "kavach_native_body_").into_iter();
        let at = |s: &kavach_ast::Span| {
            checked.line_of(s.start) <= line && line <= checked.line_of(s.end)
        };
        match mine.find(|(_, s)| at(s)) {
            Some((i, _)) if outcomes[i].is_none() => outcomes[i] = Some(NativeOutcome::NotRun(why)),
            _ => return all_not_run(outcomes, &why),
        }
    };
    // A test with `approvals: [...]` (spec 11.8) has its `main` read them.
    program.approvals = (todo.iter()).any(|&i| {
        matches!(
            tests[i].kind,
            NativeKind::Block {
                approvals: Some(_),
                ..
            }
        )
    });
    let folder = kavach_link::build_folder("kavach-test");
    let exe = folder.join(format!("tests{}", std::env::consts::EXE_SUFFIX));
    let built = std::fs::create_dir_all(&folder)
        .map_err(|e| e.to_string())
        .and_then(|()| {
            let options = kavach_link::Exe::default();
            kavach_pipeline::build(&program, &exe, options)
        });
    if let Err(e) = built {
        let _ = std::fs::remove_dir_all(&folder);
        return all_not_run(outcomes, &not_built(&e));
    }
    for i in todo {
        // What the test scripted for its fake window (spec 11.8).
        let script = folder.join(format!("script-{i}.txt"));
        if let Err(e) = std::fs::write(&script, &tests[i].script) {
            outcomes[i] = Some(NativeOutcome::NotRun(not_built(&e.to_string())));
            continue;
        }
        outcomes[i] = Some(run_one(&exe, i, &tests[i], &script, limit));
    }
    let _ = std::fs::remove_dir_all(&folder);
    finish(outcomes)
}

/// The program's files with these `texts`, checked.
fn compile(
    sources: &[(Source, u32)],
    texts: Vec<String>,
    options: kavach_driver::Options,
) -> Compiled {
    let sources = (sources.iter().zip(texts))
        .map(|((s, _), text)| Source { text, ..s.clone() })
        .collect();
    kavach_pipeline::check_sources(sources, options)
}

/// The first compile error in `c`, and the test whose body it is in.
fn first_error(c: &Compiled) -> Option<(Option<usize>, String)> {
    let e = (c.messages.iter()).find(|m| m.severity == Severity::Error)?;
    let bodies = fns_named(c, "kavach_native_body_");
    let inside = bodies
        .iter()
        .find(|(_, s)| s.start <= e.span.start && e.span.end <= s.end);
    Some((inside.map(|(i, _)| *i), e.text.clone()))
}

/// The own functions whose names start with `prefix` and a number, by
/// that number, with their spans.
fn fns_named(c: &Compiled, prefix: &str) -> Vec<(usize, kavach_ast::Span)> {
    (c.own_items().iter())
        .filter_map(|item| match &item.kind {
            kavach_ast::ItemKind::Fn(f) => {
                // A test that gives implementations has more functions,
                // `kavach_native_body_0_then_1` (`test_source::body`).
                let number = f.name.name.strip_prefix(prefix)?.split('_').next()?;
                let i = number.parse().ok()?;
                Some((i, item.span))
            }
            _ => None,
        })
        .collect()
}

/// The fakes test `t` is given: a `test` block's with `with`, as `with
/// Env = fake` (or `real`), and those of the machine's devices; an
/// example's clock is
/// the fake one, as the interpreter's frozen clock (7.6).
pub(crate) fn fakes(t: &NativeTest) -> Vec<&str> {
    match &t.kind {
        NativeKind::Block { with, .. } => {
            let mut all: Vec<&str> = (with.iter().map(String::as_str))
                .filter(|w| *w != EMPTY_ENV)
                .map(|w| if w == REAL_ENV { "Env" } else { w })
                .collect();
            let more = DEVICES
                .iter()
                .copied()
                .filter(|d| with.iter().all(|w| w != d));
            all.extend(more);
            all
        }
        NativeKind::Example { .. } => vec!["Clock"],
    }
}

/// Whether `named`, `REAL_ENV` or `EMPTY_ENV`, is test `t`'s environment.
fn has_env(t: &NativeTest, named: &str) -> bool {
    matches!(&t.kind, NativeKind::Block { with, .. } if with.iter().any(|w| w == named))
}

/// Whether test `t` says `with Ai = real`: only then does its `ask`
/// reach a model, under `kavach test --real-ai` (spec 11.8).
fn real_ai(t: &NativeTest) -> bool {
    matches!(t.kind, NativeKind::Block { real_ai: true, .. })
}

/// The capabilities test `t` gives an implementation, `with Payments =
/// FakePayments()` (spec 11.8).
pub(crate) fn implemented(t: &NativeTest) -> impl Iterator<Item = &str> {
    let gives = match &t.kind {
        NativeKind::Block { gives, .. } => gives.as_slice(),
        NativeKind::Example { .. } => &[],
    };
    gives.iter().map(|(cap, _)| cap.as_str())
}

/// Whether test `t` is a `test` block that freezes the clock (14.4): its
/// clock is fake from then on, so it may read the clock and sleep.
pub(crate) fn freezes(c: &Compiled, t: &NativeTest) -> bool {
    match &t.kind {
        NativeKind::Block { body, .. } => {
            c.src[body.start as usize..body.end as usize].contains("time.freeze(")
        }
        NativeKind::Example { .. } => false,
    }
}

fn no_fake(cap: &str) -> String {
    format!("needs the {cap} fake, which native code doesn't have yet")
}

/// Why not, with the first line of `why`, and the line after it when
/// the first only introduces it (`the linker failed:`).
fn not_built(why: &str) -> String {
    let mut lines = why.lines().map(str::trim).filter(|l| !l.is_empty());
    let first = lines.next().unwrap_or(why);
    match lines.next() {
        Some(next) if first.ends_with(':') => format!("{NOT_BUILT}: {first} {next}"),
        _ => format!("{NOT_BUILT}: {first}"),
    }
}

fn all_not_run(outcomes: Vec<Option<NativeOutcome>>, why: &str) -> Vec<NativeOutcome> {
    (outcomes.into_iter())
        .map(|o| o.unwrap_or_else(|| NativeOutcome::NotRun(why.to_string())))
        .collect()
}

fn finish(outcomes: Vec<Option<NativeOutcome>>) -> Vec<NativeOutcome> {
    all_not_run(outcomes, NOT_BUILT)
}

/// Runs test `i` of `exe`, which is `t`, in a process of its own, with
/// its fakes, its seed and its script, stopped after `limit`.
fn run_one(exe: &Path, i: usize, t: &NativeTest, script: &Path, limit: Duration) -> NativeOutcome {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut command = Command::new(exe);
    // `approvals: [yes, no]` (spec 11.8), as written: `[yes,no]`.
    if let NativeKind::Block {
        approvals: Some(answers),
        ..
    } = &t.kind
    {
        let answers: Vec<&str> = (answers.iter())
            .map(|&yes| if yes { "yes" } else { "no" })
            .collect();
        command.env("KAVACH_TEST_APPROVALS", format!("[{}]", answers.join(",")));
    }
    // Its `ask`s reach the real model (spec 11.8).
    if real_ai(t) {
        command.env("KAVACH_TEST_REAL_AI", "1");
    }
    // The real environment, with the `--env` values and the `.env` file
    // this run read (10.13), or an empty one, with only
    // the variables the test sets and the first (11.8).
    let mut faked = fakes(t);
    if has_env(t, REAL_ENV) {
        faked.retain(|c| *c != "Env");
        command.envs(env_file::for_child());
    } else if has_env(t, EMPTY_ENV) {
        faked.push(EMPTY_ENV);
        // The first of a name is found: the test's own.
        let vars = [t.vars.clone(), env_file::given()].concat();
        command.env(env_file::TEST_ENV, env_file::write(&vars));
    }
    let child = command
        .arg(i.to_string())
        .env("KAVACH_TEST_FAKES", faked.join(","))
        .env("KAVACH_TEST_SEED", t.seed.to_string())
        .env("KAVACH_TEST_SCRIPT", script)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(c) => c,
        Err(e) => return NativeOutcome::NotRun(format!("{NOT_BUILT}: can't start it: {e}")),
    };
    // Read as it runs, so a test that prints much doesn't wait on a full pipe.
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut bytes);
            }
            String::from_utf8_lossy(&bytes).into_owned()
        })
    };
    let out = read(
        child
            .stdout
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let err = read(
        child
            .stderr
            .take()
            .map(|p| Box::new(p) as Box<dyn Read + Send>),
    );
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if start.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(_) => break None,
        }
    };
    let (stdout, stderr) = (
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default(),
    );
    match status {
        Some(status) => outcome(&stdout, &stderr, status.code()),
        None => NativeOutcome::Failed {
            output: String::new(),
            why: Some(format!(
                "stopped: it ran past the limit of {} s (spec 11.9)",
                limit.as_secs()
            )),
        },
    }
}

/// What a native test's output and exit code say about it.
fn outcome(stdout: &str, stderr: &str, code: Option<i32>) -> NativeOutcome {
    let (output, said) = match stdout.rfind(MARK) {
        Some(at) => (&stdout[..at], Some(stdout[at + MARK.len()..].trim_end())),
        None => (stdout, None),
    };
    let output = output.to_string();
    match said {
        Some("passed") if code == Some(0) => NativeOutcome::Passed { output },
        Some("false") if code == Some(0) => NativeOutcome::Failed { output, why: None },
        Some(said) if code == Some(0) && said.starts_with("error ") => NativeOutcome::Failed {
            output,
            why: Some(format!("failed with error {}", &said["error ".len()..])),
        },
        _ => {
            let panic = stderr.lines().find(|l| l.starts_with("panic: "));
            let why = match (panic, code) {
                (Some(p), _) => p.to_string(),
                // A crash on Windows, as its status: `0xC0000005`.
                (None, Some(code)) if code < 0 => {
                    format!("ended with exit code {:#010X}", code as u32)
                }
                (None, Some(code)) => format!("ended with exit code {code}"),
                (None, None) => "ended by a signal".to_string(),
            };
            NativeOutcome::Failed {
                output,
                why: Some(why),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MARK, NativeOutcome, outcome};

    /// Each way a native test can end, as the report shows it.
    #[test]
    fn outcomes_are_read_from_the_output() {
        let passed = |o: &str| NativeOutcome::Passed { output: o.into() };
        let failed = |o: &str, why: Option<&str>| NativeOutcome::Failed {
            output: o.into(),
            why: why.map(String::from),
        };
        let cases = [
            (format!("{MARK}passed\n"), "", Some(0), passed("")),
            (format!("hi\n{MARK}passed\n"), "", Some(0), passed("hi\n")),
            (format!("{MARK}false\n"), "", Some(0), failed("", None)),
            (
                format!("{MARK}error Bad.Thing\n"),
                "",
                Some(0),
                failed("", Some("failed with error Bad.Thing")),
            ),
            (
                "x\n".into(),
                "panic: index 3 is out of range\n  at a.kav:4\n",
                Some(101),
                failed("x\n", Some("panic: index 3 is out of range")),
            ),
            (
                String::new(),
                "",
                Some(-1073741819),
                failed("", Some("ended with exit code 0xC0000005")),
            ),
            (
                String::new(),
                "",
                Some(3),
                failed("", Some("ended with exit code 3")),
            ),
            (
                String::new(),
                "",
                None,
                failed("", Some("ended by a signal")),
            ),
        ];
        for (stdout, stderr, code, want) in cases {
            assert_eq!(
                outcome(&stdout, stderr, code),
                want,
                "{stdout:?} {stderr:?}"
            );
        }
    }
}
