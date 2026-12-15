// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-fuzz refuse`: the checker's soundness, tried with mutants
//! (`mutate.rs`). For each, the checker must accept the twin, refuse
//! the mistake with its kind's code and no other, and `kavach run` must
//! refuse it too, printing nothing, so the interpreter never runs a
//! program the checker refused. A mutant that breaks one of these is
//! kept in `<out>/refused/` (README).

use crate::engines::Engines;
use crate::mutate::{Mutant, Program, mutant};
use kavach_driver::{Options, Severity, Source, compile_sources};
use std::collections::BTreeMap;
use std::path::Path;

/// What trying one mutant found.
#[derive(Debug, PartialEq)]
pub enum Found {
    /// The checker did all it must.
    Refused,
    /// The generated program has no place for the mutant, or is itself
    /// refused (spec 1.8's arithmetic that always panics): not tried.
    Skipped,
    /// The twin, written right, was refused: the checker's messages.
    TwinRefused(String),
    /// The mistake was accepted: a hole in the checker.
    Accepted,
    /// The mistake was refused, but not (only) with its kind's code.
    WrongCode(String),
    /// `kavach run` ran the refused program: its exit code and output.
    Ran(String),
}

impl Found {
    /// What `run` counts it under.
    pub fn name(&self) -> &'static str {
        match self {
            Found::Refused => "refused",
            Found::Skipped => "skipped",
            Found::TwinRefused(_) => "twin refused",
            Found::Accepted => "ACCEPTED",
            Found::WrongCode(_) => "wrong code",
            Found::Ran(_) => "RAN",
        }
    }

    /// Whether it is a problem to keep and report.
    pub fn is_problem(&self) -> bool {
        !matches!(self, Found::Refused | Found::Skipped)
    }
}

fn sources(p: &Program) -> Vec<Source> {
    let mut out = vec![Source {
        path: "main.kav".into(),
        module: "main".into(),
        text: p.main.clone(),
        package: String::new(),
    }];
    if let Some(acct) = &p.acct {
        out.push(Source {
            path: "acct.kav".into(),
            module: "acct".into(),
            text: acct.clone(),
            package: String::new(),
        });
    }
    out
}

/// The program's errors: each one's code, and each one shown as
/// `[code] file:line: message` with its line's text.
pub fn errors(p: &Program) -> (Vec<&'static str>, String) {
    let c = compile_sources(sources(p), Options::default());
    let errs: Vec<_> = (c.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .collect();
    let shown = (errs.iter())
        .map(|m| {
            let (file, line) = c.shown_location(m.span.start);
            let start = c.src[..m.span.start as usize]
                .rfind('\n')
                .map_or(0, |i| i + 1);
            let text = c.src[start..].lines().next().unwrap_or("").trim();
            format!("[{}] {file}:{line}: {}\n    {text}\n", m.code, m.text)
        })
        .collect();
    (errs.iter().map(|m| m.code).collect(), shown)
}

/// Tries `m`. With `run`, `kavach run` is tried too, in the folder
/// `run.1` with the `kavach` at `run.0`.
pub fn judge(seed: u64, m: &Mutant, run: Option<(&Engines, &Path)>) -> Found {
    let (twin, shown) = errors(&m.good);
    // A value the generator made that always panics (spec 1.8): the
    // twin can't be checked.
    if twin.contains(&"always-fails") {
        return Found::Skipped;
    }
    if !twin.is_empty() {
        let base = crate::program::generate(seed);
        let (base, _) = errors(&Program {
            main: base,
            acct: None,
        });
        return match base.is_empty() {
            true => Found::TwinRefused(shown),
            false => Found::Skipped,
        };
    }
    let (bad, shown) = errors(&m.bad);
    // A value of the mistake's own that always panics says nothing of
    // the mistake: left out, and with nothing else, not tried.
    let always = bad.contains(&"always-fails");
    let bad: Vec<&str> = bad.into_iter().filter(|c| *c != "always-fails").collect();
    if bad.is_empty() {
        return if always {
            Found::Skipped
        } else {
            Found::Accepted
        };
    }
    if bad.iter().any(|c| m.code.split(" or ").all(|k| k != *c)) {
        return Found::WrongCode(shown);
    }
    let Some((e, dir)) = run else {
        return Found::Refused;
    };
    if write_project(dir, &m.bad).is_err() {
        return Found::Ran("can't write the program".into());
    }
    match e.interpret(dir, "src/main.kav") {
        Some((o, _)) if o.code != Some(0) && o.stdout.is_empty() => Found::Refused,
        Some((o, err)) => Found::Ran(format!("exit {:?}\n{}\n{err}", o.code, o.stdout)),
        None => Found::Ran("ran out of time".into()),
    }
}

/// `p` as a project in `dir`: `kavach.toml` and `src/`.
pub fn write_project(dir: &Path, p: &Program) -> std::io::Result<()> {
    let src = dir.join("src");
    std::fs::create_dir_all(&src)?;
    let toml = "[package]\nname = \"case\"\nversion = \"0.1.0\"\nedition = \"2026\"\n";
    std::fs::write(dir.join("kavach.toml"), toml)?;
    std::fs::write(src.join("main.kav"), &p.main)?;
    match &p.acct {
        Some(a) => std::fs::write(src.join("acct.kav"), a),
        None => match std::fs::remove_file(src.join("acct.kav")) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        },
    }
}

/// The counts of a run: by what was found, and by kind and form.
#[derive(Default)]
pub struct Tally {
    pub found: BTreeMap<&'static str, u64>,
    pub forms: BTreeMap<String, u64>,
}

impl Tally {
    pub fn add(&mut self, m: Option<&Mutant>, f: &Found) {
        *self.found.entry(f.name()).or_default() += 1;
        if let Some(m) = m.filter(|_| *f == Found::Refused) {
            *self
                .forms
                .entry(format!("{} {}", m.kind.name(), m.form))
                .or_default() += 1;
        }
    }

    pub fn problems(&self) -> u64 {
        (self.found.iter())
            .filter(|(k, _)| !matches!(**k, "refused" | "skipped"))
            .map(|(_, n)| n)
            .sum()
    }
}

/// Tries mutant `n` of `seed`; a problem goes to `kept` as `<seed>-<n>`:
/// the mistake, its twin and what was found.
pub fn one(
    seed: u64,
    n: u64,
    run: Option<(&Engines, &Path)>,
    kept: &Path,
) -> (Option<Mutant>, Found) {
    let case = crate::case_seed(seed, n);
    let Some(m) = mutant(case) else {
        return (None, Found::Skipped);
    };
    let f = judge(case, &m, run);
    if f.is_problem() {
        let name = format!("{seed}-{n}");
        let detail = match &f {
            Found::TwinRefused(s) | Found::WrongCode(s) | Found::Ran(s) => s.as_str(),
            _ => "",
        };
        let text = format!(
            "{}: {} {}, code {}\nrepro: kavach-fuzz mutant {seed} {n}\n\n{detail}\n",
            f.name(),
            m.kind.name(),
            m.form,
            m.code
        );
        let _ = std::fs::create_dir_all(kept);
        let _ = std::fs::write(kept.join(format!("{name}.txt")), text);
        let _ = write_project(&kept.join(format!("{name}-bad")), &m.bad);
        let _ = write_project(&kept.join(format!("{name}-good")), &m.good);
    }
    (Some(m), f)
}
