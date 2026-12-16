// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Programs built for a board (spec 10.19, decision 0222): built for the
//! test board `tests/boards/lm3s6965`, run in QEMU, their output and exit
//! code compared with what each case says; and the `no_heap` profile's
//! errors, which need no emulator. A machine without `qemu-system-arm`
//! or Rust's `thumbv7m-none-eabi` runs only the errors, and says so.

#[path = "common/board_programs.rs"]
mod board_programs;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TARGET: &str = "thumbv7m-none-eabi";

/// A project in its own folder that depends on the test board.
fn project(name: &str, main: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-board-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let board = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/boards/lm3s6965");
    let board = board.display().to_string().replace('\\', "/");
    let toml = format!(
        "[package]\nname = \"{name}\"\n\n[dependencies]\nlm3s6965 = {{ path = \"{board}\", unsafe = true }}\n\n[build]\nboard = \"lm3s6965\"\n"
    );
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    std::fs::write(dir.join("main.kav"), main).unwrap();
    dir
}

fn kavach(dir: &Path, args: &[&str], runtime: Option<&Path>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
    cmd.args(args).current_dir(dir);
    if let Some(runtime) = runtime {
        cmd.env("KAVACH_BARE_RUNTIME", runtime);
    }
    cmd.output().unwrap()
}

/// `runtime/bare` built for the test board's processor, when this
/// machine has QEMU and the Rust target to build it; `None` with why not.
fn board_runtime() -> Result<PathBuf, String> {
    let qemu = Command::new("qemu-system-arm").arg("--version").output();
    if !qemu.is_ok_and(|o| o.status.success()) {
        return Err("no qemu-system-arm".into());
    }
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target_dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("bare");
    let built = Command::new(env!("CARGO"))
        .args([
            "rustc",
            "-q",
            "-p",
            "kavach-runtime-bare",
            "--release",
            "--target",
            TARGET,
        ])
        .args(["--crate-type", "staticlib"])
        .env("CARGO_TARGET_DIR", &target_dir)
        .current_dir(&workspace)
        .output()
        .map_err(|e| e.to_string())?;
    if !built.status.success() {
        return Err(format!(
            "can't build runtime/bare for {TARGET} (`rustup target add {TARGET}`): {}",
            String::from_utf8_lossy(&built.stderr)
        ));
    }
    Ok(target_dir
        .join(TARGET)
        .join("release/libkavach_runtime_bare.a"))
}

