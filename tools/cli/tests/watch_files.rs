// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --watch` and `--hot` (spec 10.5): a file the program read
//! runs it again when it changes, but not one it wrote itself, in the
//! interpreter and in native code; an embedded file runs a hot program
//! again; and each message says which file changed, from the project's
//! folder.

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

fn scratch(name: &str) -> PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    dir
}

/// `kavach run <modes…> main.kav` in `dir`: its lines as they come.
fn start(dir: &Path, modes: &[&str]) -> (Child, mpsc::Receiver<String>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("run")
        .args(modes)
        .arg("main.kav")
        .current_dir(dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let out = child.stdout.take().unwrap();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    (child, rx)
}

/// Lines until `want`, waiting at most half a minute.
fn wait_for(rx: &mpsc::Receiver<String>, want: &str) {
    loop {
        let line = rx.recv_timeout(Duration::from_secs(30));
        if line.as_deref() == Ok(want) {
            return;
        }
        assert!(line.is_ok(), "no line {want:?}");
    }
}

/// What the run said, once stopped.
fn stop(mut child: Child, dir: &Path) -> String {
    let _ = child.kill();
    let mut said = String::new();
    if let Some(mut e) = child.stderr.take() {
        let _ = e.read_to_string(&mut said);
    }
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(dir);
    said
}

const READS: &str = "use std.fs

fn main() ! Error uses Fs {
    const settings = try fs.read_text(\"settings.txt\")
    try fs.write_text(\"settings.txt\", settings + \"!\")
    print(try fs.read_text(\"assets/level.txt\"))
}
";

/// A file the program read runs it again when it changes, saying so; a
/// file it wrote itself doesn't.
fn read_file_runs_again(name: &str, modes: &[&str]) {
    let dir = scratch(name);
    std::fs::write(dir.join("main.kav"), READS).unwrap();
    std::fs::write(dir.join("settings.txt"), "a").unwrap();
    std::fs::write(dir.join("assets/level.txt"), "1").unwrap();
    let (child, rx) = start(&dir, modes);
    wait_for(&rx, "1");
    // The watcher looks a few times a second: let it see the file first.
    std::thread::sleep(Duration::from_millis(1500));
    std::fs::write(dir.join("assets/level.txt"), "2").unwrap();
    wait_for(&rx, "2");
    // `settings.txt` was written by the program itself: no run again.
    let more = rx.recv_timeout(Duration::from_millis(2000));
    let said = stop(child, &dir);
    assert!(
        more.is_err(),
        "ran again for its own write: {more:?}\n{said}"
    );
    assert!(
        said.contains("-- running again: assets/level.txt changed"),
        "{said}"
    );
    assert!(!said.contains("settings.txt"), "{said}");
}

#[test]
fn a_file_the_program_read_runs_it_again_and_says_so() {
    read_file_runs_again("watch-reads", &["--watch"]);
}

#[test]
fn a_file_a_native_program_read_runs_it_again_and_says_so() {
    read_file_runs_again("watch-reads-native", &["--watch", "--native"]);
}

const EMBEDS: &str = "use std.time

const level = embed_text(\"assets/level.txt\")

fn tick(n: Int) -> Int {
    n + 1
}

fn main() uses Clock {
    print(level)
    let n = 0
    for _ in 0..600 {
        n = tick(n)
        time.sleep(50.ms)
    }
}
";

#[test]
fn an_embedded_file_runs_a_hot_program_again_and_says_so() {
    let dir = scratch("hot-embeds");
    std::fs::write(dir.join("main.kav"), EMBEDS).unwrap();
    std::fs::write(dir.join("assets/level.txt"), "1").unwrap();
    let (child, rx) = start(&dir, &["--hot"]);
    wait_for(&rx, "1");
    std::thread::sleep(Duration::from_millis(1000));
    std::fs::write(dir.join("assets/level.txt"), "2").unwrap();
    wait_for(&rx, "2");
    let said = stop(child, &dir);
    assert!(
        said.contains("-- running again: assets/level.txt changed\n"),
        "{said}"
    );
    assert!(!said.contains("types changed"), "{said}");
}

/// Killed, the watching process takes the program it runs with it, so the
/// program's port is free again (Rath's report, 2027-01-02).
#[test]
fn a_program_ends_with_the_watch_that_runs_it() {
    let dir = scratch("watch-killed");
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = free.local_addr().unwrap();
    drop(free);
    let src = format!(
        "use std.net\nuse std.time\n\nfn main() ! Error uses Net, Clock {{\n    const door = try net.listen(\"{at}\")\n    print(\"open\")\n    time.sleep(120.seconds)\n    door.close()\n}}\n"
    );
    std::fs::write(dir.join("main.kav"), src).unwrap();
    let (child, rx) = start(&dir, &["--watch"]);
    wait_for(&rx, "open");
    assert!(std::net::TcpListener::bind(at).is_err());
    stop(child, &dir);
    let free = || {
        std::thread::sleep(Duration::from_millis(200));
        std::net::TcpListener::bind(at).is_ok()
    };
    assert!((0..50).any(|_| free()), "the program still holds {at}");
}
