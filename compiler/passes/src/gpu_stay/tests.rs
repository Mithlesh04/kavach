// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tests of `gpu_stay.rs`: which reads of a list kept on the GPU fetch it.

use kavach_kir::RtOp;
use kavach_kir::ir::ExprKind;

/// How many of each op the program's `main` has.
fn ops(src: &str, op: RtOp) -> usize {
    let c = kavach_driver::compile(src, "t.kav", Default::default());
    let program = kavach_lower::lower(&c).expect("lowers");
    let main = &program.functions[program.entry as usize];
    let mut n = 0;
    kavach_kir::walk::any_in_block(&main.body, &mut |e| {
        n += usize::from(matches!(&e.kind, ExprKind::Rt(o, _) if *o == op));
        false
    });
    n
}

#[test]
fn a_loop_of_maps_fetches_once_after_it() {
    let src = "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    let xs: [Int32] = [1, 2]\n    for _ in 0..9 {\n        xs = xs.map(step)\n    }\n    let t = 0\n    for i in 0..xs.len() {\n        t += Int(xs[i])\n    }\n    print(t)\n}\n";
    assert_eq!(ops(src, RtOp::GpuMapStay), 1);
    // One fetch before the second loop: none for `xs.len()`, which
    // reads no items, nor for the `map`'s own list.
    assert_eq!(ops(src, RtOp::GpuFetch), 1);
}

/// Setting items of a list in GPU memory sends them there: the list
/// isn't brought back for it (spec 15.7).
#[test]
fn setting_items_doesnt_fetch() {
    let src = "gpu fn step(x: Int32) -> Int32 {
x + 1
}

fn main() {
let xs: [Int32] = [1, 2, 3]
xs = xs.map(step)
xs[0] = 7
xs[1:3] = [8, 9]
xs = xs.map(step)
print(xs.len())
}
";
    assert_eq!(ops(src, RtOp::GpuFetch), 0);
}

#[test]
fn a_map_only_a_sum_reads_stays_on_the_gpu() {
    let src = "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    const xs: [Int32] = [1, 2]\n    print(xs.map(step).sum(x => x))\n}\n";
    assert_eq!(ops(src, RtOp::GpuMapStay), 1);
    assert_eq!(ops(src, RtOp::GpuMap), 0);
    assert_eq!(ops(src, RtOp::GpuFetch), 0);
}

#[test]
fn a_sum_min_or_max_reads_the_list_on_the_gpu() {
    let src = "gpu fn step(x: Int32) -> Int32 {
x + 1
}

fn main() {
let xs: [Int32] = [1, 2]
for _ in 0..9 {
    xs = xs.map(step)
}
print(xs.sum(x => x))
print(xs.max())
}
";
    assert_eq!(ops(src, RtOp::GpuSum), 1);
    assert_eq!(ops(src, RtOp::GpuMax), 1);
    assert_eq!(ops(src, RtOp::GpuFetch), 0);
}

#[test]
fn a_filter_kept_in_a_variable_stays_on_the_gpu() {
    let src = "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    let xs: [Int32] = [1, 2]\n    xs = xs.map(step)\n    let ys = xs.filter(x => x > 1)\n    ys = ys.map(step)\n    print(ys)\n}\n";
    assert_eq!(ops(src, RtOp::GpuFilterStay), 1);
    assert_eq!(ops(src, RtOp::GpuMapStay), 2);
    // Only `print(ys)` reads a list on the CPU.
    assert_eq!(ops(src, RtOp::GpuFetch), 1);
}

/// A slice of a list in GPU memory reads it there, and stays there
/// when it is kept or only a GPU op reads it (spec 15.4).
#[test]
fn a_slice_of_a_list_on_the_gpu_is_made_there() {
    let src = "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    let xs: [Int32] = [1, 2]\n    xs = xs.map(step)\n    const ys = xs[0:1]\n    print(xs[::-1].sum(x => x))\n    print(ys)\n}\n";
    assert_eq!(ops(src, RtOp::GpuSliceStay), 2);
    // Only `print(ys)` reads a list on the CPU.
    assert_eq!(ops(src, RtOp::GpuFetch), 1);
}