/// Each case: its name, the program, what it prints, and its exit code.
const RUNS: &[(&str, &str, &str, i32)] = &[
    (
        "printing",
        "fn main() {\n    let n: Int32 = 0\n    while n < 3 {\n        print(`tick {n}`)\n        n += 1\n    }\n    print(2.5)\n    print(true)\n    print('k')\n    print(Float32(0.1))\n    print(-7)\n    const big: UInt32 = 4000000000\n    print(big)\n}\n",
        "tick 0\ntick 1\ntick 2\n2.5\ntrue\nk\n0.1\n-7\n4000000000\n",
        0,
    ),
    (
        "panic-template",
        "fn half(x: Int) -> Int {\n    if x > 100 {\n        panic(`too big {x}`)\n    }\n    x / 2\n}\n\nfn main() {\n    print(half(40))\n    print(half(120))\n}\n",
        "20\npanic: too big 120\n  at main.kav:3\n",
        101,
    ),
    (
        "overflow",
        "fn bump(n: Int32) -> Int32 {\n    n + 1\n}\n\nfn main() {\n    let n: Int32 = 2147483646\n    for _ in 0..3 {\n        n = bump(n)\n        print(n)\n    }\n}\n",
        "2147483647\npanic: integer overflow: 2147483647 + 1 doesn't fit in Int32\n  at main.kav:2\n",
        101,
    ),
    (
        "secret-overflow",
        "fn bump(secret pin: Int32) -> secret Int32 {\n    pin * pin\n}\n\nfn main() {\n    const _ = bump(773177)\n}\n",
        "panic: integer overflow: <secret> * <secret> doesn't fit in Int32\n  at main.kav:2\n",
        101,
    ),
    (
        "secret-index",
        "fn pick(secret pin: Int) {\n    let xs: [Int]<max: 3> = []\n    xs.push(4)\n    xs[pin] = 5\n}\n\nfn main() {\n    pick(7731)\n}\n",
        "panic: index <secret> is out of range: the list has <secret> items\n  at main.kav:4\n",
        101,
    ),
    (
        "contract",
        "fn root(x: Int) -> Int\n    require x >= 0\n{\n    x / 2\n}\n\nfn both(start: Int) {\n    print(root(start))\n    print(root(start - 9))\n}\n\nfn main() {\n    both(8)\n}\n",
        "4\npanic:",
        101,
    ),
    (
        "deep",
        "fn down(n: Int) -> Int {\n    if n == 0 {\n        return 0\n    }\n    down(n - 1) + 1\n}\n\nfn main() {\n    print(down(10))\n    print(down(100000000))\n}\n",
        "10\npanic: stack overflow: calls are nested too deeply (spec 3.8)\n",
        101,
    ),
    ("records", RECORDS, RECORDS_PRINT, 0),
    ("lists", LISTS, LISTS_PRINT, 101),
    ("tasks", TASKS, TASKS_PRINT, 0),
    ("text", TEXT, TEXT_PRINT, 101),
    // Spec 10.19's own programs.
    (
        "spec-readings",
        "fn main() {\n    let readings: [Int32]<max: 8> = []\n    for i in 0..5 {\n        readings.push(Int32(i) * 3)\n    }\n    let total: Int32 = 0\n    for r in readings {\n        total += r\n    }\n    print(`sum: {total}`)\n    print(readings)\n}\n",
        "sum: 30\n[0, 3, 6, 9, 12]\n",
        0,
    ),
    (
        "spec-tasks",
        "fn count(to: Int32, out: Sender<Int32>) {\n    for i in 1..=to {\n        out.put(i)\n    }\n    out.close()\n}\n\nfn main() {\n    const (send, receive) = Channel<Int32>(capacity: 2)\n    const t = spawn count(3, send)\n    for n in receive {\n        print(n)\n    }\n    t.wait() catch _ => {}\n}\n",
        "1\n2\n3\n",
        0,
    ),
    (
        "list-equal",
        "fn main() {\n    let xs: [Int32]<max: 4> = [1, 2]\n    let ys: [Int32]<max: 4> = [1, 2]\n    print(xs == ys, xs != ys)\n    xs.push(3)\n    print(xs == ys)\n    ys.push(4)\n    print(xs == ys)\n}\n",
        "true false\nfalse\nfalse\n",
        0,
    ),
    (
        "spec-text",
        "fn main() {\n    const total: Int32 = 30\n    let line: String<max: 32> = \"sum: \"\n    line += `{total}`\n    print(line)\n    print(line.is_full())\n}\n",
        "sum: 30\nfalse\n",
        0,
    ),
    (
        "deadlock",
        "fn main() {\n    const (send, _receive) = Channel<Int32>(capacity: 1)\n    send.put(1)\n    print(1)\n    send.put(2)\n    print(2)\n}\n",
        "1\npanic: every task is waiting for another one (a deadlock)",
        101,
    ),
];

/// Text literals and `String<max: n>`, kept by value.
const TEXT: &str = r#"type Point {
    x: Int32
    y: Int32
}

fn show(label: String, n: Int32) {
    print(`{label}: {n}`)
}

fn main() {
    let line: String<max: 24> = "sum: "
    const total: Int32 = 30
    line += `{total}`
    print(line)
    print(line.is_full())
    const name = "board"
    show(name, 7)
    let copy: String<max: 24> = line
    copy += "!"
    print(line, copy)
    const p = Point(x: 1, y: 2)
    line = `at {p}`
    print(line)
    line += " and more text past it"
    print(line)
}
"#;

const TEXT_PRINT: &str = "sum: 30\nfalse\nboard: 7\nsum: 30 sum: 30!\nat Point(x: 1, y: 2)\npanic: text of 42 bytes doesn't fit String<max: 24>\n  at main.kav:24\n";

/// Tasks and a channel, on the board's scheduler (spec 9.7).
const TASKS: &str = r#"fn count(to: Int32, out: Sender<Int32>) {
    for i in 1..=to {
        out.put(i)
        print(`sent {i}`)
    }
    out.close()
}

