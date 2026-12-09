// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Compiling one form of a pipeline (`pipelines.rs`) on a GPU: its
//! module, with the length of its list of textures when it takes one
//! (spec 15.3); its bind groups' layouts, from its first line
//! (`layout.rs`); its vertex buffers; its depths and mask (spec 15.3,
//! 14.24.1); and its fragment entry for the form's blending and mask.

use crate::Gpu;
use crate::layout::{Blend, Layout};
use crate::pipelines::{Form, Made, Mask};

/// The line of a module giving its list of textures' length, which each
/// form sets for its own.
const LIST_LENGTH: &str = "const klen: u32 = 1u;";

fn attributes(formats: &[wgpu::VertexFormat], first: u32) -> Vec<wgpu::VertexAttribute> {
    (formats.iter().enumerate())
        .map(|(k, f)| wgpu::VertexAttribute {
            format: *f,
            offset: 4 * k as u64,
            shader_location: first + k as u32,
        })
        .collect()
}

/// The depths and mask a form keeps: nearer pixels only, each keeping
/// its depth (spec 15.3), and the mask marked or read (spec 14.24.1).
fn depth_stencil(layout: &Layout, mask: Mask) -> Option<wgpu::DepthStencilState> {
    if !layout.depth && mask == Mask::Off {
        return None;
    }
    let (compare, pass) = match mask {
        Mask::Off => (wgpu::CompareFunction::Always, wgpu::StencilOperation::Keep),
        Mask::Write => (
            wgpu::CompareFunction::Always,
            wgpu::StencilOperation::Replace,
        ),
        Mask::Inside => (wgpu::CompareFunction::Equal, wgpu::StencilOperation::Keep),
        Mask::Outside => (
            wgpu::CompareFunction::NotEqual,
            wgpu::StencilOperation::Keep,
        ),
    };
    let face = wgpu::StencilFaceState {
        compare,
        fail_op: wgpu::StencilOperation::Keep,
        depth_fail_op: wgpu::StencilOperation::Keep,
        pass_op: pass,
    };
    Some(wgpu::DepthStencilState {
        format: crate::texture::DEPTH,
        depth_write_enabled: Some(layout.depth),
        depth_compare: Some(if layout.depth {
            wgpu::CompareFunction::Less
        } else {
            wgpu::CompareFunction::Always
        }),
        stencil: wgpu::StencilState {
            front: face,
            back: face,
            read_mask: 0xFF,
            write_mask: if mask == Mask::Write { 0xFF } else { 0 },
        },
        bias: wgpu::DepthBiasState::default(),
    })
}

pub(crate) fn compile(g: &Gpu, wgsl: &str, layout: &Layout, form: Form) -> Option<Made> {
    // The length of its list of textures (`compiler/backend/wgsl`).
    let wgsl = match form.list {
        0 => wgsl.to_string(),
        n => wgsl.replacen(LIST_LENGTH, &format!("const klen: u32 = {n}u;"), 1),
    };
    let module = g.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("kavach pipeline"),
        source: wgpu::ShaderSource::Wgsl(wgsl.as_str().into()),
    });
    // The shared value's words, then its lists (spec 15.3).
    let entries: Vec<wgpu::BindGroupLayoutEntry> = (0..=layout.lists as u32)
        .map(|binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        })
        .collect();
    let shared = (layout.shared > 0).then(|| {
        g.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("kavach shared"),
                entries: &entries,
            })
    });
    let textures =
        (layout.textures > 0).then(|| crate::sampler::layout(g, &layout.views, form.list));
    let mut groups: Vec<Option<&wgpu::BindGroupLayout>> = vec![shared.as_ref()];
    if let Some(t) = &textures {
        groups.push(Some(t));
    }
    while groups.last() == Some(&None) {
        groups.pop();
    }
    let pipeline_layout = g
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kavach pipeline"),
            bind_group_layouts: &groups,
            immediate_size: 0,
        });
    let vertex = attributes(&layout.vertex, 0);
    let instance = attributes(&layout.instance, layout.vertex.len() as u32);
    let mut buffers = vec![Some(wgpu::VertexBufferLayout {
        array_stride: 4 * layout.vertex.len() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &vertex,
    })];
    if !instance.is_empty() {
        buffers.push(Some(wgpu::VertexBufferLayout {
            array_stride: 4 * layout.instance.len() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &instance,
        }));
    }
    let writing = form.mask == Mask::Write;
    let entry = if writing {
        // Marking the mask leaves out the pixels of no opacity.
        "fs_mask"
    } else if layout.blend == Blend::Multiply && !form.premultiplied {
        "fs_premultiplied"
    } else {
        "fs_main"
    };
    let pipeline = g
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kavach pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: wgpu::PrimitiveState {
                topology: layout.shape,
                ..Default::default()
            },
            depth_stencil: depth_stencil(layout, form.mask),
            multisample: wgpu::MultisampleState {
                count: form.samples,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                // Opacity blends a pixel with what is drawn under it,
                // in each picture (spec 14.24.1).
                targets: &(std::iter::once(form.format).chain(form.also.iter().flatten().copied()))
                    .map(|format| {
                        Some(wgpu::ColorTargetState {
                            format,
                            blend: Some(layout.blend.state(form.premultiplied)),
                            write_mask: if writing {
                                wgpu::ColorWrites::empty()
                            } else {
                                wgpu::ColorWrites::ALL
                            },
                        })
                    })
                    .collect::<Vec<_>>(),
            }),
            multiview_mask: None,
            cache: None,
        });
    Some(Made {
        pipeline,
        shared,
        textures,
    })
}
