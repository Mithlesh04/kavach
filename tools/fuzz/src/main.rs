// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-fuzz`: differential fuzzing of Kavach's three engines. It
//! generates small well-typed programs that always end, runs each in the
//! interpreter, Cranelift and LLVM, and keeps every program whose runs
//! differ, made as small as it can be. For this repository only; see
//! README.md.

mod body_forms;
mod engines;
mod expr;
mod flow_forms;
mod forms;
mod mutate;
mod number_forms;
mod program;
mod refuse;
mod rng;
mod shrink;

use engines::{Engines, Verdict};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

const USAGE: &str = "usage:
  kavach-fuzz run [--seed N] [--cases N | --minutes N] [--jobs N] [--out DIR] [--kavach PATH]
  kavach-fuzz gen SEED CASE        print one generated program
  kavach-fuzz check FILE           run one program in the three engines
  kavach-fuzz shrink FILE          make a program that differs smaller
  kavach-fuzz refuse [--seed N] [--cases N | --minutes N] [--jobs N] [--out DIR] [--kavach PATH]
  kavach-fuzz mutant SEED CASE     print one mutant and its twin";

struct Opts {
    seed: u64,
    cases: u64,
    minutes: u64,
    jobs: usize,
    out: PathBuf,
    kavach: PathBuf,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("gen") if args.len() == 3 => match (args[1].parse(), args[2].parse()) {
            (Ok(s), Ok(c)) => {
                print!("{}", program::generate(case_seed(s, c)));
                0
            }
            _ => usage(),
        },
        Some("run") => match options(&args[1..]) {
            Some(o) => run(&o),
            None => usage(),
        },
        Some("refuse") => match options(&args[1..]) {
            Some(o) => refuse_run(&o),
            None => usage(),
        },
        Some("mutant") if args.len() == 3 => match (args[1].parse(), args[2].parse()) {
            (Ok(s), Ok(c)) => show_mutant(case_seed(s, c)),
            _ => usage(),
        },
        Some(cmd @ ("check" | "shrink")) if args.len() >= 2 => match options(&args[2..]) {
            Some(o) => one(&o, Path::new(&args[1]), cmd == "shrink"),
            None => usage(),
        },
        _ => usage(),
    };
    std::process::exit(code);
}

fn usage() -> i32 {
    eprintln!("{USAGE}");
    2
}

fn options(args: &[String]) -> Option<Opts> {
    let exe = std::env::current_exe().ok()?;
    let mut o = Opts {
        seed: 1,
        cases: u64::MAX,
        minutes: 0,
        jobs: std::thread::available_parallelism().map_or(4, |n| n.get()),
        out: PathBuf::from("fuzz-out"),
        kavach: exe.with_file_name(format!("kavach{}", std::env::consts::EXE_SUFFIX)),
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let v = it.next()?;
        match a.as_str() {
            "--seed" => o.seed = v.parse().ok()?,
            "--cases" => o.cases = v.parse().ok()?,
            "--minutes" => o.minutes = v.parse().ok()?,
            "--jobs" => o.jobs = v.parse().ok()?,
            "--out" => o.out = PathBuf::from(v),
            "--kavach" => o.kavach = PathBuf::from(v),
            _ => return None,
        }
    }
    if o.cases == u64::MAX && o.minutes == 0 {
        o.cases = 100;
    }
    Some(o)
}

/// The seed of case `n` of a run with seed `seed`.
fn case_seed(seed: u64, n: u64) -> u64 {
    seed.wrapping_mul(0x1000_0000_01B3) ^ n
}

fn engines(o: &Opts) -> Engines {
    Engines {
        kavach: o.kavach.clone(),
        limit: Duration::from_secs(60),
    }
}

/// `check` or `shrink` of one file: prints the verdict, and for a
/// difference that shrinks, the smaller program.
fn one(o: &Opts, file: &Path, shrinking: bool) -> i32 {
    let Ok(src) = std::fs::read_to_string(file) else {
        eprintln!("can't read {}", file.display());
        return 2;
    };
    let work = o.out.join("work-one");
    let e = engines(o);
    match check_text(&e, &work, &src) {
        Verdict::Differs { kind, report } => {
            println!("differs ({kind}):\n{report}");
            if shrinking {
                println!("smaller:\n{}", smaller(&e, &work, &src, &kind));
            }
            1
        }
        v => {
            println!("{}", describe(&v));
            0
        }
    }
}

fn check_text(e: &Engines, dir: &Path, src: &str) -> Verdict {
    let _ = std::fs::create_dir_all(dir);
    if std::fs::write(dir.join("case.kav"), src).is_err() {
        return Verdict::Rejected("can't write the program".into());
    }
    e.check(dir, "case.kav")
}

fn smaller(e: &Engines, dir: &Path, src: &str, kind: &str) -> String {
    shrink::shrink(
        src,
        400,
        |cand| matches!(check_text(e, dir, cand), Verdict::Differs { kind: k, .. } if k == kind),
    )
}

fn describe(v: &Verdict) -> String {
    match v {
        Verdict::Same => "same".into(),
        Verdict::Rejected(why) => format!("rejected: {why}"),
        Verdict::Unsupported(why) => format!("unsupported: {why}"),
        Verdict::Timeout(who) => format!("timeout: {who}"),
        Verdict::Differs { kind, .. } => format!("differs: {kind}"),
    }
}

/// What `run` counts a case that wasn't compared under: its verdict,
/// numbers left out, so the same reason counts once.
fn kind_of(v: &Verdict) -> String {
    let mut out = String::new();
    for c in describe(v).chars() {
        if !c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('N') {
            out.push('N');
        }
    }
    out
}