fn square(n: Int) -> Int {
    n * n
}

fn main() {
    const (send, receive) = Channel<Int32>(capacity: 2)
    const t = spawn count(4, send)
    for n in receive {
        print(`got {n}`)
    }
    t.wait() catch _ => {}
    const s = spawn square(7)
    print(s.wait() catch _ => 0)
}
"#;

const TASKS_PRINT: &str = "sent 1\nsent 2\ngot 1\ngot 2\nsent 3\nsent 4\ngot 3\ngot 4\n49\n";

/// Lists with a limit, kept by value.
const LISTS: &str = r#"fn total(xs: [Int32]<max: 8>) -> Int32 {
    let t: Int32 = 0
    for x in xs {
        t += x
    }
    t
}

fn fill(n: Int) {
    let full: [Int]<max: 2> = []
    for i in 0..n {
        full.push(i)
    }
}

fn main() {
    let xs: [Int32]<max: 8> = []
    xs.push(4)
    xs.push(5)
    xs[0] = 7
    print(xs[1], xs.len(), xs.is_full())
    const ys: [Int]<len: 3> = [1, 2, 3]
    print(ys)
    print(total(xs))
    let copy = xs
    copy.push(9)
    print(xs, copy)
    const last = xs.pop()
    print(last, xs)
    const cs: [Char]<len: 2> = ['a', 'b']
    print(cs)
    fill(3)
}
"#;

const LISTS_PRINT: &str = "5 2 false\n[1, 2, 3]\n12\n[7, 5] [7, 5, 9]\n5 [7]\n['a', 'b']\npanic: the list is full (max 2)\n  at main.kav:12\n";

/// Records, tuples, unions, optionals and errors, kept by value.
const RECORDS: &str = r#"type Point {
    x: Int32
    y: Int32
}

type Mode = Off | On | Blink

type Shape = Dot(at: Point) | Line(from: Point, len: Int)

type Bad = TooBig | Odd(n: Int)

fn move(p: Point, dx: Int32) -> Point {
    Point(x: p.x + dx, y: p.y)
}

fn pick(n: Int) -> Int? {
    if n > 0 {
        return n
    }
    none
}

fn half(n: Int) -> Int ! Bad {
    if n % 2 != 0 {
        fail Bad.Odd(n: n)
    }
    n / 2
}

fn twice(n: Int) -> Int ! Bad {
    const h = try half(n)
    h * 2
}

fn corner(s: Shape) -> Point {
    match s {
        Shape.Dot(at) => at,
        Shape.Line(from: f, len: _) => f,
    }
}

fn main() {
    let p = Point(x: 1, y: 2)
    p = move(p, 3)
    p.y = 9
    print(p)
    print(p.x)
    const m = Mode.On
    match m {
        Mode.Off => print("off"),
        Mode.On => print("on"),
        Mode.Blink => print("blink"),
    }
    const t = (3, 'k')
    print(t.0)
    print(t)
    const s = Shape.Line(from: p, len: 4)
    print(s)
    print(corner(s).y)
    if let v = pick(5) {
        print(v)
    }
    print(pick(-1))
    print(twice(6) catch _ => 0)
    const e = twice(7) catch err => match err {
        Bad.Odd(n) => n * 100,
        Bad.TooBig => 1,
    }
    print(e)
    print(p == Point(x: 4, y: 9), p == move(p, 1))
}
"#;

const RECORDS_PRINT: &str = "Point(x: 4, y: 9)\n4\non\n3\n(3, 'k')\nLine(from: Point(x: 4, y: 9), len: 4)\n9\n5\nnone\n6\n700\ntrue false\n";

