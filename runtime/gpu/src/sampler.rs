// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How textures are sampled (spec 15.3, 14.24.1): blending between the
//! nearest pixels or taking the nearest one, and clamping, repeating or
//! mirroring past the edges. A pipeline whose fragment fn takes textures
//! has a second bind group: one sampler, which a draw's textures share,
//! then each texture in turn, then, when it compares with a canvas's
//! depths, the sampler that compares (spec 15.3).

use crate::Gpu;
use crate::layout::View;

/// What a texture's `sample` reads past its edges (spec 15.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edges {
    /// The edge's pixels.
    #[default]
    Clamp,
    /// The texture again.
    Repeat,
    /// The texture again, mirrored at each edge.
    Mirror,
}

impl Edges {
    /// The edges of number `n`, as `std.gpu`'s `Edges` numbers them.
    pub fn of(n: i64) -> Edges {
        match n {
            1 => Edges::Repeat,
            2 => Edges::Mirror,
            _ => Edges::Clamp,
        }
    }

    fn address(self) -> wgpu::AddressMode {
        match self {
            Edges::Clamp => wgpu::AddressMode::ClampToEdge,
            Edges::Repeat => wgpu::AddressMode::Repeat,
            Edges::Mirror => wgpu::AddressMode::MirrorRepeat,
        }
    }
}

/// How a texture is sampled: to the nearest pixel or blended (spec
/// 14.24.1), and what is past its edges (spec 15.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sampling {
    pub nearest: bool,
    pub edges: Edges,
}

/// The bind group layout on `g` of textures read as `views` say, and
/// their samplers; a list of textures holds `list` (spec 15.3).
pub(crate) fn layout(g: &Gpu, views: &[View], list: u32) -> wgpu::BindGroupLayout {
    let mut entries = vec![wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }];
    for (k, view) in views.iter().enumerate() {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1 + k as u32,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: if *view == View::Depth {
                    wgpu::TextureSampleType::Depth
                } else {
                    wgpu::TextureSampleType::Float { filterable: true }
                },
                view_dimension: match view {
                    View::Flat | View::Depth | View::List => wgpu::TextureViewDimension::D2,
                    View::Layers => wgpu::TextureViewDimension::D2Array,
                    View::Cube => wgpu::TextureViewDimension::Cube,
                },
                multisampled: false,
            },
            count: (*view == View::List)
                .then(|| std::num::NonZeroU32::new(list))
                .flatten(),
        });
    }
    if views.contains(&View::Depth) {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1 + views.len() as u32,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
            count: None,
        });
    }
    g.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kavach textures"),
            entries: &entries,
        })
}

/// `g`'s six samplers: blending between the nearest pixels, or taking
/// the nearest one; past an edge, the edge's pixels, the texture again,
/// or the texture mirrored (spec 15.3).
fn sampler(g: &Gpu, how: Sampling) -> Option<&wgpu::Sampler> {
    const ALL: [Edges; 3] = [Edges::Clamp, Edges::Repeat, Edges::Mirror];
    let all = g.samplers.get_or_init(|| {
        let make = |filter, edges: Edges| {
            g.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("kavach sampler"),
                address_mode_u: edges.address(),
                address_mode_v: edges.address(),
                address_mode_w: edges.address(),
                mag_filter: filter,
                min_filter: filter,
                // Between mipmap levels too, as between pixels (14.24.1).
                mipmap_filter: match filter {
                    wgpu::FilterMode::Linear => wgpu::MipmapFilterMode::Linear,
                    wgpu::FilterMode::Nearest => wgpu::MipmapFilterMode::Nearest,
                },
                ..Default::default()
            })
        };
        let filters = [wgpu::FilterMode::Linear, wgpu::FilterMode::Nearest];
        (ALL.iter())
            .flat_map(|e| filters.map(|f| make(f, *e)))
            .collect()
    });
    let at = 2 * ALL.iter().position(|e| *e == how.edges)? + usize::from(how.nearest);
    all.get(at)
}

/// `g`'s sampler that compares a depth with a canvas's (spec 15.3): 1
/// where it is as near or nearer, blended between the four nearest.
fn comparing(g: &Gpu) -> &wgpu::Sampler {
    g.comparing.get_or_init(|| {
        g.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kavach depths"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        })
    })
}

