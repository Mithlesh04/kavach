// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Unix sockets (spec 14.10), in the interpreter and natively: a
//! listener at a path, a connection both ways, the peer's user on Linux,
//! a path already taken, and the socket file gone once the listener is.
//! Everything lives in a folder of the test's own, removed at the end.

use std::process::Command;

const PROGRAM: &str = r#"use std.cli
use std.fs
use std.net

fn serve(listener: Listener) -> String ! NetError uses Net {
    const conn = try listener.accept()
    const data = (try conn.read()) ?? return "nothing"
    try conn.write(`echo {data.text() ?? "?"}`.bytes())
    `peer {conn.peer() == listener.address()} user {conn.peer_user() != none}`
}

fn reason(e: NetError) -> String {
    match e {
        NetError.Refused(address: _) => "refused"
        NetError.Failed(address: _, reason: _) => "failed"
        _ => "another error"
    }
}

fn listen_again(path: String) uses Net {
    const _l = net.listen_unix(path) catch e => {
        print(`again: {reason(e)}`)
        return
    }
    print("again: listening")
}

fn connect_again(path: String) uses Net {
    const _c = net.connect_unix(path) catch e => {
        print(`gone: {reason(e)}`)
        return
    }
    print("gone: connected")
}

fn main() ! Error {
    const path = `{cli.args()[0]}/k.sock`
    const listener = try net.listen_unix(path)
    print(`file {fs.exists(path)}`)
    const server = spawn serve(listener)
    const conn = try net.connect_unix(path)
    try conn.write("hi".bytes())
    const back = (try conn.read()) ?? Bytes([])
    print(back.text() ?? "?")
    print(try server.wait())
    print(`client user {conn.peer_user() != none}`)
    conn.close()
    listen_again(path)
    listener.close()
    print(`file {fs.exists(path)}`)
    connect_again(path)
}
"#;

#[test]
fn unix_sockets_connect_listen_and_clean_up() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("unix-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("unix.kav");
    std::fs::write(&file, PROGRAM).unwrap();
    // Only Linux says who is on the other side (decision 0188).
    let user = cfg!(target_os = "linux");
    let expected = format!(
        "file true\necho hi\npeer true user {user}\nclient user {user}\n\
         again: failed\nfile false\ngone: refused\n"
    );
    for native in [false, true] {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
        cmd.arg("run");
        if native {
            cmd.arg("--native");
        }
        let out = cmd.arg(&file).arg(&dir).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            expected,
            "native: {native}\n{said}"
        );
        assert!(!dir.join("k.sock").exists(), "native: {native}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
