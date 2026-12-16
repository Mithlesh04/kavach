// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Plugins (spec 8.10, decision 0219): a game loads mods, each in a
//! sandboxed process of its own, in both engines, with the same output.
//! A mod that reaches for files, the network, the clock or tasks is
//! refused when loaded; one that loops forever or asks for too much
//! memory fails that call with `Denied`, and the game goes on. These need
//! the host program beside `kavach`: `cargo build -p kavach-plugin-host`.
#![cfg(any(target_os = "linux", windows))]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

const GAME: &str = r#"use std.cli
use std.fs
use std.plugin

type Spot json camel {
    x: Int
    y: Int as "down" | "y"
}

type Layout {
    name: String
    minutes: Int as "playMinutes" | "minutes"
}
type JobError = NoRoom | Denied(reason: String)

capability Jobs {
    fn place_target(at: Spot) -> Int ! JobError
    fn nowhere() -> Int         // no error of its own (spec 8.2)
}

interface JobScript {
    fn on_start(self, seed: Int) -> Layout ! JobError
    fn on_alarm(self, guards: Int) -> Int ! JobError
}

type GameJobs: Jobs {
    room: Int

    fn place_target(self, at: Spot) -> Int ! JobError {
        if at.x > self.room {
            fail JobError.NoRoom
        }
        at.x * 10 + at.y
    }

    fn nowhere(self) -> Int {
        -1
    }
}

fn play(path: String) {
    const source = fs.read_text(path) catch e => {
        print(`can't read {path}`)
        return
    }
    const script = plugin.load<JobScript>(path, source, Jobs: GameJobs(room: 50), steps: 100_000, memory: 16_000_000) catch e => {
        match e {
            PluginError.Rejected(errors) => {
                for line in errors {
                    print(line)
                }
            },
        }
        return
    }
    const layout = script.on_start(7) catch e => {
        print(`on_start: {e}`)
        Layout(name: "none", minutes: 0)
    }
    print(layout)
    const guards = script.on_alarm(3) catch e => {
        print(`on_alarm: {e}`)
        0
    }
    print(guards)
}

fn main() {
    for path in cli.args() {
        play(path)
    }
    print("the game goes on")
}
"#;

const GOOD: &str = r#"use host.{Jobs, JobError, Layout, Spot}

pub fn on_start(seed: Int) -> Layout ! JobError uses Jobs {
    const t = try Jobs.place_target(Spot(x: 4, y: seed))
    const far = Jobs.place_target(Spot(x: 99, y: 0)) catch e => (Jobs.nowhere() catch _ => -2)
    Layout(name: `vault {t} {far}`, minutes: 8)
}

pub fn on_alarm(guards: Int) -> Int ! JobError {
    guards + 2
}
"#;

const GREEDY: &str = r#"use std.fs
use std.time
use std.net
use host.{Jobs, JobError, Layout}

pub fn on_start(seed: Int) -> Layout ! JobError uses Jobs {
    const t = spawn seed + 1
    Layout(name: "x", minutes: 1)
}
"#;

const FOREVER: &str = r#"use host.{JobError, Layout}

pub fn on_start(seed: Int) -> Layout ! JobError {
    let n = 0
    while n >= 0 {
        n = n + 1
    }
    Layout(name: "never", minutes: n)
}

pub fn on_alarm(guards: Int) -> Int ! JobError {
    guards * 2
}
"#;

const HUNGRY: &str = r#"use host.{JobError, Layout}

pub fn on_start(seed: Int) -> Layout ! JobError {
    let xs = [seed]
    for i in 0..40 {
        xs = xs + xs
    }
    Layout(name: "big", minutes: xs.len())
}

pub fn on_alarm(guards: Int) -> Int ! JobError {
    guards * 3
}
"#;

const DEEP: &str = r#"use host.{JobError, Layout}

fn down(n: Int) -> Int {
    if n == 0 {
        return 0
    }
    down(n - 1) + 1
}

pub fn on_start(seed: Int) -> Layout ! JobError {
    Layout(name: "deep", minutes: down(10_000_000))
}

pub fn on_alarm(guards: Int) -> Int ! JobError {
    guards * 4
}
"#;

fn kavach() -> &'static str {
    env!("CARGO_BIN_EXE_kavach")
}

fn host() -> PathBuf {
    let host = Path::new(kavach()).with_file_name(kavach_runtime_process::plugins::HOST);
    assert!(
        host.is_file(),
        "{} is missing: build it with `cargo build -p kavach-plugin-host`",
        host.display()
    );
    host
}

/// A folder of its own with the game and `mods`, empty before.
fn folder(name: &str, mods: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-plugins-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("game.kav"), GAME).unwrap();
    for (file, text) in mods {
        std::fs::write(dir.join(file), text).unwrap();
    }
    dir
}

