// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A capability whose methods have bodies and no error (spec 8.2,
//! decisions 0310 and 0311): its calls are still refused by a limit,
//! outside an agent and in a test, in both engines, and the caller must
//! handle that. Each body prints, so a test sees whether it ran.

use std::path::{Path, PathBuf};
use std::process::Command;

const BOT: &str = r#"
capability Mail {
    fn send(to: String, copies: Int) uses Console {
        print(`[sent] {copies} to {to}`)
    }

    fn size(of: String) -> Int {
        of.len()
    }

    fn count(inout total: Int) {
        total += 1
    }
}

agent Bot {
    settings AgentSettings(audit: Audit(file: "bot.log"))

    can Mail.send {
        copies <= 2
    }
    can Mail.size, Mail.count

    on welcome(to: String, copies: Int) -> String {
        let total = Mail.size(to) catch _ => -100
        Mail.count(total) catch _ => {
            total = -200
        }
        Mail.send(to, copies) catch e => match e {
            CapabilityError.Denied(reason) => return `{total}: {reason}`
        }
        `{total}: sent`
    }
}

fn outside() -> String {
    Mail.send("omar", 1) catch e => return `{e}`
    "sent"
}

fn main() ! Error {
    const bot = Bot.start()
    print(try bot.welcome("anna", 1))
    print(try bot.welcome("liam", 5))
    print(outside())
}

test "no body runs in a test" uses Mail {
    const said = try Bot.start().welcome("maria", 1)
    assert said.starts_with("-200: no implementation of Mail")
}
"#;

/// A folder of its own with `src` as `main.kav`.
fn folder(name: &str, src: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "kavach-denied-bodies-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    dir
}

/// `kavach <args> main.kav` in `dir`: whether it succeeded, its output
/// and its errors.
fn kavach(dir: &Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .env("KAVACH_CHECK_LEAKS", "1")
        .args(args)
        .arg("main.kav")
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (out.status.success(), text(&out.stdout), text(&out.stderr))
}

#[test]
fn both_engines_run_and_refuse_the_bodies() {
    let mut logs = Vec::new();
    for (name, args) in [("interp", &["run"][..]), ("native", &["run", "--native"])] {
        let dir = folder(name, BOT);
        let (ok, out, err) = kavach(&dir, args);
        assert!(ok, "{name}: {out}{err}");
        assert_eq!(
            out,
            "[sent] 1 to anna\n5: sent\n5: limit broken: copies <= 2\nDenied(reason: \"no implementation of Mail\")\n",
            "{name}: {err}"
        );
        assert!(!err.contains("not freed"), "{name}: {err}");
        let log = std::fs::read_to_string(dir.join("bot.log")).unwrap();
        // Without each entry's time and the hash of the one before.
        let lines = log.lines().filter(|l| !l.starts_with("  prev: "));
        let untimed = lines.map(|l| match l.starts_with(' ') {
            true => l,
            false => l.split_once(' ').map_or(l, |(_, rest)| rest),
        });
        logs.push(untimed.collect::<Vec<_>>().join("\n"));
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(
        logs[0].contains("result: denied: limit broken: copies <= 2"),
        "{}",
        logs[0]
    );
    assert_eq!(logs[0], logs[1]);
}

#[test]
fn a_dry_run_refuses_and_runs_no_body() {
    let dir = folder("dry", BOT);
    let (ok, out, err) = kavach(&dir, &["run", "--dry-run"]);
    assert!(ok, "{out}{err}");
    assert!(!(out + &err).contains("[sent]"), "{err}");
    assert!(
        err.contains("[dry run] Mail.send(to: \"anna\", copies: 1)"),
        "{err}"
    );
    assert!(err.contains("refused: limit broken: copies <= 2"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_test_runs_no_body() {
    let dir = folder("test", BOT);
    let (ok, out, err) = kavach(&dir, &["test"]);
    assert!(ok, "{out}{err}");
    assert!(out.contains("1 passed, 0 failed"), "{out}{err}");
    assert!(!(out + &err).contains("[sent]"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The generated scenarios of an agent refuse such a call too, so a
/// handler that can't take the refusal is found.
#[test]
fn a_scenario_finds_a_handler_that_takes_no_refusal() {
    let careless = BOT.replace("return `{total}: {reason}`", "panic(`stopped: {reason}`)");
    assert_ne!(careless, BOT);
    let dir = folder("scenario", &careless);
    let (ok, out, err) = kavach(&dir, &["test"]);
    assert!(!ok, "{out}{err}");
    assert!((out + &err).contains("stopped: "), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Declaring no error doesn't make the call safe to forget.
#[test]
fn a_call_of_a_body_with_no_error_must_be_handled() {
    let forgotten = BOT.replace(
        "    Mail.send(\"omar\", 1) catch e => return `{e}`\n",
        "    Mail.send(\"omar\", 1)\n",
    );
    assert_ne!(forgotten, BOT);
    let dir = folder("forgotten", &forgotten);
    let (ok, _, err) = kavach(&dir, &["check"]);
    assert!(!ok && err.contains("can fail"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}