#[derive(Default)]
struct Stats {
    done: u64,
    same: u64,
    found: u64,
    /// Rejected, unsupported and timed-out cases, by their first line.
    other: BTreeMap<String, u64>,
}

fn run(o: &Opts) -> i32 {
    let found = o.out.join("found");
    if std::fs::create_dir_all(&found).is_err() {
        eprintln!("can't make {}", found.display());
        return 2;
    }
    let e = engines(o);
    let next = AtomicU64::new(0);
    let stats = Mutex::new(Stats::default());
    let start = Instant::now();
    let deadline = start + Duration::from_secs(o.minutes * 60);
    std::thread::scope(|s| {
        for w in 0..o.jobs {
            let (e, next, stats, found) = (&e, &next, &stats, &found);
            let work = o.out.join(format!("work-{w}"));
            s.spawn(move || {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    if n >= o.cases || (o.minutes > 0 && Instant::now() > deadline) {
                        break;
                    }
                    let src = program::generate(case_seed(o.seed, n));
                    let v = check_text(e, &work, &src);
                    let mut st = stats.lock().unwrap();
                    st.done += 1;
                    match &v {
                        Verdict::Same => st.same += 1,
                        Verdict::Differs { kind, report } => {
                            st.found += 1;
                            drop(st);
                            keep(e, &work, found, (o.seed, n), &src, kind, report);
                            continue;
                        }
                        other => *st.other.entry(kind_of(other)).or_default() += 1,
                    }
                    if st.done % 500 == 0 {
                        eprintln!(
                            "{} cases, {} same, {} differ, {:?}",
                            st.done,
                            st.same,
                            st.found,
                            start.elapsed()
                        );
                    }
                }
            });
        }
    });
    let st = stats.into_inner().unwrap();
    println!(
        "seed {}: {} cases in {:?}: {} same, {} differ",
        o.seed,
        st.done,
        start.elapsed(),
        st.same,
        st.found
    );
    for (what, n) in &st.other {
        println!("  {n:>7}  {what}");
    }
    i32::from(st.found > 0)
}

/// Writes a case that differs, and its smaller form, to `found`.
fn keep(
    e: &Engines,
    work: &Path,
    found: &Path,
    case: (u64, u64),
    src: &str,
    kind: &str,
    report: &str,
) {
    let (seed, n) = case;
    let name = format!("{seed}-{n}");
    let _ = std::fs::write(found.join(format!("{name}.kav")), src);
    let small = smaller(e, work, src, kind);
    let again = match check_text(e, work, &small) {
        Verdict::Differs { report, .. } => report,
        v => describe(&v),
    };
    let _ = std::fs::write(found.join(format!("{name}.min.kav")), &small);
    let text = format!(
        "differs: {kind}\nrepro: kavach-fuzz gen {seed} {n}\n\n{report}\n=== smaller:\n{small}\n{again}\n"
    );
    let _ = std::fs::write(found.join(format!("{name}.txt")), text);
    eprintln!("found: {kind}, case {seed} {n}");
}

/// `mutant`: the mistake, its twin, and what the checker says of each.
fn show_mutant(case: u64) -> i32 {
    let Some(m) = mutate::mutant(case) else {
        println!("no place for this mutant");
        return 0;
    };
    let found = refuse::judge(case, &m, None);
    println!(
        "{} {}, code {}: {}",
        m.kind.name(),
        m.form,
        m.code,
        found.name()
    );
    for (side, p) in [("mistake", &m.bad), ("twin", &m.good)] {
        println!("=== {side}:\n{}", p.main);
        if let Some(a) = &p.acct {
            println!("=== {side}, acct.kav:\n{a}");
        }
        println!("=== {side}, messages:\n{}", refuse::errors(p).1);
    }
    i32::from(found.is_problem())
}

/// `refuse`: mutants tried on every worker until the cases or the
/// minutes run out; problems kept in `<out>/refused/`.
fn refuse_run(o: &Opts) -> i32 {
    let kept = o.out.join("refused");
    let e = engines(o);
    let next = AtomicU64::new(0);
    let tally = Mutex::new(refuse::Tally::default());
    let start = Instant::now();
    let deadline = start + Duration::from_secs(o.minutes * 60);
    std::thread::scope(|s| {
        for w in 0..o.jobs {
            let (e, next, tally, kept) = (&e, &next, &tally, &kept);
            let work = o.out.join(format!("refuse-{w}"));
            s.spawn(move || {
                loop {
                    let n = next.fetch_add(1, Ordering::Relaxed);
                    if n >= o.cases || (o.minutes > 0 && Instant::now() > deadline) {
                        break;
                    }
                    let (m, f) = refuse::one(o.seed, n, Some((e, &work)), kept);
                    if f.is_problem() {
                        eprintln!("{}: case {} {n}", f.name(), o.seed);
                    }
                    let mut t = tally.lock().unwrap();
                    t.add(m.as_ref(), &f);
                    let done: u64 = t.found.values().sum();
                    if done.is_multiple_of(2000) {
                        eprintln!(
                            "{done} mutants, {} problems, {:?}",
                            t.problems(),
                            start.elapsed()
                        );
                    }
                }
            });
        }
    });
    let t = tally.into_inner().unwrap();
    let done: u64 = t.found.values().sum();
    println!("seed {}: {done} mutants in {:?}", o.seed, start.elapsed());
    for (what, n) in &t.found {
        println!("  {n:>8}  {what}");
    }
    println!("refused, by kind and form:");
    for (what, n) in &t.forms {
        println!("  {n:>8}  {what}");
    }
    i32::from(t.problems() > 0)
}

#[cfg(test)]
mod tests;
