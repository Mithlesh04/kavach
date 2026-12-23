// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values nested millions of levels deep, and JSON text past 1 GB (spec
//! 2.12, 3.8, 5.6): a panic that a task's `wait` gives, never a crash,
//! and the program goes on. Each program runs in a process of its own
//! with a time limit and, on Linux, little memory, in the interpreter and
//! as native code from both backends.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const STACK: &str = "panicked: stack overflow: calls are nested too deeply (spec 3.8)";
const LONG: &str = "panicked: out of memory: JSON text of more than 1 GB: write the value in parts, one at a time (spec 2.12)";

/// What every program here starts with: `tried` runs `work` in a task and
/// says how it ended. `LEVELS` is as many as the interpreter's values of
/// that depth fit the memory, or 3 million for native code.
const START: &str = r#"use std.json

type Node {
    id: Int
    kids: [Node]
}

type Link {
    next: Link? = none
}

fn wrap(n: Int) -> Json {
    let j: Json = 1
    for _ in 0..n { j = Json.Array(items: [j]) }
    j
}

fn nodes(n: Int) -> Node {
    let at = Node(id: 0, kids: [])
    for i in 1..n { at = Node(id: i, kids: [at]) }
    at
}

fn shown_of(j: Json) -> String { `{j}` }

fn tried(what: String, work: fn() -> Int) {
    const said = match (spawn work()).wait() {
        ok(n) => `{n}`,
        err(e) => `{e}`.split(" at main.kav")[0],
    }
    print(`{what}: {said}`)
}
"#;

struct Program {
    dir: PathBuf,
    text: String,
}

/// For `Program::run`: as much memory as the machine has.
const NO_LIMIT: usize = 0;

impl Program {
    fn new(name: &str, main: &str) -> Program {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("kavach-deep-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a folder");
        let text = format!("{START}\n{main}");
        Program { dir, text }
    }

