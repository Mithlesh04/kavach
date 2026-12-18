// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A durable agent's handler that sends an event to another agent, stopped
//! before, during and after the send (spec 8.5, decision 0314): after the
//! restart the same send finds its event, in either engine, and the other
//! agent never handles a second one. `durable_stops.rs` does it at random.

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const PROGRAM: &str = "use std.agents
use std.cli
use std.fs

type PayError = Declined | TooMuch(limit: Int) | Denied(reason: String)

fn point(name: String) uses Env {
    if cli.args().contains(`stop {name}`) {
        cli.exit(3)
    }
}

capability Pay {
    fn refund(n: Int) -> String ! PayError uses Fs, Env {
        point(`before {n}`)
        fs.append_text(\"ledger\", `{agents.call_key() ?? \"none\"} {n}\\n`) catch _ => {}
        point(`after {n}`)
        `r{n}`
    }
}

capability Result {
    fn put(text: String) ! PayError uses Fs, Env {
        point(\"sent\")
        fs.append_text(\"result\", `{text}\\n`) catch _ => {}
    }
}

agent Clerk {
    can Pay
    approve Pay.refund when n >= 100 by \"finance\" within 1.hours

    on refund(n: Int) -> String ! PayError {
        const said = try Pay.refund(n)
        if n == 13 {
            panic(\"unlucky\")
        }
        if n == 50 {
            fail PayError.TooMuch(limit: 40)
        }
        said
    }
}

agent Helper {
    settings AgentSettings(journal: false)
    can Pay

    on refund(n: Int) -> String ! PayError {
        try Pay.refund(n)
    }
}

fn _send(n: Int) -> String uses Pay {
    Clerk.start().refund(n) catch e => match e {
        PayError.TooMuch(limit) => `over {limit}`,
        _ => `{e}`,
    }
}

agent Desk {
    can Pay, Result

    on one(n: Int) ! Error {
        try Result.put(_send(n))
    }

    on two(n: Int) ! Error {
        const a = spawn _send(n)
        const b = spawn _send(n)
        try Result.put(`{try a.wait()} {try b.wait()}`)
    }

    on helped(n: Int) ! Error {
        try Result.put(try Helper.start().refund(n))
    }
}

fn main() ! Error {
    const bot = Desk.start()
    print(\"started\")
    const n = Int(cli.args()[1]) catch _ => 0
    match cli.args()[0] {
        \"one\" => try bot.one(n),
        \"two\" => try bot.two(n),
        \"helped\" => try bot.helped(n),
        _ => {}
    }
}
";

/// The engine before the stop, and the one after it.
const ENGINES: [[bool; 2]; 4] = [[false, false], [true, true], [false, true], [true, false]];

struct Shop(PathBuf);

impl Shop {
    fn new(name: &str) -> Shop {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-sends-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"shop\"\n").unwrap();
        std::fs::write(dir.join("src/main.kav"), PROGRAM).unwrap();
        Shop(dir)
    }

    fn command(&self, native: bool, args: &[&str]) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.current_dir(&self.0).arg("run");
        if native {
            cmd.arg("--native");
        }
        cmd.arg("src/main.kav").args(args);
        cmd
    }

    /// Runs the program to its end: its exit code and its errors.
    fn run(&self, native: bool, args: &[&str]) -> (Option<i32>, String) {
        let out = self.command(native, args).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        (out.status.code(), said)
    }

    fn fresh(&self) {
        let _ = std::fs::remove_dir_all(self.0.join("agents"));
        for f in ["ledger", "result"] {
            let _ = std::fs::remove_file(self.0.join(f));
        }
    }

    fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.0.join(file)).unwrap_or_default()
    }

    /// The payments as a service that drops a repeated key sees them.
    fn paid(&self) -> Vec<String> {
        let ledger = self.read("ledger");
        ledger
            .lines()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    fn change(&self, file: &str, change: impl Fn(&str) -> String) {
        let text = self.read(file);
        let changed = change(&text);
        assert_ne!(text, changed, "{file}");
        std::fs::write(self.0.join(file), changed).unwrap();
    }
}

impl Drop for Shop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_send_made_again_finds_its_event() {
    let shop = Shop::new("found");
    for [first, then] in ENGINES {
        for (what, n, stop, result, paid) in [
            ("one", "5", "before 5", "r5", "Clerk-1-1 5"),
            ("one", "5", "after 5", "r5", "Clerk-1-1 5"),
            ("one", "5", "sent", "r5", "Clerk-1-1 5"),
            ("one", "50", "after 50", "over 40", "Clerk-1-1 50"),
            ("one", "50", "sent", "over 40", "Clerk-1-1 50"),
            ("two", "5", "before 5", "r5 r5", "Clerk-1-1 5,Clerk-2-1 5"),
            ("two", "5", "after 5", "r5 r5", "Clerk-1-1 5,Clerk-2-1 5"),
            ("two", "5", "sent", "r5 r5", "Clerk-1-1 5,Clerk-2-1 5"),
            ("helped", "5", "before 5", "r5", "none 5"),
        ] {
            let case = format!("{what} {n}, stop {stop}, {first} then {then}");
            shop.fresh();
            let (code, said) = shop.run(first, &[what, n, &format!("stop {stop}")]);
            assert_eq!(code, Some(3), "{case}: {said}");
            // Twice: what the first restart did is kept.
            for _ in 0..2 {
                let (code, said) = shop.run(then, &["none", "0"]);
                // An event run again has nobody to tell of its error.
                let more = (said.lines()).find(|l| !l.starts_with("error in an event run"));
                assert_eq!((code, more), (Some(0), None), "{case}");
                assert_eq!(shop.read("result"), format!("{result}\n"), "{case}");
                assert_eq!(shop.paid().join(","), paid, "{case}");
            }
        }
    }
}

/// The receiver's events go once their sender has ended, and no sooner.
#[test]
fn the_receiver_keeps_an_event_while_its_sender_may_ask() {
    let shop = Shop::new("kept");
    for native in [false, true] {
        shop.fresh();
        shop.run(native, &["one", "5", "stop sent"]);
        let journal = || shop.read("agents/Clerk/journal");
        assert!(journal().contains("\"done\":1"), "{}", journal());
        shop.run(native, &["none", "0"]);
        shop.run(native, &["one", "6"]);
        let events = |n: &str| journal().contains(&format!("\"event\":{n}"));
        assert!(!events("1") && events("2"), "{}", journal());
    }
}

#[test]
fn a_panic_in_the_receiver_stays_the_sends_error() {
    let shop = Shop::new("panicked");
    for [first, then] in ENGINES {
        let case = format!("{first} then {then}");
        for stop in ["after 13", "sent"] {
            shop.fresh();
            let (code, said) = shop.run(first, &["one", "13", &format!("stop {stop}")]);
            assert_eq!(code, Some(3), "{case}: {said}");
            let (code, _) = shop.run(then, &["none", "0"]);
            assert_eq!(code, Some(0), "{case}");
            let result = shop.read("result");
            assert!(
                result.starts_with("panicked: unlucky at "),
                "{case}: {result}"
            );
            assert_eq!(result.lines().count(), 1, "{case}: {result}");
            assert_eq!(shop.paid(), ["Clerk-1-1 13"], "{case}");
        }
    }
}

/// The send waits for the event that waits for a person: one request, one
/// payment, and `start` doesn't wait.
#[test]
fn a_send_joins_its_event_that_waits_for_a_person() {
    let shop = Shop::new("approval");
    let kavach = |words: &[&str]| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        let out = cmd.args(words).current_dir(&shop.0).output().unwrap();
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    for [first, then] in ENGINES {
        let case = format!("{first} then {then}");
        shop.fresh();
        let start = |native, args: &[&str]| {
            let mut cmd = shop.command(native, args);
            cmd.stdin(Stdio::null()).stdout(Stdio::piped());
            cmd.stderr(Stdio::piped()).spawn().unwrap()
        };
        let mut child = start(first, &["one", "100"]);
        let mut line = String::new();
        let mut said = BufReader::new(child.stderr.as_mut().unwrap());
        said.read_line(&mut line).unwrap();
        let id = line.split("(request ").nth(1).expect(&line);
        let id = id.split(')').next().unwrap().to_string();
        child.kill().unwrap();
        child.wait().unwrap();
        // The same event of `Desk` again: it joins the one that waits.
        let mut child = start(then, &["one", "100"]);
        let mut line = String::new();
        let mut said = BufReader::new(child.stdout.as_mut().unwrap());
        said.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "started", "{case}");
        let listed = kavach(&["approvals"]);
        assert_eq!(listed.lines().count(), 1, "{case}: {listed}");
        assert!(listed.starts_with(&id), "{case}: {listed}");
        kavach(&["approve", &id, "--as", "anna"]);
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{case}: {out:?}");
        assert_eq!(shop.read("result"), "r100\n", "{case}");
        assert_eq!(shop.paid(), ["Clerk-1-1 100"], "{case}");
    }
}

/// Nobody can tell how the send ended, or it isn't the same send: the
/// sender's event stops and nothing more is paid.
#[test]
fn a_send_that_cant_be_found_stops_the_event() {
    let shop = Shop::new("stops");
    let clerk = "agents/Clerk/journal";
    let desk = "agents/Desk/journal";
    type Change<'a> = &'a dyn Fn();
    let other_arguments = || {
        shop.change("src/main.kav", |t| {
            t.replace("Result.put(_send(n))", "Result.put(_send(n + 1))")
        });
    };
    let deleted = || std::fs::remove_file(shop.0.join(clerk)).unwrap();
    let started_often = || shop.change(clerk, |t| format!("{t}{{\"again\":1}}\n{{\"again\":1}}\n"));
    // As 1.0.1 left it: nothing about the send.
    let before_notes = || {
        shop.change(desk, |t| {
            let lines = t.lines().filter(|l| !l.contains("Clerk.refund"));
            let lines = lines.map(|l| l.replace(",\"sends\":true", "") + "\n");
            lines.collect()
        });
    };
    let cases: [(&str, &str, Change, &str, usize); 6] = [
        (
            "one",
            "before 5",
            &other_arguments,
            "has another handler or other arguments",
            1,
        ),
        (
            "one",
            "sent",
            &other_arguments,
            "has another handler or other arguments",
            1,
        ),
        (
            "one",
            "sent",
            &deleted,
            "the journal of Clerk has no event",
            1,
        ),
        (
            "one",
            "before 5",
            &started_often,
            "event #1 of Clerk was set aside",
            0,
        ),
        (
            "one",
            "sent",
            &before_notes,
            "it began with Kavach 1.0.1 or older",
            1,
        ),
        (
            "helped",
            "sent",
            &|| {},
            "keeps no journal that says how",
            1,
        ),
    ];
    for [first, then] in ENGINES {
        for (what, stop, change, why, paid) in &cases {
            let case = format!("{what}, stop {stop}, {first} then {then}: {why}");
            shop.fresh();
            std::fs::write(shop.0.join("src/main.kav"), PROGRAM).unwrap();
            let (code, said) = shop.run(first, &[what, "5", &format!("stop {stop}")]);
            assert_eq!(code, Some(3), "{case}: {said}");
            change();
            let (_, said) = shop.run(then, &["none", "0"]);
            assert!(said.contains(why), "{case}: {said}");
            assert!(said.contains("event #1 can't go on"), "{case}: {said}");
            assert_eq!(shop.read("result"), "", "{case}");
            assert_eq!(shop.paid().len(), *paid, "{case}");
        }
    }
}
