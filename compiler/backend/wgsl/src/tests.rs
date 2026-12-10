// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Kernels written from whole programs.

use kavach_kir::{ExprKind, RtOp, walk};

/// The kernel text of the `map` in `src` (empty when the CPU runs it).
pub(crate) fn kernel_of(src: &str) -> String {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut text = String::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::GpuMap, args) = &e.kind
                && let ExprKind::Str(s) = &args[2].kind
            {
                text = s.clone();
            }
            false
        });
    }
    text
}

/// The work in the first line of the kernel of the `map` in `src`.
fn work_of(src: &str) -> u64 {
    let text = kernel_of(src);
    let first = text.lines().next().unwrap_or_default();
    first
        .strip_prefix("// work ")
        .expect(first)
        .parse()
        .unwrap()
}

#[test]
fn a_loop_counts_once_per_round() {
    let map = |body: &str| {
        format!(
            "gpu fn f(x: Float32) -> Float32 {{\n{body}\n}}\n\nfn main() {{\n    let xs: [Float32] = [1.0]\n    print(xs.map(f))\n}}\n"
        )
    };
    let light = work_of(&map("    x * 2.0"));
    let looped = work_of(&map(
        "    let v = x\n    for _ in 0..1000 {\n        v = v * 0.5 + 1.0\n    }\n    v",
    ));
    assert!(light < 20, "{light}");
    assert!((3000..10_000).contains(&looped), "{looped}");
}

#[test]
fn a_record_item_comes_in_field_by_field() {
    let text = kernel_of(
        "type P {\n    x: Float32\n    v: Float32\n    on: Bool\n}\n\ngpu fn step(x: Float32, v: Float32) -> Float32 {\n    x + v\n}\n\nfn main() {\n    const ps = [P(x: 1.0, v: 2.0, on: true)]\n    print(ps.map(p => step(p.x, p.v)))\n}\n",
    );
    assert!(text.contains("items[k * 3u + 0u]"), "{text}");
    assert!(text.contains("items[k * 3u + 2u]"), "{text}");
    // Which item, in one line the runtime swaps to read a slice in place.
    assert_eq!(text.matches(crate::ITEM_AT).count(), 1, "{text}");
}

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

/// `(a..b).map(f)`: each item is the range's start, after the captured
/// values in `info`, plus the thread's place; no list is read.
#[test]
fn a_range_item_is_its_start_plus_its_place() {
    let text = kernel_of(
        "gpu fn scale(x: Int32, k: Int32) -> Int32 {
    x * k
}

fn main() {
    const n: Int32 = 10
    const k: Int32 = 3
    print((2..n).map(x => scale(x, k)))
}
",
    );
    assert!(text.contains("bitcast<i32>((info[2u] + i))"), "{text}");
    let out = text
        .lines()
        .find(|l| l.contains("out[i] ="))
        .unwrap_or_default();
    assert!(!out.contains("items["), "{out}");
}

/// A lambda reading `peer.x` of a captured record captures that field as
/// a number of its own, so the `map` has a kernel (spec 15.2); a field
/// that is a record leaves it to the CPU.
#[test]
fn a_captured_records_field_is_a_captured_number() {
    let src = |call: &str| {
        format!(
            "type Pos {{\n    x: Float32\n}}\n\ntype Peer {{\n    x: Float32\n    pos: Pos\n    seen: Int\n}}\n\ngpu fn step(q: Float32, by: Float32) -> Float32 {{\n    q + by\n}}\n\ngpu fn near(q: Float32, p: Pos) -> Float32 {{\n    q - p.x\n}}\n\nfn main() {{\n    const peer = Peer(x: 2.0, pos: Pos(x: 1.0), seen: 1)\n    const qs: [Float32] = [1.0, 2.0]\n    print(qs.map(q => {call}))\n}}\n"
        )
    };
    let text = kernel_of(&src("step(q, peer.x)"));
    assert!(text.contains("var<private> cap1: f32;"), "{text}");
    assert!(!text.contains("cap2"), "{text}");
    assert_eq!(kernel_of(&src("near(q, peer.pos)")), "");
}

/// A record of four 32-bit fields comes in and goes out as one `vec4`,
/// which the GPU reads and writes faster than four words apart.
#[test]
fn four_fields_go_as_one_vec4() {
    let text = kernel_of(
        "type P {\n    x: Float32\n    y: Float32\n    vx: Float32\n    vy: Float32\n}\n\ngpu fn step(p: P) -> P {\n    P(x: p.x + p.vx, y: p.y + p.vy, vx: p.vx, vy: p.vy)\n}\n\nfn main() {\n    const ps = [P(x: 1.0, y: 2.0, vx: 0.5, vy: 0.25)]\n    print(ps.map(step)[0].x)\n}\n",
    );
    assert!(text.contains("items: array<vec4<u32>>;"), "{text}");
    assert!(text.contains("out: array<vec4<u32>>;"), "{text}");
    assert!(text.contains("items[k].w"), "{text}");
    assert!(text.contains("out[i] = vec4<u32>("), "{text}");
}

