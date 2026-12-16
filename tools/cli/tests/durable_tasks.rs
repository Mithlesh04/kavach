// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Durable agents whose handlers make capability calls in tasks (spec
//! 8.5): an event with such a call in its journal doesn't run again after
//! a crash, as one call could get another's outcome. It is set aside at
//! the next start, which says so. Either engine reads what the other left.

use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = "use std.cli
use std.time

type PayError = Declined | Denied(reason: String)

capability Pay {
    fn refund(order: Int, wait: Int) -> String ! PayError uses Clock {
        time.sleep(wait.ms)
        print(`pay {order}`)
        `r{order}`
    }
}

capability Stop {
    fn at(place: String) ! PayError uses Env {
        if cli.args().contains(place) {
            cli.exit(3)
        }
    }
}

agent Desk {
    settings AgentSettings(audit: Audit(file: \"audit.log\"))
    can Pay, Stop, Console

    on both() ! Error {
        const a = SPAWN Pay.refund(1, 400)
        const b = SPAWN Pay.refund(2, 50)
        try Stop.at(\"before\")
        const second = try b.wait()
        try Stop.at(\"between\")
        const first = try a.wait()
        try Stop.at(\"after\")
        print(`{first} {second}`)
    }

    on one(order: Int) ! Error {
        const r = try Pay.refund(order, 1)
        try Stop.at(\"after\")
        print(r)
    }
}

fn main() ! Error {
    const bot = Desk.start()
    const args = cli.args()
    if args.contains(\"both\") {
        try bot.both()
    }
    if args.contains(\"one\") {
        try bot.one(7)
    }
    print(\"started\")
}
";

const SAID: &str = "event #1 of Desk made calls in parallel tasks, and the program stopped before it ended: it can't go on by itself, so check what was done (spec 8.5)";

fn project(name: &str, spawn: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-tasks-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"desk\"\n").unwrap();
    std::fs::write(dir.join("src/main.kav"), PROGRAM.replace("SPAWN", spawn)).unwrap();
    dir
}

/// The program's output, errors and exit code.
fn run(dir: &Path, native: bool, args: &[&str]) -> (String, String, Option<i32>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.current_dir(dir).arg("run");
    if native {
        cmd.arg("--native");
    }
    let out = cmd.arg("src/main.kav").args(args).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (text(&out.stdout), text(&out.stderr), out.status.code())
}

const ENGINES: [(bool, bool); 4] = [(false, false), (true, true), (false, true), (true, false)];

/// Stopped after both calls ended, or after one: no call runs again, none
/// gets another's outcome, and the next starts say nothing more of it.
#[test]
fn an_event_with_calls_in_tasks_is_set_aside() {
    for spawn in ["spawn", "spawn cores"] {
        for (first, then) in ENGINES {
            for (place, paid) in [("after", "pay 2\npay 1\n"), ("between", "pay 2\n")] {
                let case = format!("{spawn} {first} {then} {place}");
                let dir = project(&case.replace(' ', "-"), spawn);
                let (out, _, code) = run(&dir, first, &["both", place]);
                assert_eq!((out.as_str(), code), (paid, Some(3)), "{case}");
                let (out, err, code) = run(&dir, then, &[]);
                assert_eq!(
                    (out.as_str(), code),
                    ("started\n", Some(0)),
                    "{case}: {err}"
                );
                assert_eq!(err.matches(SAID).count(), 1, "{case}: {err}");
                let audit = std::fs::read_to_string(dir.join("audit.log")).unwrap();
                let line = "set aside: event #1 of both (made calls in parallel tasks";
                assert!(audit.contains(line), "{case}: {audit}");
                for _ in 0..2 {
                    let (out, err, _) = run(&dir, then, &[]);
                    assert_eq!((out.as_str(), err.as_str()), ("started\n", ""), "{case}");
                }
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }
}

/// Stopped before any call in a task ended, the event runs again from its
/// start; so does one whose handler made its calls itself.
#[test]
fn other_events_go_on() {
    for (first, then) in ENGINES {
        let dir = project(&format!("on-{first}-{then}"), "spawn");
        let (out, _, code) = run(&dir, first, &["both", "before"]);
        assert_eq!((out.as_str(), code), ("", Some(3)));
        let (out, err, _) = run(&dir, then, &[]);
        assert_eq!(out, "pay 2\npay 1\nr1 r2\nstarted\n", "{err}");
        let (out, _, code) = run(&dir, first, &["one", "after"]);
        assert_eq!((out.as_str(), code), ("pay 7\n", Some(3)));
        let (out, err, _) = run(&dir, then, &[]);
        assert_eq!(out, "r7\nstarted\n", "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
