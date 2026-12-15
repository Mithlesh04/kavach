// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --dry-run` touches nothing outside the program (spec 8.5,
//! decision 0276): each test gives the program something real to change
//! or reach, in a folder of its own, and checks that it didn't. The
//! devices and the actions on the machine are tested in the interpreter
//! (`compiler/interp/src/tests.rs`), where nothing real can be reached.

use std::path::{Path, PathBuf};
use std::process::Command;

/// A folder of its own, with `src` as `main.kav`.
fn folder(name: &str, src: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-dry-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    dir
}

/// A dry run of `dir`'s program: its exit code, output and errors.
fn dry(dir: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .env("KAVACH_DRY_TEST", "the real value")
        .args(["run", "--dry-run", "main.kav"])
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).replace("\r\n", "\n");
    (out.status.code(), text(&out.stdout), text(&out.stderr))
}

/// The names in `dir`, sorted.
fn names(dir: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    all.sort();
    all
}

const FILES: &str = r#"use std.app
use std.fs

fn main() ! Error {
    try fs.write_text("kept.txt", "changed")
    print(try fs.read_text("kept.txt"))
    try fs.append_text("kept.txt", "!")
    try fs.write_bytes("b.bin", Bytes([1]))
    try fs.write_durable("d.bin", Bytes([1]))
    try fs.create_dir("made/inside")
    const w = try fs.create_writer("w.txt")
    try w.write_text("piece")
    print(try w.finish())
    try fs.copy("kept.txt", "copy.txt")
    try fs.rename("copy.txt", "moved.txt")
    try fs.symlink("kept.txt", "link")
    try fs.set_read_only("kept.txt", true)
    try fs.set_read_only("kept.txt", false)
    try fs.remove("kept.txt")
    try fs.remove_all("made")
    print(fs.exists("main.kav"), fs.read_text("main.kav") catch e => `{e}`)
    const data = try app.data_dir("kavach-dry-run-test")
    print(data)
}
"#;

#[test]
fn files_are_written_in_memory() {
    let dir = folder("files", FILES);
    std::fs::write(dir.join("kept.txt"), "real").unwrap();
    let (code, out, err) = dry(&dir, &[]);
    let (kept, all) = (std::fs::read_to_string(dir.join("kept.txt")), names(&dir));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(kept.unwrap(), "real");
    assert_eq!(all, ["kept.txt", "main.kav"]);
    assert_eq!(
        out,
        "changed\n5\nfalse NotFound(path: \"main.kav\")\n/fake/data/kavach-dry-run-test\n"
    );
    for line in [
        "[dry run] fs.write_text(\"kept.txt\")\n",
        "[dry run] fs.create_writer(\"w.txt\")\n",
        "[dry run] fs.rename(\"copy.txt\", \"moved.txt\")\n",
        "[dry run] fs.remove_all(\"made\")\n",
    ] {
        assert!(err.contains(line), "{line} is missing from {err}");
    }
}

/// A server of the test's own hears nothing, and the program's own
/// servers don't start.
#[test]
fn the_network_is_fake() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    server.set_nonblocking(true).unwrap();
    let address = server.local_addr().unwrap().to_string();
    let src = "use std.cli\nuse std.net\n\nfn try_to(address: String) ! NetError uses Net {\n    const conn = try net.connect(address)\n    try conn.write(\"hello\".bytes())\n}\n\nfn main() {\n    const address = cli.args()[0]\n    try_to(address) catch e => print(`{e}`)\n    print(\"tried\")\n    const server = net.listen(\"127.0.0.1:0\") catch e => {\n        print(`{e}`)\n        return\n    }\n    print(\"listening\")\n}\n";
    let dir = folder("net", src);
    let (code, out, err) = dry(&dir, &[&address]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, Some(0), "{out}{err}");
    let heard = server.accept();
    assert!(heard.is_err(), "the dry run connected: {heard:?}");
    assert!(
        out.contains("tried\n") && !out.contains("listening"),
        "{out}"
    );
    let line = format!("[dry run] net.connect(\"{address}\")\n");
    assert!(err.contains(&line), "{err}");
    assert!(
        err.contains("[dry run] net.listen(\"127.0.0.1:0\")\n"),
        "{err}"
    );
}

