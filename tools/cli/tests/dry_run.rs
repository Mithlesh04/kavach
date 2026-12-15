// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --dry-run` finds the program's real files and settings, and
//! changes nothing outside it (spec 8.5, decision 0276): each test gives
//! the program something real to change or reach, in a folder of its own,
//! and checks that it didn't. The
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
        // Where `app.data_dir` would make a folder.
        .env("HOME", dir)
        .env("XDG_DATA_HOME", "")
        .env("APPDATA", dir)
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

/// Everything under `dir`: each path, its details (when it changed and
/// its permissions too) and its contents, or where a link points.
fn snapshot(dir: &Path) -> Vec<(PathBuf, String, Vec<u8>)> {
    let mut out = Vec::new();
    for name in names(dir) {
        let path = dir.join(name);
        let m = std::fs::symlink_metadata(&path).unwrap();
        let details = format!(
            "{:?} {} {:?} {:?}",
            m.file_type(),
            m.len(),
            m.modified().unwrap(),
            m.permissions()
        );
        let data = if m.is_symlink() {
            let to = std::fs::read_link(&path).unwrap();
            to.to_string_lossy().into_owned().into_bytes()
        } else if m.is_dir() {
            out.extend(snapshot(&path));
            Vec::new()
        } else {
            std::fs::read(&path).unwrap()
        };
        out.push((path, details, data));
    }
    out
}

/// What the program of `files_keep_their_contents` does, each change to a
/// file that is there: it reads it back changed.
const FILES: &str = r#"use std.app
use std.fs

fn main() ! Error {
    print(try fs.read_text("settings.toml"), try fs.list("logs"))
    try fs.write_text("settings.toml", "port = 2")
    try fs.append_text("logs/app.log", "two")
    try fs.append_text("logs/app.log", " three")
    print(try fs.read_text("settings.toml"), try fs.read_text("logs/app.log"))
    try fs.remove("old.txt")
    print(fs.exists("old.txt"), fs.read_text("old.txt") catch e => `{e}`)
    try fs.rename("photos", "pictures")
    print(try fs.list("pictures/2026"), try fs.read_text("pictures/2026/a.txt"), fs.exists("photos"))
    try fs.copy("settings.toml", "copy.toml")
    try fs.copy_all("logs", "pictures/logs")
    try fs.set_read_only("settings.toml", true)
    fs.append_text("settings.toml", "!") catch e => print(`{e}`)
    try fs.set_permissions("run.sh", 0o600)
    try fs.write_bytes("b.bin", Bytes([1]))
    try fs.write_durable("d.bin", Bytes([1]))
    try fs.create_dir("made/inside")

    const w = try fs.create_writer("opened.txt")
    try w.write_text("from a writer")
    print(try w.finish(sync: true))
    print(try fs.read_text("opened.txt"))
    const r = try fs.open("opened.txt")
    print((try r.read_at(5, 1)).len(), try r.size())
    cut_short() catch e => print(`{e}`)
    print(fs.exists("cut.txt"))

    let lines = 0
    for line in try fs.lines("logs/app.log") {
        lines += 1
    }
    print(lines, try fs.list("."))
    try fs.remove_all("logs")
    print(fs.exists("logs/app.log"))
    const data = try app.data_dir("kavach-dry-run-test")
    print(fs.exists(data))
}

/// A writer let go before `finish` deletes its file.
fn cut_short() ! FsError uses Fs {
    const w = try fs.create_writer("cut.txt")
    try w.write_text("half")
}
"#;

