// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Capabilities whose methods have bodies (spec 8.2, decision 0311): both
//! engines run them behind the agent's guard, and a dry run and `kavach
//! test` never do. Each body writes a file, so a test sees whether it ran.

use std::path::{Path, PathBuf};
use std::process::Command;

const BOT: &str = "use std.fs

type EmailError = NotSent | Denied(reason: String)

capability Email {
    fn send(to: String, body: String) -> Int ! EmailError uses Fs {
        if body == \"\" {
            fail EmailError.NotSent
        }
        fs.write_text(`sent-{to}.txt`, body) catch _ => fail EmailError.NotSent
        body.len()
    }

    fn count(inout total: Int) ! EmailError {
        total += 1
    }
}

// Never given: both kinds of implementation are in the program.
type Silent: Email {
    fn send(self, to: String, body: String) -> Int ! EmailError {
        0
    }

    fn count(self, inout total: Int) ! EmailError {
    }
}

agent Bot {
    settings AgentSettings(audit: Audit(file: \"audit/bot.log\")) with { MODE }
    can Email

    limit Email.send {
        count <= 2 per day
    }

    on greet(to: String, body: String) -> Int ! Error {
        let total = try Email.send(to, body)
        try Email.count(total)
        total
    }
}

fn show(bot: Bot, to: String, body: String) {
    const n = bot.greet(to, body) catch e => {
        print(`{to}: {e}`)
        return
    }
    print(`{to}: {n}`)
}

fn main() {
    const bot = Bot.start()
    show(bot, \"anna\", \"hello\")
    show(bot, \"liam\", \"\")
    show(bot, \"maria\", \"hi\")
    show(bot, \"omar\", \"late\")
}
";

fn project(name: &str, main: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-bodies-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let toml = "[package]\nname = \"bot\"\nunsafe = true\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("src/main.kav"), main).unwrap();
    dir
}

/// `kavach <args> src/main.kav` in `dir`: its output and errors.
fn kavach(dir: &Path, args: &[&str]) -> String {
    let (out, err) = both(dir, args);
    out + &err
}

/// Its output alone: the warning about the unused `Silent` goes to its
/// errors, which say nothing of objects not freed.
fn printed(dir: &Path, args: &[&str]) -> String {
    let (out, err) = both(dir, args);
    assert!(!err.contains("not freed"), "{err}");
    out
}

fn both(dir: &Path, args: &[&str]) -> (String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(args)
        .arg("src/main.kav")
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (text(&out.stdout), text(&out.stderr))
}

/// The files the bodies wrote.
fn sent(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = (std::fs::read_dir(dir).unwrap())
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("sent-"))
        .collect();
    names.sort();
    names
}

/// The audit log without what differs from run to run: each entry's time
/// and its `prev` hash.
fn audit(dir: &Path) -> Vec<String> {
    let log = std::fs::read_to_string(dir.join("audit/bot.log")).unwrap_or_default();
    (log.lines().filter(|l| !l.starts_with("  prev: ")))
        .map(|l| match l.starts_with(' ') {
            true => l.to_string(),
            false => l.split_once(' ').map_or(l, |(_, rest)| rest).to_string(),
        })
        .collect()
}

#[test]
fn both_engines_run_the_bodies_behind_the_guard() {
    let source = BOT.replace(" with { MODE }", "");
    let (interp, native) = (project("interp", &source), project("native", &source));
    let want = "anna: 6
liam: NotSent
maria: 3
omar: Denied(reason: \"limit broken: count <= 2 per day\")
";
    assert_eq!(printed(&interp, &["run"]), want);
    assert_eq!(printed(&native, &["run", "--native"]), want);
    for dir in [&interp, &native] {
        assert_eq!(sent(dir), ["sent-anna.txt", "sent-maria.txt"]);
    }
    let log = audit(&interp);
    assert!(log.iter().any(|l| l == "  result: ok 5"), "{log:?}");
    assert_eq!(audit(&native), log);
    let _ = std::fs::remove_dir_all(&interp);
    let _ = std::fs::remove_dir_all(&native);
}

/// In `observe` mode a broken limit is only noted, so the body runs.
#[test]
fn observe_mode_runs_the_bodies() {
    let source = BOT.replace("MODE", "mode: AgentMode.Observe");
    let (interp, native) = (project("seen", &source), project("seen-native", &source));
    let out = printed(&interp, &["run"]);
    assert!(out.contains("omar: 5\n"), "{out}");
    assert_eq!(printed(&native, &["run", "--native"]), out);
    assert_eq!(sent(&native), sent(&interp));
    assert_eq!(sent(&interp).len(), 3, "{out}");
    let _ = std::fs::remove_dir_all(&interp);
    let _ = std::fs::remove_dir_all(&native);
}

#[test]
fn a_dry_run_never_runs_a_body() {
    let dir = project("dry", &BOT.replace(" with { MODE }", ""));
    let out = kavach(&dir, &["run", "--dry-run"]);
    assert!(
        out.contains("[dry run] Email.send(to: \"anna\", body: \"hello\")"),
        "{out}"
    );
    assert_eq!(sent(&dir), Vec::<String>::new(), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// What a body uses shows in `kavach audit`, where code left in a
/// capability is seen.
#[test]
fn audit_lists_what_a_body_uses() {
    let dir = project("audit", &BOT.replace(" with { MODE }", ""));
    let out = kavach(&dir, &["audit"]);
    assert!(out.contains("fn send: Fs"), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A test that reaches C runs in native code (spec 11.2): an agent it
/// starts without an implementation gets the test's, given whole or as
/// fakes of its methods (decision 0317), and no body runs.
#[test]
fn a_native_test_never_runs_a_body() {
    let tests = "
extern c \"c\" {
    fn llabs(n: Int) -> Int
}

test \"the test's\" uses Email with Email = Silent() {
    const n = unsafe { llabs(-3) }
    assert n == 3
    assert (try Bot.start().greet(\"kenji\", \"hello\")) == 0
}

test \"given\" uses Email with Email = Silent() {
    const n = unsafe { llabs(-1) }
    assert (try Bot.start(Email: Silent()).greet(\"kenji\", \"hello\")) == n - 1
}

test \"faked\" with Email.send = (to, body) => to.len(), Email.count = (total) => { total += 5 } {
    const n = unsafe { llabs(-1) }
    assert (try Bot.start().greet(\"kenji\", \"hello\")) == 10 * n
}
";
    let source = BOT.replace(" with { MODE }", "") + tests;
    let dir = project("tested", &source);
    let out = kavach(&dir, &["test"]);
    assert!(
        out.contains("✓ test \"the test's\"\n✓ test \"given\"\n✓ test \"faked\""),
        "{out}"
    );
    assert_eq!(sent(&dir), Vec::<String>::new(), "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A durable agent whose program stops half way (spec 8.5): `Email.send`
/// ends it under `crash`.
const DURABLE: &str = "use std.cli

type PaymentError = Declined | Denied(reason: String)
type EmailError = NotSent | Denied(reason: String)

capability Payments {
    fn refund(order: Int) -> String ! PaymentError {
        print(`[pay] {order}`)
        `r{order}`
    }
}

capability Email {
    fn send(to: String) ! EmailError uses Env {
        if cli.args().contains(\"crash\") {
            cli.exit(3)
        }
        print(`[email] {to}`)
    }
}

agent Bot {
    can Payments.refund, Email.send

    on request(order: Int) ! Error {
        const id = try Payments.refund(order)
        try Email.send(`order {order}: {id}`)
    }
}

fn main() ! Error {
    const bot = Bot.start()
    if cli.args().contains(\"crash\") {
        try bot.request(7)
    }
    print(\"started\")
}

test \"starting in a test finishes nothing\" {
    const _bot = Bot.start()
}
";

/// After a restart, a call the journal has isn't run again, and the event
/// is finished with the bodies. A dry run or a test in between runs none.
#[test]
fn a_replay_runs_each_body_once() {
    for (first, then) in [(false, false), (true, true), (false, true), (true, false)] {
        let dir = project(&format!("durable-{first}-{then}"), DURABLE);
        let run = |native: bool, flags: &[&str], args: &[&str]| {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
            cmd.current_dir(&dir).arg("run").args(flags);
            let cmd = if native {
                cmd.arg("--native")
            } else {
                &mut cmd
            };
            let out = cmd.arg("src/main.kav").args(args).output().unwrap();
            String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
        };
        assert_eq!(run(first, &[], &["crash"]), "[pay] 7\n");
        assert_eq!(run(false, &["--dry-run"], &[]), "started\n");
        let tested = kavach(&dir, &["test"]);
        assert!(!tested.contains("[email]"), "{tested}");
        assert!(tested.contains("1 passed, 0 failed"), "{tested}");
        let done = "[email] order 7: r7\nstarted\n";
        assert_eq!(run(then, &[], &[]), done, "{first} then {then}");
        assert_eq!(run(then, &[], &[]), "started\n");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