#[test]
fn a_known_divisor_has_no_guard() {
    let kernel = |body: &str| {
        kernel_of(&format!(
            "gpu fn work(x: Int32) -> Int32 {{\n{body}\n}}\nfn main() {{\n    let xs: [Int32] = []\n    for i in 0..10_000_000 {{ xs.push(Int32(i % 1000)) }}\n    print(xs.map(x => work(x)).len())\n}}\n"
        ))
    };
    let fixed = kernel(
        "    let v = x % 100\n    for _ in 0..200 {\n        v = (v * 3 + 1) % 100\n    }\n    v / 7",
    );
    let f1 = &fixed[fixed.find("fn f1(").expect("the kernel's function")..];
    assert!(!f1.contains("rem_i") && !f1.contains("div_i"), "{f1}");
    assert!(
        !f1.contains("halted"),
        "nothing here can stop the item: {f1}"
    );
    for (body, helper) in [
        ("x % (x + 1)", "rem_i"),
        ("x / (x - 2)", "div_i"),
        ("x % -1", "rem_i"),
        ("x / 0", "div_i"),
    ] {
        let k = kernel(&format!("    {body}"));
        let f1 = &k[k.find("fn f1(").expect("the kernel's function")..];
        assert!(f1.contains(helper), "{body}: {f1}");
    }
}

#[test]
fn only_loops_that_surely_end_are_marked() {
    let kernel = |body: &str| {
        kernel_of(&format!(
            "gpu fn work(x: Int32) -> Int32 {{\n    let v = x\n{body}\n    v\n}}\nfn main() {{\n    let xs: [Int32] = []\n    for i in 0..10_000_000 {{ xs.push(Int32(i % 1000)) }}\n    print(xs.map(x => work(x)).len())\n}}\n"
        ))
    };
    let marked = |k: &str| k.lines().take(6).any(|l| l == crate::LOOPS_END);
    for body in [
        "",
        "    for _ in 0..200 {\n        v = (v * 3 + 1) % 100\n    }",
    ] {
        let k = kernel(body);
        assert!(!k.is_empty() && marked(&k), "{body}: {k}");
    }
    for body in [
        "    while v > 3 {\n        v -= 2\n    }",
        "    for _ in 0..=200 {\n        v = (v * 3 + 1) % 100\n    }",
        "    for _ in 0..4 {\n        while v > 3 {\n            v -= 2\n        }\n    }",
    ] {
        let k = kernel(body);
        assert!(!k.is_empty() && !marked(&k), "{body}: {k}");
    }
}

/// The shaders of the `gpu.pipeline` in `src`.
pub(crate) fn pipeline_of(src: &str) -> String {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    assert!(!c.has_errors(), "{}", c.render());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut text = String::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::DrawPipeline, args) = &e.kind
                && let ExprKind::Str(s) = &args[2].kind
            {
                text = s.clone();
            }
            false
        });
    }
    text
}

/// The spec's example (15.3): a vertex of two `Float32`s, an instance of
/// three, a shared value of one word, and `heat` blended to the pixel.
pub(crate) const SWARM: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Dot {
    x: Float32
    y: Float32
    heat: Float32
}

type Camera {
    zoom: Float32
}

type Lit {
    position: (Float32, Float32, Float32, Float32)
    heat: Float32
}

gpu vertex fn place(c: Corner, d: Dot, cam: Camera) -> Lit {
    Lit(position: ((c.x + d.x) * cam.zoom, (c.y + d.y) * cam.zoom, 0.0, 1.0), heat: d.heat)
}

gpu fragment fn glow(l: Lit) -> (Float32, Float32, Float32, Float32) {
    (l.heat, 0.2, 1.0 - l.heat, 1.0)
}

fn main() {
    const _ = gpu.pipeline(place, glow)
}
";

/// The game engine session's bug: with a task cancelled anywhere, every
/// function got a stop point (spec 9.6), the GPU's too, which WGSL can't
/// write, so the pipeline had no module and panicked when made.
#[test]
fn a_cancelled_task_leaves_gpu_functions_alone() {
    let src = SWARM.replace(
        "fn main() {
    const _ = gpu.pipeline(place, glow)
}",
        "fn main() {
    const listening = spawn {}
    const _ = gpu.pipeline(place, glow)
    listening.cancel()
}",
    );
    assert!(src.contains("listening.cancel()"));
    let text = pipeline_of(&src);
    assert!(
        text.starts_with(
            "// draw f f | f f f | 1 | 0 | 0 | triangles | over
"
        ),
        "{text}"
    );
}