#[test]
fn programs_run_on_the_board() {
    let runtime = match board_runtime() {
        Ok(path) => path,
        Err(why) => {
            // A job that must run them says so (`KAVACH_BOARD_TESTS=1`).
            assert!(
                std::env::var_os("KAVACH_BOARD_TESTS").is_none(),
                "board tests asked for, but {why}"
            );
            eprintln!("not run here: {why}");
            return;
        }
    };
    let mut wrong = Vec::new();
    for (name, main, printed, code) in RUNS.iter().chain(board_programs::MORE) {
        let dir = project(name, main);
        let out = kavach(&dir, &["run", "main.kav"], Some(&runtime));
        let stdout = String::from_utf8_lossy(&out.stdout);
        if !stdout.starts_with(printed) || out.status.code() != Some(*code) {
            wrong.push(format!(
                "{name}: exit {:?}, printed {stdout:?}, want {printed:?} and {code}\n{}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each case: its name, the program, and what the error says.
const REFUSED: &[(&str, &str, &str)] = &[
    (
        "list",
        "fn main() {\n    let xs = [1, 2]\n    xs.push(3)\n    print(xs.len())\n}\n",
        "a list without a limit",
    ),
    (
        "text",
        "fn main() {\n    const n = 4\n    const s = `n = {n}`\n    print(s)\n}\n",
        "text made while running",
    ),
    (
        "lambda",
        "fn main() {\n    const f = (x: Int) => x + 1\n    print(f(2))\n}\n",
        "function",
    ),
];

#[test]
fn what_needs_the_heap_is_refused_at_its_line() {
    let mut wrong = Vec::new();
    for (name, main, why) in REFUSED {
        let dir = project(&format!("refused-{name}"), main);
        // `kavach check` refuses what `kavach build` does.
        for command in ["build", "check"] {
            let out = kavach(&dir, &[command, "main.kav"], None);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let at_line = stderr.contains("main.kav:2") || stderr.contains("main.kav:3");
            if out.status.code() != Some(1) || !stderr.contains(why) || !at_line {
                let code = out.status.code();
                wrong.push(format!(
                    "{command} {name}: exit {code:?}, said {stderr:?}, want {why:?}"
                ));
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `kavach check --format json` gives each refusal as a message with the
/// code `board` (spec 13.6), at its line.
#[test]
fn refusals_have_the_code_board() {
    let (name, main, why) = REFUSED[0];
    let dir = project(&format!("json-{name}"), main);
    let out = kavach(&dir, &["check", "--format", "json", "main.kav"], None);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("\"code\":\"board\""), "{stdout}");
    assert!(
        stdout.contains("\"line\":2") || stdout.contains("\"line\":3"),
        "{stdout}"
    );
    assert!(stdout.contains(why), "{stdout}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_board_that_isnt_a_dependency_is_named() {
    let dir = project("missing", "fn main() {\n    print(1)\n}\n");
    let toml = "[package]\nname = \"missing\"\n\n[build]\nboard = \"nowhere\"\n";
    std::fs::write(dir.join("kavach.toml"), toml).unwrap();
    let out = kavach(&dir, &["build", "main.kav"], None);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("`nowhere`, which isn't a dependency"),
        "{stderr}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Each refusal is shown as other errors are: the file relative to the
/// folder `kavach` runs in, whatever path it was given, a line of the
/// program's own (never 0) and a column; and a capability's call by the
/// name the program wrote, never the run-time operation's.
#[test]
fn refusals_name_what_the_program_wrote_where_it_wrote_it() {
    let cases = [
        (
            "capability",
            "use std.fs\n\nfn main() uses Fs {\n    print(fs.exists(\"a.txt\"))\n}\n",
            "`fs.exists` needs the heap or an operating system",
            "main.kav:4:5",
        ),
        (
            "made-text",
            "fn main() {\n    const n = 4\n    const s = `n = {n}`\n    print(s)\n}\n",
            "text made while running",
            "main.kav:3:5",
        ),
    ];
    let mut wrong = Vec::new();
    for (name, main, why, at) in cases {
        let dir = project(&format!("shown-{name}"), main);
        let absolute = dir.join("main.kav").display().to_string();
        let out = kavach(&dir, &["check", &absolute], None);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let places: Vec<&str> = (stderr.lines())
            .filter_map(|l| l.strip_prefix(" --> "))
            .collect();
        let fine = out.status.code() == Some(1)
            && stderr.contains(why)
            && places.first() == Some(&at)
            && places
                .iter()
                .all(|p| p.starts_with("main.kav:") && !p.ends_with(":0"))
            && !["DropRegister", "FsExists", "which a board doesn't have"]
                .iter()
                .any(|s| stderr.contains(s));
        if !fine {
            wrong.push(format!(
                "{name}: exit {:?}, said {stderr:?}",
                out.status.code()
            ));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