/// `kavach new made` would make a folder: it isn't run.
#[test]
fn no_program_is_started() {
    let src = "use std.cli\nuse std.process\n\nfn main() {\n    const done = process.run(cli.args()[0], [\"new\", \"made\"]) catch e => {\n        print(`{e}`)\n        return\n    }\n    print(done.code)\n}\n";
    let dir = folder("process", src);
    let (code, out, err) = dry(&dir, &[env!("CARGO_BIN_EXE_kavach")]);
    let all = names(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(all, ["main.kav"]);
    assert_eq!(out, "Failed(reason: \"a dry run starts no programs\")\n");
    assert!(
        err.contains(") refused: a dry run starts no programs\n"),
        "{err}"
    );
}

/// No real variable is read; the arguments are those of the command line.
#[test]
fn variables_are_generated_and_arguments_are_real() {
    let src = "use std.cli\n\nfn main() {\n    const v = env(\"KAVACH_DRY_TEST\") catch _ => \"not set\"\n    print(reveal(v) == \"the real value\", cli.args())\n}\n";
    let dir = folder("env", src);
    let (code, out, err) = dry(&dir, &["a", "b"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "false [\"a\", \"b\"]\n"),
        "{err}"
    );
}

/// A window's loop ends, with no window shown.
#[test]
fn a_windows_loop_ends() {
    let src = "use std.window\n\nfn main() ! Error {\n    const win = try window.open(\"Dry\", 320, 200)\n    let open = true\n    while open {\n        for e in win.events() {\n            match e {\n                Event.Closed => {\n                    open = false\n                },\n                _ => {}\n            }\n        }\n    }\n    print(\"closed\")\n}\n";
    let dir = folder("window", src);
    let (code, out, err) = dry(&dir, &[]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((code, out.as_str()), (Some(0), "closed\n"), "{err}");
}

/// The file `[log]` names isn't written, and its collector isn't reached:
/// events go to the console. A child of `spawn process` is a dry run too.
#[test]
fn logs_and_children_write_nothing() {
    let collector = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    collector.set_nonblocking(true).unwrap();
    let src = "use std.fs\nuse std.log\n\ntype Started: LogEvent {\n    n: Int\n}\n\nfn child(n: Int) -> Int ! Error uses Fs {\n    try fs.write_text(\"child.txt\", \"made\")\n    n + 1\n}\n\nfn main() ! Error {\n    log.info(Started(n: 1))\n    const t = spawn process child(4)\n    print(try t.wait())\n}\n";
    let dir = folder("logs", src);
    let toml = format!(
        "[package]\nname = \"dry\"\n\n[log]\nconsole = false\nfile = \"app.log\"\n\n[log.otlp]\nendpoint = \"http://{}\"\n",
        collector.local_addr().unwrap()
    );
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    let (code, out, err) = dry(&dir, &[]);
    let all = names(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(all, ["kavach.toml", "main.kav"], "{out}{err}");
    assert!(out.contains("Started") && out.ends_with("5\n"), "{out}");
    assert!(
        err.contains("[dry run] fs.write_text(\"child.txt\")\n"),
        "{err}"
    );
    let heard = collector.accept();
    assert!(heard.is_err(), "the dry run sent its log: {heard:?}");
}

const REFUNDS: &str = "type PaymentError = Declined | Denied(reason: String)

capability Payments {
    fn refund(id: Int, amount: Int) -> Int ! PaymentError
}

type Bank: Payments {
    fn refund(self, id: Int, amount: Int) -> Int ! PaymentError {
        print(\"a real refund\")
        id
    }
}

agent Bot {
    can Payments.refund

    approve Payments.refund when amount > 50 by \"finance\"

    on refund(id: Int, amount: Int) -> Int ! PaymentError {
        try Payments.refund(id, amount)
    }
}

fn main() {
    const bot = Bot.start(Payments: Bank())
    const done = bot.refund(7, 80) catch e => {
        print(`{e}`)
        0
    }
}
";

/// With no one at a terminal, a call that needs approval is refused, and
/// no request is kept in the agent's folder for a person to answer.
#[test]
fn approval_requests_are_not_kept() {
    let dir = folder("approvals", REFUNDS);
    std::fs::write(dir.join("kavach.toml"), "[package]\nname = \"refunds\"\n").unwrap();
    let (code, out, err) = dry(&dir, &[]);
    let all = names(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(code, Some(0), "{out}{err}");
    assert_eq!(all, ["kavach.toml", "main.kav"]);
    assert!(out.starts_with("Denied(reason: \"not approved"), "{out}");
    let line = "[dry run] Payments.refund(id: 7, amount: 80) refused: not approved by finance";
    assert!(err.contains(line), "{err}");
}

/// C code has no fake: the run stops at its call.
#[test]
fn c_is_never_called() {
    let src = "extern c \"c\" {\n    fn llabs(n: Int) -> Int\n}\n\nfn main() {\n    print(\"before\")\n    print(unsafe { llabs(-5) })\n}\n";
    let dir = folder("c", src);
    let toml = "[package]\nname = \"calls\"\nunsafe = true\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    let (code, out, err) = dry(&dir, &[]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!((code, out.as_str()), (Some(101), "before\n"), "{err}");
}
