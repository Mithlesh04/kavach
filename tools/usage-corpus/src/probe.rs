// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a case's runs print for the runner and not for `expect output`
//! (docs/architecture/usage-tests.md, "Traces and hashes"): `trace <tick>
//! <id> <values…>` lines, kept for the dataset, and hash lines, `<name>
//! Bytes(<16 hex digits>)`, which the checks `same-twice` and
//! `same-on-every-machine` compare; and the check `within-budget`, from
//! how long the program took.

use super::output::sum;
use super::proc::Ran;
use super::runcase::RunCase;
use super::stages::Stage;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

/// The checks a matrix's `check` may name: format.md's, then the three
/// this module makes.
pub(super) const CHECKS: [&str; 7] = [
    "engines-agree",
    "same-every-core-count",
    "ends-in-time",
    "same-every-repeat",
    "same-twice",
    "same-on-every-machine",
    "within-budget",
];

/// One run of a case's program.
#[derive(Debug)]
struct Seen {
    stage: &'static str,
    hashes: Vec<String>,
    took: Duration,
}

/// What a case's runs showed, in order.
#[derive(Debug, Default)]
pub(super) struct Notes {
    seen: Mutex<Vec<Seen>>,
    /// The kept trace lines of the first run that printed any.
    trace: Mutex<Vec<String>>,
}

/// `trace <tick> …`: the tick.
fn tick(line: &str) -> Option<u64> {
    let rest = line.strip_prefix("trace ")?;
    rest.split(' ').next()?.parse().ok()
}

/// `<name> Bytes(<16 hex digits>)`: the name.
fn hash_name(line: &str) -> Option<&str> {
    let (name, digits) = line.strip_suffix(')')?.rsplit_once(" Bytes(")?;
    let hex = digits.len() == 16 && digits.bytes().all(|b| b.is_ascii_hexdigit());
    hex.then_some(name)
}

impl RunCase {
    /// Whether a printed line is the runner's, not the expected output's:
    /// only in a corpus outside this repository, and never a line the
    /// case expects.
    pub(super) fn leaves_out(&self, line: &str) -> bool {
        self.probe
            && (tick(line).is_some() || hash_name(line).is_some())
            && !self.expect.output.iter().any(|want| want == line)
    }

    /// A run as it is compared: without the lines `leaves_out` names.
    pub(super) fn compared(&self, ran: &Ran) -> Ran {
        let kept = ran.stdout.lines().filter(|line| !self.leaves_out(line));
        Ran {
            stdout: kept.map(|line| format!("{line}\n")).collect(),
            stderr: ran.stderr.clone(),
            code: ran.code,
            timed_out: ran.timed_out,
        }
    }

    /// Notes what a program of the case printed, when it was a run of the
    /// case itself: `kavach run`, `kavach test` or a program built.
    pub(super) fn note(
        &self,
        program: &Path,
        kavach: &Path,
        args: &[String],
        ran: (&Ran, Duration),
    ) {
        let name = program.file_stem().unwrap_or_default().to_string_lossy();
        let stage = match args.first().map(String::as_str) {
            Some("run") if program == kavach => "run",
            Some("test") if program == kavach => "test",
            _ if program == kavach => return,
            _ if name == "program-release" => "release",
            _ if name == "program" => "build",
            _ => return,
        };
        let (ran, took) = ran;
        if !self.probe || ran.timed_out {
            return;
        }
        let lines = || ran.stdout.lines().map(str::trim);
        let hashes = lines().filter(|l| hash_name(l).is_some());
        let seen = Seen {
            stage,
            hashes: hashes.map(str::to_string).collect(),
            took,
        };
        (self.notes.seen.lock().unwrap_or_else(|e| e.into_inner())).push(seen);
        let mut trace = self.notes.trace.lock().unwrap_or_else(|e| e.into_inner());
        let every = match self.get("Trace") {
            "off" => return,
            n => n.parse().unwrap_or(1).max(1),
        };
        if trace.is_empty() {
            let kept = lines().filter(|l| tick(l).is_some_and(|t| t % every == 0));
            trace.extend(kept.map(str::to_string));
        }
    }

