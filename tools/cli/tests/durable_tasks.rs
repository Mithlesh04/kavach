// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Durable agents whose handlers make capability calls in tasks (spec
//! 8.5, decision 0312): after a crash the event goes on, and each call
//! that ended gets its own outcome, though they ended in another order
//! than they began. Code that asks for something else stops the event.
//! Either engine goes on with what the other left.

use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = "use std.cli
use std.random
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
    can Pay, Stop, Console, Random

    on both() ! Error {
        const a = SPAWN Pay.refund(1, 1500)
        const b = SPAWN Pay.refund(2, 50)
        try Stop.at(\"before\")
        const second = try b.wait()
        try Stop.at(\"between\")
        const first = try a.wait()
        try Stop.at(\"after\")
        print(`{first} {second}`)
    }

    on drawn() ! Error {
        const a = SPAWN Pay.refund(random.int(1, 1_000_000_000), 1)
        const got = a.wait() catch _ => \"caught\"
        try Stop.at(\"after\")
        print(got)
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
    if args.contains(\"drawn\") {
        try bot.drawn()
    }
    if args.contains(\"one\") {
        try bot.one(7)
    }
    print(\"started\")
}
";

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

/// Stopped after both calls ended, or after the second one: only a call
/// with no outcome runs again, and each has its own.
#[test]
fn an_event_with_calls_in_tasks_goes_on() {
    for spawn in ["spawn", "spawn cores"] {
        for (first, then) in ENGINES {
            let after = ("after", "pay 2\npay 1\n", "r1 r2\nstarted\n");
            let between = ("between", "pay 2\n", "pay 1\nr1 r2\nstarted\n");
            for (place, paid, rest) in [after, between] {
                let case = format!("{spawn} {first} {then} {place}");
                let dir = project(&case.replace(' ', "-"), spawn);
                let (out, _, code) = run(&dir, first, &["both", place]);
                assert_eq!((out.as_str(), code), (paid, Some(3)), "{case}");
                let (out, err, code) = run(&dir, then, &[]);
                let ended = (out.as_str(), err.as_str(), code);
                assert_eq!(ended, (rest, "", Some(0)), "{case}");
                let (out, err, _) = run(&dir, then, &[]);
                assert_eq!((out.as_str(), err.as_str()), ("started\n", ""), "{case}");
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }
}

/// A random argument is another one in the second run: the call isn't made
/// again, the event stops although the task's error is caught, and the
/// message says what to do. After three starts it is set aside.
#[test]
fn other_arguments_stop_the_event() {
    for (first, then) in ENGINES {
        let dir = project(&format!("drawn-{first}-{then}"), "spawn");
        let (out, _, code) = run(&dir, first, &["drawn", "after"]);
        assert!(out.starts_with("pay ") && code == Some(3), "{out}");
        for _ in 0..2 {
            let (out, err, _) = run(&dir, then, &[]);
            assert_eq!(out, "started\n", "{err}");
            assert!(err.contains("event #1 can't go on: `Pay.refund` is called with other arguments than before the stop"), "{err}");
            assert!(err.contains("make random values"), "{err}");
        }
        let (out, err, _) = run(&dir, then, &[]);
        assert_eq!((out.as_str(), err.as_str()), ("started\n", ""));
        let audit = std::fs::read_to_string(dir.join("audit.log")).unwrap();
        assert!(audit.contains("panicked: event #1 can't go on"), "{audit}");
        assert!(
            audit.contains("set aside: event #1 of drawn (started 3 times"),
            "{audit}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A journal of Kavach 1.0.0 doesn't say which call an outcome is for: the
/// event is set aside, and the start says so.
#[test]
fn an_event_of_1_0_0_is_set_aside() {
    for native in [false, true] {
        let dir = project(&format!("old-{native}"), "spawn");
        let journal = "{\"event\":1,\"handler\":\"both\",\"args\":[]}\n{\"of\":1,\"call\":\"Pay.refund\",\"ok\":\"r2\",\"task\":true}\n";
        std::fs::create_dir_all(dir.join("agents/Desk")).unwrap();
        std::fs::write(dir.join("agents/Desk/journal"), journal).unwrap();
        let (out, err, _) = run(&dir, native, &[]);
        assert_eq!(out, "started\n", "{err}");
        assert!(err.contains("event #1 of Desk can't go on after the stop, so check what was done: it made calls in tasks with Kavach 1.0.0"), "{err}");
        let audit = std::fs::read_to_string(dir.join("audit.log")).unwrap();
        assert!(
            audit.contains("set aside: event #1 of both (made calls in tasks"),
            "{audit}"
        );
        let _ = std::fs::remove_dir_all(&dir);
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
