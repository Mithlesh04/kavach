// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The ways a value of a limited number type (spec 2.1) is passed on
//! before an operator: a lambda, a field, an interface, generic code, a
//! task, a table and the rest (`limited_ways/ways.rs`), and the ways one
//! is read from outside (`limited_ways/reads.rs`). Each way must give
//! what the plain operator gives, in the interpreter, Cranelift and LLVM:
//! the same number, or a panic with the same words. A way that forgets
//! the type's limits gives a wrong number with no error.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

#[path = "limited_ways/generic.rs"]
mod generic;
#[path = "limited_ways/one_for_all.rs"]
mod one_for_all;
#[path = "limited_ways/reads.rs"]
mod reads;
#[path = "limited_ways/values.rs"]
mod values;
#[path = "limited_ways/ways.rs"]
mod ways;

/// The lines a run printed, or what went wrong with it.
type Shown = Result<Vec<String>, String>;

fn shown(mut c: Command) -> Shown {
    let out = c.output().expect("it runs");
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    // A panic's message ends with its place, which differs.
    let words = |l: &str| l.split(" at ").next().unwrap_or(l).to_string();
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(words)
        .collect())
}

/// The three engines, each ready to run one program.
struct Engines {
    file: PathBuf,
    built: Vec<(&'static str, PathBuf)>,
}

impl Engines {
    /// Writes `src` as `name` in `dir` and builds it with each backend.
    fn new(dir: &Path, name: &str, src: &str) -> Result<Engines, String> {
        let file = dir.join(format!("{name}.kav"));
        std::fs::write(&file, src).expect("written");
        let mut built = Vec::new();
        for backend in ["cranelift", "llvm"] {
            let exe = dir.join(format!("{name}_{backend}{}", std::env::consts::EXE_SUFFIX));
            let mut build = Command::new(env!("CARGO_BIN_EXE_kavach"));
            build.env("KAVACH_BACKEND", backend).arg("build");
            let out = (build.arg(&file).arg("-o").arg(&exe).output()).expect("a build");
            if !out.status.success() {
                let text = String::from_utf8_lossy(&out.stderr).into_owned();
                let why = text.split("\nwarning: ").find(|p| p.contains("error"));
                let why = why.unwrap_or(&text);
                return Err(format!("{name}, {backend}: {why}"));
            }
            built.push((backend, exe));
        }
        Ok(Engines { file, built })
    }

    /// What each engine shows for `args`, the interpreter first.
    fn run(&self, args: &[&str]) -> Vec<(&'static str, Shown)> {
        let mut run = Command::new(env!("CARGO_BIN_EXE_kavach"));
        run.arg("run").arg(&self.file).args(args);
        let mut all = vec![("interpreter", shown(run))];
        for (backend, exe) in &self.built {
            let mut run = Command::new(exe);
            run.args(args);
            all.push((backend, shown(run)));
        }
        all
    }
}

/// Runs `jobs` on 8 threads, each adding what is wrong; panics with the
/// list. Each job gets a folder of its own.
fn check_all<J: Sync>(what: &str, jobs: &[J], check: impl Fn(&J, &Path) -> Vec<String> + Sync) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(what);
    let (next, wrong) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..8 {
            s.spawn(|| {
                while let Some((i, job)) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    jobs.get(i).map(|j| (i, j))
                } {
                    let own = dir.join(i.to_string());
                    std::fs::create_dir_all(&own).expect("a folder");
                    let found = check(job, &own);
                    wrong.lock().expect("no panic").extend(found);
                }
            });
        }
    });
    let _ = std::fs::remove_dir_all(dir);
    let wrong = wrong.into_inner().expect("no panic");
    assert!(
        wrong.is_empty(),
        "{} differ:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// What is wrong with a run that gave `got`: a line for each of `names`
/// that isn't `want`.
fn differ(got: &Shown, names: &[&str], want: impl Fn(&str) -> bool) -> Vec<String> {
    match got {
        Ok(got) if got.len() == names.len() => (names.iter().zip(got))
            .filter(|(_, g)| !want(g))
            .map(|(n, g)| format!("{n}: {g}"))
            .collect(),
        Ok(got) => vec![format!("{} lines, not {}", got.len(), names.len())],
        Err(why) => vec![why.clone()],
    }
}

#[test]
fn every_way_to_an_operator_keeps_a_types_limits() {
    let compared = AtomicUsize::new(0);
    let jobs: Vec<_> = (ways::CASES.iter())
        .flat_map(|case| ways::programs(case).into_iter().map(move |p| (case, p)))
        .collect();
    check_all("limited-ways", &jobs, |(case, program), dir| {
        let (name, names) = (&program.name, &program.ways);
        let engines = match Engines::new(dir, name, &program.src) {
            Ok(e) => e,
            Err(why) => return vec![why],
        };
        let mut wrong = Vec::new();
        for (pair, (a, b, want)) in case.pairs.iter().enumerate() {
            // A number the type can't hold panics, naming the type.
            let refused = format!(" doesn't fit in {}", case.ty);
            let right = |g: &str| match want.is_empty() {
                true => g.starts_with("panicked: ") && g.contains(&refused),
                false => g == *want,
            };
            let all = engines.run(&[&pair.to_string()]);
            for (engine, got) in &all {
                compared.fetch_add(names.len(), Ordering::Relaxed);
                let mut found = differ(got, names, right);
                if found.is_empty() && *got != all[0].1 {
                    found.push(format!("{got:?}\n  the interpreter: {:?}", all[0].1));
                }
                let found = found
                    .iter()
                    .map(|f| format!("{name}, {engine}, {a} and {b}: {f}"));
                wrong.extend(found);
            }
        }
        wrong
    });
    println!("{} results compared", compared.into_inner());
}

#[test]
fn every_read_refuses_a_number_its_type_cant_hold() {
    let compared = AtomicUsize::new(0);
    check_all("limited-reads", reads::CASES, |case, dir| {
        let (name, src) = reads::program(case);
        let engines = match Engines::new(dir, &name, &src) {
            Ok(e) => e,
            Err(why) => return vec![why],
        };
        let names: Vec<&str> = reads::READS.iter().map(|r| r.0).collect();
        let csv = dir.join("a.csv").to_string_lossy().into_owned();
        let mut wrong = Vec::new();
        for (text, fits) in case.texts {
            let want = if *fits { *text } else { "refused" };
            for (engine, got) in engines.run(&[text, &csv]) {
                compared.fetch_add(names.len(), Ordering::Relaxed);
                let found = differ(&got, &names, |g| g == want).into_iter();
                wrong.extend(found.map(|f| format!("{name}, {engine}, {text}: {f}")));
            }
        }
        wrong
    });
    println!("{} results compared", compared.into_inner());
}

#[test]
fn one_function_never_serves_values_whose_limits_it_would_check() {
    check_all(
        "one-for-all",
        one_for_all::PROGRAMS,
        |(name, refused, src), dir| match (Engines::new(dir, "one", src), refused) {
            (Err(why), true) if why.contains("have different limits") => Vec::new(),
            (Ok(_), true) => vec![format!("{name}: it was built")],
            (Err(why), _) => vec![format!("{name}: {why}")],
            (Ok(engines), false) => {
                let all = engines.run(&[]);
                let differs = all[0].1.is_err() || all.iter().any(|(_, got)| *got != all[0].1);
                differs
                    .then(|| format!("{name}: {all:?}"))
                    .into_iter()
                    .collect()
            }
        },
    );
}
