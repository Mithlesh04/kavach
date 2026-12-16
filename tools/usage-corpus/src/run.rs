// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus run`: runs the cases one feature names, never
//! the whole corpus by accident.
//!
//! ```text
//! kavach-usage-corpus run [--spec 9.10,14.11] [--find std.http] [<id or folder>…]
//!     [--container-ok] [--layouts] [--jobs N] [--timeout S] [--kavach PATH] [--out DIR] [--work DIR] [--keep]
//! ```
//!
//! A case is picked when its `Spec:` names a section given, or one inside
//! it (`14.11` picks `14.11.3`), when its `Item:` or `Uses:` names the
//! item `--find` gives (as `find` does), or when its ID starts with an ID
//! or folder given. Tables give a case per row, matrices one per
//! combination. Each case runs in a new folder, each program in it with a
//! time limit. The result: one line per case that didn't pass, the
//! counts, and in `--out` (`target/usage`) `run.json` and `report.txt`.
//! The exit code is 1 when a case failed or a `Known-bug:` mark is stale.
//! `Known-bug: native: <reason>` (or `interp:`) expects only that
//! engine's stages to fail (`known.rs`).
//! `--layouts` also runs each positive case's layout variants
//! (`layout.rs`), each a stage `layout~<variant>`: per feature, never
//! across the corpus. `--stages check,run` keeps only those stages, and
//! `--seeds 10` only the first 10 numbers of each range axis.
//!
//! With `--root` the cases are another repository's and the output goes
//! where its settings say (`batch.rs`): `--sample N` takes N cases spread
//! over its files, and `--reference` says this is the machine its
//! `budget_ms` are written for.

use super::corpus::Corpus;
use super::known::{self, Outcome};
use super::runcase::RunCase;
use super::select::select;
use super::stages::{self, Ctx, Stage};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// What a case came to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Status {
    Fail,
    Stale,
    Known,
    Skipped,
    Pass,
}

/// Every status, in the order the counts are shown.
pub(super) const STATUSES: [Status; 5] = [
    Status::Pass,
    Status::Fail,
    Status::Stale,
    Status::Known,
    Status::Skipped,
];

impl Status {
    pub(super) fn word(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::Stale => "STALE",
            Status::Known => "KNOWN",
            Status::Skipped => "SKIPPED",
        }
    }
}

pub(super) struct Done {
    pub(super) id: String,
    file: String,
    pub(super) status: Status,
    stages: Vec<(String, Stage)>,
    pub(super) reason: String,
}

#[derive(Default)]
pub(super) struct Options {
    pub(super) specs: Vec<String>,
    pub(super) finds: Vec<String>,
    pub(super) ids: Vec<String>,
    pub(super) container_ok: bool,
    pub(super) layouts: bool,
    pub(super) keep: bool,
    /// At most this many numbers of each range axis.
    pub(super) seeds: Option<usize>,
    /// At most this many cases, spread over the files.
    pub(super) sample: Option<usize>,
    stages: Vec<String>,
    pub(super) reference: bool,
    jobs: Option<usize>,
    timeout: Option<u64>,
    kavach: Option<PathBuf>,
    out: Option<PathBuf>,
    work: Option<PathBuf>,
}

impl Options {
    pub(super) fn jobs(&self) -> usize {
        let cores = || std::thread::available_parallelism().map_or(4, |n| n.get());
        self.jobs.unwrap_or_else(cores).max(1)
    }
}