#[test]
fn a_map_of_a_value_not_kept_copies_back() {
    let src = "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    const xs: [Int32] = [1, 2]\n    print(xs.map(step))\n}\n";
    assert_eq!(ops(src, RtOp::GpuMapStay), 0);
    assert_eq!(ops(src, RtOp::GpuFetch), 0);
}

/// A swarm moved by a GPU `map` each frame is drawn where it is: a list
/// passed to `frame.draw` is not brought back (decision 0106).
#[test]
fn a_list_drawn_is_not_fetched() {
    let src = "use std.window
use std.gpu

type Corner {
x: Float32
y: Float32
}

type Dot {
x: Float32
y: Float32
}

type Lit {
position: (Float32, Float32, Float32, Float32)
}

gpu fn step(d: Dot) -> Dot {
Dot(x: d.x + 0.01, y: d.y)
}

gpu vertex fn place(c: Corner, d: Dot) -> Lit {
Lit(position: (c.x + d.x, c.y + d.y, 0.0, 1.0))
}

gpu fragment fn glow(l: Lit) -> (Float32, Float32, Float32, Float32) {
(1.0, 1.0, 1.0, 1.0)
}

fn main() ! Error uses Window {
const win = try window.open(\"Swarm\", 64, 64)
const screen = try gpu.screen(win)
const p = gpu.pipeline(place, glow)
const square = [Corner(x: 0.0, y: 0.0), Corner(x: 0.1, y: 0.0), Corner(x: 0.0, y: 0.1)]
let swarm = [Dot(x: 0.0, y: 0.0), Dot(x: 0.5, y: 0.5)]
for _ in 0..10 {
    swarm = swarm.map(step)
    const frame = try screen.frame()
    frame.draw(p, square, instances: swarm)
    frame.show()
}
}
";
    assert_eq!(ops(src, RtOp::GpuFetch), 0);
}

/// A loop of `gpu.run`s leaves its list on the GPU: neither the runs nor
/// their loop on the CPU fetch it, nor `xs.len()`; the print after does,
/// once (spec 15.7).
#[test]
fn a_loop_of_runs_fetches_once_after_it() {
    let src = "use std.gpu\n\ngpu kernel fn bump(i: Int32, inout xs: [Int32], by: Int32) {\n    xs[i] = xs[i] + by\n}\n\nfn main() {\n    let xs: [Int32] = [1, 2]\n    for _ in 0..9 {\n        gpu.run(bump, xs.len(), xs, 2)\n    }\n    print(xs)\n}\n";
    assert_eq!(ops(src, RtOp::GpuRunStay), 1);
    assert_eq!(ops(src, RtOp::GpuRun), 0);
    assert_eq!(ops(src, RtOp::GpuFetch), 1);
}

/// A list the loop's condition sets is fetched in the loop, each round.
#[test]
fn a_list_the_condition_sets_isnt_fetched_before_the_loop() {
    let src = "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    let xs: [Int32] = [1, 2]\n    let n = 0\n    let t = 0\n    while (if n < 5 {\n        xs = xs.map(step)\n        true\n    } else { false }) {\n        t += Int(xs[1])\n        n += 1\n    }\n    print(t)\n}\n";
    let c = kavach_driver::compile(src, "t.kav", Default::default());
    let program = kavach_lower::lower(&c).expect("lowers");
    let main = &program.functions[program.entry as usize];
    let in_loop = main.body.stmts.iter().any(|s| match s {
        kavach_kir::ir::Stmt::While { body, .. } => {
            kavach_kir::walk::any_in_block(body, &mut |e| {
                matches!(&e.kind, ExprKind::Rt(RtOp::GpuFetch, _))
            })
        }
        _ => false,
    });
    assert!(in_loop);
}
