// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A pipeline's layout (spec 15.3): the first line of its WGSL module,
//! `// draw f f | f f f | 1 | 0 | 0 | triangles | over`, gives the
//! vertex's fields, the instance's, the shared value's words, whether it
//! has depth (1), how many textures its fragment fn takes, and its shape
//! and blending; then, each only when it or one after it is needed: how
//! many lists its shared value holds (spec 15.3), how many colours its
//! fragment fn gives (spec 14.24.1), and a letter for each texture, `c`
//! a picture and `d` a canvas's depths (spec 15.3): `| 0 | 2`,
//! `| 0 | 1 | c d`.

/// What the first line of a pipeline's module says.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub vertex: Vec<wgpu::VertexFormat>,
    pub instance: Vec<wgpu::VertexFormat>,
    pub shared: usize,
    /// Whether a pixel is drawn only where it is nearer (spec 15.3).
    pub depth: bool,
    /// The textures its fragment fn takes.
    pub textures: usize,
    /// What its vertices make (spec 15.3).
    pub shape: wgpu::PrimitiveTopology,
    /// How it blends its colours with what is there (spec 15.3).
    pub blend: Blend,
    /// The lists its shared value holds, bound after its words.
    pub lists: usize,
    /// How many colours its fragment fn gives: 1, or one for each
    /// picture a frame draws into at once (spec 14.24.1).
    pub colors: usize,
    /// For each texture its fragment fn takes, whether it is a canvas's
    /// depths, compared with (spec 15.3).
    pub depths: Vec<bool>,
}

/// How a pipeline blends its colours with what is there (spec 15.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Blend {
    /// Over it, by their opacity.
    #[default]
    Over,
    /// Added to it.
    Add,
    /// Multiplying it.
    Multiply,
}

impl Blend {
    /// How a colour `premultiplied` or not blends: its red, green and
    /// blue by the mode, its opacity always as `Over` does.
    pub(crate) fn state(self, premultiplied: bool) -> wgpu::BlendState {
        use wgpu::BlendFactor::{Dst, One, OneMinusSrcAlpha, SrcAlpha};
        let part = |src_factor, dst_factor| wgpu::BlendComponent {
            src_factor,
            dst_factor,
            operation: wgpu::BlendOperation::Add,
        };
        let by_opacity = if premultiplied { One } else { SrcAlpha };
        // A colour that isn't premultiplied is made so by `fs_premultiplied`
        // before it multiplies.
        let color = match self {
            Blend::Over => part(by_opacity, OneMinusSrcAlpha),
            Blend::Add => part(by_opacity, One),
            Blend::Multiply => part(Dst, OneMinusSrcAlpha),
        };
        wgpu::BlendState {
            color,
            alpha: part(One, OneMinusSrcAlpha),
        }
    }
}

