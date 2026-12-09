// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The kernels of `gpu.run` (spec 15.7), written from whole programs and
//! checked as WGSL with no GPU.

use kavach_kir::{ExprKind, RtOp, walk};

/// The kernel text of the first `gpu.run` in `src` (empty when the CPU
/// runs it), checked as WGSL.
fn run_kernel(src: &str) -> String {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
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
    if !text.is_empty()
        && let Some(e) = kavach_runtime_gpu::wgsl_errors(&text)
    {
        panic!("{e}\n{text}");
    }
    text
}

const DOTS: &str = "use std.gpu

type Dot {
    x: Float32
    y: Float32
    vx: Float32
    vy: Float32
}

gpu fn ahead(x: Float32, v: Float32, dt: Float32) -> Float32 {
    x + v * dt
}

gpu kernel fn move(i: Int32, inout dots: [Dot], dt: Float32) {
    const d = dots[i]
    dots[i] = Dot(x: ahead(d.x, d.vx, dt), y: ahead(d.y, d.vy, dt), vx: d.vx, vy: d.vy)
}

gpu kernel fn count(i: Int32, inout seen: [Int32], dots: [Dot], extra: Int32) {
    seen[i] = dots.len() + extra
}

fn main() {
    let dots = [Dot(x: 1.0, y: 2.0, vx: 1.0, vy: 0.0)]
    for _ in 0..3 {
        gpu.run(move, dots.len(), dots, 0.5)
    }
    let seen: [Int32] = [0, 0]
    gpu.run(count, 2, seen, dots, 7)
    print(seen)
    print(dots)
}
";

#[test]
fn a_kernel_writes_its_inout_list_in_place() {
    let text = run_kernel(DOTS);
    assert!(text.contains("// kernel w4\n"), "{text}");
    // The list is its buffer, written; `dt` comes in `info`, a uniform.
    assert!(
        text.contains("var<storage, read_write> b0: array<u32>;"),
        "{text}"
    );
    assert!(
        text.contains("var<uniform> info: array<vec4<u32>, 1>;"),
        "{text}"
    );
    assert!(text.contains("set0(") && text.contains("get0("), "{text}");
    assert!(text.contains("bitcast<f32>(info[0u].z)"), "{text}");
    assert!(text.lines().any(|l| l == crate::LOOPS_END), "{text}");
}

#[test]
fn a_list_only_read_is_bound_read_only() {
    let src = DOTS.replace("gpu.run(move, dots.len(), dots, 0.5)", "");
    let text = run_kernel(&src);
    assert!(text.contains("// kernel w1 r4\n"), "{text}");
    assert!(
        text.contains("var<storage, read> b1: array<u32>;"),
        "{text}"
    );
    // `dots.len()`: its length in `info`, after `n` and `seen`'s, in
    // items of 4 words.
    assert!(text.contains("i32((info[0u].z / 4u))"), "{text}");
}

#[test]
fn an_item_out_of_range_stops_with_its_line() {
    let text = run_kernel(
        "use std.gpu

gpu kernel fn shift(i: Int32, inout xs: [Int32]) {
    xs[i] = xs[i + 1]
}

fn main() {
    let xs: [Int32] = [1, 2, 3]
    gpu.run(shift, xs.len(), xs)
    print(xs)
}
",
    );
    assert!(text.contains("halt(29u, bitcast<u32>(j)"), "{text}");
    assert!(text.contains(", 4u)"), "the kernel's line: {text}");
}

/// A list an atomic changes is bound as atomics, and each atomic is the
/// GPU's own: an add checked as `+` is, and a compare-exchange that
/// fails never by chance, in a loop the GPU bounds.
#[test]
fn a_list_atomics_change_is_bound_as_atomics() {
    let text = run_kernel(
        "use std.gpu

gpu kernel fn count(i: Int32, inout cells: [UInt32], xs: [Int32]) {
    const _ = gpu.atomic_add(cells[xs[i]], 1)
    const r = gpu.compare_exchange(cells[0], 0, 7)
    cells[1] = cells[2]
}

fn main() {
    const xs: [Int32] = [0, 1]
    let cells: [UInt32] = [0, 0, 0]
    gpu.run(count, xs.len(), cells, xs)
    print(cells)
}
",
    );
    assert!(text.contains("// kernel a1 r1\n"), "{text}");
    assert!(text.contains("b0: array<atomic<u32>>;"), "{text}");
    assert!(
        text.contains("= add0(") && text.contains("= cx0("),
        "{text}"
    );
    assert!(text.contains("atomicStore(&b0[a], v);"), "{text}");
    assert!(!text.lines().any(|l| l == crate::LOOPS_END), "{text}");
}

/// A list of records is as long as its items, not its words: its length
/// and its range check divide by each item's words.
#[test]
fn a_list_of_records_is_as_long_as_its_items() {
    let text = run_kernel(DOTS);
    assert!(text.contains("(info[0u].y / 4u)"), "{text}");
}

