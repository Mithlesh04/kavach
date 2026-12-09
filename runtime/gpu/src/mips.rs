// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Mipmaps made on the GPU (spec 14.24.1): each level of a texture half
//! as wide and high as the one before, down to 1 × 1, each pixel the
//! average of the four under it. A small pipeline draws each level from
//! the one before through a blending sampler, so an sRGB texture is
//! averaged as linear colours, as the GPU reads it.

use crate::device::Gpu;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// A triangle over the whole level, reading the level before at the
/// middle of each of its pixels: the four pixels under it, blended.
const HALVE: &str = "@group(0) @binding(0) var before: texture_2d<f32>;
@group(0) @binding(1) var blend: sampler;
struct Out { @builtin(position) at: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var o: Out;
    o.at = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    o.uv = uv;
    return o;
}
@fragment
fn fs(o: Out) -> @location(0) vec4<f32> {
    return textureSampleLevel(before, blend, o.uv, 0.0);
}
";

/// How many levels a `width` × `height` texture with mipmaps has: down
/// to 1 × 1.
pub(crate) fn levels(width: u32, height: u32) -> u32 {
    32 - width.max(height).max(1).leading_zeros()
}

/// The pipeline drawing a level of `format` on `g`, made once for each
/// device: one opened again after a loss gets its own (spec 14.24.6).
fn halving(g: &Gpu, format: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    type Made = HashMap<(usize, wgpu::TextureFormat), wgpu::RenderPipeline>;
    static MADE: OnceLock<Mutex<Made>> = OnceLock::new();
    let mut made = (MADE.get_or_init(Mutex::default).lock()).unwrap_or_else(|e| e.into_inner());
    let make = || {
        let module = g.device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kavach mipmaps"),
            source: wgpu::ShaderSource::Wgsl(HALVE.into()),
        });
        g.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("kavach mipmaps"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
    };
    // A device is never freed, so its address names it.
    let device = std::ptr::from_ref(g) as usize;
    made.entry((device, format)).or_insert_with(make).clone()
}

/// Makes every level of `texture`, on `g`, after the first, for each of
/// its layers, from its first level.
pub(crate) fn make(g: &Gpu, texture: &wgpu::Texture) {
    if texture.mip_level_count() < 2 {
        return;
    }
    // A texture a kernel writes keeps sRGB bytes, read as sRGB (`store.rs`).
    let format = texture.format().add_srgb_suffix();
    let pipeline = halving(g, format);
    let sampler = g.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("kavach mipmaps"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let mut encoder = g.device.create_command_encoder(&Default::default());
    for layer in 0..texture.depth_or_array_layers() {
        let level = |k: u32| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(format),
                usage: Some(
                    wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
                ),
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_mip_level: k,
                mip_level_count: Some(1),
                base_array_layer: layer,
                array_layer_count: Some(1),
                ..Default::default()
            })
        };
        for k in 1..texture.mip_level_count() {
            let (before, this) = (level(k - 1), level(k));
            let group = g.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("kavach mipmaps"),
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&before),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kavach mipmaps"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &this,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
    }
    g.queue.submit([encoder.finish()]);
}

#[cfg(test)]
mod tests {
    use super::levels;

    #[test]
    fn levels_go_down_to_one_pixel() {
        for (w, h, n) in [
            (1, 1, 1),
            (2, 1, 2),
            (64, 64, 7),
            (64, 3, 7),
            (5, 100, 7),
            (8192, 8192, 14),
        ] {
            assert_eq!(levels(w, h), n, "{w} × {h}");
        }
    }
}
