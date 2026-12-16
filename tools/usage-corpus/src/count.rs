// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach-usage-corpus count [<id or folder>…]`: how many cases each
//! file, group and the whole corpus makes, how long a run would take and
//! how much disk it would fill, before anything runs. Cases that differ
//! only in a range's number are worked out once.

use super::corpus::Corpus;
use super::output::{shard_files, size};
use super::run::Options;
use super::runcase::RunCase;
use super::select::{Picked, select};
use super::stages::ALL;
use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader};
use std::ops::AddAssign;
use std::process::ExitCode;

/// What some cases come to.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Estimate {
    pub(super) cases: u64,
    /// Milliseconds of one core.
    pub(super) ms: u64,
    /// Bytes a run writes: results, traces and hashes.
    pub(super) run: u64,
    /// Bytes `export` writes.
    pub(super) dataset: u64,
}

impl AddAssign for Estimate {
    fn add_assign(&mut self, other: Estimate) {
        self.cases += other.cases;
        self.ms += other.ms;
        self.run += other.run;
        self.dataset += other.dataset;
    }
}

/// What each stage costs besides the program's own time: about what a
/// small case takes on the build server.
const STAGE_MS: [(&str, u64); 7] = [
    ("check", 100),
    ("run", 100),
    ("build", 600),
    ("release", 1_500),
    ("fmt", 50),
    ("fix", 100),
    ("test", 200),
];

/// How many lines of each shard `measured` reads.
const MEASURED_LINES: usize = 20;

/// What one tick of a case that gives only `Ticks:` costs, in
/// microseconds.
const TICK_US: u64 = 200;

/// A trace line, and the lines a tick prints when nothing says.
const TRACE_LINE: u64 = 70;

/// One case's estimate: from its stages, its `budget_ms`, or its
/// `ticks`, and what it prints.
fn one(case: &RunCase) -> Estimate {
    let number = |name: &str| case.get(name).parse::<u64>().ok();
    let ticks = number("Ticks");
    let program = number("Budget-ms").unwrap_or(ticks.unwrap_or(0) * TICK_US / 1000);
    let runs = case.cores.len().max(1) as u64 * case.repeat.max(1) as u64;
    let (named, only) = (case.list("Stages"), case.list("Only"));
    let mut ms = 0;
    for stage in ALL {
        let runs_it = match stage {
            _ if !named.is_empty() && !named.iter().any(|n| n == stage) => false,
            "run" | "build" | "release" if case.expect.compile_error => false,
            "run" if only.iter().any(|w| w == "native") => false,
            "build" | "release" if only.iter().any(|w| w == "interp") => false,
            "fix" => !case.fixes.is_empty(),
            "test" => case.expect.test.is_some(),
            _ => true,
        };
        if runs_it {
            let own = STAGE_MS.iter().find(|(s, _)| *s == stage);
            ms += own.map_or(0, |(_, ms)| *ms);
            if ["run", "build", "release", "test"].contains(&stage) {
                ms += program * runs;
            }
        }
    }
    let calls = case.text.matches("trace(").count() as u64;
    let trace = match case.get("Trace") {
        "off" => 0,
        every => {
            let every = every.parse::<u64>().unwrap_or(1).max(1);
            calls * TRACE_LINE * (ticks.unwrap_or(100) / every + 1)
        }
    };
    let id = case.id.len() as u64;
    Estimate {
        cases: 1,
        ms,
        run: 2 * id + 250 + trace,
        dataset: id + 700 + case.text.len() as u64 + case.get("About").len() as u64,
    }
}

/// A case's group: the first folder of its ID.
fn group(id: &str) -> &str {
    id.split('/').next().unwrap_or("")
}

/// The time each group's cases took in runs before, on average: from the
/// first lines of each shard, so from at most a few thousand cases, in no
/// group's favour.
pub(super) fn measured(corpus: &Corpus) -> BTreeMap<String, u64> {
    let mut sums: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    let results = corpus.output.as_ref().map(|dir| dir.join("results"));
    for byte in 0..=255 {
        let files = results.iter().flat_map(|dir| shard_files(dir, byte));
        for path in files.take(1) {
            let Ok(file) = std::fs::File::open(path) else {
                continue;
            };
            let lines = BufReader::new(file).lines().map_while(Result::ok);
            for line in lines.take(MEASURED_LINES) {
                let ms = line.rsplit_once("\"ms\": ").and_then(|(_, n)| {
                    let digits = n.trim_end_matches('}');
                    digits.parse::<u64>().ok()
                });
                if let (Some(id), Some(ms)) = (line.split('"').nth(3), ms)
                    && !line.contains("\"status\": \"SKIPPED\"")
                {
                    let sum = sums.entry(group(id).to_string()).or_default();
                    *sum = (sum.0 + ms, sum.1 + 1);
                }
            }
        }
    }
    let mean = |(group, (ms, n)): (String, (u64, u64))| (group, ms / n.max(1));
    sums.into_iter().map(mean).collect()
}