/// A kernel's subgroup calls are the GPU's own (spec 15.8): its header
/// says it needs subgroups, and a sum is checked as `+` is.
#[test]
fn subgroup_calls_are_the_gpus_own() {
    let text = run_kernel(
        "use std.gpu

gpu kernel fn total(i: Int32, inout sums: [Int32], xs: [UInt32]) {
    const s = gpu.subgroup_add(xs[i])
    if gpu.subgroup_exclusive_add(1) == 0 and gpu.subgroup_all(s > 0) {
        sums[0] = gpu.subgroup_min(i) + gpu.subgroup_max(i)
    }
}

fn main() {
    const xs: [UInt32] = [1, 2]
    let sums: [Int32] = [0]
    if gpu.features().subgroups {
        gpu.run(total, xs.len(), sums, xs)
    }
    print(sums)
}
",
    );
    assert!(text.contains("\n// needs subgroups\n"), "{text}");
    assert!(text.contains("sg_sum_u(subgroupAdd("), "{text}");
    assert!(text.contains("sg_sum_i(subgroupExclusiveAdd("), "{text}");
    assert!(
        text.contains("subgroupAll(") && text.contains("subgroupMax("),
        "{text}"
    );
    assert!(
        text.contains("a subgroup's sum doesn't fit in UInt32"),
        "{text}"
    );
}

/// A list of `Int`s or `UInt64`s is bound as 64-bit atomics, its length
/// in items, and the kernel needs the GPU's 64-bit atomics (spec 15.8).
#[test]
fn a_list_of_ints_is_bound_as_64_bit_atomics() {
    let text = run_kernel(
        "use std.gpu

gpu kernel fn pack(i: Int32, inout seen: [UInt64], inout totals: [Int], xs: [UInt32]) {
    const key = (UInt64(xs[i]) << 32) | UInt64(UInt32(i))
    const _ = gpu.atomic_max(seen[0], key)
    const r = gpu.compare_exchange(totals[0], 0, Int(i))
    if r.1 {
        const _ = gpu.atomic_add(totals[1], Int(xs[i]))
    }
}

fn main() {
    const xs: [UInt32] = [1, 2]
    let seen: [UInt64] = [0]
    let totals: [Int] = [0, 0]
    gpu.run(pack, xs.len(), seen, totals, xs)
    print(seen)
}
",
    );
    assert!(text.contains("// kernel a2 a2 r1\n"), "{text}");
    assert!(text.contains("\n// needs atomics64\n"), "{text}");
    assert!(text.contains("b0: array<atomic<u64>>;"), "{text}");
    assert!(text.contains("b1: array<atomic<i64>>;"), "{text}");
    assert!(
        text.contains("shl_lu(") && text.contains("add_l("),
        "{text}"
    );
    assert!(text.contains("(info[0u].y / 2u)"), "{text}");
}

/// A list of records is as long as its items, not its words: its length
/// and its range check divide by each item's words.
#[test]
fn a_list_of_records_is_as_long_as_its_items() {
    let text = run_kernel(DOTS);
    assert!(text.contains("(info[0u].y / 4u)"), "{text}");
}

/// A texture a kernel stores into is a storage texture bound after
/// `stop`, its number a word of the values, and each store stops a pixel
/// outside it with `Texture.store`'s own contract (spec 15.7).
#[test]
fn a_kernel_stores_into_a_storage_texture() {
    let text = run_kernel(
        "use std.gpu

gpu kernel fn fill(i: Int32, inout seen: [Int32], inout t: Texture, size: Int32) {
    seen[i] = i
    t.store(i % size, i / size, (1.0, 0.5, 0.0, 1.0))
}

fn main() uses Window {
    let seen: [Int32] = [0, 0, 0, 0]
    const black: [UInt8] = [0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255]
    let t = gpu.texture(2, 2, black) catch _ => return
    gpu.run(fill, 4, seen, t, 2)
    print(seen)
}
",
    );
    assert!(text.contains("// kernel w1\n// textures 0\n"), "{text}");
    assert!(
        text.contains("@group(0) @binding(3) var ktw0: texture_storage_2d<rgba8unorm, write>;"),
        "{text}"
    );
    assert!(
        text.contains("kstore0(") && text.contains("fn kstore0("),
        "{text}"
    );
    let stop = format!(": {}\n", crate::texture::OUTSIDE);
    assert!(text.contains(&stop), "{text}");
}

/// The panic of a pixel outside the texture is the CPU's: the text of
/// `Texture.store`'s contract.
#[test]
fn a_store_outside_says_the_cpus_contract() {
    let kav = include_str!("../../../../stdlib/gpu/gpu.kav");
    let want = crate::texture::OUTSIDE.replace("contract failed: ", "        ");
    assert!(kav.contains(&format!("{want}\n")), "{want}");
}

/// A kernel with two `inout` lists, which it gives back together, runs
/// on the GPU: the tuple it gives them back in is nothing there.
#[test]
fn a_kernel_sets_two_inout_lists() {
    let text = run_kernel(
        "use std.gpu

gpu kernel fn both(i: Int32, inout xs: [Int32], inout ys: [Int32]) {
    xs[i] = i
    ys[i] = i + 1
}

fn main() {
    let xs: [Int32] = [0, 0]
    let ys: [Int32] = [0, 0]
    gpu.run(both, 2, xs, ys)
    print(xs)
    print(ys)
}
",
    );
    assert!(text.contains("// kernel w1 w1\n"), "{text}");
}
