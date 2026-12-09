// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `fs.map` in native code (spec 14.3): the file is mapped, not read.
//! Replacing it while it is held works on every system, and the mapping
//! keeps the old contents; on Windows, emptying it is refused. A tensor
//! of `tensor.view_bytes` reads the mapped numbers in place (14.33).

use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAM: &str = r#"use std.cli
use std.fs

fn look(path: String) ! FsError uses Fs, Console {
    const data = try fs.map(path)
    try fs.write_text(path, "new")
    print(data.text() ?? "?")
}

fn empty(path: String) ! FsError uses Fs, Console {
    const data = try fs.map(path)
    const _w = fs.create_writer(path) catch e => {
        match e {
            fs.Failed(_, _) => print("emptying refused")
            _ => print(e)
        }
        return
    }
    print(`emptied {data.len() > 0}`)
}

fn main() ! FsError uses Fs, Console {
    const path = cli.args()[0]
    try fs.write_text(path, "old")
    try look(path)
    print(try fs.read_text(path))
    if cli.args().len() > 1 {
        try empty(path)
    }
}
"#;

/// A folder of its own under Cargo's folder for test files, empty.
fn folder() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fs-map-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn output(cmd: &mut Command) -> String {
    let out = cmd.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n")
}

#[test]
fn a_mapped_file_keeps_its_contents_when_the_file_is_replaced() {
    let dir = folder();
    let file = dir.join("map.kav");
    std::fs::write(&file, PROGRAM).unwrap();
    let data = dir.join("data.txt");
    let data = data.to_str().unwrap();
    let want = "old\nnew\n";
    let kavach = env!("CARGO_BIN_EXE_kavach");
    let native = output(
        Command::new(kavach)
            .args(["run", "--native"])
            .arg(&file)
            .arg(data),
    );
    assert_eq!(native, want, "kavach run --native");
    let exe = dir.join(format!("map{}", std::env::consts::EXE_SUFFIX));
    output(
        Command::new(kavach)
            .arg("build")
            .arg(&file)
            .arg("-o")
            .arg(&exe),
    );
    assert_eq!(output(Command::new(&exe).arg(data)), want, "kavach build");
    // Emptying a mapped file: Windows refuses it. Elsewhere, reading the
    // mapping past the new end would end the program, so it isn't tried.
    if cfg!(windows) {
        let out = output(Command::new(&exe).args([data, "empty"]));
        assert_eq!(out, "old\nnew\nemptying refused\n");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Numbers read in place from a mapped file (decision 0184): a view
/// shows a change made to the file after it was made, so its numbers
/// were never copied; `from_bytes`, a changed view and numbers not
/// aligned are copies, and don't.
const VIEW: &str = r#"use std.cli
use std.fs
use std.io
use std.tensor

fn show(view: Tensor<Float32>, copy: Tensor<Float32>, tuned: Tensor<Float32>, odd: Tensor<Float32>) uses Console {
    print(`{view[0, 0]} {copy[0, 0]} {tuned[0, 0]} {odd[0]}`)
}

fn main() ! FsError uses Fs.read, Console {
    const path = cli.args()[0]
    const b = try fs.map(path)
    const view = tensor.view_bytes<Float32>(b, [2, 2])
    let tuned = view
    tuned[0, 0] = 9.0
    const odd = tensor.view_bytes<Float32>(try fs.map(path, at: 4, len: 8), [2])
    const copy = tensor.from_bytes<Float32>(b, [2, 2])
    show(view, copy, tuned, odd)
    const _ = io.read_line()
    show(view, copy, tuned, odd)
}
"#;

#[test]
fn a_view_of_a_mapped_file_reads_it_in_place() {
    use std::io::{BufRead, Seek, Write};
    // A folder of its own: `folder()` empties the other test's.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fs-view-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("view.kav");
    std::fs::write(&file, VIEW).unwrap();
    let data = dir.join("weights.bin");
    let floats: Vec<u8> = [1.0f32, 2.0, 3.0, 4.0]
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    std::fs::write(&data, floats).unwrap();
    let exe = dir.join(format!("view{}", std::env::consts::EXE_SUFFIX));
    let kavach = env!("CARGO_BIN_EXE_kavach");
    output(
        Command::new(kavach)
            .arg("build")
            .arg(&file)
            .arg("-o")
            .arg(&exe),
    );
    let mut child = Command::new(&exe)
        .arg(&data)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut lines = std::io::BufReader::new(child.stdout.take().unwrap()).lines();
    assert_eq!(lines.next().unwrap().unwrap(), "1.0 1.0 9.0 2.0");
    // Written in place, as another program might: not replaced.
    let mut f = std::fs::OpenOptions::new().write(true).open(&data).unwrap();
    f.seek(std::io::SeekFrom::Start(0)).unwrap();
    f.write_all(&[5.0f32.to_le_bytes(), 6.0f32.to_le_bytes()].concat())
        .unwrap();
    f.sync_all().unwrap();
    drop(f);
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(b"\n").unwrap();
    drop(stdin);
    assert_eq!(lines.next().unwrap().unwrap(), "5.0 1.0 9.0 2.0");
    assert!(child.wait().unwrap().success());
    std::fs::remove_dir_all(&dir).unwrap();
}
