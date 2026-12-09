// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pipelines (spec 15.3, decision 0106). A pipeline is its WGSL module,
//! written by the compiler (`compiler/backend/wgsl/src/render.rs`), whose
//! first line gives its layout (`layout.rs`).
//!
//! It is compiled in a form for each place it draws into: the color
//! format and samples a pixel, its blending and its use of the mask
//! (spec 14.24.1). The plain form is compiled ahead, never in the middle
//! of a frame: for every screen's format when the screen opens, and when
//! it is made while a screen is open. Another form is compiled at its
//! first draw, which `KAVACH_PAR_LOG` notes (spec 14.24.1). On a GPU
//! opened again after a loss, each is compiled again (spec 14.24.6).

use crate::Gpu;
use crate::devices::gpu;
use crate::layout::Blend;
pub use crate::layout::{Layout, layout};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// How a draw uses the frame's mask (spec 14.24.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Mask {
    /// Not at all.
    #[default]
    Off,
    /// It marks the pixels it covers, and colours none.
    Write,
    /// It draws only inside the marked pixels.
    Inside,
    /// It draws only outside them.
    Outside,
}

impl Mask {
    /// The mask of number `n`, as `std.gpu`'s `Mask` numbers them.
    pub fn of(n: i64) -> Mask {
        match n {
            1 => Mask::Write,
            2 => Mask::Inside,
            3 => Mask::Outside,
            _ => Mask::Off,
        }
    }
}

/// The form of a pipeline for one place and one way of drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Form {
    pub format: wgpu::TextureFormat,
    pub samples: u32,
    pub premultiplied: bool,
    pub mask: Mask,
    /// The formats of the other pictures it draws into (spec 14.24.1).
    pub also: [Option<wgpu::TextureFormat>; 3],
}

impl Form {
    /// The plain form for a place of `format` and `samples`.
    pub(crate) fn plain(format: wgpu::TextureFormat, samples: u32) -> Form {
        Form {
            format,
            samples,
            premultiplied: false,
            mask: Mask::Off,
            also: [None; 3],
        }
    }
}

pub(crate) struct Made {
    pub(crate) pipeline: wgpu::RenderPipeline,
    pub(crate) shared: Option<wgpu::BindGroupLayout>,
    pub(crate) textures: Option<wgpu::BindGroupLayout>,
}

struct Pipeline {
    wgsl: String,
    layout: Layout,
    made: HashMap<Form, Arc<Made>>,
}

#[derive(Default)]
struct Pipelines {
    /// The device the forms are compiled on (its address).
    on: usize,
    /// The places' formats and samples opened so far.
    places: Vec<(wgpu::TextureFormat, u32)>,
    all: HashMap<i64, Pipeline>,
    by_text: HashMap<String, i64>,
}

fn pipelines() -> MutexGuard<'static, Pipelines> {
    static PIPELINES: OnceLock<Mutex<Pipelines>> = OnceLock::new();
    PIPELINES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// The number of the pipeline of module `wgsl`: the same for the same
/// text. It is compiled now for each place open.
pub fn pipeline(wgsl: &str) -> Result<i64, String> {
    let layout = layout(wgsl).ok_or("this pipeline's shaders couldn't be written for the GPU")?;
    let mut p = pipelines();
    if let Some(&n) = p.by_text.get(wgsl) {
        return Ok(n);
    }
    let n = p.all.len() as i64 + 1;
    p.all.insert(
        n,
        Pipeline {
            wgsl: wgsl.to_string(),
            layout,
            made: HashMap::new(),
        },
    );
    p.by_text.insert(wgsl.to_string(), n);
    let places = p.places.clone();
    drop(p);
    if let Some(g) = gpu() {
        for (format, samples) in places {
            made(g, n, Form::plain(format, samples), false);
        }
    }
    Ok(n)
}

/// Under `kavach run --hot` (spec 10.5): the pipeline of module `old`
/// becomes module `new`, as a `gpu fn` it uses changed. It keeps its
/// number, so the program's value of it draws the new shaders; each form
/// is compiled again at its next draw. A pipeline not made yet is left:
/// it is made from `new` when the program asks for it.
pub fn rebuild(old: &str, new: &str) {
    pipelines().rebuild(old, new);
}

impl Pipelines {
    /// `rebuild`'s work, on these pipelines.
    fn rebuild(&mut self, old: &str, new: &str) {
        let Some(layout) = layout(new) else {
            return;
        };
        let Some(n) = self.by_text.remove(old) else {
            return;
        };
        if let Some(pipe) = self.all.get_mut(&n) {
            pipe.wgsl = new.to_string();
            pipe.layout = layout;
            pipe.made.clear();
        }
        self.by_text.insert(new.to_string(), n);
    }
}

/// Compiles every pipeline made so far for a place of `format` and
/// `samples` on `g`, and those made later as they come, so frames never
/// wait for a compile.
pub(crate) fn ready_for(g: &Gpu, format: wgpu::TextureFormat, samples: u32) {
    let mut p = pipelines();
    p.move_to(g);
    if p.places.contains(&(format, samples)) {
        return;
    }
    p.places.push((format, samples));
    let all: Vec<i64> = p.all.keys().copied().collect();
    drop(p);
    for n in all {
        made(g, n, Form::plain(format, samples), false);
    }
}

