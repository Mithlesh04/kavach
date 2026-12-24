// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Canvases of floats, several pictures at once and canvases' depths
//! compared with (spec 14.24.1, 15.3), written and drawn off-screen. The
//! drawing tests are skipped on a machine with no GPU.

use crate::tests::{drawing, one, pipeline_of};
use kavach_runtime_gpu::draw;

/// A fragment fn giving a colour and a normal past 1, over the whole
/// picture.
const SURFACE: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Spot {
    position: (Float32, Float32, Float32, Float32)
}

type Surface {
    color: (Float32, Float32, Float32, Float32)
    normal: (Float32, Float32, Float32, Float32)
}

gpu vertex fn place(c: Corner) -> Spot {
    Spot(position: (c.x, c.y, 0.0, 1.0))
}

gpu fragment fn surface(s: Spot) -> Surface {
    Surface(color: (1.0, 0.0, 0.0, 1.0), normal: (2.5, -1.0, 0.25, 1.0))
}

fn main() {
    const _ = gpu.pipeline(place, surface)
}
";

/// A triangle over the whole picture.
const ALL: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];

fn words(fs: &[f32]) -> Vec<u32> {
    fs.iter().map(|f| f.to_bits()).collect()
}

/// The first pixel of canvas `n` of floats.
fn first_floats(n: i64) -> Vec<f32> {
    let bytes = draw::canvas_pixels(n).expect("read back");
    (bytes.as_chunks::<4>().0.iter().take(4))
        .map(|b| f32::from_le_bytes(*b))
        .collect()
}

#[test]
fn several_colours_go_to_locations_of_their_own() {
    let text = pipeline_of(SURFACE);
    let first = text.lines().next().unwrap_or_default();
    assert!(first.ends_with("| triangles | over | 0 | 2"), "{first}");
    for part in [
        "struct FOut { @location(0) c0: vec4<f32>, @location(1) c1: vec4<f32> }",
        "fn fs_main(i: VOut) -> FOut",
        "if (o.c0.w <= 0.0)",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
    let multiplied = pipeline_of(&SURFACE.replace("surface)", "surface, blend: Blend.Multiply)"));
    assert!(
        multiplied.contains("o.c1 = vec4<f32>(o.c1.xyz * o.c1.w, o.c1.w);"),
        "{multiplied}"
    );
}

/// One draw writes a canvas of bytes and a canvas of floats at once;
/// the floats keep what is past 1 and below 0 (spec 14.24.1).
#[test]
fn one_draw_writes_two_canvases() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    let n = kavach_runtime_gpu::render::pipeline(&pipeline_of(SURFACE)).expect("a pipeline");
    let colors = draw::canvas(2, 2, 1, 0).expect("a canvas");
    let normals = draw::canvas(2, 2, 1, 1).expect("a canvas of floats");
    let f = draw::frame(colors, 0, 0).expect("a frame");
    draw::set_state(f, 4, &[normals]);
    draw::clear(f, [0.0, 0.0, 0.0, 0.0]);
    let all = words(&ALL);
    draw::draw(f, one(n, &all, &[], &[])).expect("drawn");
    draw::show(f);
    assert_eq!(
        draw::canvas_pixels(colors).expect("read")[..4],
        [255, 0, 0, 255]
    );
    assert_eq!(first_floats(normals), [2.5, -1.0, 0.25, 1.0]);
    // A frame of one picture can't take a pipeline of two colours.
    let g = draw::frame(colors, 0, 0).expect("a frame");
    let one_picture = draw::draw(g, one(n, &all, &[], &[]));
    assert!(one_picture.is_err_and(|e| e.contains("gives 2 colour(s)")));
    draw::drop_frame(g);
    draw::close(colors);
    draw::close(normals);
}

/// A `Float11` canvas keeps no sign and no opacity, where the GPU draws
/// into one (spec 14.24.1).
#[test]
fn a_float11_canvas_reads_back_with_an_opacity_of_1() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    let n = kavach_runtime_gpu::render::pipeline(&pipeline_of(SURFACE)).expect("a pipeline");
    let Ok(small) = draw::canvas(1, 1, 1, 2) else {
        return;
    };
    let colors = draw::canvas(1, 1, 1, 0).expect("a canvas");
    let f = draw::frame(colors, 0, 0).expect("a frame");
    draw::set_state(f, 4, &[small]);
    draw::draw(f, one(n, &words(&ALL), &[], &[])).expect("drawn");
    draw::show(f);
    assert_eq!(first_floats(small), [2.5, 0.0, 0.25, 1.0]);
    draw::close(colors);
    draw::close(small);
}

/// A fragment fn comparing with a canvas's depths, and sampling a
/// picture (spec 15.3).
const SHADOWED: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Seen {
    position: (Float32, Float32, Float32, Float32)
    u: Float32
    v: Float32
}

gpu vertex fn floor(c: Corner) -> Seen {
    Seen(position: (c.x, c.y, 0.5, 1.0), u: c.x, v: c.y)
}

gpu fragment fn lit(s: Seen, skin: Texture, shadow: Texture) -> (Float32, Float32, Float32, Float32) {
    const light = shadow.sample_compare(s.u, s.v, 0.7)
    skin.sample(s.u * light, s.v)
}

fn main() {
    const _ = gpu.pipeline(floor, lit)
}
";

#[test]
fn a_texture_compared_is_a_canvas_s_depths() {
    let text = pipeline_of(SHADOWED);
    let first = text.lines().next().unwrap_or_default();
    assert!(first.ends_with("| 2 f d | triangles | over"), "{first}");
    for part in [
        "@group(1) @binding(1) var ktex0: texture_2d<f32>;",
        "@group(1) @binding(2) var ktex1: texture_depth_2d;",
        "@group(1) @binding(3) var kcompare: sampler_comparison;",
        ": texture_depth_2d) -> ",
        "textureSampleCompareLevel(",
        // A depth within one 24-bit step is as near (spec 15.3).
        ") - 5.9604645e-8)",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
    let layout = kavach_runtime_gpu::render::layout(&text).expect("a layout");
    use kavach_runtime_gpu::texture::View;
    assert_eq!(layout.views, [View::Flat, View::Depth]);
}