/// What the game printed, run with `mods` in this order, in the
/// interpreter or in native code, ended after two minutes.
fn play(dir: &Path, native: bool, mods: &[&str]) -> String {
    let mut cmd = Command::new(kavach());
    cmd.arg("run");
    if native {
        cmd.arg("--native");
    }
    let child = cmd
        .arg("game.kav")
        .args(mods)
        .current_dir(dir)
        .env("KAVACH_PLUGIN_HOST", host())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Ended after two minutes, unless it has ended by then.
    let id = child.id();
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let watch = std::thread::spawn(move || {
        if wait.recv_timeout(Duration::from_secs(120)).is_err() {
            let _ = match cfg!(windows) {
                true => Command::new("taskkill")
                    .args(["/F", "/T", "/PID", &id.to_string()])
                    .status(),
                false => Command::new("kill").args(["-9", &id.to_string()]).status(),
            };
        }
    });
    let out = child.wait_with_output().unwrap();
    let _ = done.send(());
    let _ = watch.join();
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        out.status.success(),
        "{text}
{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text
}

fn both(name: &str, mods: &[(&str, &str)]) -> String {
    let dir = folder(name, mods);
    let names: Vec<&str> = mods.iter().map(|(f, _)| *f).collect();
    let interpreted = play(&dir, false, &names);
    let native = play(&dir, true, &names);
    assert_eq!(interpreted, native, "the engines differ");
    interpreted
}

#[test]
fn a_mod_runs_with_what_the_game_grants() {
    let out = both("good", &[("good.kav", GOOD)]);
    assert_eq!(
        out,
        "Layout(name: \"vault 47 -1\", minutes: 8)
5
the game goes on
"
    );
}

/// A capability with bodies (spec 8.2) is granted as any other: the
/// implementation given answers, and the plugin never sees a body.
#[test]
fn a_mod_runs_no_body_of_a_capability() {
    let write = "uses Fs {\n        fs.write_text(\"ran.txt\", \"\") catch _ => ";
    let mut game = GAME.to_string();
    for (signature, body) in [
        (
            "fn place_target(at: Spot) -> Int ! JobError\n",
            format!(
                "fn place_target(at: Spot) -> Int ! JobError {write}fail JobError.NoRoom\n        7\n    }}\n"
            ),
        ),
        // One that declares no error (spec 8.2).
        (
            "fn nowhere() -> Int         // no error of its own (spec 8.2)\n",
            format!("fn nowhere() -> Int {write}return 8\n        8\n    }}\n"),
        ),
    ] {
        assert!(game.contains(signature));
        game = game.replacen(signature, &body, 1);
    }
    let dir = folder("bodies", &[("good.kav", GOOD)]);
    std::fs::write(dir.join("game.kav"), game).unwrap();
    for native in [false, true] {
        let out = play(&dir, native, &["good.kav"]);
        assert!(out.starts_with("Layout(name: \"vault 47 -1\""), "{out}");
    }
    assert!(!dir.join("ran.txt").exists());
}

#[test]
fn a_mod_that_reaches_further_is_refused_when_loaded() {
    let out = both("greedy", &[("greedy.kav", GREEDY), ("good.kav", GOOD)]);
    for want in [
        "greedy.kav:1: `std.fs` can't be used by a plugin",
        "greedy.kav:2: `std.time` can't be used by a plugin",
        "greedy.kav:3: `std.net` can't be used by a plugin",
        "greedy.kav:7: `spawn` can't be used in a plugin",
    ] {
        assert!(
            out.contains(want),
            "{want} not in:
{out}"
        );
    }
    assert!(
        out.ends_with(
            "Layout(name: \"vault 47 -1\", minutes: 8)
5
the game goes on
"
        ),
        "{out}"
    );
}

#[test]
fn a_mod_that_runs_too_long_or_too_big_fails_that_call() {
    let out = both(
        "budgets",
        &[
            ("forever.kav", FOREVER),
            ("hungry.kav", HUNGRY),
            ("deep.kav", DEEP),
        ],
    );
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[0], "on_start: Denied(reason: \"forever.kav: it ran out of steps: 100000\")",
        "{out}"
    );
    assert_eq!(
        &lines[1..3],
        ["Layout(name: \"none\", minutes: 0)", "6"],
        "{out}"
    );
    // Too much memory, or calls nested too deep: the process ends, the
    // call fails, and the next call starts it again.
    let hungry = "on_start: Denied(reason: \"hungry.kav: it ran out of memory\")";
    assert_eq!((lines[3], lines[5]), (hungry, "9"), "{out}");
    let deep = "on_start: Denied(reason: \"deep.kav: its calls nested too deep\")";
    assert_eq!((lines[6], lines[8]), (deep, "12"), "{out}");
    assert_eq!(lines.last(), Some(&"the game goes on"), "{out}");
}

#[test]
fn the_host_can_reach_no_file_network_or_program() {
    let dir = folder("probe", &[]);
    let file = dir.join("save.txt");
    std::fs::write(&file, "the player's own").unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (out, ended) = kavach_runtime_process::plugins::probe(&host(), &file, port).unwrap();
    assert!(out.starts_with("file: refused\n"), "{out}");
    if cfg!(windows) {
        assert_eq!(out, "file: refused\nnet: refused\nprocess: refused\n");
    } else {
        // The socket's system call ends the host at once.
        assert_eq!(out, "file: refused\n");
        assert_eq!(ended, None, "ended by seccomp");
    }
}
