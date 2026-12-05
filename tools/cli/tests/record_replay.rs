// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Recording and replaying a run (spec 10.18, decision 0173): a replay
//! gives the recorded answers back without asking the outside world, and
//! stops where the program asks something else.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A fresh folder of its own for each test, outside any project.
fn folder(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-replay-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn kavach(dir: &Path, args: &[&str], who: Option<&str>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.args(args).current_dir(dir);
    match who {
        Some(w) => cmd.env("KAVACH_REPLAY_WHO", w),
        None => cmd.env_remove("KAVACH_REPLAY_WHO"),
    };
    cmd.output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// Asks the clocks, waits, draws a random number, reads a variable and a
/// file, and prints what it got.
const ASKS: &str = "use std.fs
use std.random
use std.time

fn main() uses Console, Clock, Random, Env, Fs {
    const roll = random.int(0, 1_000_000_000)
    const at = time.now_ms()
    time.sleep_ms(1)
    const mono = time.monotonic_ns()
    const who = reveal(env(\"KAVACH_REPLAY_WHO\") catch \"nobody\")
    const data = fs.read_text(\"data.txt\") catch \"missing\"
    const gone = fs.read_text(\"never.txt\") catch \"missing\"
    print(`{roll} {at} {mono} {who} {data} {gone}`)
}
";

#[test]
fn a_replay_prints_what_the_recorded_run_printed() {
    let dir = folder("same");
    std::fs::write(dir.join("asks.kav"), ASKS).unwrap();
    std::fs::write(dir.join("data.txt"), "first").unwrap();
    let rec = ["run", "--record", "run.journal", "asks.kav"];
    let recorded = kavach(&dir, &rec, None);
    assert!(recorded.status.success(), "{}", text(&recorded.stderr));
    let printed = text(&recorded.stdout);
    assert!(printed.ends_with(" nobody first missing\n"), "{printed}");
    let journal = std::fs::read_to_string(dir.join("run.journal")).unwrap();
    assert!(
        journal.starts_with("{\"journal\":\"run\",\"version\":1}\n"),
        "{journal}"
    );
    assert!(journal.contains("\"call\":\"time.sleep()\""), "{journal}");
    assert!(journal.contains("\"variant\":\"NotFound\""), "{journal}");

    // The outside world changed: the variable set, the file gone. A real
    // run sees that; the replay sees what the recording saw.
    std::fs::remove_file(dir.join("data.txt")).unwrap();
    let rep = ["run", "--replay", "run.journal", "asks.kav"];
    for _ in 0..2 {
        let replayed = kavach(&dir, &rep, Some("grace"));
        assert!(replayed.status.success(), "{}", text(&replayed.stderr));
        assert_eq!(text(&replayed.stdout), printed);
    }
    let live = kavach(&dir, &["run", "asks.kav"], Some("grace"));
    assert!(text(&live.stdout).ends_with(" grace missing missing\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// An environment variable's value is a secret (spec 8.7, 10.13): the
/// journal says only that it was one, and a replay stops there.
#[test]
fn a_secret_stays_out_of_the_journal() {
    let dir = folder("secret");
    std::fs::write(dir.join("asks.kav"), ASKS).unwrap();
    let rec = ["run", "--record", "run.journal", "asks.kav"];
    let recorded = kavach(&dir, &rec, Some("sk_live_ada_42"));
    assert!(recorded.status.success(), "{}", text(&recorded.stderr));
    let journal = std::fs::read_to_string(dir.join("run.journal")).unwrap();
    assert!(!journal.contains("sk_live_ada_42"), "{journal}");
    let line = "{\"call\":\"env(\\\"KAVACH_REPLAY_WHO\\\")\",\"secret\":true}\n";
    assert!(journal.contains(line), "{journal}");

    let rep = ["run", "--replay", "run.journal", "asks.kav"];
    let out = kavach(&dir, &rep, Some("sk_live_ada_42"));
    assert_eq!(out.status.code(), Some(101));
    let err = text(&out.stderr);
    assert!(
        err.contains("the replay can't go on at answer 5 of the journal run.journal: `env(\"KAVACH_REPLAY_WHO\")` gave a secret, so the journal doesn't hold it"),
        "{err}"
    );
    assert!(err.contains("asks.kav:10"), "{err}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_replay_stops_where_the_program_asks_something_else() {
    let dir = folder("differs");
    std::fs::write(dir.join("asks.kav"), ASKS).unwrap();
    let rec = ["run", "--record", "run.journal", "asks.kav"];
    assert!(kavach(&dir, &rec, None).status.success());

    // The clock is asked before the random number now.
    let swapped = ASKS.replace(
        "    const roll = random.int(0, 1_000_000_000)\n    const at = time.now_ms()\n",
        "    const at = time.now_ms()\n    const roll = random.int(0, 1_000_000_000)\n",
    );
    std::fs::write(dir.join("asks.kav"), swapped).unwrap();
    let rep = ["run", "--replay", "run.journal", "asks.kav"];
    let out = kavach(&dir, &rep, None);
    assert_eq!(out.status.code(), Some(101));
    let err = text(&out.stderr);
    assert!(
        err.contains("the replay differs from the journal run.journal at answer 1: the journal has `random.bits()` there, but the program asks `time.now_ms()`"),
        "{err}"
    );
    assert!(err.contains("asks.kav:6"), "{err}");

    // A program that asks less than the journal holds.
    std::fs::write(dir.join("asks.kav"), "fn main() {\n    print(1)\n}\n").unwrap();
    let out = kavach(&dir, &rep, None);
    assert_eq!(out.status.code(), Some(1));
    let err = text(&out.stderr);
    assert!(
        err.contains(
            "the program ended, but the journal has 7 more answers, from answer 1 (`random.bits()`)"
        ),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn record_and_replay_are_for_one_interpreted_run() {
    let dir = folder("flags");
    std::fs::write(dir.join("one.kav"), "fn main() {\n    print(1)\n}\n").unwrap();
    let cases: [(&[&str], &str); 4] = [
        (
            &["run", "--native", "--record", "r.journal", "one.kav"],
            "not with `--native`",
        ),
        (
            &["run", "--record", "a", "--replay", "b", "one.kav"],
            "give one of",
        ),
        (&["run", "--record", "one.kav"], "needs a file"),
        (
            &["run", "--replay", "none.journal", "one.kav"],
            "can't be read",
        ),
    ];
    for (args, says) in cases {
        let out = kavach(&dir, args, None);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let err = text(&out.stderr);
        assert!(err.contains(says), "{args:?}: {err}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