    /// The trace lines the case keeps, taken out.
    pub(super) fn take_trace(&self) -> Vec<String> {
        std::mem::take(&mut *self.notes.trace.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// The sum of the case's hash lines, when it checks them against
    /// other machines.
    pub(super) fn hash_sum(&self) -> Option<String> {
        let asked = self
            .list("Check")
            .iter()
            .any(|c| c == "same-on-every-machine");
        let seen = self.notes.seen.lock().unwrap_or_else(|e| e.into_inner());
        let hashes = &seen.first()?.hashes;
        (asked && !hashes.is_empty()).then(|| sum(hashes.join("\n").as_bytes())[..16].to_string())
    }
}

/// The checks of this module the case asks for, each as a stage.
/// `reference`: this is the machine `budget_ms` is written for.
pub(super) fn checks(case: &RunCase, reference: bool) -> Vec<(String, Stage)> {
    let seen = case.notes.seen.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    for name in case.list("Check") {
        let result = match name.as_str() {
            "same-twice" | "same-on-every-machine" | "within-budget" if seen.is_empty() => {
                Stage::Skip("the program didn't run".into())
            }
            "same-twice" => judged(same_twice(&seen)),
            "same-on-every-machine" => judged(same_everywhere(&seen)),
            "within-budget" if !reference => {
                Stage::Skip("only on the reference machine: --reference".into())
            }
            "within-budget" => judged(within_budget(&seen, case.get("Budget-ms"))),
            _ => continue,
        };
        out.push((name, result));
    }
    out
}

fn judged(wrong: Option<String>) -> Stage {
    wrong.map_or(Stage::Pass, Stage::Fail)
}

/// The scene ran twice in one program: each name's hash lines are the
/// same in the first half as in the second (a program that compared the
/// two itself prints one). And the program, run again, prints them again.
fn same_twice(seen: &[Seen]) -> Option<String> {
    for run in seen {
        let mut names: Vec<&str> = run.hashes.iter().filter_map(|l| hash_name(l)).collect();
        names.sort_unstable();
        names.dedup();
        if names.is_empty() {
            return Some(format!("{} printed no hash line", run.stage));
        }
        for name in names {
            let lines = run.hashes.iter().filter(|l| hash_name(l) == Some(name));
            let lines: Vec<&String> = lines.collect();
            let (first, second) = lines.split_at(lines.len() / 2);
            if lines.len() > 1 && first != second {
                return Some(format!(
                    "{}: the two scenes gave different hash lines for `{name}`",
                    run.stage
                ));
            }
        }
        let before = seen.iter().find(|r| r.stage == run.stage);
        if before.is_some_and(|r| r.hashes != run.hashes) {
            return Some(format!("{} run twice gave different hash lines", run.stage));
        }
    }
    None
}

/// Every engine on this machine prints the same hash lines; other
/// machines are compared by `machines` (`machines.rs`).
fn same_everywhere(seen: &[Seen]) -> Option<String> {
    let first = &seen[0];
    if first.hashes.is_empty() {
        return Some(format!("{} printed no hash line", first.stage));
    }
    let other = seen.iter().find(|r| r.hashes != first.hashes)?;
    Some(format!(
        "{} and {} gave different hash lines",
        first.stage, other.stage
    ))
}

/// The quickest run of the fastest engine that ran: `release`, else
/// `build`, else the interpreter's, whose time holds the compiler's too.
fn within_budget(seen: &[Seen], budget: &str) -> Option<String> {
    let Ok(budget) = budget.parse::<u64>() else {
        return Some("no `budget_ms` that is a whole number".into());
    };
    let order = ["release", "build", "run", "test"];
    let stage = order.iter().find(|s| seen.iter().any(|r| r.stage == **s))?;
    let runs = seen.iter().filter(|r| r.stage == *stage);
    let took = runs.map(|r| r.took).min()?;
    (took > Duration::from_millis(budget))
        .then(|| format!("{stage} took {} ms, over {budget} ms", took.as_millis()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(headers: &str) -> RunCase {
        let text = format!("// Item: x\n{headers}// expect output: ok\n\nfn main() {{}}\n");
        let mut case = crate::runcase::parse("a/b/c", "x", &text, true);
        case.probe = true;
        case
    }

    fn run(case: &RunCase, stage: &str, stdout: &str, ms: u64) {
        let ran = Ran {
            stdout: stdout.into(),
            stderr: String::new(),
            code: Some(0),
            timed_out: false,
        };
        let kavach = Path::new("kavach");
        let (program, args) = match stage {
            "run" | "test" => (kavach, vec![stage.to_string()]),
            program => (Path::new(program), Vec::new()),
        };
        case.note(program, kavach, &args, (&ran, Duration::from_millis(ms)));
    }

    /// `name` passes, or the reason it doesn't.
    fn check(case: &RunCase, name: &str, reference: bool) -> String {
        let found = checks(case, reference).into_iter().find(|(n, _)| n == name);
        match found.map(|(_, s)| s) {
            Some(Stage::Pass) => "pass".into(),
            Some(Stage::Fail(why)) => why,
            Some(Stage::Skip(why)) => format!("skip: {why}"),
            None => "none".into(),
        }
    }

    const A: &str = "world Bytes(00112233aabbccdd)\n";
    const B: &str = "world Bytes(00112233aabbccde)\n";

    #[test]
    fn traces_and_hashes_are_left_out_of_the_output() {
        let mut c = case("");
        for (line, out) in [
            ("trace 3 1 0.5 1.5", true),
            ("trace the car", false),
            ("traces 3", false),
            ("world Bytes(00112233aabbccdd)", true),
            ("world Bytes(0011)", false),
            ("world Bytes(00112233aabbccdg)", false),
            ("ok", false),
        ] {
            assert_eq!(c.leaves_out(line), out, "{line}");
        }
        // A line the case expects is compared, and so is every line of
        // this repository's own cases.
        c.expect.output.push("trace 3 1".into());
        assert!(!c.leaves_out("trace 3 1"));
        c.probe = false;
        assert!(!c.leaves_out("trace 4 1"));
    }

    #[test]
    fn the_trace_header_thins_the_lines() {
        let printed = "trace 0 1 a\ntrace 1 1 b\nok\ntrace 2 1 c\ntrace 4 1 d\n";
        for (header, kept) in [
            (
                "",
                vec!["trace 0 1 a", "trace 1 1 b", "trace 2 1 c", "trace 4 1 d"],
            ),
            (
                "// Trace: 2\n",
                vec!["trace 0 1 a", "trace 2 1 c", "trace 4 1 d"],
            ),
            ("// Trace: off\n", vec![]),
        ] {
            let c = case(header);
            run(&c, "run", printed, 1);
            // A second engine's lines are the same: kept once.
            run(&c, "program", printed, 1);
            assert_eq!(c.take_trace(), kept, "{header}");
        }
    }

    #[test]
    fn same_twice_compares_the_two_scenes_and_the_two_runs() {
        let one = |runs: &[(&str, String)]| {
            let c = case("// Check: same-twice\n");
            for (stage, printed) in runs {
                run(&c, stage, printed, 1);
            }
            check(&c, "same-twice", false)
        };
        assert_eq!(one(&[("run", A.repeat(2)), ("run", A.repeat(2))]), "pass");
        assert_eq!(one(&[("test", A.into())]), "pass");
        assert!(one(&[("run", format!("{A}{B}"))]).contains("two scenes"));
        assert!(one(&[("run", A.repeat(3))]).contains("two scenes"));
        assert!(one(&[("run", A.into()), ("run", B.into())]).contains("run twice"));
        assert!(one(&[("run", "ok\n".into())]).contains("no hash line"));
        assert!(one(&[]).starts_with("skip"));
    }

    #[test]
    fn same_on_every_machine_compares_the_engines_and_gives_a_sum() {
        let c = case("// Check: same-twice, same-on-every-machine\n");
        run(&c, "run", A, 1);
        run(&c, "program", A, 1);
        assert_eq!(check(&c, "same-on-every-machine", false), "pass");
        let sum = c.hash_sum().unwrap();
        assert_eq!(sum.len(), 16);
        run(&c, "program-release", B, 1);
        assert!(check(&c, "same-on-every-machine", false).contains("run and release"));
        // Not asked: no sum.
        let c = case("");
        run(&c, "run", A, 1);
        assert_eq!(c.hash_sum(), None);
    }

    #[test]
    fn the_budget_counts_only_on_the_reference_machine() {
        let c = case("// Check: within-budget\n// Budget-ms: 100\n");
        run(&c, "run", "ok\n", 900);
        assert!(check(&c, "within-budget", true).contains("run took 900 ms, over 100 ms"));
        // Native code is what the budget is for, its quickest run.
        run(&c, "program", "ok\n", 120);
        run(&c, "program", "ok\n", 80);
        assert_eq!(check(&c, "within-budget", true), "pass");
        assert!(check(&c, "within-budget", false).contains("--reference"));
        let c = case("// Check: within-budget\n");
        run(&c, "run", "ok\n", 1);
        assert!(check(&c, "within-budget", true).contains("no `budget_ms`"));
    }
}
