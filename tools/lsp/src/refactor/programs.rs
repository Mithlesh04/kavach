// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The programs a change can touch (spec 13.5, 13.13), compiled before and
//! after it.

use super::{NewText, Refused, place};
use crate::at_once::each;
use crate::diagnostics::with_method_calls;
use kavach_driver::{Compiled, Layout, Options, Part, Severity, Source, plain_path};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The files of one program of the workspace, not compiled yet.
#[derive(Clone)]
pub(super) struct Found {
    pub sources: Vec<Source>,
    pub options: Options,
    /// Its project's folder.
    pub root: Option<PathBuf>,
    /// The files of the tests folder that are programs of their own, and
    /// so no part of this one.
    pub apart: Vec<String>,
}

impl Found {
    /// A program in no project.
    pub fn alone(sources: Vec<Source>) -> Found {
        Found {
            sources,
            options: Options::default(),
            root: None,
            apart: Vec::new(),
        }
    }

    pub fn compile(self) -> Program {
        let compiled = compile(self.sources.clone(), &self.options);
        Program {
            sources: self.sources,
            options: self.options,
            apart: self.apart,
            compiled,
        }
    }
}

/// One program of the workspace: its files, and what the compiler made of
/// them.
pub(super) struct Program {
    pub sources: Vec<Source>,
    pub options: Options,
    /// As in [`Found`].
    pub apart: Vec<String>,
    pub compiled: Compiled,
}

pub(super) fn compile(sources: Vec<Source>, options: &Options) -> Compiled {
    with_method_calls(kavach_pipeline::check_sources(sources, options.clone()))
}

/// The programs the change can touch: those of the project of `file`, a
/// file or a folder, or
/// of the current folder, and of its workspace's other members; `file`
/// alone in no project.
pub(super) fn programs(file: Option<&str>) -> Result<Vec<Program>, Refused> {
    Ok(compiled(found_programs(file, |_| true, |_, _| true)?))
}

/// The programs of `programs`, not compiled yet, without the test files
/// `keep` leaves out, which no other file can use, and without the programs
/// `wanted` says no to.
pub(super) fn found_programs(
    file: Option<&str>,
    keep: impl Fn(&Source) -> bool,
    wanted: impl Fn(&[Source], &Path) -> bool,
) -> Result<Vec<Found>, Refused> {
    let from = match file {
        Some(f) => {
            let full = std::fs::canonicalize(f);
            plain_path(&full.map_err(|e| Refused::Asked(format!("can't read {f}: {e}")))?)
        }
        None => std::env::current_dir().map_err(|e| Refused::Asked(e.to_string()))?,
    };
    // A file beside a project's source folder is a program of its own.
    let root = (from.ancestors().find(|d| d.join("kavach.toml").is_file())).filter(|root| {
        file.is_none()
            || from.is_dir()
            || Layout::of(root).map_or(true, |l| l.holds(&from) || l.holds_story(&from))
    });
    let Some(root) = root else {
        let Some(file) = file else {
            return Err(Refused::Asked(
                "no project here: run it inside one, or name the file last, as in `kavach rename total sum shop.kav`".into(),
            ));
        };
        if from.is_dir() {
            return Err(Refused::Asked(format!(
                "the folder {file} is in no project: name a file"
            )));
        }
        let text = std::fs::read_to_string(file)
            .map_err(|e| Refused::Asked(format!("can't read {file}: {e}")))?;
        let sources = vec![Source::single(file, &text)];
        return Ok(vec![Found::alone(sources)]);
    };
    programs_of(root, keep, wanted)
}

/// Whether the test file `s`, or the module it tests, whose `use` lines it
/// has too, writes one of `words`.
pub(super) fn writes(s: &Source, words: &[String]) -> bool {
    let has = |text: &str| words.iter().any(|w| text.contains(w));
    let module = s.path.strip_suffix(".test.kav").map(|m| format!("{m}.kav"));
    has(&s.text) || module.is_some_and(|m| std::fs::read_to_string(m).is_ok_and(|t| has(&t)))
}

/// The programs whose own code has one of `words`, compiled with the test
/// files that do: a change to what is named so touches no other. All when
/// none has, so that a refusal can say what is near.
pub(super) fn programs_with(file: Option<&str>, words: &[&str]) -> Result<Vec<Program>, Refused> {
    let has = |s: &Source| words.iter().any(|w| s.text.contains(w));
    let own = |all: &[Source], _: &Path| all.iter().any(|s| s.package.is_empty() && has(s));
    let some = found_programs(file, has, own)?;
    match some.is_empty() {
        true => programs(file),
        false => without_errors(compiled(some)),
    }
}

