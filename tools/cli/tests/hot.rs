// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --hot` (spec 10.5), in the interpreter and with
//! `--native`: a function changed while the program runs is swapped in at
//! its next call, and the program's values are kept; a change with errors
//! leaves it as it was; a new type runs the program again from its start,
//! naming it; a record's fields added or removed keep the values. A
//! changed `gpu fn` rebuilds the pipelines that use it. In native code, a
//! package's C keeps its state across a change.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

const PROGRAM: &str = "use std.time

fn update(n: Int) -> Int {
    n + 1
}

fn main() uses Clock {
    let n = 0
    for _ in 0..400 {
        n = update(n)
        print(n)
        time.sleep(50.ms)
    }
}
";

/// A program drawing into a canvas each frame through one pipeline, and
/// printing the frame's number and its pixel's red and green.
const DRAWING: &str = "use std.gpu
use std.time

type Corner {
    x: Float32
    y: Float32
}

type Spot {
    position: (Float32, Float32, Float32, Float32)
}

gpu vertex fn place(c: Corner) -> Spot {
    Spot(position: (c.x, c.y, 0.0, 1.0))
}

gpu fragment fn paint(s: Spot) -> (Float32, Float32, Float32, Float32) {
    (1.0, 0.0, 0.0, 1.0)
}

fn drawn(canvas: Canvas, pipe: Pipeline<Corner, NoInput, NoInput, NoInput>) -> [UInt8] ! GpuError uses Window {
    const frame = try canvas.frame()
    frame.clear(0.0, 0.0, 0.0)
    frame.draw(pipe, [Corner(x: -1.0, y: -1.0), Corner(x: 3.0, y: -1.0), Corner(x: -1.0, y: 3.0)])
    frame.show()
    canvas.pixels()
}

