// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A glyph's outline (`f.outline`, spec 14.31): the font's own curves,
//! as `ttf-parser` reads them from its `glyf`, `CFF` or `CFF2` table,
//! scaled to pixels and turned so `y` grows downwards, as `shape` places
//! glyphs.

use rustybuzz::ttf_parser::{GlyphId, OutlineBuilder};

/// What each step of `outline_flat` starts with.
const MOVE: f64 = 0.0;
const LINE: f64 = 1.0;
const QUAD: f64 = 2.0;
const CUBIC: f64 = 3.0;
const CLOSE: f64 = 4.0;

/// The steps as `std.font` reads them, the font's units made pixels.
struct Steps {
    scale: f64,
    out: Vec<f64>,
}

impl Steps {
    fn step(&mut self, kind: f64, points: &[f32]) {
        self.out.push(kind);
        for (k, v) in points.iter().enumerate() {
            let v = f64::from(*v) * self.scale;
            // Every second number is a `y`: the font's grows upwards.
            // `0.0 - v` keeps a `y` of 0 from becoming -0.
            self.out.push(if k % 2 == 1 { 0.0 - v } else { v });
        }
    }
}

impl OutlineBuilder for Steps {
    fn move_to(&mut self, x: f32, y: f32) {
        self.step(MOVE, &[x, y]);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.step(LINE, &[x, y]);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.step(QUAD, &[x1, y1, x, y]);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.step(CUBIC, &[x1, y1, x2, y2, x, y]);
    }
    fn close(&mut self) {
        self.step(CLOSE, &[]);
    }
}

/// Glyph `id`'s outline at `size` pixels to the em, from its origin, `y`
/// downwards: each step's kind (0 move, 1 line, 2 quadratic, 3 cubic,
/// 4 close), then its points, `x` then `y`, the end point last. Nothing
/// for a glyph with no outline, a number the font has no glyph for, or
/// bytes that aren't a font (`std.font` checked them when it loaded it).
pub fn outline_flat(bytes: &[u8], id: i64, size: f64) -> Vec<f64> {
    let (Ok(f), Ok(id)) = (crate::face(bytes), u16::try_from(id)) else {
        return Vec::new();
    };
    let mut steps = Steps {
        scale: size / f64::from(f.units_per_em().max(1)),
        out: Vec::new(),
    };
    match f.outline_glyph(GlyphId(id), &mut steps) {
        Some(_) => steps.out,
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::outline_flat;

    const FONT: &[u8] = include_bytes!("sample.ttf");

    /// The sample font's `A`, a square from (100, 0) to (600, 700) in
    /// its units, at 500 pixels to the em: half that, `y` downwards, each
    /// contour closed back at its start. `B`, a square with a hole, is
    /// two closed contours.
    #[test]
    fn a_glyphs_outline_is_its_contours_in_pixels() {
        let a = [
            0.0, 50.0, 0.0, 1.0, 50.0, -350.0, 1.0, 300.0, -350.0, 1.0, 300.0, 0.0,
        ];
        let mut want = a.to_vec();
        want.extend([1.0, 50.0, 0.0, 4.0]);
        assert_eq!(outline_flat(FONT, 1, 500.0), want);
        let b = outline_flat(FONT, 3, 1000.0);
        assert_eq!(b.iter().filter(|v| **v == 4.0).count(), 2);
        assert_eq!(b[..3], [0.0, 100.0, 0.0]);
    }

    /// A space, a glyph number the font lacks, and bytes of no font give
    /// no steps.
    #[test]
    fn nothing_to_draw_gives_no_steps() {
        let (space, _) = crate::shape(FONT, " ", 100.0);
        assert!(outline_flat(FONT, i64::from(space[0].id), 100.0).is_empty());
        assert!(outline_flat(FONT, 60_000, 100.0).is_empty());
        assert!(outline_flat(FONT, -1, 100.0).is_empty());
        assert!(outline_flat(b"hello", 1, 100.0).is_empty());
    }
}