#[test]
fn a_pipeline_is_one_module_with_its_layout_first() {
    let text = pipeline_of(SWARM);
    assert!(
        text.starts_with("// draw f f | f f f | 1 | 0 | 0 | triangles | over\n"),
        "{text}"
    );
    for part in [
        "@vertex\nfn vs_main(a: VIn) -> VOut",
        "@fragment\nfn fs_main(i: VOut)",
        "@builtin(position) position: vec4<f32>",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
}

/// One drawing test at a time: two pictures drawn at once from parallel
/// tests made the GPU stop under a full test run's load.
pub(crate) fn drawing() -> std::sync::MutexGuard<'static, ()> {
    static DRAWING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    DRAWING.lock().unwrap_or_else(|e| e.into_inner())
}

/// The swarm example's shaders, drawn off-screen: each dot's triangle
/// takes its color from its `heat`, and what no triangle covers stays
/// black. Skipped on a machine with no GPU.
#[test]
fn a_pipeline_draws_what_its_gpu_fns_say() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    let n = kavach_runtime_gpu::render::pipeline(&pipeline_of(SWARM)).expect("a layout");
    let words = |fs: &[f32]| fs.iter().map(|f| f.to_bits()).collect::<Vec<u32>>();
    let corners = words(&[-0.2, -0.2, 0.2, -0.2, 0.0, 0.2]);
    // A hot dot in the middle, a cold one up and to the right.
    let dots = words(&[0.0, 0.0, 1.0, 0.5, 0.5, 0.0]);
    let camera = words(&[1.0]);
    let pixels =
        kavach_runtime_gpu::render::picture(vec![one(n, &corners, &dots, &camera)], (32, 32))
            .expect("drawn");
    let at = |x: usize, y: usize| pixels[y * 32 + x];
    assert_eq!(at(16, 16), [255, 51, 0, 255], "the hot dot");
    assert_eq!(at(24, 8), [0, 51, 255, 255], "the cold dot");
    assert_eq!(at(1, 1), [0, 0, 0, 255], "nothing drawn there");
}

/// A pipeline made once something has been drawn is compiled at once, not
/// at its first draw, so a frame never waits for it (decision 0106).
#[test]
fn a_pipeline_compiles_before_its_first_draw() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    use kavach_runtime_gpu::render;
    let wgsl = pipeline_of(SWARM);
    let first = render::pipeline(&wgsl).expect("a layout");
    let words = |fs: &[f32]| fs.iter().map(|f| f.to_bits()).collect::<Vec<u32>>();
    let corners = words(&[-0.2, -0.2, 0.2, -0.2, 0.0, 0.2]);
    let (dot, camera) = (words(&[0.0, 0.0, 1.0]), words(&[1.0]));
    render::picture(vec![one(first, &corners, &dot, &camera)], (8, 8)).expect("drawn");
    let second = render::pipeline(&format!("{wgsl}// another\n")).expect("a layout");
    assert!(render::is_made(second), "compiled when it was made");
}

/// A draw through pipeline `n` of words, with no textures.
pub(crate) fn one<'a>(
    n: i64,
    vertices: &'a [u32],
    instances: &'a [u32],
    shared: &'a [u32],
) -> kavach_runtime_gpu::render::Draw<'a> {
    use kavach_runtime_gpu::render::Items::Words;
    kavach_runtime_gpu::render::Draw {
        pipeline: n,
        parts: (Words(vertices), Words(instances), shared),
        textures: &[],
        indices: None,
        lists: &[],
        commands: None,
    }
}

/// The game engine session's bug: `clamp` checks `lo <= hi` with a panic
/// whose message was text made while running, which WGSL can't write, so
/// a `map` with `clamp` ran on the CPU and a pipeline had no shaders.
#[test]
fn clamp_is_written_for_each_number_type() {
    for (ty, lo, hi) in [
        ("Float32", "0.0", "1.0"),
        ("Int32", "-2", "7"),
        ("UInt32", "2", "7"),
    ] {
        let src = format!(
            "gpu fn f(x: {ty}) -> {ty} {{\n    x.clamp({lo}, {hi})\n}}\n\nfn main() {{\n    let xs: [{ty}] = []\n    print(xs.map(f))\n}}\n"
        );
        let text = kernel_of(&src);
        assert!(!text.is_empty(), "no kernel for {ty}");
    }
    let src = SWARM.replace("(l.heat, 0.2", "(l.heat.clamp(0.0, 1.0), 0.2");
    assert!(src.contains("clamp"));
    let text = pipeline_of(&src);
    assert!(
        text.starts_with("// draw f f | f f f | 1 | 0 | 0 | triangles | over\n"),
        "{text}"
    );
}

