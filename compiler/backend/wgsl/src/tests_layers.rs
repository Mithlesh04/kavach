// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Textures of layers and cube maps (spec 15.3), written and drawn
//! off-screen. The drawing tests are skipped on a machine with no GPU.

use crate::tests::{drawing, pipeline_of};
use kavach_runtime_gpu::render::{self, Draw, Items::Words};
use kavach_runtime_gpu::texture;

/// A square over the picture, reading the layer the draw shares.
const LAYERED: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Spot {
    position: (Float32, Float32, Float32, Float32)
}

type Which {
    layer: Int32
}

gpu vertex fn place(c: Corner) -> Spot {
    Spot(position: (c.x, c.y, 0.0, 1.0))
}

gpu fragment fn pick(s: Spot, which: Which, skins: Texture) -> (Float32, Float32, Float32, Float32) {
    skins.sample(0.5, 0.5, which.layer)
}

fn main() {
    const _ = gpu.pipeline(place, pick)
}
";

/// A square over the picture, reading a cube map in the direction its
/// corners give, or a face by layer when `by_face` is above 0.5; a flat
/// texture beside it.
const CUBED: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
    dx: Float32
    dy: Float32
    dz: Float32
    by_face: Float32
}

type Look {
    position: (Float32, Float32, Float32, Float32)
    dx: Float32
    dy: Float32
    dz: Float32
    by_face: Float32
}

gpu vertex fn place(c: Corner) -> Look {
    Look(position: (c.x, c.y, 0.0, 1.0), dx: c.dx, dy: c.dy, dz: c.dz, by_face: c.by_face)
}

gpu fragment fn sky(l: Look, faces: Texture, flat: Texture) -> (Float32, Float32, Float32, Float32) {
    if l.by_face > 0.5 {
        return faces.sample(l.dx, l.dy, Int32(l.dz))
    }
    const c = faces.sample_dir(l.dx, l.dy, l.dz)
    const under = flat.sample(0.5, 0.5)
    (c.0, c.1, c.2, under.3)
}

fn main() {
    const _ = gpu.pipeline(place, sky)
}
";

#[test]
fn how_each_texture_is_read_is_in_the_first_line() {
    let layered = pipeline_of(LAYERED);
    assert!(
        layered.starts_with("// draw f f |  | 1 | 0 | 1 a | triangles | over\n"),
        "{layered}"
    );
    assert!(
        layered.contains("var ktex0: texture_2d_array<f32>;"),
        "{layered}"
    );
    assert!(layered.contains("textureNumLayers(t)"), "{layered}");
    let cubed = pipeline_of(CUBED);
    assert!(
        cubed.starts_with("// draw f f f f f f |  | 0 | 0 | 2 c f | triangles | over\n"),
        "{cubed}"
    );
    for part in [
        "var ktex0: texture_cube<f32>;",
        "var ktex1: texture_2d<f32>;",
        "fn kface(",
        "texture_cube<f32>, x: f32",
    ] {
        assert!(cubed.contains(part), "{part} missing in {cubed}");
    }
    let views = |s: &str| texture::read_views(s).map(|v| v.len());
    assert_eq!(views("2 c f"), Some(2));
    assert_eq!(views("3"), Some(3));
    assert_eq!(views("2 c"), None, "a letter for each, or none");
}

/// One colour from 0 or 255 a part, for each of `n`.
fn solid(colors: &[[u8; 3]], each: usize) -> Vec<u8> {
    (colors.iter())
        .flat_map(|c| std::iter::repeat_n([c[0], c[1], c[2], 255], each))
        .flatten()
        .collect()
}

fn words(fs: &[f32]) -> Vec<u32> {
    fs.iter().map(|f| f.to_bits()).collect()
}

/// A square over the picture, each corner with `rest` after its place.
fn square(rest: &[f32]) -> Vec<u32> {
    let mut all = Vec::new();
    for (x, y) in [
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 1.0),
        (-1.0, -1.0),
        (1.0, 1.0),
        (-1.0, 1.0),
    ] {
        all.extend([x, y]);
        all.extend(rest);
    }
    words(&all)
}

/// Each layer is read by its number; past the last, the last.
#[test]
fn a_texture_is_read_by_layer() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    let n = render::pipeline(&pipeline_of(LAYERED)).expect("a layout");
    let rgb = [[255, 0, 0], [0, 255, 0], [0, 0, 255]];
    let skins = texture::texture_of((1, 1, 3), &solid(&rgb, 1), 4, Default::default(), false)
        .expect("a texture");
    let all = square(&[]);
    for (layer, want) in [
        (0, rgb[0]),
        (1, rgb[1]),
        (2, rgb[2]),
        (7, rgb[2]),
        (-3, rgb[0]),
    ] {
        let shared = [layer as u32];
        let draw = Draw {
            pipeline: n,
            parts: (Words(&all), Words(&[]), &shared),
            textures: &[skins],
            indices: None,
            lists: &[],
            commands: None,
        };
        let pixels = render::picture(vec![draw], (1, 1)).expect("drawn");
        assert_eq!(pixels[0], [want[0], want[1], want[2], 255], "layer {layer}");
    }
    texture::drop_texture(skins);
}

