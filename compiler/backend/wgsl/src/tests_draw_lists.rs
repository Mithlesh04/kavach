// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists of a draw's shared value read by index (spec 15.3), written and
//! drawn off-screen. The drawing test is skipped on a machine with no
//! GPU.

use crate::tests::{drawing, pipeline_of};
use kavach_runtime_gpu::render::{self, Draw, Items::Words};

/// Each instance's square moved by `left[k]`, painted `palette[k]`: an
/// item past the end is zero, so red.
const LOOKED: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Pick {
    k: Int32
}

type Paint {
    r: Float32
    g: Float32
    b: Float32
}

type Look {
    gain: Float32
    left: [Float32]
    palette: [Paint]
}

type Spot {
    position: (Float32, Float32, Float32, Float32)
    pick: Float32
}

gpu vertex fn place(c: Corner, p: Pick, look: Look) -> Spot {
    Spot(position: (c.x + look.left[p.k], c.y, 0.0, 1.0), pick: Float32(p.k))
}

gpu fragment fn paint(s: Spot, look: Look) -> (Float32, Float32, Float32, Float32) {
    const c = look.palette[Int32(s.pick)]
    const n = Float32(look.palette.len())
    (1.0 - c.g, c.g * look.gain, c.b + n * 0.0, 1.0)
}

fn main() {
    const _ = gpu.pipeline(place, paint)
}
";

#[test]
fn shared_lists_are_buffers_after_the_shared_words() {
    let text = pipeline_of(LOOKED);
    // One number, then the two lists' lengths; two lists.
    assert!(
        text.starts_with("// draw f f | i | 3 | 0 | 0 | triangles | over | 2\n"),
        "{text}"
    );
    for part in [
        "@group(0) @binding(1) var<storage, read> dlist0: array<u32>;",
        "@group(0) @binding(2) var<storage, read> dlist1: array<u32>;",
        "return bitcast<i32>(shared_words[1u]);",
        "return bitcast<i32>(shared_words[2u]);",
        "let a = u32(j) * 3u;",
        "dl0(",
        "dlen1()",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
}

fn words(fs: &[f32]) -> Vec<u32> {
    fs.iter().map(|f| f.to_bits()).collect()
}

/// Two squares, one a pixel each: the first green from the palette, the
/// second red, as its item is past the palette's end; with an empty
/// palette, both red.
#[test]
fn a_draw_reads_its_shared_lists_by_index() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    let n = render::pipeline(&pipeline_of(LOOKED)).expect("a layout");
    let square = words(&[
        0.0, -1.0, 1.0, -1.0, 1.0, 1.0, 0.0, -1.0, 1.0, 1.0, 0.0, 1.0,
    ]);
    let picks = [0u32, 1];
    let left = words(&[-1.0, 0.0]);
    let green = words(&[0.0, 1.0, 0.0]);
    for (palette, first) in [(&green[..], [0, 255, 0, 255]), (&[][..], [255, 0, 0, 255])] {
        let shared = [1.0f32.to_bits(), 2, (palette.len() / 3) as u32];
        let lists = [Words(&left), Words(palette)];
        let draw = Draw {
            pipeline: n,
            parts: (Words(&square), Words(&picks), &shared),
            textures: &[],
            indices: None,
            lists: &lists,
            commands: None,
        };
        let pixels = render::picture(vec![draw], (2, 1)).expect("drawn");
        assert_eq!(pixels[0], first, "the first square");
        assert_eq!(pixels[1], [255, 0, 0, 255], "past the palette's end");
    }
}
