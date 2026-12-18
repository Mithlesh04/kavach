// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent that a program starts twice is one agent (spec 8.8, decision
//! 0313): its limits count the calls of both handles, at any moment and
//! after a restart; an event runs once, whatever starts and stops; and a
//! call's key is no other call's.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const AGENT: &str = "use std.agents
use std.cli
use std.fs
use std.time

type PayError = Declined | Denied(reason: String)

fn point() uses Fs, Env {
    fs.append_text(\"points\", `x\\n`) catch _ => {}
    const seen = fs.read_text(\"points\") catch _ => \"\"
    const stop = Int(cli.args()[0]) catch _ => 0
    if stop > 0 and seen.lines().len() >= stop {
        cli.exit(3)
    }
}

capability Pay {
    fn refund(order: Int, amount: Int) -> String ! PayError uses Fs, Env, Clock {
        fs.append_text(\"under-way\", \"+\") catch _ => {}
        const wait = if order >= 100 { 300 } else { order % 4 * 3 }
        time.sleep(wait.ms)
        point()
        fs.append_text(\"ledger\", `{agents.call_key() ?? \"none\"} {order}\\n`) catch _ => {}
        point()
        fs.append_text(\"under-way\", \"-\") catch _ => {}
        `r{order}`
    }
}

agent Clerk {
    can Pay
    RULES
    on refund(order: Int, amount: Int) -> String ! Error {
        try Pay.refund(order, amount)
    }
}

fn _ask(c: Clerk, order: Int, amount: Int) -> Int {
    const r = c.refund(order, amount) catch _ => \"\"
    r.len().min(1)
}

";

fn project(name: &str, rules: &str, main: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-twice-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"twice\"\n").unwrap();
    let text = AGENT.replace("RULES", rules) + main;
    std::fs::write(dir.join("src/main.kav"), text).unwrap();
    dir
}

/// Runs the program of `dir`, stopped at step `args[0]` (0: never): what it printed, its errors and exit code.
fn run(dir: &Path, native: bool, args: &[&str]) -> (String, String, Option<i32>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.current_dir(dir).arg("run");
    if native {
        cmd.arg("--native");
    }
    let out = cmd.arg("src/main.kav").args(args).output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (text(&out.stdout), text(&out.stderr), out.status.code())
}

fn fresh(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir.join("agents"));
    for f in ["points", "ledger", "under-way"] {
        let _ = std::fs::remove_file(dir.join(f));
    }
}

/// The payments of the ledger, by key: no key stands for two orders.
fn ledger(dir: &Path, case: &str) -> BTreeMap<String, String> {
    let mut paid = BTreeMap::new();
    let text = std::fs::read_to_string(dir.join("ledger")).unwrap_or_default();
    for line in text.lines() {
        let (key, order) = line.split_once(' ').unwrap();
        let first = paid.entry(key.to_string()).or_insert(order.to_string());
        assert_eq!(first, order, "{case}: {key} stands for two payments");
    }
    paid
}

/// Two handles alive at once, calls one after the other: what the rule
/// allows in all, then nothing, in the next run too.
#[test]
fn both_handles_count_for_one_limit() {
    const MAIN: &str = "fn main() {
    const a = Clerk.start()
    const b = Clerk.start()
    let paid: [Int] = []
    for i in 0..3 {
        paid.push(_ask(a, i, 30))
        paid.push(_ask(b, i, 30))
    }
    const c = Clerk.start()
    paid.push(_ask(c, 9, 30))
    print(`{paid}`)
}
";
    for rule in ["sum(amount) <= 100 per day", "count <= 3 per day"] {
        let dir = project("limit", &format!("limit Pay.refund {{ {rule} }}"), MAIN);
        for native in [false, true] {
            fresh(&dir);
            let (out, err, _) = run(&dir, native, &["0"]);
            assert_eq!(out, "[1, 1, 1, 0, 0, 0, 0]\n", "{rule}, {native}: {err}");
            let (out, err, _) = run(&dir, !native, &["0"]);
            assert_eq!(out, "[0, 0, 0, 0, 0, 0, 0]\n", "{rule}, {native}: {err}");
            // With no project folder, for as long as the program runs.
            std::fs::rename(dir.join("kavach.toml"), dir.join("not.toml")).unwrap();
            let (out, err, _) = run(&dir, native, &["0"]);
            std::fs::rename(dir.join("not.toml"), dir.join("kavach.toml")).unwrap();
            assert_eq!(out, "[1, 1, 1, 0, 0, 0, 0]\n", "{rule}, {native}: {err}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// 40 calls at once through two handles, in tasks and on every core:
/// exactly 10 fit under the total, and never more than 3 are under way.
#[test]
fn a_limit_holds_for_calls_at_the_same_time() {
    const MAIN: &str = "fn main() {
    const a = Clerk.start()
    const b = Clerk.start()
    let asked: [Task<Int>] = []
    for i in 0..20 {
        asked.push(SPAWN _ask(a, i, 100))
        asked.push(SPAWN _ask(b, i, 100))
    }
    let paid = 0
    for t in asked { paid += t.wait() catch _ => 100 }
    print(paid)
}
";
    for spawn in ["spawn", "spawn cores"] {
        let main = MAIN.replace("SPAWN", spawn);
        let sum = project(
            "at-once",
            "limit Pay.refund { sum(amount) <= 1000 per day }",
            &main,
        );
        for round in 0..8 {
            let native = round > 1;
            fresh(&sum);
            let (out, err, _) = run(&sum, native, &["0"]);
            assert_eq!(out, "10\n", "{spawn}, round {round}: {err}");
        }
        let _ = std::fs::remove_dir_all(&sum);
        let held = project("held", "limit Pay { held <= 3 }", &main);
        for native in [false, true] {
            fresh(&held);
            let (out, err, _) = run(&held, native, &["0"]);
            let paid: usize = out.trim().parse().unwrap_or_else(|_| panic!("{out}{err}"));
            assert!((3..40).contains(&paid), "{spawn}, {native}: {out}");
            let text = std::fs::read_to_string(held.join("under-way")).unwrap();
            let most = text.chars().scan(0, |n, c| {
                *n += if c == '+' { 1 } else { -1 };
                Some(*n)
            });
            // On a busy machine a call may end before the third begins.
            let most = most.max().unwrap_or(0);
            assert!((2..=3).contains(&most), "{spawn}, {native}: {text}");
        }
        let _ = std::fs::remove_dir_all(&held);
    }
}

/// Two calls that are each under the limit wait for a person at the same
/// time. Both are approved, and only one fits: the limit is checked again
/// when the call starts.
#[test]
fn an_approved_call_still_fits_under_the_limit() {
    const MAIN: &str = "fn main() ! Error {
    const a = Clerk.start()
    const b = Clerk.start()
    const one = spawn _ask(a, 1, 60)
    const two = spawn _ask(b, 2, 60)
    while agents.waiting().len() < 2 { time.sleep(20.ms) }
    for r in agents.waiting() { try agents.answer(r.id, approved: true, by: \"anna\") }
    print((try one.wait()) + (try two.wait()))
}
";
    let rules = "limit Pay.refund { sum(amount) <= 100 per day }
    approve Pay.refund when amount > 50 by \"finance\"";
    let dir = project("approved", rules, MAIN);
    for native in [false, true] {
        fresh(&dir);
        let (out, err, _) = run(&dir, native, &["0"]);
        assert_eq!(out, "1\n", "{native}: {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A second start while events are under way runs none of them again, and
/// every payment has a key of its own.
#[test]
fn a_second_start_leaves_events_under_way_alone() {
    const MAIN: &str = "fn main() ! Error {
    const a = Clerk.start()
    const one = spawn _ask(a, 100, 1)
    time.sleep(20.ms)
    const b = Clerk.start()
    const two = spawn _ask(b, 2, 1)
    const n = (try one.wait()) + (try two.wait())
    print(n + _ask(a, 4, 1) + _ask(b, 5, 1) + _ask(a, 6, 1))
}
";
    let dir = project("under-way", "", MAIN);
    for native in [false, true] {
        fresh(&dir);
        let (out, err, _) = run(&dir, native, &["0"]);
        assert_eq!((out.as_str(), err.as_str()), ("5\n", ""), "{native}");
        let paid: Vec<String> = ledger(&dir, "under way").into_values().collect();
        let lines = std::fs::read_to_string(dir.join("ledger")).unwrap();
        assert_eq!((paid.len(), lines.lines().count()), (5, 5), "{lines}");
        let (out, err, _) = run(&dir, !native, &["0"]);
        assert_eq!((out.as_str(), err.as_str()), ("5\n", ""), "{native}");
        assert_eq!(ledger(&dir, "second run").len(), 10);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The function that started the agent returns while an event runs: the
/// event is unfinished, and goes on once, at the next start of the agent
/// in the same program. Two starts at the same moment run it once too.
#[test]
fn an_event_left_behind_goes_on_once() {
    const MAIN: &str = "fn _leave() {
    const a = Clerk.start()
    const _t = spawn _ask(a, 100, 1)
    time.sleep(20.ms)
}

fn _start() -> Int {
    const c = Clerk.start()
    _ask(c, 4, 1)
}

fn main() ! Error {
    _leave()
    const one = spawn _start()
    const two = spawn _start()
    print((try one.wait()) + (try two.wait()))
}
";
    let dir = project("left", "", MAIN);
    for native in [false, true] {
        fresh(&dir);
        let (out, err, _) = run(&dir, native, &["0"]);
        assert_eq!(out, "2\n", "{native}: {err}");
        let lines = std::fs::read_to_string(dir.join("ledger")).unwrap();
        let mut orders: Vec<&str> = lines.lines().filter_map(|l| l.split(' ').nth(1)).collect();
        orders.sort_unstable();
        assert_eq!(orders, ["100", "4", "4"], "{native}: {lines}");
        assert_eq!(ledger(&dir, "left").len(), 3, "{lines}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The program stops at every step of the payments of two handles, and
/// starts again: each event that began is paid once, under one key.
#[test]
fn a_stop_anywhere_pays_each_event_once() {
    const MAIN: &str = "fn main() ! Error {
    const a = Clerk.start()
    const b = Clerk.start()
    if cli.args().contains(\"go\") {
        const one = spawn _ask(a, 1, 1)
        const two = spawn _ask(b, 2, 1)
        const three = spawn _ask(a, 3, 1)
        const _1 = try one.wait()
        const c = Clerk.start()
        const _4 = _ask(c, 4, 1)
        const _2 = try two.wait()
        const _5 = _ask(b, 5, 1)
        const _3 = try three.wait()
    }
}
";
    let dir = project("stops", "", MAIN);
    for stop in 1.. {
        let engines = [stop % 2 == 0, stop % 4 < 2];
        let case = format!("stop {stop}, {engines:?}");
        fresh(&dir);
        let (_, err, code) = run(&dir, engines[0], &[&stop.to_string(), "go"]);
        if code == Some(0) {
            assert_eq!(stop, 11, "{case}");
            break;
        }
        assert_eq!(code, Some(3), "{case}: {err}");
        let journal = std::fs::read_to_string(dir.join("agents/Clerk/journal")).unwrap();
        // Those that ended may be gone, and their numbers go on.
        let number = |l: &str| l.split(['}', ',']).next()?.parse::<usize>().ok();
        let last = |key| journal.split(key).skip(1).filter_map(number).max();
        let next = last("\"next\":").map_or(0, |n| n - 1);
        let began = last("\"event\":").unwrap_or(0).max(next);
        let (_, err, code) = run(&dir, engines[1], &["0"]);
        assert_eq!((err.as_str(), code), ("", Some(0)), "{case}");
        let mut orders: Vec<String> = ledger(&dir, &case).into_values().collect();
        orders.sort_unstable();
        let all = orders.len();
        orders.dedup();
        assert_eq!((all, orders.len()), (began, began), "{case}: {journal}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Each handle's events run with its own implementations, and the limit
/// counts both. Under `kavach test`, each test has agents of its own.
#[test]
fn each_handle_keeps_its_implementations() {
    const MAIN: &str = "type Fake: Pay {
    fn refund(self, order: Int, amount: Int) -> String ! PayError {
        `fake {order}`
    }
}

fn _show(c: Clerk, order: Int) -> String {
    c.refund(order, 40) catch _ => \"refused\"
}

fn main() {
    const a = Clerk.start(Pay: Fake())
    const b = Clerk.start()
    print([_show(a, 1), _show(b, 2), _show(a, 3), _show(b, 4)].join(\", \"))
}

test \"two handles are one agent\" uses Pay {
    const a = Clerk.start(Pay: Fake())
    const b = Clerk.start(Pay: Fake())
    assert [_show(a, 1), _show(b, 2), _show(a, 3)] == [\"fake 1\", \"fake 2\", \"refused\"]
}

test \"another test starts from nothing\" uses Pay {
    assert _show(Clerk.start(Pay: Fake()), 1) == \"fake 1\"
}
";
    let rules = "limit Pay.refund { sum(amount) <= 100 per day }";
    let dir = project("own", rules, MAIN);
    for native in [false, true] {
        fresh(&dir);
        let (out, err, _) = run(&dir, native, &["0"]);
        assert_eq!(out, "fake 1, r2, refused, refused\n", "{native}: {err}");
    }
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    let out = cmd.current_dir(&dir).arg("test").output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let err = String::from_utf8_lossy(&out.stderr);
    // The generated tests aside: `point` needs an argument.
    assert!(text.contains("2 passed, 0 failed"), "{text}{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A handler that starts another agent, which then finishes an event of
/// its own, makes its next call under the number it had before the stop.
#[test]
fn a_start_in_a_handler_moves_no_number() {
    const MAIN: &str = "agent Boss {
    can Pay
    on pay(order: Int) -> String ! Error {
        const _c = Clerk.start()
        try Pay.refund(order, 1)
    }
}

fn main() ! Error {
    const boss = Boss.start()
    if cli.args().contains(\"go\") {
        const one = spawn _ask(Clerk.start(), 100, 1)
        time.sleep(20.ms)
        const _r = try boss.pay(8)
        const _1 = try one.wait()
    }
}
";
    let dir = project("handler", "", MAIN);
    for native in [false, true] {
        fresh(&dir);
        let (_, err, code) = run(&dir, native, &["2", "go"]);
        assert_eq!(code, Some(3), "{err}");
        let (_, err, code) = run(&dir, !native, &["0"]);
        assert_eq!((err.as_str(), code), ("", Some(0)), "{native}");
        let paid = ledger(&dir, "handler");
        let want = [("Boss-1-1", "8"), ("Clerk-1-1", "100")];
        let want = want.map(|(k, o)| (k.to_string(), o.to_string()));
        assert_eq!(paid, BTreeMap::from(want), "{native}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A call that a panic, a time limit or a cancel stopped holds no place any
/// more, for either handle.
#[test]
fn a_stopped_call_lets_its_place_go() {
    const MAIN: &str = "type Odd: Pay {
    fn refund(self, order: Int, amount: Int) -> String ! PayError {
        if order == 1 { panic(\"no\") }
        if order == 2 { time.sleep(5.seconds) }
        `r{order}`
    }
}

fn _show(c: Clerk, order: Int) -> String {
    c.refund(order, 1) catch e => `{e}`.split(\" at \")[0]
}

fn main() {
    const a = Clerk.start(Pay: Odd())
    const b = Clerk.start(Pay: Odd())
    print([_show(a, 1), _show(b, 3)].join(\", \"))
    const late = a.refund(2, 1).timeout(50.ms) catch _ => \"late\"
    print([late, _show(b, 4)].join(\", \"))
    const t = spawn _show(a, 2)
    time.sleep(20.ms)
    t.cancel()
    const gone = t.wait() catch _ => \"gone\"
    print([gone, _show(b, 5)].join(\", \"))
}
";
    let dir = project("stopped", "limit Pay { held <= 1 }", MAIN);
    for native in [false, true] {
        fresh(&dir);
        let (out, err, _) = run(&dir, native, &["0"]);
        let want = "panicked: no, r3\nlate, r4\ngone, r5\n";
        assert_eq!(out, want, "{native}: {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