impl Pipelines {
    /// Forgets the forms compiled on another device than `g`: the one
    /// before was lost (spec 14.24.6).
    fn move_to(&mut self, g: &Gpu) {
        let at = std::ptr::from_ref(g) as usize;
        if self.on != at {
            self.on = at;
            self.places.clear();
            self.all.values_mut().for_each(|p| p.made.clear());
        }
    }
}

/// Whether pipeline `n` is compiled for some screen or picture yet.
pub fn is_made(n: i64) -> bool {
    pipelines().all.get(&n).is_some_and(|p| !p.made.is_empty())
}

/// Whether pipeline `n` draws with depth, so its target needs depths.
pub fn has_depth(n: i64) -> bool {
    pipelines().all.get(&n).is_some_and(|p| p.layout.depth)
}

/// How many colours pipeline `n`'s fragment fn gives: one for each
/// picture it draws into (spec 14.24.1).
pub fn colors(n: i64) -> usize {
    pipelines().all.get(&n).map_or(1, |p| p.layout.colors)
}

/// Pipeline `n` compiled in `form` on `g`, and its layout. One compiled
/// now `in_frame`, at its first draw, is noted with `KAVACH_PAR_LOG`. A
/// form of another number of pictures than its colours is never
/// compiled: a pipeline of several colours is compiled at its first draw.
pub(crate) fn made(g: &Gpu, n: i64, form: Form, in_frame: bool) -> Option<(Arc<Made>, Layout)> {
    let mut p = pipelines();
    p.move_to(g);
    let pipe = p.all.get_mut(&n)?;
    if let Some(m) = pipe.made.get(&form) {
        return Some((m.clone(), pipe.layout.clone()));
    }
    if 1 + form.also.iter().flatten().count() != pipe.layout.colors {
        return None;
    }
    let m = Arc::new(compile(g, &pipe.wgsl, &pipe.layout, form)?);
    pipe.made.insert(form, m.clone());
    if in_frame && std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!("{}", frame_note(n, form));
    }
    Some((m, pipe.layout.clone()))
}

/// What `KAVACH_PAR_LOG` prints when pipeline `n` is compiled in `form`
/// while a frame is drawn (spec 14.24.1).
fn frame_note(n: i64, form: Form) -> String {
    let s = if form.samples == 1 { "" } else { "s" };
    let mut how = format!("{:?}, {} sample{s}", form.format, form.samples);
    if form.premultiplied {
        how.push_str(", premultiplied");
    }
    if form.mask != Mask::Off {
        how.push_str(&format!(", mask {:?}", form.mask));
    }
    for other in form.also.iter().flatten() {
        how.push_str(&format!(", also {other:?}"));
    }
    format!("kavach: pipeline {n} was compiled during a frame ({how}); the frame waited for it")
}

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

fn compile(g: &Gpu, wgsl: &str, layout: &Layout, form: Form) -> Option<Made> {
    let module = g.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("kavach pipeline"),
        source: wgpu::ShaderSource::Wgsl(wgsl.into()),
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
    let textures = (layout.textures > 0).then(|| crate::sampler::layout(g, layout.textures));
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

#[cfg(test)]
mod tests {
    use super::{Form, Mask, Pipeline, Pipelines, frame_note, layout};
    use std::collections::HashMap;
    use wgpu::TextureFormat::{Bgra8UnormSrgb, Rgba8Unorm};

    #[test]
    fn a_rebuilt_pipeline_keeps_its_number_and_compiles_again() {
        let (old, new) = ("// draw f | | 0\nold", "// draw f | | 0\nnew");
        let mut p = Pipelines::default();
        let pipe = Pipeline {
            wgsl: old.into(),
            layout: layout(old).unwrap(),
            made: HashMap::new(),
        };
        p.all.insert(7, pipe);
        p.by_text.insert(old.into(), 7);
        p.rebuild(old, new);
        assert_eq!(p.by_text.get(new), Some(&7), "the same number");
        assert!(!p.by_text.contains_key(old), "the old text makes a new one");
        assert_eq!(p.all[&7].wgsl, new);
        // A pipeline not made yet is left to be made from the new text.
        p.rebuild("// draw f | | 0\nnever", new);
        assert_eq!(p.all.len(), 1);
    }

    #[test]
    fn a_form_compiled_in_a_frame_is_noted_by_its_parts() {
        let form = |format, samples, premultiplied, mask| Form {
            format,
            samples,
            premultiplied,
            mask,
            also: [None; 3],
        };
        let table = [
            (
                3,
                form(Bgra8UnormSrgb, 4, false, Mask::Inside),
                "Bgra8UnormSrgb, 4 samples, mask Inside",
            ),
            (
                1,
                form(Rgba8Unorm, 1, true, Mask::Off),
                "Rgba8Unorm, 1 sample, premultiplied",
            ),
            (
                2,
                form(Rgba8Unorm, 1, true, Mask::Write),
                "Rgba8Unorm, 1 sample, premultiplied, mask Write",
            ),
        ];
        for (n, f, parts) in table {
            assert_eq!(
                frame_note(n, f),
                format!(
                    "kavach: pipeline {n} was compiled during a frame ({parts}); \
                     the frame waited for it"
                )
            );
        }
    }
}
