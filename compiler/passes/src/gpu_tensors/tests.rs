// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tests of `gpu_tensors.rs`: which programs reach the GPU's tensor
//! operations, and which reads of a tensor's numbers fetch them.

use kavach_kir::RtOp;
use kavach_kir::ir::{ExprKind, Program, Stmt};

fn lowered(src: &str) -> Program {
    let c = kavach_driver::compile(src, "t.kav", Default::default());
    kavach_lower::lower(&c).expect("lowers")
}

/// How many `op`s the program's `main` has, and its whole program.
fn ops(p: &Program, op: RtOp) -> (usize, usize) {
    let count = |f: &kavach_kir::ir::Function| {
        let mut n = 0;
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            n += usize::from(matches!(&e.kind, ExprKind::Rt(o, _) if *o == op));
            false
        });
        n
    };
    let main = count(&p.functions[p.entry as usize]);
    (main, p.functions.iter().map(count).sum())
}

const GPU_FN: &str = "gpu fn half(i: Int32) -> Float32 {\n    Float32(i) * 0.5\n}\n\n";

#[test]
fn a_program_with_no_other_gpu_work_keeps_tensors_on_the_cpu() {
    let src = "use std.tensor\n\nfn main() {\n    const t = tensor.of([1.0, 2.0]) * 2.0\n    print(t.sum(axis: 0).items)\n}\n";
    let p = lowered(src);
    let mut found = Vec::new();
    for f in &p.functions {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(o, _) = &e.kind
                && o.entry() == "kv_rt_gpu"
            {
                found.push(format!("{o:?} in {}", f.name));
            }
            false
        });
    }
    assert!(found.is_empty(), "nothing calls the GPU runtime: {found:?}");
}

#[test]
fn reads_of_a_tensors_numbers_fetch_them_and_printing_it_brings_all_back() {
    let src = format!(
        "use std.tensor\n\n{GPU_FN}fn main() {{\n    const xs: [Int32] = [1, 2, 3, 4]\n    const t = tensor.of(xs.map(i => half(i))) * 2.0\n    print(t.items[1])\n    print(t)\n}}\n"
    );
    let p = lowered(&src);
    assert!(ops(&p, RtOp::GpuTensor).1 > 0, "the GPU's operations stay");
    assert!(ops(&p, RtOp::GpuFetch).0 >= 1, "t.items[1] fetches");
    assert_eq!(ops(&p, RtOp::GpuFetchAll).0, 1, "print(t) brings all back");
}

#[test]
fn a_loop_that_reads_a_tensor_fetches_it_once_before() {
    let src = format!(
        "use std.tensor\n\n{GPU_FN}fn main() {{\n    const xs: [Int32] = [1, 2, 3, 4]\n    const t = tensor.of(xs.map(i => half(i))) + 1.0\n    let s: Float32 = 0.0\n    for i in 0..4 {{\n        s += t.items[i]\n    }}\n    print(s)\n}}\n"
    );
    let p = lowered(&src);
    let main = &p.functions[p.entry as usize];
    let in_loop = main.body.stmts.iter().any(|s| match s {
        Stmt::ForRange { body, .. } => kavach_kir::walk::any_in_block(body, &mut |e| {
            matches!(&e.kind, ExprKind::Rt(RtOp::GpuFetch, _))
        }),
        _ => false,
    });
    assert!(!in_loop, "no fetch in the loop");
    assert!(ops(&p, RtOp::GpuFetch).0 >= 1, "one before it");
}