/// Changes of files that are there, in every way there is, are read back
/// by the run and never reach the disk: the folder is the same after.
#[test]
fn files_are_read_for_real_and_never_changed() {
    let dir = folder("files", FILES);
    for folder in ["logs", "photos/2026"] {
        std::fs::create_dir_all(dir.join(folder)).unwrap();
    }
    for (file, text) in [
        ("settings.toml", "port = 1"),
        ("logs/app.log", "one\n"),
        ("old.txt", "old"),
        ("photos/2026/a.txt", "a photo"),
        ("run.sh", "echo hi"),
        ("opened.txt", "before"),
        ("cut.txt", "whole"),
    ] {
        std::fs::write(dir.join(file), text).unwrap();
    }
    let before = snapshot(&dir);
    let (code, out, err) = dry(&dir, &[]);
    let after = snapshot(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(before, after, "{out}{err}");
    assert_eq!(code, Some(0), "{out}{err}");
    let want = "port = 1 [\"app.log\"]
port = 2 one
two three
false NotFound(path: \"old.txt\")
[\"a.txt\"] a photo false
Denied(path: \"settings.toml\")
13
from a writer
1 13
false
2 [\"b.bin\", \"copy.toml\", \"d.bin\", \"logs\", \"made\", \"main.kav\", \"opened.txt\", \"pictures\", \"run.sh\", \"settings.toml\"]
false
true
";
    assert_eq!(out, want, "{err}");
    for line in [
        "[dry run] fs.write_text(\"settings.toml\")\n",
        "[dry run] fs.append_text(\"logs/app.log\")\n",
        "[dry run] fs.remove(\"old.txt\")\n",
        "[dry run] fs.rename(\"photos\", \"pictures\")\n",
        "[dry run] fs.create_writer(\"opened.txt\")\n",
        "[dry run] fs.remove_all(\"logs\")\n",
    ] {
        assert!(err.contains(line), "{line} is missing from {err}");
    }
    assert!(!err.contains("read_text"), "reads are not printed: {err}");
}

/// A write through a link changes what it points to, in the run only:
/// links to a file and to a folder, inside and outside the folder the
/// program runs in, and one the run made itself.
#[cfg(unix)]
#[test]
fn a_write_through_a_link_never_reaches_its_target() {
    use std::os::unix::fs::symlink;
    let src = r#"use std.fs

fn main() ! Error {
    try fs.append_text("file-link", " more")
    print(try fs.read_text("real.txt"))
    const w = try fs.create_writer("file-link")
    try w.write_text("rewritten")
    const _ = try w.finish()
    print(try fs.read_text("real.txt"))
    try fs.write_text("folder-link/new.txt", "new")
    try fs.remove("folder-link/there.txt")
    print(try fs.list("folder-link"))
    try fs.symlink("real.txt", "made-link")
    try fs.append_text("made-link", "!")
    print(try fs.read_text("real.txt"))
    try fs.set_permissions("file-link", 0o600)
    try fs.write_text("file-link", "a file now")
    print(try fs.read_text("real.txt"), try fs.read_text("file-link"))
}
"#;
    let dir = folder("links", src);
    let outside = folder("links-outside", "");
    std::fs::write(dir.join("real.txt"), "real").unwrap();
    std::fs::write(outside.join("there.txt"), "there").unwrap();
    symlink("real.txt", dir.join("file-link")).unwrap();
    symlink(&outside, dir.join("folder-link")).unwrap();
    let before = (snapshot(&dir), snapshot(&outside));
    let (code, out, err) = dry(&dir, &[]);
    let after = (snapshot(&dir), snapshot(&outside));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&outside);
    assert_eq!(before, after, "{out}{err}");
    assert_eq!(
        (code, out.as_str()),
        (
            Some(0),
            "real more\nrewritten\n[\"main.kav\", \"new.txt\"]\nrewritten!\nrewritten! a file now\n"
        ),
        "{err}"
    );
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
    // It goes on as if the program had run and printed nothing.
    assert_eq!(out, "0\n");
    assert!(
        err.contains("[dry run] process.start(") && err.contains("[\"new\", \"made\"])\n"),
        "{err}"
    );
}

/// A program finds its settings: the variables and the arguments are the
/// real ones.
#[test]
fn variables_and_arguments_are_real() {
    let src = "use std.cli\n\nfn main() {\n    const v = env(\"KAVACH_DRY_TEST\") catch _ => \"not set\"\n    print(reveal(v) == \"the real value\", cli.args())\n}\n";
    let dir = folder("env", src);
    let (code, out, err) = dry(&dir, &["a", "b"]);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        (code, out.as_str()),
        (Some(0), "true [\"a\", \"b\"]\n"),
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
    settings AgentSettings(audit: Audit(file: \"audit.log\"))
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

/// No one is asked: a call that needs approval is refused, and no request
/// is kept in the agent's folder. Nor is its audit log written: the
/// entries are printed.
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
    assert!(err.contains("  result: denied: not approved"), "{err}");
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

/// Native code has no dry run: asking for both runs nothing.
#[test]
fn native_code_has_no_dry_run() {
    let src = "use std.fs\n\nfn main() ! Error {\n    try fs.write_text(\"made.txt\", \"x\")\n}\n";
    let dir = folder("native", src);
    for flags in [["--native", "--dry-run"], ["--dry-run", "--native"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .current_dir(&dir)
            .arg("run")
            .args(flags)
            .arg("main.kav")
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{flags:?}: {said}");
        assert_eq!(names(&dir), ["main.kav"], "{flags:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
