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
//! `--layouts` also runs each positive case's layout variants
//! (`layout.rs`), each a stage `layout~<variant>`: per feature, never
//! across the corpus.

use super::case;
use super::runcase::{self, RunCase};
use super::stages::{self, Ctx, Stage};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use toml::Value;

/// What a case came to.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Status {
    Fail,
    Stale,
    Known,
    Skipped,
    Pass,
}

impl Status {
    fn word(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Fail => "FAIL",
            Status::Stale => "STALE",
            Status::Known => "KNOWN",
            Status::Skipped => "SKIPPED",
        }
    }
}

struct Done {
    id: String,
    file: String,
    status: Status,
    stages: Vec<(String, Stage)>,
    reason: String,
}

#[derive(Default)]
struct Options {
    specs: Vec<String>,
    finds: Vec<String>,
    ids: Vec<String>,
    container_ok: bool,
    layouts: bool,
    keep: bool,
    jobs: Option<usize>,
    timeout: Option<u64>,
    kavach: Option<PathBuf>,
    out: Option<PathBuf>,
    work: Option<PathBuf>,
}

fn options(args: &[&str]) -> Result<Options, String> {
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
    if o.specs.is_empty() && o.finds.is_empty() && o.ids.is_empty() {
        return Err("name what to run: --spec, --find or a case ID or folder (never the whole corpus at once)".into());
    }
    Ok(o)
}

pub(super) fn run(root: &Path, args: &[&str]) -> ExitCode {
    let o = match options(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let repo = root
        .parent()
        .and_then(Path::parent)
        .unwrap_or(root)
        .to_path_buf();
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
    let picked: Vec<RunCase> = all(root).into_iter().filter(|c| picks(&o, c)).collect();
    eprintln!("{} cases picked", picked.len());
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
    };
    let work = o.work.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!("kavach-usage-{}", std::process::id()))
    });
    let jobs = o
        .jobs
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    let out = o
        .out
        .clone()
        .unwrap_or_else(|| repo.join("target").join("usage"));
    let _ = std::fs::create_dir_all(&out);
    // Each case as it starts and ends: a run that is killed shows where.
    let log = std::fs::File::create(out.join("progress.txt"))
        .ok()
        .map(Mutex::new);
    let results = run_all(&ctx, &picked, &work, jobs.max(1), log.as_ref());
    if !o.keep {
        let _ = std::fs::remove_dir_all(&work);
    }
    let out = o
        .out
        .clone()
        .unwrap_or_else(|| repo.join("target").join("usage"));
    report(&o, &ctx, &results, &out)
}

/// Every case of the corpus, tables and matrices expanded.
fn all(root: &Path) -> Vec<RunCase> {
    let values = case::values(root);
    let mut found = Vec::new();
    for path in super::files(root) {
        let rel = super::rel(root, &path);
        let Some(ext) = case::EXTENSIONS.iter().find(|e| rel.ends_with(**e)) else {
            continue;
        };
        let (id, file, text) = (
            &rel[..rel.len() - ext.len()],
            format!("tests/usage/{rel}"),
            super::read(&path),
        );
        if *ext == ".kav" {
            found.push(runcase::parse(id, &file, &text, false));
            continue;
        }
        let Ok(table) = case::parse(&text) else {
            eprintln!("warning: {file} can't be read; `kavach-usage-corpus check` says why");
            continue;
        };
        if *ext == ".cases.toml" {
            for row in case::rows(&table, &values) {
                let program = super::show::expand(&table, &row);
                found.push(runcase::parse(
                    &format!("{id}#{}", row.id),
                    &file,
                    &program,
                    true,
                ));
            }
            continue;
        }
        let run = table.get("run").and_then(Value::as_table);
        let cores: Vec<Option<String>> =
            match run.and_then(|r| r.get("cores")).and_then(Value::as_array) {
                Some(list) => list
                    .iter()
                    .map(|v| Some(case::text(v)).filter(|n| n != "all"))
                    .collect(),
                None => vec![None],
            };
        let repeat = run
            .and_then(|r| r.get("repeat"))
            .and_then(Value::as_integer)
            .unwrap_or(1);
        for (t, row) in super::matrix::combinations(&text, &table, &values) {
            let program = super::show::expand(&t, &row);
            let mut c = runcase::parse(&format!("{id}#{}", row.id), &file, &program, true);
            c.cores = cores.clone();
            c.repeat = usize::try_from(repeat).unwrap_or(1);
            found.push(c);
        }
    }
    found
}

