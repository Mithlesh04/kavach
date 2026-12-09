// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A pipeline's layout (spec 15.3): the first line of its WGSL module,
//! `// draw f f | f f f | 1 | 0 | 0 | triangles | over`, gives the
//! vertex's fields, the instance's, the shared value's words, whether it
//! has depth (1), how many textures its fragment fn takes, with a letter
//! for each when not all are flat (`2 f d`, `View`), and its shape and
//! blending; then, each only when it or one after it is needed: how many
//! lists its shared value holds (spec 15.3) and how many colours its
//! fragment fn gives (spec 14.24.1): `| 0 | 2`.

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
    /// How its fragment fn reads each texture it takes (spec 15.3).
    pub views: Vec<View>,
}

/// How a fragment fn reads a texture (spec 15.3): its first layer, its
/// layers by number, its six as a cube, or a canvas's depths, compared
/// with; or its list of textures, last, each read by its first layer.
/// The first line names them `f`, `a`, `c`, `d` and `l`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Flat,
    Layers,
    Cube,
    Depth,
    List,
}

/// How a fragment fn reads each texture, from the first line's textures
/// part: their number, then a letter for each when not all are flat
/// (`2 f c`).
pub fn read_views(part: &str) -> Option<Vec<View>> {
    let mut words = part.split_whitespace();
    let count: usize = words.next()?.parse().ok()?;
    let mut views = Vec::new();
    for w in words {
        views.push(match w {
            "f" => View::Flat,
            "a" => View::Layers,
            "c" => View::Cube,
            "d" => View::Depth,
            "l" => View::List,
            _ => return None,
        });
    }
    // A list only last.
    let list = views.iter().position(|v| *v == View::List);
    match views.len() {
        0 => Some(vec![View::Flat; count]),
        n if n == count && list.is_none_or(|k| k + 1 == n) => Some(views),
        _ => None,
    }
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
    let (vertex, instance, shared, depth, textures, shape, blend, lists, colors) = match parts[..] {
        [v, i, s] => (v, i, s, "0", "0", "triangles", "over", "0", "1"),
        [v, i, s, d, t] => (v, i, s, d, t, "triangles", "over", "0", "1"),
        [v, i, s, d, t, sh, b] => (v, i, s, d, t, sh, b, "0", "1"),
        [v, i, s, d, t, sh, b, l] => (v, i, s, d, t, sh, b, l, "1"),
        [v, i, s, d, t, sh, b, l, c] => (v, i, s, d, t, sh, b, l, c),
        _ => return None,
    };
    let views = read_views(textures)?;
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
        textures: views.len(),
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
        views,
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
    fn the_first_line_says_how_each_texture_is_read() {
        use super::View::{Cube, Depth, Flat, Layers, List};
        let table: [(&str, Option<&[super::View]>); 8] = [
            ("// draw f |  | 0 | 0 | 2 f l", Some(&[Flat, List])),
            ("// draw f |  | 0 | 0 | 2 l f", None),
            (
                "// draw f |  | 0 | 0 | 2 | triangles | over",
                Some(&[Flat, Flat]),
            ),
            (
                "// draw f |  | 0 | 0 | 2 f d | triangles | over",
                Some(&[Flat, Depth]),
            ),
            ("// draw f |  | 0 | 0 | 2 a c", Some(&[Layers, Cube])),
            (
                "// draw f |  | 0 | 0 | 1 d | triangles | over | 0 | 2",
                Some(&[Depth]),
            ),
            ("// draw f |  | 0 | 0 | 2 d | triangles | over", None),
            ("// draw f |  | 0 | 0 | 1 x | triangles | over", None),
        ];
        for (line, want) in table {
            let got = layout(line).map(|l| l.views);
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