/// `std.math`'s functions with a WGSL form are written as it (spec 14.5),
/// so a `map` with them runs on the GPU rather than the CPU.
#[test]
fn math_functions_are_written_as_wgsls() {
    let calls = [
        ("math.sinh(x)", "sinh("),
        ("math.atanh(x)", "atanh("),
        ("math.log2(x)", "log2("),
        ("math.exp2(x)", "exp2("),
        ("math.trunc(x)", "trunc("),
        ("math.sign(x)", "sign("),
        ("math.fma(x, x, 1.0)", "fma("),
        ("math.to_radians(x)", "radians("),
        ("math.to_degrees(x)", "degrees("),
    ];
    for (call, wgsl) in calls {
        let src = format!(
            "use std.math\n\ngpu fn f(x: Float32) -> Float32 {{\n    {call}\n}}\n\nfn main() {{\n    let xs: [Float32] = []\n    print(xs.map(f))\n}}\n"
        );
        let text = kernel_of(&src);
        assert!(text.contains(wgsl), "{call}: {text}");
    }
}

/// A `std.vec` vector goes out by its parts' indexes, as WGSL reads them,
/// and the kernel is valid WGSL; a matrix result stays on the CPU.
#[test]
fn a_vector_result_goes_out_by_its_parts() {
    let text = kernel_of(
        "use std.vec\n\ngpu fn grow(p: Vec4<Float32>) -> Vec4<Float32> {\n    p * Float32(2.0)\n}\n\nfn main() {\n    const ps: [Vec4<Float32>] = [Vec4(x: 1.0, y: 2.0, z: 3.0, w: 4.0)]\n    print(ps.map(grow)[0].w)\n}\n",
    );
    assert!(
        text.contains("out[i] = vec4<u32>(bitcast<u32>((r)[0]),"),
        "{text}"
    );
    assert_eq!(kavach_runtime_gpu::wgsl_errors(&text), None, "{text}");
    let text = kernel_of(
        "use std.vec\n\ngpu fn spin(p: Vec4<Float32>) -> Mat4<Float32> {\n    Mat4.scaling(Vec3(x: p.x, y: p.y, z: p.z))\n}\n\nfn main() {\n    const ps: [Vec4<Float32>] = [Vec4(x: 1.0, y: 2.0, z: 3.0, w: 4.0)]\n    print(ps.map(spin)[0].c0.x)\n}\n",
    );
    assert_eq!(text, "");
}

/// The kernel texts of every GPU `map`, `filter`, `sum`, `min` and `max`
/// in `src`, empty for those the CPU runs.
fn kernels_of(src: &str) -> Vec<String> {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let mut program = kavach_lower::lower(&c).expect("lowered");
    crate::attach(&mut program);
    let mut texts = Vec::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::GpuMap | RtOp::GpuFilter | RtOp::GpuSum | RtOp::GpuMin, args) =
                &e.kind
                && let Some(ExprKind::Str(s)) = args.get(2).map(|a| &a.kind)
            {
                texts.push(s.clone());
            }
            false
        });
    }
    texts
}

#[test]
fn reductions_and_filters_say_which_item_they_read() {
    // So the runtime can make them read a slice in place (spec 15.4).
    let texts = kernels_of(
        "gpu fn step(x: Int32) -> Int32 {\n    x + 1\n}\n\nfn main() {\n    let xs: [Int32] = [1, 2, 3]\n    xs = xs.map(step)\n    print(xs[::2].sum(x => x * 2))\n    print(xs[1:].min())\n    print(xs[::-1].filter(x => x > 2))\n}\n",
    );
    // The `map`, the `sum`, the `min` and the `filter`.
    let has = |part: &str| texts.iter().filter(|t| t.contains(part)).count();
    assert_eq!(has("var<workgroup> rs:"), 2, "{texts:?}");
    assert_eq!(has("var<workgroup> kept:"), 1, "{texts:?}");
    for text in &texts {
        assert_eq!(text.matches(crate::ITEM_AT).count(), 1, "{text}");
        assert!(text.contains("items[k"), "{text}");
        assert!(!text.contains("items[i"), "{text}");
    }
}

#[test]
fn a_types_own_index_and_its_require_go_to_the_gpu() {
    let text = kernel_of(
        "type Pair: Index<Int32, Float32> {\n    a: Float32\n    b: Float32\n\n    fn index(self, k: Int32) -> Float32\n        require k >= 0 and k < 2\n    {\n        if k == 0 { self.a } else { self.b }\n    }\n}\n\ngpu fn larger(p: Pair) -> Float32 {\n    p[0].max(p[1])\n}\n\nfn main() {\n    const ps = [Pair(a: 1.0, b: 2.0)]\n    print(ps.map(larger))\n}\n",
    );
    assert!(
        text.contains("// stop 100: contract failed: require k >= 0 and k < 2"),
        "{text}"
    );
    assert!(text.contains("halt(100u, 0u, 0u, 6u)"), "{text}");
}
