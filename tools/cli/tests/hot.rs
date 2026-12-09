// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --hot` (spec 10.5): a function changed while the program
//! runs is swapped in at its next call, and the program's values are
//! kept; a new type runs the program again from its start, naming it. A
//! changed `gpu fn` rebuilds the pipelines that use it.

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

/// The program's lines as they come, and its messages once it ends.
fn start(dir: &std::path::Path) -> (std::process::Child, mpsc::Receiver<String>) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["run", "--hot", "main.kav"])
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

#[test]
fn a_changed_function_is_swapped_in_keeping_values() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-hot-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), PROGRAM).unwrap();
    let (mut child, rx) = start(&dir);
    assert_eq!(next(&rx), "1");
    std::fs::write(dir.join("main.kav"), PROGRAM.replace("n + 1", "n + 1000")).unwrap();
    // Counted by ones until the swap, then by thousands, from where it was.
    let mut last: i64 = 1;
    let swapped = loop {
        let n: i64 = next(&rx).parse().unwrap();
        if n - last == 1000 {
            break last;
        }
        assert_eq!(n, last + 1, "counted by ones before the swap");
        last = n;
    };
    assert!(swapped >= 1, "the values were kept: {swapped}");
    // A new type can't keep the values: it runs again from its start.
    let typed = format!("{}\ntype Extra {{\n    x: Int\n}}\n", PROGRAM);
    std::fs::write(dir.join("main.kav"), typed).unwrap();
    let again = loop {
        let line = next(&rx);
        if line == "1" {
            break true;
        }
    };
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(again, "it ran again from its start");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains(
            "-- functions swapped: main.kav changed
"
        ),
        "{said}"
    );
    assert!(
        said.contains(
            "-- running again: main.kav added the type `Extra`
"
        ),
        "{said}"
    );
}

#[test]
fn a_changed_gpu_fn_rebuilds_its_pipeline_and_nothing_else() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-hot-gpu-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), DRAWING).unwrap();
    let (mut child, rx) = start(&dir);
    let first = next(&rx);
    if first == "no GPU" {
        let _ = child.kill();
        let _ = child.wait();
        eprintln!("skipped: this machine has no GPU");
        return;
    }
    assert_eq!(first, "0 255 0", "red at first");
    let green = DRAWING.replace("(1.0, 0.0, 0.0, 1.0)", "(0.0, 1.0, 0.0, 1.0)");
    std::fs::write(dir.join("main.kav"), green).unwrap();
    // Red frames until the swap, then green ones, counting on: the
    // canvas, the pipeline and the count were kept.
    let mut last = 0;
    loop {
        let line = next(&rx);
        let parts: Vec<i64> = line.split(' ').map(|p| p.parse().unwrap()).collect();
        assert_eq!(parts[0], last + 1, "counted on, not run again: {line}");
        last = parts[0];
        if parts[1..] == [0, 255] {
            break;
        }
        assert_eq!(parts[1..], [255, 0], "red before the swap: {line}");
    }
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        said.contains("-- functions swapped: main.kav changed"),
        "{said}"
    );
    assert!(!said.contains("running again"), "{said}");
}