/// A cube of 2 × 2 faces, each's top left pixel coloured and the rest
/// black: a direction to the middle of that pixel reads its colour, and
/// one to the face's bottom right reads black; by layer, the same.
#[test]
fn a_cube_map_is_read_by_direction() {
    let _alone = drawing();
    if !kavach_runtime_gpu::available() {
        return;
    }
    let n = render::pipeline(&pipeline_of(CUBED)).expect("a layout");
    let colors: Vec<[u8; 3]> = (1..=6u8)
        .map(|k| [255 * (k & 1), 255 * ((k >> 1) & 1), 255 * ((k >> 2) & 1)])
        .collect();
    let mut faces = Vec::new();
    for c in &colors {
        faces.extend(solid(&[*c, [0, 0, 0], [0, 0, 0], [0, 0, 0]], 1));
    }
    let cube =
        texture::texture_of((2, 2, 6), &faces, 4, Default::default(), false).expect("a cube");
    let flat = texture::texture(1, 1, &[0, 0, 0, 255]).expect("a texture");
    // The direction to each face's top left pixel (spec 15.3's table).
    let top_left: [[f32; 3]; 6] = [
        [1.0, 0.5, 0.5],
        [-1.0, 0.5, -0.5],
        [-0.5, 1.0, -0.5],
        [-0.5, -1.0, 0.5],
        [-0.5, 0.5, 1.0],
        [0.5, 0.5, -1.0],
    ];
    let read = |rest: &[f32], textures: &[i64]| {
        let all = square(rest);
        let draw = Draw {
            pipeline: n,
            parts: (Words(&all), Words(&[]), &[]),
            textures,
            indices: None,
            lists: &[],
            commands: None,
        };
        render::picture(vec![draw], (1, 1)).map(|p| p[0])
    };
    for (face, d) in top_left.iter().enumerate() {
        let c = colors[face];
        let want = Ok([c[0], c[1], c[2], 255]);
        assert_eq!(
            read(&[d[0], d[1], d[2], 0.0], &[cube, flat]),
            want,
            "face {face}"
        );
        // The other way, a black pixel of the opposite face.
        let across = read(&[-d[0], -d[1], -d[2], 0.0], &[cube, flat]);
        assert_eq!(across, Ok([0, 0, 0, 255]), "face {face}, the other way");
        let by_layer = read(&[0.25, 0.25, face as f32, 1.0], &[cube, flat]);
        assert_eq!(by_layer, want, "face {face} by layer");
        let corner = read(&[0.75, 0.75, face as f32, 1.0], &[cube, flat]);
        assert_eq!(corner, Ok([0, 0, 0, 255]), "face {face}'s bottom right");
    }
    // A texture that isn't six square layers can't be read as a cube.
    assert!(read(&[1.0, 0.0, 0.0, 0.0], &[flat, flat]).is_err());
    texture::drop_texture(cube);
    texture::drop_texture(flat);
}

/// A square over the picture, its fragment fn picking a texture from its
/// list by the number the draw shares (spec 15.3).
const LISTED: &str = "use std.gpu

type Corner {
    x: Float32
    y: Float32
}

type Spot {
    position: (Float32, Float32, Float32, Float32)
}

type Which {
    k: Int32
}

gpu vertex fn place(c: Corner) -> Spot {
    Spot(position: (c.x, c.y, 0.0, 1.0))
}

gpu fragment fn pick(s: Spot, which: Which, skins: [Texture]) -> (Float32, Float32, Float32, Float32) {
    if which.k >= skins.len() {
        return (1.0, 1.0, 1.0, 1.0)
    }
    skins[which.k].sample(0.5, 0.5)
}

fn main() {
    const _ = gpu.pipeline(place, pick)
}
";

/// The list is a binding array as long as the draw's, which the runtime
/// sets for each form; each pixel reads the one its number picks.
#[test]
fn a_fragment_fn_picks_from_its_list_of_textures() {
    let text = pipeline_of(LISTED);
    assert!(text.contains("| 1 l |"), "{text}");
    for part in [
        "var klist: binding_array<texture_2d<f32>, klen>;",
        "const klen: u32 = 1u;",
        "fn kls(",
        "i32(klen)",
    ] {
        assert!(text.contains(part), "{part} missing in {text}");
    }
    let _alone = drawing();
    let lists = kavach_runtime_gpu::features::limits().map_or(0, |l| l[8]);
    if !kavach_runtime_gpu::available() || lists < 3 {
        return;
    }
    let n = render::pipeline(&text).expect("a layout");
    let rgb = [[255, 0, 0], [0, 255, 0], [0, 0, 255]];
    let skins: Vec<i64> = (rgb.iter())
        .map(|c| texture::texture(1, 1, &solid(&[*c], 1)).expect("a texture"))
        .collect();
    let all = square(&[]);
    for (k, want) in [(0, rgb[0]), (2, rgb[2]), (1, rgb[1]), (3, [255, 255, 255])] {
        let shared = [k as u32];
        let draw = Draw {
            pipeline: n,
            parts: (Words(&all), Words(&[]), &shared),
            textures: &skins,
            indices: None,
            lists: &[],
            commands: None,
        };
        let pixels = render::picture(vec![draw], (1, 1)).expect("drawn");
        assert_eq!(pixels[0], [want[0], want[1], want[2], 255], "texture {k}");
    }
    skins.into_iter().for_each(texture::drop_texture);
}