/// The bind group giving textures `ids`, in order, to a draw on `g`
/// through a pipeline of `layout`, whose fragment fn reads a texture
/// as each of `views` says.
pub(crate) fn group(
    g: &Gpu,
    layout: &wgpu::BindGroupLayout,
    views: &[View],
    ids: &[i64],
) -> Result<wgpu::BindGroup, String> {
    let count = views.len();
    // A list of textures takes the rest, at least one (spec 15.3).
    let list = views.last() == Some(&View::List);
    if (list && ids.len() < count) || (!list && ids.len() != count) {
        let more = if list {
            " and a list of at least one"
        } else {
            ""
        };
        return Err(format!(
            "this pipeline's fragment fn takes {} texture(s){more}, and the draw gives {}",
            count - usize::from(list),
            ids.len()
        ));
    }
    let singles = count - usize::from(list);
    let mut views = views[..singles].to_vec();
    views.resize(ids.len(), View::Flat);
    let views = &views[..];
    let count = ids.len();
    let depths: Vec<bool> = views.iter().map(|v| *v == View::Depth).collect();
    let given = crate::texture::are_depths(ids);
    if let Some(k) = (0..count).find(|k| given[*k] != depths[*k]) {
        return Err(match depths[k] {
            true => format!(
                "texture {k} of this draw is compared with `sample_compare`: give it a canvas's depths"
            ),
            false => format!(
                "texture {k} of this draw is a canvas's depths, which only `sample_compare` reads"
            ),
        });
    }
    let (views, sampling): (Vec<_>, Vec<Sampling>) =
        crate::texture::for_draw(g, ids, views)?.into_iter().unzip();
    // Depths are compared, with a sampler of their own.
    let colors: Vec<Sampling> = (sampling.iter().zip(&depths))
        .filter(|(_, d)| !**d)
        .map(|(s, _)| *s)
        .collect();
    shared_sampling(&colors)?;
    let first = colors.first().copied().unwrap_or_default();
    let sampler = sampler(g, first).ok_or("no sampler for these textures")?;
    let mut entries = vec![wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::Sampler(sampler),
    }];
    for (k, v) in views.iter().take(singles).enumerate() {
        entries.push(wgpu::BindGroupEntry {
            binding: 1 + k as u32,
            resource: wgpu::BindingResource::TextureView(v),
        });
    }
    let listed: Vec<&wgpu::TextureView> = views[singles..].iter().collect();
    if list {
        entries.push(wgpu::BindGroupEntry {
            binding: 1 + singles as u32,
            resource: wgpu::BindingResource::TextureViewArray(&listed),
        });
    }
    if depths.contains(&true) {
        entries.push(wgpu::BindGroupEntry {
            binding: 1 + (singles + usize::from(list)) as u32,
            resource: wgpu::BindingResource::Sampler(comparing(g)),
        });
    }
    Ok(g.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("kavach textures"),
        layout,
        entries: &entries,
    }))
}

/// Why the textures of one draw, sampled as `all` says, can't share one
/// sampler, if they can't (spec 14.24.1, 15.3).
fn shared_sampling(all: &[Sampling]) -> Result<(), String> {
    let first = all.first().copied().unwrap_or_default();
    if all.iter().any(|s| s.nearest != first.nearest) {
        return Err("a draw's textures are all sampled to the nearest pixel, or none is".into());
    }
    if let Some(other) = all.iter().find(|s| s.edges != first.edges) {
        return Err(format!(
            "a draw's textures share their edges: one has {:?} and another {:?}",
            first.edges, other.edges
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Edges, Sampling, shared_sampling};

    #[test]
    fn edges_are_numbered_as_std_gpu_numbers_them() {
        let table = [
            (0, Edges::Clamp),
            (1, Edges::Repeat),
            (2, Edges::Mirror),
            (7, Edges::Clamp),
        ];
        for (n, edges) in table {
            assert_eq!(Edges::of(n), edges, "{n}");
        }
    }

    #[test]
    fn the_textures_of_one_draw_share_one_sampler() {
        let s = |nearest, edges| Sampling { nearest, edges };
        let table: [(&[Sampling], Option<&str>); 4] = [
            (&[s(false, Edges::Repeat), s(false, Edges::Repeat)], None),
            (&[s(true, Edges::Mirror)], None),
            (
                &[s(false, Edges::Clamp), s(true, Edges::Clamp)],
                Some("nearest pixel"),
            ),
            (
                &[s(false, Edges::Clamp), s(false, Edges::Repeat)],
                Some("one has Clamp and another Repeat"),
            ),
        ];
        for (all, why) in table {
            match (shared_sampling(all), why) {
                (Ok(()), None) => {}
                (Err(e), Some(w)) => assert!(e.contains(w), "{e}"),
                (got, want) => panic!("{all:?}: {got:?}, not {want:?}"),
            }
        }
    }
}