/// As `found_programs`, of the project at `root` and the packages it goes with
/// (`kavach_driver::nearby`).
pub(super) fn programs_of(
    root: &Path,
    keep: impl Fn(&Source) -> bool,
    wanted: impl Fn(&[Source], &Path) -> bool,
) -> Result<Vec<Found>, Refused> {
    let roots = kavach_driver::nearby::together(root).map_err(Refused::Asked)?;
    let home = roots[0].clone();
    let mut out = Vec::new();
    let mut skipped = false;
    for root in roots {
        let layout = Layout::of(&root).map_err(Refused::Asked)?;
        let entry = shown(layout.entry());
        // As `kavach check` does first: without them it has errors.
        if root.join("kavach.toml").is_file() {
            kavach_driver::deps::resolve(&root, true).map_err(Refused::Asked)?;
        }
        // The root of a workspace may be no package itself.
        let Some(mut sources) = kavach_driver::sources_for(&entry, Part::Tests) else {
            continue;
        };
        let is_test = |s: &Source| s.path.ends_with(".test.kav") || s.module.starts_with("tests/");
        sources.retain(|s| !is_test(s) || keep(s));
        let is_program = |s: &Source| s.module.starts_with("tests/") && has_main(&s.text);
        let (apart, sources): (Vec<Source>, Vec<Source>) =
            sources.into_iter().partition(is_program);
        let apart = apart.into_iter().map(|s| s.path).collect();
        if !wanted(&sources, &root) {
            skipped = true;
            continue;
        }
        let options = kavach_pipeline::options(&entry).map_err(Refused::Asked)?;
        out.push(Found {
            sources,
            options,
            root: Some(root),
            apart,
        });
    }
    if out.is_empty() && !skipped {
        return Err(Refused::Asked(format!(
            "no program in {}: it has no main file and no library",
            home.display()
        )));
    }
    Ok(out)
}

/// Whether the file with this text is a program. A story has no `main`
/// (spec 11.8), so one of the tests folder that has is a sample: no part of
/// the project's tests, its errors its own.
pub(super) fn has_main(text: &str) -> bool {
    text.lines().any(|l| l.starts_with("fn main("))
}

/// What to say of the samples in the tests folder that write `word`, which
/// a change leaves as they are.
pub(super) fn left_apart(programs: &[Program], word: &str) -> Option<String> {
    let all: BTreeSet<&String> = programs.iter().flat_map(|p| &p.apart).collect();
    let first = all.first()?;
    let (files, them) = match all.len() {
        1 => (format!("{first} is a program of its own"), "it"),
        n => (
            format!("{first} and {} more files are programs of their own", n - 1),
            "them",
        ),
    };
    Some(format!(
        "{files} with the word `{word}`, and nothing changed in {them}"
    ))
}

/// How many programs are compiled at once.
pub(super) const PROGRAMS: usize = 8;

/// Each of `all` compiled: a workspace can have dozens.
pub(super) fn compiled(all: Vec<Found>) -> Vec<Program> {
    each(&all, PROGRAMS, |f| f.clone().compile())
}

/// `path` from the current folder, when it is below it.
fn shown(path: &Path) -> PathBuf {
    let here = std::env::current_dir().unwrap_or_default();
    path.strip_prefix(&here).unwrap_or(path).to_path_buf()
}

/// The errors of `c`, the first few of many: one fault can make hundreds.
pub(super) fn first_errors(mut c: Compiled) -> String {
    const MOST: usize = 5;
    c.messages.retain(|m| m.severity == Severity::Error);
    let more = c.messages.len().saturating_sub(MOST);
    c.messages.truncate(MOST);
    match more {
        0 => c.render(),
        1 => format!("{}1 more error\n", c.render()),
        _ => format!("{}{more} more errors\n", c.render()),
    }
}

/// Refused when one of `programs` has errors: a use could be missed.
pub(super) fn without_errors(programs: Vec<Program>) -> Result<Vec<Program>, Refused> {
    let (mut broken, good): (Vec<Program>, Vec<Program>) =
        programs.into_iter().partition(|p| p.compiled.has_errors());
    match broken.is_empty() {
        true => Ok(good),
        false => Err(Refused::Asked(format!(
            "the program has errors, so not every use can be found: fix them first\n{}",
            first_errors(broken.swap_remove(0).compiled)
        ))),
    }
}

/// The code of a syntax error's message.
const SYNTAX: &str = "syntax";

/// `after`, a program changed from `before`; refused when it has an error
/// `before` had not. A syntax error of `before` may have hidden others:
/// then only those in the new code of `texts`, and in its syntax, count.
pub(super) fn compared(
    before: &Compiled,
    mut after: Compiled,
    texts: &[NewText],
) -> Result<Compiled, Refused> {
    // The same mistake may be worded another way beside the new code.
    let mistake =
        |c: &Compiled, m: &kavach_driver::Message| (m.code, m.span.text(&c.src).to_string());
    let mut had: Vec<(&str, String)> = (before.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| mistake(before, m))
        .collect();
    let hiding = !texts.is_empty() && had.iter().any(|(code, _)| *code == SYNTAX);
    let mut found = std::mem::take(&mut after.messages);
    found.retain(|m| {
        let same = had.iter().position(|b| *b == mistake(&after, m));
        if let Some(i) = same {
            had.remove(i);
        }
        let counts = !hiding || m.code == SYNTAX || {
            let (path, at) = place(&after, m.span);
            texts.iter().any(|t| t.is_new(&path, at))
        };
        m.severity == Severity::Error && same.is_none() && counts
    });
    after.messages = found;
    match after.messages.is_empty() {
        true => Ok(after),
        false => Err(Refused::Breaks(first_errors(after))),
    }
}
