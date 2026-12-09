// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernels of unsafe kernels, run in groups (spec 15.9), written from
//! whole programs and checked as WGSL with no GPU.

use kavach_kir::{ExprKind, RtOp, walk};

/// The kernel text of the first `gpu.run` in `src`, a package allowed
/// `unsafe`, checked as WGSL with each group size given.
fn group_kernel(src: &str) -> String {
    let options = kavach_driver::Options {
        allow_unsafe: true,
        ..Default::default()
    };
    let c = kavach_driver::compile(src, "main.kav", options);
    assert!(!c.has_errors(), "{}", c.render());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut text = String::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::GpuRun | RtOp::GpuRunStay, args) = &e.kind
                && let ExprKind::Str(s) = &args[2].kind
                && text.is_empty()
            {
                text = s.clone();
            }
            false
        });
    }
    for size in [1, 64, 256] {
        let line = format!("const group_size: u32 = {size}u;");
        let sized = text.replacen(crate::group::SIZE_LINE, &line, 1);
        if let Some(e) = kavach_runtime_gpu::wgsl_errors(&sized) {
            panic!("{e}\n{sized}");
        }
    }
    text
}

const SUMS: &str = "use std.gpu

type Pair {
    a: Float32
    b: Int32
}

unsafe gpu kernel fn sums(i: Int32, g: Group, inout out: [Float32], xs: [Float32], scale: Float32) {
    let part = gpu.group_memory<Float32>(256)
    let pairs = gpu.group_memory<Pair>(4)
    part[g.local] = if i < xs.len() { xs[i] * scale } else { 0.0 }
    pairs[0] = Pair(a: 1.0, b: g.size)
    gpu.barrier()
    let s = g.size / 2
    while s > 0 {
        if g.local < s {
            part[g.local] = part[g.local] + part[g.local + s]
        }
        gpu.barrier()
        s = s / 2
    }
    if g.local == 0 {
        out[i / g.size] = part[0] * pairs[0].a
    }
}

fn main() {
    let out: [Float32] = [0.0]
    const xs: [Float32] = [1.0, 2.0]
    gpu.run(sums, 256, out, xs, 1.0, group: 256)
    print(out)
}
";

#[test]
fn a_group_kernel_shares_memory_and_waits_at_barriers() {
    let k = group_kernel(SUMS);
    assert!(k.contains("// kernel w1 r1\n"), "{k}");
    assert!(k.contains("// group\n"), "{k}");
    assert!(k.contains(crate::group::SIZE_LINE), "{k}");
    assert!(k.contains("@workgroup_size(group_size)"), "{k}");
    // Group memory: 256 words, then 4 records of 2 words; no bindings.
    assert!(k.contains("var<workgroup> b2: array<u32, 256>;"), "{k}");
    assert!(k.contains("var<workgroup> b3: array<u32, 8>;"), "{k}");
    assert!(!k.contains("@binding(4)"), "{k}");
    assert_eq!(k.matches("workgroupBarrier();").count(), 2, "{k}");
    assert!(
        k.contains("@builtin(local_invocation_index) local: u32"),
        "{k}"
    );
    // A stopped number goes on to the end, with its group.
    assert!(!k.contains("if (halted) { return"), "{k}");
}

/// The CPU's run: `GpuGroups` with a member function for each number,
/// which takes the kernel's arguments and gives its `inout` list back.
#[test]
fn a_group_kernel_runs_on_the_cpu_as_members() {
    let options = kavach_driver::Options {
        allow_unsafe: true,
        ..Default::default()
    };
    let c = kavach_driver::compile(SUMS, "main.kav", options);
    let program = kavach_lower::lower(&c).expect("lowered");
    let count = |op: RtOp| {
        let mut n = 0;
        for f in &program.functions {
            walk::any_in_block(&f.body, &mut |e| {
                n += usize::from(matches!(&e.kind, ExprKind::Rt(o, _) if *o == op));
                false
            });
        }
        n
    };
    assert_eq!(count(RtOp::GpuGroups), 1);
    assert_eq!(count(RtOp::GpuBarrier), 2);
    // Each barrier gives the list and both memories and takes them back,
    // and the kernel's end gives the memories; a member gives the list.
    assert_eq!(count(RtOp::GpuGroupGive), 2 * 3 + 2 + 1);
    assert!(program.functions.iter().any(|f| f.name == "sums member"));
}