/// Reads the options of `run`, `count` and `export`.
pub(super) fn options(args: &[&str]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut it = args.iter();
    while let Some(&arg) = it.next() {
        let mut value = || {
            it.next()
                .map(|v| v.to_string())
                .ok_or(format!("{arg} needs a value"))
        };
        match arg {
            "--spec" => o
                .specs
                .extend(value()?.split(',').map(|s| s.trim().to_string())),
            "--find" => o.finds.push(value()?),
            "--container-ok" => o.container_ok = true,
            "--layouts" => o.layouts = true,
            "--keep" => o.keep = true,
            "--reference" => o.reference = true,
            "--seeds" => o.seeds = Some(value()?.parse().map_err(|_| "--seeds takes a number")?),
            "--sample" => o.sample = Some(value()?.parse().map_err(|_| "--sample takes a number")?),
            "--stages" => o
                .stages
                .extend(value()?.split(',').map(|s| s.trim().to_string())),
            "--jobs" => o.jobs = Some(value()?.parse().map_err(|_| "--jobs takes a number")?),
            "--timeout" => {
                o.timeout = Some(value()?.parse().map_err(|_| "--timeout takes seconds")?)
            }
            "--kavach" => o.kavach = Some(value()?.into()),
            "--out" => o.out = Some(value()?.into()),
            "--work" => o.work = Some(value()?.into()),
            flag if flag.starts_with("--") => return Err(format!("unknown flag {flag}")),
            id => o
                .ids
                .push(id.replace('\\', "/").trim_end_matches('/').to_string()),
        }
    }
    o.specs.retain(|s| !s.is_empty());
    if let Some(wrong) = o.stages.iter().find(|s| !stages::ALL.contains(&s.as_str())) {
        return Err(format!("no stage `{wrong}`: {}", stages::ALL.join(", ")));
    }
    Ok(o)
}

pub(super) fn run(corpus: &Corpus, args: &[&str]) -> ExitCode {
    let o = match options(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    if let Err(why) = fits(corpus, &o) {
        eprintln!("error: {why}");
        return ExitCode::from(2);
    }
    let kavach = o.kavach.clone().unwrap_or_else(|| {
        let here = std::env::current_exe().unwrap_or_default();
        here.with_file_name("kavach")
            .with_extension(std::env::consts::EXE_EXTENSION)
    });
    if !kavach.is_file() {
        eprintln!(
            "error: no kavach at {}: build it, or give --kavach",
            kavach.display()
        );
        return ExitCode::from(2);
    }
    let kavach = std::fs::canonicalize(&kavach).unwrap_or(kavach);
    let release = std::process::Command::new(&kavach)
        .args(["build", "--help"])
        .output()
        .is_ok_and(|out| {
            String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).contains("--release")
        });
    let ctx = Ctx {
        kavach,
        timeout: Duration::from_secs(o.timeout.unwrap_or(60)),
        container_ok: o.container_ok,
        release,
        layouts: o.layouts,
        only: o.stages.clone(),
        temp: None,
        c_libs: corpus.c_libs.clone(),
    };
    if !corpus.own {
        return super::batch::run(corpus, &o, ctx);
    }
    let picked: Vec<RunCase> = (select(corpus, &o).iter())
        .flat_map(|p| (0..p.len()).map(|k| p.file.get(corpus, p.at(k))))
        .collect();
    eprintln!("{} cases picked", picked.len());
    let work = o.work.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!("kavach-usage-{}", std::process::id()))
    });
    let jobs = o.jobs();
    let out = o
        .out
        .clone()
        .unwrap_or_else(|| corpus.repo.join("target").join("usage"));
    let _ = std::fs::create_dir_all(&out);
    // Each case as it starts and ends: a run that is killed shows where.
    let log = std::fs::File::create(out.join("progress.txt"))
        .ok()
        .map(Mutex::new);
    let results = run_all(&ctx, &picked, &work, jobs, log.as_ref());
    if !o.keep {
        let _ = std::fs::remove_dir_all(&work);
    }
    let out = o
        .out
        .clone()
        .unwrap_or_else(|| corpus.repo.join("target").join("usage"));
    report(&o, &ctx, &results, &out)
}

