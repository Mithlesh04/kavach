// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernels of chains of `map`s (spec 15.2), written from whole
//! programs.

use crate::tests::kernel_of;
use kavach_kir::{ExprKind, RtOp, walk};

#[test]
fn chained_maps_become_one_kernel() {
    // `xs.map(f).map(g)`: one `GpuMap`, whose kernel calls the second
    // function on the first's result, with both closures' captures.
    let src = "gpu fn scale(x: Float32, k: Float32) -> Float32 {\n    x * k\n}\n\ngpu fn shift(x: Float32, d: Float32) -> Float32 {\n    x + d\n}\n\nfn main() {\n    let xs: [Float32] = [1.0]\n    const k: Float32 = 2.0\n    const d: Float32 = 0.5\n    print(xs.map(x => scale(x, k)).map(y => shift(y, d)))\n}\n";
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut maps = 0;
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::GpuMap, _) = &e.kind {
                maps += 1;
            }
            false
        });
    }
    assert_eq!(maps, 1, "two maps fused into one");
    let text = kernel_of(src);
    assert!(
        text.contains("cap1 = ") && text.contains("cap2 = "),
        "{text}"
    );
    let call = text
        .lines()
        .find(|l| l.contains("out[i] ="))
        .unwrap_or_default();
    // The second function's call holds the first's: `f2(f1(item))`.
    assert!(call.contains("f2(f1("), "{call}");
}

/// A record-taking function twice in a chain, `balls.map(fall).map(fall)`:
/// each kernel is valid WGSL, or there is none and the CPU runs the chain,
/// never one that calls the function with the record it takes field by
/// field.
#[test]
fn a_record_function_twice_in_a_chain() {
    let src = "type Ball {
    y: Int32
    vy: Int32
}

gpu fn fall(b: Ball) -> Ball {
    const vy = b.vy - 10
    Ball(y: b.y + vy, vy: vy)
}

fn main() {
    print(fall(fall(Ball(y: 100, vy: 0))).y)
    const balls = [Ball(y: 100, vy: 0), Ball(y: 50, vy: 20)]
    print(balls.map(fall).map(fall).map(b => b.y))
}
";
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut kernels = Vec::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::GpuMap | RtOp::GpuMapStay, args) = &e.kind
                && let ExprKind::Str(s) = &args[2].kind
                && !s.is_empty()
            {
                kernels.push(s.clone());
            }
            false
        });
    }
    for text in kernels {
        if let Some(e) = kavach_runtime_gpu::wgsl_errors(&text) {
            panic!("{e}\n{text}");
        }
    }
}