fn picks(o: &Options, c: &RunCase) -> bool {
    let specs = c.get("Spec").split(',').map(str::trim).collect::<Vec<_>>();
    let by_spec = (o.specs.iter()).any(|want| {
        specs
            .iter()
            .any(|s| s == want || s.starts_with(&format!("{want}.")))
    });
    let by_item = (o.finds.iter()).any(|item| {
        super::find::listed(c.get("Item"), item) || super::find::listed(c.get("Uses"), item)
    });
    let by_id = (o.ids.iter()).any(|id| {
        c.id == *id || c.id.starts_with(&format!("{id}/")) || c.id.starts_with(&format!("{id}#"))
    });
    by_spec || by_item || by_id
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
                    let result = one(ctx, case, &dir);
                    note(format!("{} {}  {}\n", result.status.word(), case.id, result.reason));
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

fn one(ctx: &Ctx, case: &RunCase, dir: &Path) -> Done {
    let known = !case.get("Known-bug").is_empty();
    let mut done = Done {
        id: case.id.clone(),
        file: case.file.clone(),
        status: Status::Skipped,
        stages: Vec::new(),
        reason: String::new(),
    };
    match stages::run_case(ctx, case, dir) {
        Err(why) => done.reason = why,
        Ok(stages) => {
            let failed: Vec<String> = (stages.iter())
                .filter_map(|(name, s)| match s {
                    Stage::Fail(why) => Some(format!("{name}: {why}")),
                    _ => None,
                })
                .collect();
            let passed = stages.iter().any(|(_, s)| matches!(s, Stage::Pass));
            (done.status, done.reason) = match (failed.is_empty(), passed, known) {
                (false, _, false) => (Status::Fail, failed.join("; ")),
                (false, _, true) => (
                    Status::Known,
                    format!("{} ({})", failed.join("; "), case.get("Known-bug")),
                ),
                (true, true, true) => (
                    Status::Stale,
                    format!("passes: remove `Known-bug: {}`", case.get("Known-bug")),
                ),
                (true, true, false) => (Status::Pass, String::new()),
                (true, false, _) => (Status::Skipped, skips(&stages)),
            };
            done.stages = stages;
        }
    }
    done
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

/// The readable report on standard output and in `report.txt`, and
/// `run.json`.
fn report(o: &Options, ctx: &Ctx, results: &[Done], out: &Path) -> ExitCode {
    let count = |s: Status| results.iter().filter(|d| d.status == s).count();
    let statuses = [
        Status::Pass,
        Status::Fail,
        Status::Stale,
        Status::Known,
        Status::Skipped,
    ];
    let counts: Vec<String> = statuses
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
    let counts: Vec<String> = statuses
        .iter()
        .map(|s| format!("{}: {}", quote(s.word()), count(*s)))
        .collect();
    json.push_str(&format!(
        "  \"total\": {},\n  \"counts\": {{{}}},\n  \"cases\": [\n",
        results.len(),
        counts.join(", ")
    ));
    let lines: Vec<String> = sorted
        .iter()
        .map(|d| {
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
                "    {{\"id\": {}, \"file\": {}, \"status\": \"{}\", \"stages\": {{{}}}, \"reason\": {}}}",
                quote(&d.id), quote(&d.file), d.status.word(), stages.join(", "), quote(&d.reason)
            )
        })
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
        assert!(super::options(&[]).is_err());
        assert!(super::options(&["--container-ok"]).is_err());
        let o =
            super::options(&["--spec", "9.10, 14.11", "--find", "decimal", "int/abs/"]).unwrap();
        assert_eq!(o.specs, ["9.10", "14.11"]);
        assert_eq!(o.ids, ["int/abs"]);
    }
}