/// Every case, `jobs` at a time, each in a folder of its own.
fn run_all(
    ctx: &Ctx,
    cases: &[RunCase],
    work: &Path,
    jobs: usize,
    log: Option<&Mutex<std::fs::File>>,
) -> Vec<Done> {
    let note = |line: String| {
        if let Some(file) = log {
            let mut file = file.lock().unwrap_or_else(|e| e.into_inner());
            let _ = std::io::Write::write_all(&mut *file, line.as_bytes());
        }
    };
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..jobs.min(cases.len().max(1)) {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    let Some(case) = cases.get(n) else { break };
                    let dir = work.join(n.to_string());
                    note(format!("start {}\n", case.id));
                    let result = one(ctx, false, case, &dir);
                    note(format!(
                        "{} {}  {}\n",
                        result.status.word(),
                        case.id,
                        result.reason
                    ));
                    let _ = std::fs::remove_dir_all(&dir);
                    let mut all = done.lock().unwrap_or_else(|e| e.into_inner());
                    all.push(result);
                    if all.len() % 100 == 0 {
                        eprintln!("{} of {} run", all.len(), cases.len());
                    }
                }
            });
        }
    });
    let mut all = done.into_inner().unwrap_or_else(|e| e.into_inner());
    all.sort_by(|a, b| a.id.cmp(&b.id));
    all
}

/// Runs one case in the folder `dir`.
pub(super) fn one(ctx: &Ctx, reference: bool, case: &RunCase, dir: &Path) -> Done {
    let mark = known::Mark::parse(case.get("Known-bug"));
    let mut done = Done {
        id: case.id.clone(),
        file: case.file.clone(),
        status: Status::Skipped,
        stages: Vec::new(),
        reason: String::new(),
    };
    if let Some(why) = left_out(ctx, case) {
        done.reason = why;
        return done;
    }
    match stages::run_case(ctx, case, dir) {
        Err(why) => done.reason = why,
        Ok(mut stages) => {
            stages.extend(super::probe::checks(case, reference));
            (done.status, done.reason) = match known::judge(&stages, mark.as_ref()) {
                Outcome::Pass => (Status::Pass, String::new()),
                Outcome::Fail(why) => (Status::Fail, why),
                Outcome::Known(why) => (Status::Known, why),
                Outcome::Stale(why) => (Status::Stale, why),
                Outcome::Skipped => (Status::Skipped, skips(&stages)),
            };
            done.stages = stages;
        }
    }
    done
}

/// Why a case doesn't run at all with these options.
fn left_out(ctx: &Ctx, case: &RunCase) -> Option<String> {
    if !case.commands.is_empty() && !ctx.only.is_empty() {
        return Some("runs commands, not stages".into());
    }
    let links = ctx.only.is_empty() || ctx.only.iter().any(|s| s != "check" && s != "fmt");
    let c = case.list("Needs").iter().any(|n| n == "c");
    (c && links && ctx.c_libs.is_empty())
        .then(|| "needs c: corpus.toml gives no [c] libs".to_string())
}

/// A run must name what it runs, and only a corpus outside this
/// repository has an output folder and a reference machine.
fn fits(corpus: &Corpus, o: &Options) -> Result<(), String> {
    let named = !(o.specs.is_empty() && o.finds.is_empty() && o.ids.is_empty());
    if !named && (corpus.own || o.sample.is_none()) {
        return Err("name what to run: --spec, --find or a case ID or folder (never the whole corpus at once)".into());
    }
    if corpus.own && (o.sample.is_some() || o.reference) {
        return Err("--sample and --reference go with --root <folder>".into());
    }
    if !corpus.own && (o.out.is_some() || o.work.is_some()) {
        return Err("--out and --work are for this repository's corpus: with --root, --output <folder> is where a run writes".into());
    }
    Ok(())
}

fn skips(stages: &[(String, Stage)]) -> String {
    let all: Vec<String> = (stages.iter())
        .filter_map(|(name, s)| match s {
            Stage::Skip(why) => Some(format!("{name}: {why}")),
            _ => None,
        })
        .collect();
    if all.is_empty() {
        "no stage to run".into()
    } else {
        all.join("; ")
    }
}

/// A case's result as a JSON object, with more fields at its end.
pub(super) fn row(d: &Done, more: &str) -> String {
    let quote = super::map::quote;
    let stages: Vec<String> = (d.stages.iter())
        .map(|(name, s)| {
            let word = match s {
                Stage::Pass => "pass",
                Stage::Fail(_) => "fail",
                Stage::Skip(_) => "skip",
            };
            format!("{}: \"{word}\"", quote(name))
        })
        .collect();
    format!(
        "{{\"id\": {}, \"file\": {}, \"status\": \"{}\", \"stages\": {{{}}}, \"reason\": {}{more}}}",
        quote(&d.id),
        quote(&d.file),
        d.status.word(),
        stages.join(", "),
        quote(&d.reason)
    )
}