    /// Runs the program in way `how`; gives its output and exit code.
    /// `megabytes`: the most memory it may ask for, stacks included.
    fn run(&self, how: &str, megabytes: usize) -> (String, Option<i32>) {
        let kavach = env!("CARGO_BIN_EXE_kavach");
        let levels = if how == "run" {
            "1_500_000"
        } else {
            "3_000_000"
        };
        let text = self.text.replace("LEVELS", levels);
        std::fs::write(self.dir.join("main.kav"), text).expect("a file");
        let line = match how {
            "run" => format!("\"{kavach}\" run main.kav"),
            "native" => format!("\"{kavach}\" run --native main.kav"),
            _ => {
                let exe = format!("main{}", std::env::consts::EXE_SUFFIX);
                let built = Command::new(kavach)
                    .args(["build", "main.kav", "-o", &exe])
                    .current_dir(&self.dir)
                    .output()
                    .expect("a build");
                let said = String::from_utf8_lossy(&built.stderr);
                assert!(built.status.success(), "{said}");
                format!("\"{}\"", self.dir.join(exe).display())
            }
        };
        let mut command = if cfg!(target_os = "linux") {
            let mut c = Command::new("sh");
            c.arg("-c").arg(match megabytes {
                NO_LIMIT => format!("exec {line}"),
                n => format!("ulimit -v {}; exec {line}", n * 1024),
            });
            c
        } else {
            let mut words = line.trim_start_matches('"').splitn(2, '"');
            let mut c = Command::new(words.next().unwrap_or_default());
            c.args(words.next().unwrap_or_default().split_whitespace());
            c
        };
        let out = self.dir.join(format!("{how}.out"));
        let err = self.dir.join(format!("{how}.err"));
        let file = |p: &Path| Stdio::from(std::fs::File::create(p).expect("a file"));
        let mut child = (command.current_dir(&self.dir))
            .stdout(file(&out))
            .stderr(file(&err))
            .spawn()
            .expect("the program starts");
        let end = Instant::now() + Duration::from_secs(120);
        let code = loop {
            if let Some(status) = child.try_wait().expect("its status") {
                break status.code();
            }
            if Instant::now() > end {
                let _ = child.kill();
                let _ = child.wait();
                panic!("{how}: still running after 120 s in {}", self.dir.display());
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        (std::fs::read_to_string(&out).unwrap_or_default(), code)
    }

    /// Checks that each way of running it prints `want` and ends well.
    fn prints(self, ways: &[&str], megabytes: usize, want: &str) {
        for how in ways {
            let (out, code) = self.run(how, megabytes);
            let err = std::fs::read_to_string(self.dir.join(format!("{how}.err")));
            let err = err.unwrap_or_default();
            let from = err.char_indices().rev().nth(800).map_or(0, |(i, _)| i);
            let err = &err[from..];
            assert_eq!((out.as_str(), code), (want, Some(0)), "{how}: {err}");
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

const ALL: &[&str] = &["run", "native", "build"];
const NATIVE: &[&str] = &["native", "build"];

/// `what: panicked: …` for each of `whats`, and the last line.
fn all_panic(whats: &[&str]) -> String {
    let lines: String = whats.iter().map(|w| format!("{w}: {STACK}\n")).collect();
    lines + "goes on\n"
}

#[test]
fn every_walk_over_a_deep_json_value_panics() {
    Program::new(
        "json",
        r#"fn main() {
    const n = LEVELS
    const (a, b) = (wrap(n), wrap(n))
    tried("text", () => json.stringify(a).len())
    tried("of", () => if json.of(a).is_null() { 1 } else { 2 })
    tried("print", () => `{a}`.len())
    tried("equal", () => if a == b { 1 } else { 2 })
    tried("in a list", () => if [a].contains(b) { 1 } else { 2 })
    tried("key", () => Set.of([[`{n}`]]).len() + Set.of([a]).len())
    print("goes on")
}
"#,
    )
    .prints(
        ALL,
        8_000,
        &all_panic(&["text", "of", "print", "equal", "in a list", "key"]),
    );
}

#[test]
fn every_walk_over_a_deep_record_panics() {
    Program::new(
        "records",
        r#"fn main() {
    const n = LEVELS
    const a = nodes(n)
    tried("text", () => json.stringify(a).len())
    tried("of", () => if json.of(a).is_null() { 1 } else { 2 })
    tried("print", () => `{a}`.len())
    print("goes on")
}
"#,
    )
    .prints(ALL, 8_000, &all_panic(&["text", "of", "print"]));
}

/// Dropped, a deep value gives all its memory back, again and again; the
/// depths up to `LEVELS`, past which no walk fits the stack, are where a
/// walk and what it made just fit it.
#[test]
fn values_of_any_depth_are_let_go_of() {
    Program::new(
        "drop",
        r#"fn main() {
    for i in 1..=8 {
        const depth = i * i * (LEVELS / 64)
        const j = wrap(depth)
        const text = (spawn json.stringify(j)).wait() catch _ => "deep"
        const same = (spawn json.of(j)).wait() catch _ => Json.Null
        const shown = (spawn shown_of(j)).wait() catch _ => "deep"
        assert text == shown or text == "deep" or shown == "deep"
        assert text == "deep" or text.len() == 2 * depth + 1
        assert i > 1 or not same.is_null()
    }
    for _ in 0..4 {
        assert nodes(LEVELS).id == LEVELS - 1
    }
    let fs: fn() -> Int = () => 0
    for _ in 0..2_000_000 {
        const g = fs
        fs = () => if false { g() } else { 1 }
    }
    print(`goes on {fs()}`)
}
"#,
    )
    .prints(ALL, 8_000, "goes on 1\n");
}

/// Records with no list in between, and the copy a `Shared` makes for
/// tasks on other cores.
#[test]
fn links_and_shared_copies_panic_too() {
    Program::new(
        "links",
        r#"fn links(n: Int) -> Link {
    let at = Link()
    for _ in 0..n { at = Link(next: at) }
    at
}

fn main() {
    const a = links(5_000_000)
    const b = links(5_000_000)
    tried("equal", () => if a == b { 1 } else { 2 })
    tried("print", () => `{a}`.len())
    tried("text", () => json.stringify(a).len())
    print("goes on")
}
"#,
    )
    .prints(NATIVE, 8_000, &all_panic(&["equal", "print", "text"]));
    // `run --native` has one thread at a time: nothing is copied.
    Program::new(
        "shared",
        r#"fn main() ! Error {
    assert (try (spawn cores nodes(2)).wait()).id == 1
    const a = nodes(LEVELS)
    tried("shared", () => Shared(a).get().id)
    print(a.id)
}
"#,
    )
    .prints(&["build"], 8_000, &format!("shared: {STACK}\n2999999\n"));
}

#[test]
fn a_deep_value_prints_in_time_for_its_size() {
    Program::new(
        "print",
        "fn main() {\n    print(`{nodes(400_000)}`.len())\n}\n",
    )
    .prints(NATIVE, 8_000, "10288890\n");
}

/// A walk that stopped leaves nothing behind: the same task, and the
/// others on its thread, go on to print and compare as ever.
#[test]
fn walks_after_one_that_stopped_are_as_ever() {
    let one = format!("deep: {STACK}\n1 {{\"a\":[1,2]}} [Node(id: 1, kids: [])] true false 2\n");
    Program::new(
        "after",
        r#"fn main() ! Error {
    const (a, b) = (wrap(LEVELS), wrap(2))
    for _ in 0..3 {
        tried("deep", () => `{a}`.len())
        const j = try json.parse(`\{"a": [1, 2]}`)
        const list = [Node(id: 1, kids: [])]
        print(json.of(1), j, list, b == wrap(2), b == wrap(3), Set.of([1], [2], [1]).len())
    }
}
"#,
    )
    .prints(ALL, 8_000, &one.repeat(3));
}

