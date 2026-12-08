// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Finishing before a stop (spec 5.8 and 14.11, decision 0088): a program
//! holding its stop finishes its work after `SIGTERM`, and a server
//! answers the request under way before the program ends, in the
//! interpreter, in native code and in a built program, and the errors of
//! tasks nobody waited for are printed (spec 9.1); a signal a hold named
//! lets a job save its state (5.8); a stop runs no `drop`s (6.1). Signals
//! are sent with `kill`, so these run on Unix.

#![cfg(unix)]

use std::fs;
use std::io::{Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// A folder of its own for test `name`, empty.
fn folder(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-stopping-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The program at `file` started the three ways: interpreted, native and
/// built.
fn ways(file: &Path, dir: &Path) -> Vec<(&'static str, Command)> {
    let exe = dir.join("built");
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", file.to_str().unwrap(), "-o", exe.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let mut run = Command::new(env!("CARGO_BIN_EXE_kavach"));
    run.arg("run").arg(file);
    let mut native = Command::new(env!("CARGO_BIN_EXE_kavach"));
    native.args(["run", "--native"]).arg(file);
    vec![
        ("interpreted", run),
        ("native", native),
        ("built", Command::new(exe)),
    ]
}

/// Starts `cmd` and waits until it wrote `ready`: what it wrote there.
fn start(cmd: &mut Command, ready: &Path) -> (Child, String) {
    let _ = fs::remove_file(ready);
    let mut child = cmd
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let begun = Instant::now();
    while begun.elapsed() < Duration::from_secs(60) {
        if let Ok(text) = fs::read_to_string(ready)
            && !text.is_empty()
        {
            return (child, text);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // Don't leave the program running (or unreaped) when the test fails.
    let _ = child.kill();
    let _ = child.wait();
    panic!("the program never got ready");
}

fn term(child: &Child) {
    send(child, "TERM");
}

/// Sends `signal` (its name without `SIG`) to `child`.
fn send(child: &Child, signal: &str) {
    let sent = Command::new("kill")
        .args(["-s", signal, &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
}

/// `SIGUSR1` and `SIGUSR2`'s numbers.
#[cfg(target_os = "linux")]
const USR: (i32, i32) = (10, 12);
#[cfg(not(target_os = "linux"))]
const USR: (i32, i32) = (30, 31);

/// A signal a hold named (`also`, spec 5.8), a scheduler's warning, lets
/// the program save its state and ends it with 128 plus its number; one
/// no hold named still ends it at once, saving nothing.
#[test]
fn a_named_signal_lets_the_program_save_its_state() {
    let dir = folder("named");
    let ready = dir.join("ready");
    let saved = dir.join("checkpoint");
    let src = format!(
        "use std.cli\nuse std.fs\nuse std.time\n\nfn main() ! Error {{\n    const hold = cli.on_stop(grace: 20.seconds, also: [StopSignal.Usr1])\n    try fs.write_text(\"{}\", \"yes\")\n    while not hold.asked() {{\n        time.sleep(20.ms)\n    }}\n    try fs.write_text(\"{}\", \"saved\")\n    print(\"saved\")\n    hold.done()\n}}\n",
        ready.display(),
        saved.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    for (name, mut cmd) in ways(&file, &dir) {
        let _ = fs::remove_file(&saved);
        let (child, _) = start(&mut cmd, &ready);
        send(&child, "USR1");
        let out = child.wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "saved\n",
            "{name}: {err}"
        );
        assert_eq!(out.status.code(), Some(128 + USR.0), "{name}: {err}");
        assert_eq!(fs::read_to_string(&saved).unwrap(), "saved", "{name}");
        // `SIGUSR2` wasn't named: the system's default ends the program.
        fs::remove_file(&saved).unwrap();
        let (child, _) = start(&mut cmd, &ready);
        send(&child, "USR2");
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.signal(), Some(USR.1), "{name}");
        assert!(!saved.exists(), "{name}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_hold_lets_the_program_finish_its_work() {
    let dir = folder("hold");
    let ready = dir.join("ready");
    let src = format!(
        "use std.cli\nuse std.fs\nuse std.time\n\nfn main() ! Error {{\n    const hold = cli.on_stop(grace: 20.seconds)\n    print(\"started\")\n    try fs.write_text(\"{}\", \"yes\")\n    while not hold.asked() {{\n        time.sleep(20.ms)\n    }}\n    print(\"saving\")\n    hold.done()\n}}\n",
        ready.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    for (name, mut cmd) in ways(&file, &dir) {
        let (child, _) = start(&mut cmd, &ready);
        term(&child);
        let out = child.wait_with_output().unwrap();
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "started\nsaving\n",
            "{name}"
        );
        assert_eq!(out.status.code(), Some(143), "{name}");
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_server_answers_the_request_under_way_before_it_stops() {
    let dir = folder("drain");
    let ready = dir.join("ready");
    let src = format!(
        "use std.fs\nuse std.http\nuse std.net\nuse std.time\n\nfn main() ! Error {{\n    const listener = try net.listen(\"127.0.0.1:0\")\n    const slow = (r: Request) => {{\n        time.sleep(600.ms)\n        http.text(200, `finished {{r.path}}`)\n    }}\n    try fs.write_text(\"{}\", listener.address())\n    try http.serve(listener, slow)\n}}\n",
        ready.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    for (name, mut cmd) in ways(&file, &dir) {
        let (child, address) = start(&mut cmd, &ready);
        let mut conn = std::net::TcpStream::connect(address.trim()).unwrap();
        conn.write_all(b"GET /work HTTP/1.1\r\nhost: x\r\n\r\n")
            .unwrap();
        // The handler has begun; then the stop comes.
        std::thread::sleep(Duration::from_millis(200));
        term(&child);
        let mut answer = String::new();
        conn.set_read_timeout(Some(Duration::from_secs(20)))
            .unwrap();
        let _ = conn.read_to_string(&mut answer);
        assert!(answer.starts_with("HTTP/1.1 200"), "{name}: {answer}");
        assert!(answer.ends_with("finished /work"), "{name}: {answer}");
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(143), "{name}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// A stop while every core prints a `Display` value ends cleanly: the
/// stop's hooks finish, but free nothing other threads may still use
/// (the `unsafe` audit's (a) 3). Ten stops each way, to catch a race.
#[test]
fn a_stop_while_displaying_on_every_core_ends_cleanly() {
    let dir = folder("display");
    let ready = dir.join("ready");
    let src = format!(
        "use std.fs\n\ntype P: Display {{\n    x: Int\n\n    fn display(self) -> String {{\n        `<{{self.x}}>`\n    }}\n}}\n\nfn show(n: Int) -> Int {{\n    let i = 0\n    while i >= 0 {{\n        print(P(x: n + i))\n        i = i + 1\n    }}\n    i\n}}\n\nfn main() ! Error {{\n    let ts: [Task<Int>] = []\n    for n in 0..4 {{\n        ts.push(spawn cores show(n))\n    }}\n    try fs.write_text(\"{}\", \"yes\")\n    const _ = show(9)\n}}\n",
        ready.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    for (name, mut cmd) in ways(&file, &dir) {
        for _ in 0..10 {
            let (child, _) = start(&mut cmd, &ready);
            term(&child);
            let out = child.wait_with_output().unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(143), "{name}: {err}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

/// A stop prints the error of each task that failed and that nobody
/// waited for, in the order they failed, the same in every way the
/// program runs (spec 9.1).
#[test]
fn a_stop_prints_the_errors_nobody_read() {
    let dir = folder("unread");
    let ready = dir.join("ready");
    let src = format!(
        "use std.fs\nuse std.time\n\nfn risky(why: String, started: Sender<Bool>) -> Int ! Error {{\n    started.put(true)\n    fail Error(why)\n}}\n\nfn main() ! Error {{\n    const (started, ran) = Channel<Bool>(capacity: 1)\n    const _first = spawn risky(\"disk full\", started)\n    const _a = ran.take()\n    const _second = spawn risky(\"no network\", started)\n    const _b = ran.take()\n    try fs.write_text(\"{}\", \"yes\")\n    while true {{\n        time.sleep(20.ms)\n    }}\n}}\n",
        ready.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    for (name, mut cmd) in ways(&file, &dir) {
        let (child, _) = start(&mut cmd, &ready);
        term(&child);
        let out = child.wait_with_output().unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        let lines: Vec<&str> = err
            .lines()
            .filter(|l| l.starts_with("error in a task"))
            .collect();
        assert_eq!(lines.len(), 2, "{name}: {err}");
        for (line, (why, at)) in lines.iter().zip([("disk full", 11), ("no network", 13)]) {
            let start = format!("error in a task nobody waited for: {why} (spawned at ");
            assert!(line.starts_with(&start), "{name}: {err}");
            assert!(line.ends_with(&format!("main.kav:{at})")), "{name}: {err}");
        }
        assert_eq!(out.status.code(), Some(143), "{name}: {err}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Ctrl+C and `SIGTERM` end the program without running the `drop`s of
/// what it holds, as `cli.exit` does (spec 5.8, 6.1): cleanup that must
/// run on a stop takes a hold with `cli.on_stop`, as above.
#[test]
fn a_stop_runs_no_drops() {
    let dir = folder("drops");
    let ready = dir.join("ready");
    let src = format!(
        "use std.fs\nuse std.time\n\ntype Guard: Drop {{\n    name: String\n\n    fn drop(self) {{\n        print(`released {{self.name}}`)\n    }}\n}}\n\nfn main() ! Error {{\n    const _guard = Guard(name: \"data\")\n    print(\"working\")\n    try fs.write_text(\"{}\", \"yes\")\n    while true {{\n        time.sleep(20.ms)\n    }}\n}}\n",
        ready.display()
    );
    let file = dir.join("main.kav");
    fs::write(&file, src).unwrap();
    for (name, mut cmd) in ways(&file, &dir) {
        for (signal, code) in [("INT", 130), ("TERM", 143)] {
            let (child, _) = start(&mut cmd, &ready);
            send(&child, signal);
            let out = child.wait_with_output().unwrap();
            let err = String::from_utf8_lossy(&out.stderr);
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                "working\n",
                "{name} {signal}: {err}"
            );
            assert_eq!(out.status.code(), Some(code), "{name} {signal}: {err}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}
