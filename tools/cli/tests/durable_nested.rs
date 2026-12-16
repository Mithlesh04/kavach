// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Durable agents whose capabilities use other capabilities (spec 8.5):
//! only the outcome of the handler's own call goes to the journal, so an
//! event that a crash cut off after such a call finishes after a restart,
//! and nothing that ended runs twice.

use std::path::{Path, PathBuf};
use std::process::Command;

/// `Mail.send`'s body calls `Notes.add` itself and in a task, sends an
/// event to another durable agent, and is refused once; `Pay.refund`
/// panics in an earlier event.
const PROGRAM: &str = "use std.cli

type MailError = NotSent | Denied(reason: String)
type PayError = Declined | Denied(reason: String)

capability Notes {
    fn add(text: String) ! MailError {
        print(`note {text}`)
    }
}

capability Post {
    fn stamp(n: Int) -> Int ! MailError {
        print(`stamp {n}`)
        n + 1
    }
}

agent Clerk {
    can Post, Console

    on stamped(n: Int) -> Int ! Error {
        const a = try Post.stamp(n)
        try Post.stamp(a)
    }
}

capability Mail {
    fn send(to: String) -> Int ! MailError uses Notes, Post {
        try Notes.add(`to {to}`)
        const job = spawn Notes.add(`task for {to}`)
        job.wait() catch _ => fail MailError.NotSent
        Notes.add(`{to} is refused`) catch e => print(`{e}`)
        const n = Clerk.start().stamped(1) catch _ => fail MailError.NotSent
        print(`mail {to}`)
        n
    }
}

capability Pay {
    fn refund(order: Int) -> String ! PayError {
        if order == 13 {
            panic(\"unlucky\")
        }
        print(`pay {order}`)
        `r{order}`
    }
}

capability Stop {
    fn now() ! MailError uses Env {
        if cli.args().contains(\"crash\") {
            cli.exit(3)
        }
        print(\"went on\")
    }
}

agent Desk {
    can Notes, Mail, Pay, Stop, Console

    limit Notes.add {
        text.len() < 14
    }

    on story(order: Int, to: String) ! Error {
        const id = try Pay.refund(order)
        const n = try Mail.send(to)
        const again = try Pay.refund(order + 1)
        print(`{id} {n} {again}`)
        try Stop.now()
    }
}

fn main() ! Error {
    const bot = Desk.start()
    if cli.args().contains(\"crash\") {
        bot.story(13, \"nobody\") catch _ => {}
        try bot.story(7, \"anna\")
    }
    print(\"started\")
}
";

fn project(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-nested-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"desk\"\n").unwrap();
    std::fs::write(dir.join("src/main.kav"), PROGRAM).unwrap();
    dir
}

fn run(dir: &Path, native: bool, args: &[&str]) -> (String, Option<i32>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.current_dir(dir).arg("run");
    if native {
        cmd.arg("--native");
    }
    let out = cmd.arg("src/main.kav").args(args).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    (text, out.status.code())
}

#[test]
fn a_nested_call_is_not_journaled() {
    for (first, then) in [(false, false), (true, true), (false, true), (true, false)] {
        let dir = project(&format!("{first}-{then}"));
        let crashed = "pay 7
note to anna
note task for anna
Denied(reason: \"limit broken: text.len() < 14\")
stamp 1
stamp 2
mail anna
pay 8
r7 3 r8
";
        let (out, code) = run(&dir, first, &["crash"]);
        assert_eq!((out.as_str(), code), (crashed, Some(3)), "{first}");
        let journal = std::fs::read_to_string(dir.join("agents/Desk/journal")).unwrap();
        let calls: Vec<&str> = (journal.lines())
            .filter_map(|l| l.split("\"call\":\"").nth(1)?.split('"').next())
            .collect();
        assert_eq!(calls, ["Pay.refund", "Mail.send", "Pay.refund"], "{first}");
        // The panicked event runs again and panics; the other goes on.
        let (out, code) = run(&dir, then, &[]);
        let done = ("r7 3 r8\nwent on\nstarted\n", Some(0));
        assert_eq!((out.as_str(), code), done, "{first} then {then}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