#[test]
fn json_text_past_1_gb_is_a_panic() {
    let whats = ["parts", "shared", "printed", "one text"];
    let want: String = whats.iter().map(|w| format!("{w}: {LONG}\n")).collect();
    let want = format!("{want}{{\"goes\":\"on\"}}\n");
    Program::new(
        "long",
        r#"fn main() {
    const s = "x".repeat(1 << 26)
    let parts: [String] = []
    for _ in 0..17 { parts.push(s) }
    let doc = json.of(s)
    for _ in 0..60 { doc = Json.Array(items: [doc, doc]) }
    tried("parts", () => json.stringify(parts).len())
    tried("shared", () => json.stringify(doc).len())
    tried("printed", () => `{doc}`.len())
    tried("one text", () => json.stringify("y".repeat((1 << 30) - 1)).len())
    print(json.stringify((goes: "on")))
}
"#,
    )
    .prints(ALL, 6_000, &want);
}

/// Any other value shown as text past 1 GB: a panic too, and a quick one
/// for a small value that holds one part many times over (spec 5.6).
#[test]
fn shown_text_past_1_gb_is_a_panic() {
    const SHOWN: &str = "panicked: out of memory: a value shown as text of more than 1 GB: print it in parts, one at a time (spec 5.6)";
    let want: String = ["list", "shared"]
        .iter()
        .map(|w| format!("{w}: {SHOWN}\n"))
        .collect();
    Program::new(
        "shown",
        r#"type Twice {
    text: String
    kids: [Twice]
}

fn main() {
    const s = "x".repeat(1 << 26)
    let parts: [String] = []
    for _ in 0..17 { parts.push(s) }
    let twice = Twice(text: s, kids: [])
    for _ in 0..60 { twice = Twice(text: s, kids: [twice, twice]) }
    tried("list", () => `{parts}`.len())
    tried("shared", () => String(twice).len())
    print(`{parts.len()} {twice.kids.len()}`)
}
"#,
    )
    .prints(ALL, 6_000, &format!("{want}17 2\n"));
}

/// Escapes make a text six times as long: 200 MB of it is past 1 GB, as a
/// value and as a dict's key. (The interpreter would take 4 GB for it.)
#[test]
fn one_text_that_escapes_make_too_long_is_a_panic() {
    Program::new(
        "escapes",
        r#"fn main() {
    const text = "\u{1}".repeat(200_000_000)
    let keys: {String: Int} = {:}
    keys[text] = 1
    tried("text", () => json.stringify(text).len())
    tried("key", () => json.stringify(keys).len())
}
"#,
    )
    .prints(NATIVE, 6_000, &format!("text: {LONG}\nkey: {LONG}\n"));
}

/// A process gives back a value deeper than `json.parse` reads.
#[test]
fn a_process_gives_back_a_deep_value() {
    Program::new(
        "process",
        r#"fn main() ! Error {
    const back = try (spawn process nodes(40_000)).wait()
    print(back.id, back == nodes(40_000))
}
"#,
    )
    .prints(ALL, 8_000, "39999 true\n");
}

#[test]
fn many_tasks_read_deep_text_at_once() {
    Program::new(
        "tasks",
        r#"fn depth(text: String) -> Int ! JsonError {
    const node = try json.decode<Node>(text, max_depth: 10_000)
    if json.stringify(node) == text { text.len() } else { 0 }
}

fn main() ! Error {
    const text = `\{"id":1,"kids":[`.repeat(4_999) + `\{"id":2,"kids":[]}` + "]}".repeat(4_999)
    let tasks: [Task<Int>] = []
    for _ in 0..64 { tasks.push(spawn cores depth(text)) }
    let all = 0
    for t in tasks { all += try t.wait() }
    print(all == 64 * text.len())
}
"#,
    )
    .prints(ALL, NO_LIMIT, "true\n");
}

#[test]
fn a_large_array_is_read_item_by_item_in_little_memory() {
    let p = Program::new(
        "items",
        r#"use std.fs

type Order {
    id: Int
    note: String
}

fn main() ! Error {
    const all = try json.items<Order>(try fs.chunks("orders.json", 65_536)).count(o => o.id >= 0)
    print(all)
}
"#,
    );
    let item = format!("{{\"id\":7,\"note\":\"{}\"}}", "n".repeat(1_000));
    let text = format!("[{}]", vec![item; 300_000].join(","));
    std::fs::write(p.dir.join("orders.json"), text).expect("a file");
    p.prints(NATIVE, 1_400, "300000\n");
}