fn main() uses Window, Clock {
    const canvas = gpu.canvas(1, 1) catch _ => {
        print(\"no GPU\")
        return
    }
    const pipe = gpu.pipeline(place, paint)
    for i in 0..400 {
        const px = drawn(canvas, pipe) catch _ => return
        print(`{i} {px[0]} {px[1]}`)
        time.sleep(50.ms)
    }
}
";

/// The engines: the interpreter, and native code.
const ENGINES: [&[&str]; 2] = [&["run", "--hot"], &["run", "--hot", "--native"]];

/// `kavach <args> <file>` in `dir`: the program's lines as they come,
/// and its messages once it ends.
fn start(
    dir: &std::path::Path,
    args: &[&str],
    file: &str,
) -> (std::process::Child, mpsc::Receiver<String>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .arg(file)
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

/// The next line, waiting at most half a minute.
fn next(rx: &mpsc::Receiver<String>) -> String {
    rx.recv_timeout(Duration::from_secs(30)).expect("a line")
}

/// A new folder of this test's own, for engine `e`.
fn folder(name: &str, e: usize) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-hot-{name}-{e}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Reads numbers until one is `step` more than the one before, each
/// before it one more than the last: the swap. The last before it.
fn swapped(rx: &mpsc::Receiver<String>, mut last: i64, step: i64) -> i64 {
    loop {
        let n: i64 = next(rx).parse().unwrap();
        if n - last == step {
            return last;
        }
        assert_eq!(n, last + 1, "counted by ones before the swap");
        last = n;
    }
}

#[test]
fn a_changed_function_is_swapped_in_keeping_values() {
    for (e, args) in ENGINES.iter().enumerate() {
        let dir = folder("count", e);
        std::fs::write(dir.join("main.kav"), PROGRAM).unwrap();
        let (mut child, rx) = start(&dir, args, "main.kav");
        assert_eq!(next(&rx), "1", "{args:?}");
        let more = PROGRAM.replace("n + 1", "n + 1000");
        std::fs::write(dir.join("main.kav"), &more).unwrap();
        // Counted by ones until the swap, then by thousands, from where it was.
        let before = swapped(&rx, 1, 1000);
        assert!(before >= 1, "the values were kept: {before}");
        // A change with errors leaves the program as it was.
        std::fs::write(dir.join("main.kav"), more.replace("n + 1000", "n +")).unwrap();
        let mut last: i64 = before + 1000;
        for _ in 0..20 {
            let n: i64 = next(&rx).parse().unwrap();
            assert_eq!(n, last + 1000, "{args:?}: went on as it was");
            last = n;
        }
        // A new type can't keep the values: it runs again from its start.
        let typed = format!("{more}\ntype Extra {{\n    x: Int\n}}\n");
        std::fs::write(dir.join("main.kav"), typed).unwrap();
        while next(&rx) != "1000" {}
        let _ = child.kill();
        let output = child.wait_with_output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let said = String::from_utf8_lossy(&output.stderr);
        for line in [
            "-- functions swapped: main.kav changed\n",
            "-- main.kav changed and has errors: the program goes on as it was\n",
            "-- running again: main.kav added the type `Extra`\n",
        ] {
            assert!(said.contains(line), "{args:?}: {said}");
        }
    }
}

/// A package whose C keeps a running total, and a program adding to it.
const COUNTER_TOML: &str = "[package]
name = \"counter\"
unsafe = true

[c]
sources = [\"c/counter.c\"]
";

const COUNTER_C: &str = "static int total = 0;
int counter_add(int n) { total += n; return total; }
";

const COUNTER_LIB: &str = "extern c \"counter\" {
    fn counter_add(n: Int32) -> Int32
}

pub(out) fn add(n: Int32) -> Int32 {
    unsafe { counter_add(n) }
}
";

const APP_TOML: &str = "[package]
name = \"app\"

[dependencies]
counter = { path = \"../counter\", unsafe = true }
";

const APP_MAIN: &str = "use counter
use std.time

fn step() -> Int32 {
    counter.add(1)
}

fn main() uses Clock {
    for _ in 0..400 {
        print(step())
        time.sleep(50.ms)
    }
}
";

#[test]
fn a_packages_c_keeps_its_state_across_a_swap() {
    let dir = folder("c", 1);
    let write = |path: &str, text: &str| {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("counter/kavach.toml", COUNTER_TOML);
    write("counter/c/counter.c", COUNTER_C);
    write("counter/src/lib.kav", COUNTER_LIB);
    write("app/kavach.toml", APP_TOML);
    write("app/src/main.kav", APP_MAIN);
    let (mut child, rx) = start(&dir.join("app"), ENGINES[1], "src/main.kav");
    let Ok(first) = rx.recv_timeout(Duration::from_secs(60)) else {
        let _ = child.kill();
        let said = child.wait_with_output().unwrap();
        let said = String::from_utf8_lossy(&said.stderr);
        assert!(
            said.contains("C compiler") || said.contains("MSVC"),
            "{said}"
        );
        println!("not run: no C compiler here: {said}");
        return;
    };
    assert_eq!(first, "1");
    write("app/src/main.kav", &APP_MAIN.replace("add(1)", "add(1000)"));
    // The C total goes on from where it was, by thousands now.
    let before = swapped(&rx, 1, 1000);
    assert!(before >= 1, "{before}");
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("-- functions swapped: src/main.kav changed"),
        "{said}"
    );
}

#[test]
fn a_changed_gpu_fn_rebuilds_its_pipeline_and_nothing_else() {
    for (e, args) in ENGINES.iter().enumerate() {
        let dir = folder("gpu", e);
        std::fs::write(dir.join("main.kav"), DRAWING).unwrap();
        let (mut child, rx) = start(&dir, args, "main.kav");
        let first = next(&rx);
        if first == "no GPU" {
            let _ = child.kill();
            let _ = child.wait();
            println!("not run: this machine has no GPU");
            return;
        }
        assert_eq!(first, "0 255 0", "{args:?}: red at first");
        let green = DRAWING.replace("(1.0, 0.0, 0.0, 1.0)", "(0.0, 1.0, 0.0, 1.0)");
        std::fs::write(dir.join("main.kav"), green).unwrap();
        // Red frames until the swap, then green ones, counting on: the
        // canvas, the pipeline and the count were kept.
        let mut last = 0;
        loop {
            let line = next(&rx);
            let parts: Vec<i64> = line.split(' ').map(|p| p.parse().unwrap()).collect();
            assert_eq!(parts[0], last + 1, "{args:?}: counted on: {line}");
            last = parts[0];
            if parts[1..] == [0, 255] {
                break;
            }
            assert_eq!(
                parts[1..],
                [255, 0],
                "{args:?}: red before the swap: {line}"
            );
        }
        let _ = child.kill();
        let output = child.wait_with_output().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let said = String::from_utf8_lossy(&output.stderr);
        assert!(
            said.contains("-- functions swapped: main.kav changed"),
            "{args:?}: {said}"
        );
        assert!(!said.contains("running again"), "{args:?}: {said}");
    }
}

/// A program moving a player each frame, printing what it shows.
const PLAYER: &str = "use std.time

type Player {
    x: Int
    speed: Int = 1
}

fn update(p: Player) -> Player {
    Player(x: p.x + p.speed, speed: p.speed)
}

fn shown(p: Player) -> String {
    `{p.x}`
}

fn main() uses Clock {
    let p = Player(x: 0)
    for _ in 0..400 {
        p = update(p)
        print(shown(p))
        time.sleep(50.ms)
    }
}
";

/// The next line's numbers, reading on until one has `parts` numbers.
fn numbers(rx: &mpsc::Receiver<String>, parts: usize) -> Vec<i64> {
    loop {
        let line = next(rx);
        let found: Vec<i64> = line.split(' ').filter_map(|p| p.parse().ok()).collect();
        if found.len() == parts {
            return found;
        }
    }
}

#[test]
fn a_records_fields_change_keeping_its_values() {
    let dir = folder("fields", 0);
    let file = dir.join("main.kav");
    std::fs::write(&file, PLAYER).unwrap();
    let (mut child, rx) = start(&dir, ENGINES[0], "main.kav");
    assert_eq!(next(&rx), "1");
    // A field added with a default: the player has it, and is where it was.
    let added = PLAYER
        .replace("speed: Int = 1\n", "speed: Int = 1\n    hp: Int = 100\n")
        .replace("speed: p.speed)", "speed: p.speed, hp: p.hp - 1)")
        .replace("`{p.x}`", "`{p.x} {p.hp}`");
    std::fs::write(&file, &added).unwrap();
    let [x, hp] = numbers(&rx, 2)[..] else {
        panic!()
    };
    assert!(
        x > 1 && (hp == 99 || hp == 100),
        "kept, with the default: {x} {hp}"
    );
    assert_eq!(numbers(&rx, 2), [x + 1, hp - 1]);
    // A field removed: the rest stays.
    let removed = added
        .replace("    speed: Int = 1\n", "")
        .replace(
            "Player(x: p.x + p.speed, speed: p.speed, ",
            "Player(x: p.x + 1, ",
        )
        .replace("`{p.x} {p.hp}`", "`{p.x} {p.hp} 0`");
    std::fs::write(&file, &removed).unwrap();
    let [x2, hp2, _] = numbers(&rx, 3)[..] else {
        panic!()
    };
    assert!(x2 > x && hp2 < hp && x2 - x == hp - hp2, "kept: {x2} {hp2}");
    // A field added with no default: the program runs again.
    let no_default = removed
        .replace("hp: Int = 100\n", "hp: Int = 100\n    mana: Int\n")
        .replace("hp: p.hp - 1)", "hp: p.hp - 1, mana: 0)")
        .replace("Player(x: 0)", "Player(x: 0, mana: 0)");
    std::fs::write(&file, no_default).unwrap();
    while numbers(&rx, 3) != [1, 99, 0] {}
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        said.matches("-- functions swapped: main.kav changed\n")
            .count(),
        2,
        "{said}"
    );
    let why = "-- running again: main.kav added the field `mana` to `Player` with no default\n";
    assert!(said.contains(why), "{said}");
    // In native code, the fields changing runs the program again.
    let dir = folder("fields", 1);
    std::fs::write(dir.join("main.kav"), PLAYER).unwrap();
    let (mut child, rx) = start(&dir, ENGINES[1], "main.kav");
    assert_eq!(next(&rx), "1");
    std::fs::write(dir.join("main.kav"), &added).unwrap();
    while numbers(&rx, 2) != [1, 99] {}
    let _ = child.kill();
    let said = child.wait_with_output().unwrap().stderr;
    let said = String::from_utf8_lossy(&said);
    assert!(
        said.contains("-- running again: main.kav changed the type `Player`\n"),
        "{said}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn running_code_using_a_removed_field_runs_the_program_again() {
    let dir = folder("removed", 0);
    let file = dir.join("main.kav");
    let reads = PLAYER.replace("print(shown(p))", "print(p.x * p.speed)");
    std::fs::write(&file, &reads).unwrap();
    let (mut child, rx) = start(&dir, ENGINES[0], "main.kav");
    assert_eq!(next(&rx), "1");
    // `main` is running, and reads `p.speed` each frame.
    let removed = reads
        .replace("    speed: Int = 1\n", "")
        .replace("p.x + p.speed, speed: p.speed", "p.x + 1")
        .replace("p.x * p.speed", "p.x * 1000");
    std::fs::write(&file, removed).unwrap();
    while next(&rx) != "1000" {}
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let said = String::from_utf8_lossy(&output.stderr);
    let why = "-- running again: main.kav removed the field `speed` of `Player`, which running code uses\n";
    assert!(said.contains(why), "{said}");
}
