// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A capability's error without `Denied` written (spec 8.2, decision
//! 0310) does exactly what the same program does with it written: each
//! conformance test that writes `Denied(reason: String)` in a union runs
//! both ways, in the interpreter, as native code, as a dry run and under
//! `kavach test`. And the files of a program may come in any order.

use std::path::{Path, PathBuf};
use std::process::Command;

const WRITTEN: &str = " | Denied(reason: String)";

/// The conformance tests whose capabilities' unions write the refusal,
/// in one file each, by name.
fn written() -> Vec<(String, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let mut found = Vec::new();
    for chapter in ["03-functions", "06-memory", "08-capabilities", "11-testing"] {
        let mut files: Vec<PathBuf> = (std::fs::read_dir(root.join(chapter)).unwrap())
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|x| x == "kav"))
            .collect();
        files.sort();
        for p in files {
            let src = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
            if src.contains("\ncapability ") && src.contains(WRITTEN) {
                let name = p.file_stem().unwrap().to_string_lossy().into_owned();
                found.push((name, src));
            }
        }
    }
    found
}

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-denied-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// What `kavach <args> main.kav` gives for `src`: the exit code, the
/// output, the errors and the audit log, with no times in it.
fn ran(name: &str, src: &str, args: &[&str]) -> String {
    let dir = folder(name);
    std::fs::write(dir.join("main.kav"), src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(&dir)
        .args(args)
        .arg("main.kav")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    let all = format!(
        "{:?}\n{}\n{}",
        out.status.code(),
        text(&out.stdout),
        text(&out.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
    // An audit entry's time differs from run to run.
    let untimed = |l: &str| match l.split_once("Z ") {
        Some((time, rest)) if time.len() == 19 && time.contains('T') => rest.to_string(),
        _ => l.to_string(),
    };
    all.lines().map(untimed).collect::<Vec<_>>().join("\n")
}

fn same_both_ways(args: &[&str]) {
    let mut wrong = Vec::new();
    let all = written();
    assert!(all.len() > 15, "only {} tests found", all.len());
    for (name, src) in &all {
        let short = src.replace(WRITTEN, "");
        let kind = args.concat();
        let a = ran(&format!("{name}{kind}-a"), src, args);
        let b = ran(&format!("{name}{kind}-b"), &short, args);
        if a != b {
            wrong.push(format!("{name}\n--- written:\n{a}\n--- left out:\n{b}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn interpreted_programs_do_the_same() {
    same_both_ways(&["run"]);
}

#[test]
fn native_programs_do_the_same() {
    same_both_ways(&["run", "--native"]);
}

#[test]
fn dry_runs_do_the_same() {
    same_both_ways(&["run", "--dry-run"]);
}

#[test]
fn generated_tests_do_the_same() {
    same_both_ways(&["test", "--seed", "4211"]);
}

/// An agent whose capability's methods declare no error: a limit and a
/// person refuse calls, and `Desk.stop` ends the program in the middle
/// of an event when it is told to.
const PLAIN: &str = r#"use std.cli

capability Mail {
    fn send(to: String, copies: Int)
    fn count(of: String) -> Int
}

capability Desk {
    fn stop()
}

type Outbox: Mail {
    fn send(self, to: String, copies: Int) {
        print(`sent {copies} to {to}`)
    }

    fn count(self, of: String) -> Int {
        of.len()
    }
}

type Switch: Desk {
    on: Bool

    fn stop(self) uses Console, Env {
        if self.on {
            cli.exit(3)
        }
    }
}

agent Bot {
    settings AgentSettings(mode: AgentMode.MODE, audit: Audit())

    can Mail.send, Mail.count, Desk.stop, Console

    limit Mail.send {
        copies <= 2
    }

    approve Mail.count when of == "secret" by "boss" within 1.seconds

    on welcome(to: String, copies: Int) -> String ! CapabilityError {
        const said = match Mail.send(to, copies) {
            ok(_) => "sent"
            err(CapabilityError.Denied(reason)) => `refused, {reason}`
        }
        const n = Mail.count("secret") catch e => {
            print(`no count: {e}`)
            0
        }
        try Desk.stop()
        `{said}; {n} and {try Mail.count(to)}`
    }
}

fn main() ! Error {
    const bot = Bot.start(Mail: Outbox(), Desk: Switch(on: cli.args().contains("crash")))
    print(try bot.welcome("anna", 1))
    print(try bot.welcome("liam", 5))
    Mail.send("omar", 1) catch e => print(e)
}
"#;

/// `PLAIN` in a project of its own, run with `args` after each other: what
/// it printed, and its audit log with no times in it.
fn plain(name: &str, mode: &str, runs: &[&[&str]]) -> String {
    let dir = folder(name);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
    std::fs::write(dir.join("src/main.kav"), PLAIN.replace("MODE", mode)).unwrap();
    let mut said = String::new();
    for args in runs {
        let (before, after): (Vec<&str>, Vec<&str>) = args
            .iter()
            .partition(|a| a.starts_with("--") || **a == "run");
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .current_dir(&dir)
            .args(before)
            .arg("src/main.kav")
            .args(after)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        said += &format!("exit {:?}\n", out.status.code());
        said += &String::from_utf8_lossy(&out.stdout);
        said += &String::from_utf8_lossy(&out.stderr);
    }
    let audit = std::fs::read_to_string(dir.join("agents/Bot/audit.log")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    for line in audit.lines() {
        said += line.split_once(' ').map_or(line, |(_, rest)| rest);
        said.push('\n');
    }
    said.replace("\r\n", "\n")
}

/// Both engines say the same, and it holds each of `parts`.
fn both_say(name: &str, mode: &str, runs: [&[&str]; 2], parts: &[&str]) {
    let interpreted = plain(&format!("{name}-i"), mode, &runs);
    let natively: Vec<Vec<&str>> = (runs.iter())
        .map(|r| [&["run", "--native"], &r[1..]].concat())
        .collect();
    let natively: Vec<&[&str]> = natively.iter().map(Vec::as_slice).collect();
    let native = plain(&format!("{name}-n"), mode, &natively);
    for part in parts {
        assert!(interpreted.contains(part), "no {part:?} in:\n{interpreted}");
        assert!(native.contains(part), "no {part:?} natively in:\n{native}");
    }
}

#[test]
fn a_method_with_no_error_is_refused_and_audited() {
    both_say(
        "enforce",
        "Enforce",
        [&["run"], &["run"]],
        &[
            "sent 1 to anna\n",
            "sent; 0 and 4\n",
            "no count: Denied(reason: \"not approved by boss",
            "refused, limit broken: copies <= 2; 0 and 4\n",
            "Denied(reason: \"no implementation of Mail\")\n",
            "denied: limit broken: copies <= 2",
            "denied: not approved by boss",
        ],
    );
}

#[test]
fn a_method_with_no_error_is_observed() {
    both_say(
        "observe",
        "Observe",
        [&["run"], &["run"]],
        &["sent 5 to liam\n", "sent; 6 and 4\n", "copies <= 2"],
    );
}

/// The first run ends in the middle of the second event, whose refusals
/// the second run takes from the journal.
#[test]
fn a_refusal_with_no_error_is_replayed() {
    both_say(
        "replay",
        "Enforce",
        [&["run", "crash"], &["run"]],
        &["exit Some(3)\n", "exit Some(0)\n", "sent; 0 and 4\n"],
    );
}

#[test]
fn a_dry_run_refuses_a_method_with_no_error() {
    let said = plain("dry", "Enforce", &[&["run", "--dry-run"]]);
    for part in [
        "exit Some(0)\n",
        "[dry run] Mail.send(to: \"anna\", copies: 1)",
        "Mail.send(to: \"liam\", copies: 5) refused: limit broken: copies <= 2",
    ] {
        assert!(said.contains(part), "no {part:?} in:\n{said}");
    }
    assert!(!said.contains("sent 1 to anna"), "{said}");
}

/// A generated test's fake refuses a call that declares no error, so a
/// caller that can't take it is found; one that handles it passes.
#[test]
fn a_fake_refuses_a_method_with_no_error() {
    let program = |handler: &str| {
        format!(
            "capability Mail {{\n    fn send(to: String)\n}}\n\nfn welcome(to: String) -> String uses Mail.send {{\n    Mail.send(to) catch e => {handler}\n    \"done\"\n}}\n"
        )
    };
    let found = ran("fake-a", &program("panic(`stopped: {e}`)"), &["test"]);
    assert!(found.contains("stopped: "), "{found}");
    let passed = ran("fake-b", &program("return `{e}`"), &["test"]);
    assert!(passed.starts_with("Some(0)"), "{passed}");
}