/// The estimate of the cases taken from one file: their time is their
/// group's `measured` one when there is one.
pub(super) fn estimate(
    corpus: &Corpus,
    picked: &Picked,
    measured: &BTreeMap<String, u64>,
) -> Estimate {
    let mut all = Estimate::default();
    let step = picked.alike();
    for k in (0..picked.len()).step_by(step) {
        let mut each = one(&picked.file.get(corpus, picked.at(k)));
        each.ms = measured
            .get(group(&picked.file.id))
            .copied()
            .unwrap_or(each.ms);
        let n = step as u64;
        all += Estimate {
            cases: n,
            ms: each.ms * n,
            run: each.run * n,
            dataset: each.dataset * n,
        };
    }
    all
}

/// Milliseconds as a person reads them: `2.5 h`.
pub(super) fn time(ms: u64) -> String {
    let seconds = ms as f64 / 1000.0;
    match seconds {
        s if s < 120.0 => format!("{s:.0} s"),
        s if s < 7200.0 => format!("{:.0} min", s / 60.0),
        s => format!("{:.1} h", s / 3600.0),
    }
}

pub(super) fn count(corpus: &Corpus, o: &Options) -> ExitCode {
    let mut groups: BTreeMap<String, Estimate> = BTreeMap::new();
    let mut all = Estimate::default();
    let line = |name: &str, e: &Estimate| {
        println!(
            "{:>10}  {:>8}  {:>9}  {name}",
            e.cases,
            time(e.ms),
            size(e.run)
        );
    };
    println!("{:>10}  {:>8}  {:>9}", "cases", "one core", "run's disk");
    let measured = measured(corpus);
    for picked in select(corpus, o) {
        let found = estimate(corpus, &picked, &measured);
        line(&picked.file.name, &found);
        let group = group(&picked.file.id).to_string();
        *groups.entry(group).or_default() += found;
        all += found;
    }
    for (group, found) in &groups {
        line(&format!("{group}/"), found);
    }
    line("all", &all);
    let jobs = o.jobs();
    println!(
        "about {} with --jobs {jobs}; export would write {}",
        time(all.ms / jobs as u64),
        size(all.dataset)
    );
    if !measured.is_empty() {
        let groups: Vec<&str> = measured.keys().map(String::as_str).collect();
        println!("times as measured in runs before: {}", groups.join(", "));
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::tests::Temp;
    use crate::output::Shards;
    use crate::run::options;

    #[test]
    fn a_file_is_counted_without_making_its_cases() {
        let t = Temp::new("count");
        t.write("tests/project.toml", "[package]\n");
        t.write(
            "tests/a/b/scale.matrix.toml",
            "item = \"b\"\nstages = \"check, run\"\nbudget_ms = \"{n.ms}\"\nticks = \"60\"\n\
             trace = \"10\"\ntemplate = \"trace(1)\"\n[axes]\n\
             n = [{ name = \"1\", ms = \"1000\" }, { name = \"9\", ms = \"9000\" }]\n\
             seed = { range = [0, 1000000] }\n",
        );
        let corpus = Corpus::open(&t.0.join("tests"), &Default::default()).unwrap();
        let picked = select(&corpus, &options(&["a"]).unwrap());
        let all = estimate(&corpus, &picked[0], &BTreeMap::new());
        assert_eq!(all.cases, 2_000_000);
        assert_eq!(all.ms, 1_000_000 * (1_200 + 9_200));
        // Every tenth of 60 ticks, one line each, and the result itself.
        let case = picked[0].file.get(&corpus, 0);
        assert_eq!(one(&case).run, 2 * case.id.len() as u64 + 250 + 7 * 70);
    }

    #[test]
    fn a_group_that_ran_before_gives_its_own_time() {
        let t = Temp::new("measured");
        let corpus = Corpus {
            output: Some(t.0.clone()),
            ..Corpus::default()
        };
        let mut lines = Shards::new(t.0.join("results"), 100);
        for (id, status, ms) in [
            ("a/b/c", "PASS", 1_000),
            ("a/b/d#seed=1", "FAIL", 3_000),
            ("a/b/e", "SKIPPED", 1),
            ("z/b/c", "PASS", 5),
        ] {
            let line = format!("{{\"id\": \"{id}\", \"status\": \"{status}\", \"ms\": {ms}}}");
            lines.add(id, &line).unwrap();
        }
        let found = measured(&corpus);
        assert_eq!(
            found,
            BTreeMap::from([("a".into(), 2_000), ("z".into(), 5)])
        );
        assert!(measured(&Corpus::default()).is_empty());
    }

    #[test]
    fn times_are_read_in_one_unit() {
        for (ms, text) in [(1_400, "1 s"), (600_000, "10 min"), (9_000_000, "2.5 h")] {
            assert_eq!(time(ms), text);
        }
    }
}