/// The readable report on standard output and in `report.txt`, and
/// `run.json`.
fn report(o: &Options, ctx: &Ctx, results: &[Done], out: &Path) -> ExitCode {
    let count = |s: Status| results.iter().filter(|d| d.status == s).count();
    let counts: Vec<String> = STATUSES
        .iter()
        .map(|s| format!("{} {}", count(*s), s.word()))
        .collect();
    let mut sorted: Vec<&Done> = results.iter().collect();
    sorted.sort_by(|a, b| (a.status, &a.id).cmp(&(b.status, &b.id)));
    let mut text = String::new();
    for d in &sorted {
        text.push_str(&format!("{:<7} {}  {}\n", d.status.word(), d.id, d.reason));
    }
    let summary = format!("{} cases: {}", results.len(), counts.join(", "));
    for d in sorted
        .iter()
        .filter(|d| matches!(d.status, Status::Fail | Status::Stale))
    {
        println!("{:<7} {}  {}", d.status.word(), d.id, d.reason);
    }
    println!("{summary}");
    let quote = super::map::quote;
    let mut json = String::from("{\n");
    let kavach = ctx.kavach.to_string_lossy();
    let selection = [o.specs.join(","), o.finds.join(","), o.ids.join(",")].map(|s| quote(&s));
    json.push_str(&format!(
        "  \"kavach\": {},\n  \"spec\": {},\n  \"find\": {},\n  \"ids\": {},\n  \"container_ok\": {},\n  \"release\": {},\n",
        quote(&kavach), selection[0], selection[1], selection[2], o.container_ok, ctx.release
    ));
    let counts: Vec<String> = STATUSES
        .iter()
        .map(|s| format!("{}: {}", quote(s.word()), count(*s)))
        .collect();
    json.push_str(&format!(
        "  \"total\": {},\n  \"counts\": {{{}}},\n  \"cases\": [\n",
        results.len(),
        counts.join(", ")
    ));
    let lines: Vec<String> = (sorted.iter())
        .map(|d| format!("    {}", row(d, "")))
        .collect();
    json.push_str(&lines.join(",\n"));
    json.push_str("\n  ]\n}\n");
    let written = std::fs::create_dir_all(out)
        .and_then(|()| std::fs::write(out.join("report.txt"), format!("{text}{summary}\n")))
        .and_then(|()| std::fs::write(out.join("run.json"), json));
    match written {
        Ok(()) => eprintln!("report in {}", out.display()),
        Err(e) => eprintln!("error: can't write the report in {}: {e}", out.display()),
    }
    if count(Status::Fail) + count(Status::Stale) > 0 {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_run_must_name_what_it_runs() {
        let own = super::Corpus::own(std::path::PathBuf::new());
        let other = super::Corpus::default();
        let fits = |corpus, args: &[&str]| {
            super::options(args)
                .and_then(|o| super::fits(corpus, &o))
                .is_ok()
        };
        for (args, here, there) in [
            (vec![], false, false),
            (vec!["--container-ok"], false, false),
            (vec!["int/abs"], true, true),
            (vec!["--sample", "200"], false, true),
            (vec!["int/abs", "--out", "x"], true, false),
            (vec!["int/abs", "--reference"], false, true),
            (vec!["int/abs", "--stages", "check,bulid"], false, false),
        ] {
            assert_eq!(fits(&own, &args), here, "{args:?}");
            assert_eq!(fits(&other, &args), there, "{args:?}");
        }
        let o =
            super::options(&["--spec", "9.10, 14.11", "--find", "decimal", "int/abs/"]).unwrap();
        assert_eq!(o.specs, ["9.10", "14.11"]);
        assert_eq!(o.ids, ["int/abs"]);
    }
}