/// The layout the first line of `wgsl` gives.
pub fn layout(wgsl: &str) -> Option<Layout> {
    let line = wgsl.lines().next()?.strip_prefix("// draw ")?;
    let parts: Vec<&str> = line.split('|').map(str::trim).collect();
    let (vertex, instance, shared, depth, textures, shape, blend, lists, colors, kinds) =
        match parts[..] {
            [v, i, s] => (v, i, s, "0", "0", "triangles", "over", "0", "1", None),
            [v, i, s, d, t] => (v, i, s, d, t, "triangles", "over", "0", "1", None),
            [v, i, s, d, t, sh, b] => (v, i, s, d, t, sh, b, "0", "1", None),
            [v, i, s, d, t, sh, b, l] => (v, i, s, d, t, sh, b, l, "1", None),
            [v, i, s, d, t, sh, b, l, c] => (v, i, s, d, t, sh, b, l, c, None),
            [v, i, s, d, t, sh, b, l, c, k] => (v, i, s, d, t, sh, b, l, c, Some(k)),
            _ => return None,
        };
    let textures: usize = textures.parse().ok()?;
    let depths = match kinds {
        None => vec![false; textures],
        Some(k) => (k.split_whitespace())
            .map(|l| match l {
                "c" => Some(false),
                "d" => Some(true),
                _ => None,
            })
            .collect::<Option<Vec<bool>>>()
            .filter(|all| all.len() == textures)?,
    };
    let formats = |s: &str| {
        s.split_whitespace()
            .map(|f| match f {
                "f" => Some(wgpu::VertexFormat::Float32),
                "i" => Some(wgpu::VertexFormat::Sint32),
                "u" => Some(wgpu::VertexFormat::Uint32),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
    };
    Some(Layout {
        vertex: formats(vertex)?,
        instance: formats(instance)?,
        shared: shared.parse().ok()?,
        depth: depth == "1",
        textures,
        shape: match shape {
            "triangles" => wgpu::PrimitiveTopology::TriangleList,
            "lines" => wgpu::PrimitiveTopology::LineList,
            "points" => wgpu::PrimitiveTopology::PointList,
            _ => return None,
        },
        blend: match blend {
            "over" => Blend::Over,
            "add" => Blend::Add,
            "multiply" => Blend::Multiply,
            _ => return None,
        },
        lists: lists.parse().ok()?,
        colors: colors.parse().ok().filter(|c| (1..=4).contains(c))?,
        depths,
    })
}

#[cfg(test)]
mod tests {
    use super::{Blend, layout};

    #[test]
    fn the_first_line_gives_the_shape_and_blending() {
        use wgpu::PrimitiveTopology::{LineList, PointList, TriangleList};
        let table = [
            ("// draw f f |  | 0", Some((TriangleList, Blend::Over))),
            (
                "// draw f f |  | 0 | 0 | 0",
                Some((TriangleList, Blend::Over)),
            ),
            (
                "// draw f |  | 0 | 0 | 0 | lines | add",
                Some((LineList, Blend::Add)),
            ),
            (
                "// draw f |  | 0 | 1 | 0 | points | multiply",
                Some((PointList, Blend::Multiply)),
            ),
            ("// draw f |  | 0 | 0 | 0 | quads | over", None),
            ("// draw f |  | 0 | 0 | 0 | lines | screen", None),
        ];
        for (line, want) in table {
            let got = layout(line).map(|l| (l.shape, l.blend));
            assert_eq!(got, want, "{line}");
        }
    }

    #[test]
    fn the_first_line_gives_the_lists_and_the_colours_of_several_pictures() {
        let table = [
            ("// draw f |  | 0 | 0 | 0 | triangles | over", Some((0, 1))),
            (
                "// draw f |  | 0 | 0 | 0 | triangles | over | 2",
                Some((2, 1)),
            ),
            (
                "// draw f |  | 0 | 0 | 0 | triangles | over | 0 | 3",
                Some((0, 3)),
            ),
            (
                "// draw f |  | 0 | 0 | 0 | triangles | over | 1 | 2",
                Some((1, 2)),
            ),
            ("// draw f |  | 0 | 0 | 0 | triangles | over | 0 | 5", None),
            ("// draw f |  | 0 | 0 | 0 | triangles | over | 0 | 0", None),
        ];
        for (line, want) in table {
            assert_eq!(layout(line).map(|l| (l.lists, l.colors)), want, "{line}");
        }
    }

    #[test]
    fn the_first_line_says_which_textures_are_depths() {
        let table: [(&str, Option<&[bool]>); 5] = [
            (
                "// draw f |  | 0 | 0 | 2 | triangles | over",
                Some(&[false, false]),
            ),
            (
                "// draw f |  | 0 | 0 | 2 | triangles | over | 0 | 1 | c d",
                Some(&[false, true]),
            ),
            (
                "// draw f |  | 0 | 0 | 1 | triangles | over | 0 | 1 | d",
                Some(&[true]),
            ),
            (
                "// draw f |  | 0 | 0 | 2 | triangles | over | 0 | 1 | d",
                None,
            ),
            (
                "// draw f |  | 0 | 0 | 1 | triangles | over | 0 | 1 | x",
                None,
            ),
        ];
        for (line, want) in table {
            let got = layout(line).map(|l| l.depths);
            assert_eq!(got.as_deref(), want, "{line}");
        }
    }

    #[test]
    fn each_blending_keeps_the_opacity_as_over_does() {
        use wgpu::BlendFactor::{Dst, One, OneMinusSrcAlpha, SrcAlpha};
        let table = [
            (Blend::Over, false, (SrcAlpha, OneMinusSrcAlpha)),
            (Blend::Over, true, (One, OneMinusSrcAlpha)),
            (Blend::Add, false, (SrcAlpha, One)),
            (Blend::Add, true, (One, One)),
            (Blend::Multiply, false, (Dst, OneMinusSrcAlpha)),
            (Blend::Multiply, true, (Dst, OneMinusSrcAlpha)),
        ];
        for (blend, premultiplied, (src, dst)) in table {
            let s = blend.state(premultiplied);
            assert_eq!((s.color.src_factor, s.color.dst_factor), (src, dst));
            assert_eq!(
                (s.alpha.src_factor, s.alpha.dst_factor),
                (One, OneMinusSrcAlpha)
            );
        }
    }
}
