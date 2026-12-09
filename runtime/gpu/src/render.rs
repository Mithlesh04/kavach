// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Draws (spec 15.3, decision 0106): a pipeline's triangles from 32-bit
//! words, or from a list a GPU `map` left in GPU memory, into a frame's
//! picture, with its depths and mask, inside its clip, blended as its
//! frame says (spec 14.24.1). The pipelines themselves are in
//! `pipelines.rs`.

use crate::Gpu;
pub use crate::picture::{picture, picture_with};
use crate::pipelines::{Form, made};
pub use crate::pipelines::{Layout, Mask, has_depth, is_made, layout, pipeline, rebuild};
use crate::upload::Words;
use std::ops::Range;

/// A draw's vertices or instances: 32-bit words, the fields in turn, or a
/// list a GPU `map` left in GPU memory, drawn from there (decision 0106).
pub enum Items<'a> {
    Words(&'a [u32]),
    Kept(&'a crate::Resident),
}

/// One draw: through pipeline `pipeline`, its vertices, instances and
/// shared value (words), the numbers of the textures its fragment fn
/// reads (spec 15.3), and its indices (spec 14.24).
pub struct Draw<'a> {
    pub pipeline: i64,
    pub parts: (Items<'a>, Items<'a>, &'a [u32]),
    pub textures: &'a [i64],
    /// The vertices of each triangle by their place, when given. Kept
    /// ones (spec 15.7) were checked against the vertices by the caller.
    pub indices: Option<Items<'a>>,
    /// The lists the shared value holds, in order (spec 15.3): their
    /// lengths are the last words of `parts.2`.
    pub lists: &'a [Items<'a>],
    /// The draws its commands say, when given (spec 15.7): five words
    /// each (`indirect.rs`).
    pub commands: Option<Items<'a>>,
}

/// How a frame draws now (spec 14.24.1): only inside its clip, `x`, `y`,
/// width and height in pixels from the top left; blending premultiplied
/// colors or not; and its use of the mask.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct State {
    pub clip: Option<[u32; 4]>,
    pub premultiplied: bool,
    pub mask: Mask,
}

/// Where a draw goes: the device it is on, the picture (with samples a
/// pixel, the one they are resolved into), its color format, the other
/// pictures it draws into at once (spec 14.24.1), its size, its depths
/// and mask (with whether each is still to be cleared), and how it draws
/// now.
pub(crate) struct Target<'a> {
    pub gpu: &'static Gpu,
    pub view: &'a wgpu::TextureView,
    pub resolve: Option<&'a wgpu::TextureView>,
    pub format: wgpu::TextureFormat,
    pub also: Vec<Picture<'a>>,
    pub samples: u32,
    pub size: (u32, u32),
    pub depth: Option<(&'a wgpu::TextureView, bool, bool)>,
    pub state: State,
}

/// One more picture a draw goes into: its view, the one its samples are
/// resolved into when it has several, and its format.
pub(crate) struct Picture<'a> {
    pub view: &'a wgpu::TextureView,
    pub resolve: Option<&'a wgpu::TextureView>,
    pub format: wgpu::TextureFormat,
}

/// Whether `draw` through pipeline `n` with `state` needs depths or a
/// mask in its target.
pub fn needs_depth(n: i64, state: &State) -> bool {
    has_depth(n) || state.mask != Mask::Off
}

/// The part of a picture of `size` a clip leaves: `None` when nothing.
fn clipped(clip: Option<[u32; 4]>, size: (u32, u32)) -> Option<[u32; 4]> {
    let [x, y, w, h] = clip.unwrap_or([0, 0, size.0, size.1]);
    let (x0, y0) = (x.min(size.0), y.min(size.1));
    let (x1, y1) = (
        x.saturating_add(w).min(size.0),
        y.saturating_add(h).min(size.1),
    );
    (x1 > x0 && y1 > y0).then_some([x0, y0, x1 - x0, y1 - y0])
}

/// Draws `vertices` through the pipeline into the target, recorded on
/// `encoder`, with its words put in `words`: once for each of
/// `instances` when the pipeline takes an instance, with `shared` given
/// to every corner. What is there already stays under it, or, with
/// depth, over it where it is nearer.
pub(crate) fn draw_into(
    target: Target<'_>,
    encoder: &mut wgpu::CommandEncoder,
    words: &mut Words,
    draw: Draw<'_>,
) -> Result<(), String> {
    let (vertices, instances, shared) = draw.parts;
    let g = target.gpu;
    let state = target.state;
    // A colour for each picture (spec 14.24.1).
    let (gives, pictures) = (
        crate::pipelines::colors(draw.pipeline),
        1 + target.also.len(),
    );
    if gives != pictures {
        return Err(format!(
            "this pipeline's fragment fn gives {gives} colour(s), and the frame draws into {pictures} picture(s)"
        ));
    }
    let mut also = [None; 3];
    for (slot, p) in also.iter_mut().zip(&target.also) {
        *slot = Some(p.format);
    }
    let form = Form {
        format: target.format,
        samples: target.samples,
        premultiplied: state.premultiplied,
        mask: state.mask,
        also,
        list: list_length(g, draw.pipeline, draw.textures.len())?,
    };
    // A form not compiled ahead is compiled now, in the frame, which
    // waits for it.
    let (m, layout) = made(g, draw.pipeline, form, true).ok_or("this pipeline couldn't be made")?;
    let textures = match &m.textures {
        Some(l) => Some(crate::sampler::group(g, l, &layout.views, draw.textures)?),
        None => None,
    };
    let depth = match (layout.depth || state.mask != Mask::Off, target.depth) {
        (false, _) => None,
        (true, Some(d)) => Some(d),
        (true, None) => return Err("this picture has no depths".into()),
    };
    let mut put = |w: &[u32]| words.put(g, w);
    // Words go over with the frame's other draws' words; a kept list is
    // drawn where it is, or copied over from another device's memory
    // (spec 15.6); one only on a lost device is gone. Either way: the
    // buffer, the bytes of it the items take, and how many items there
    // are.
    fn source(
        items: &Items<'_>,
        width: usize,
        here: &Gpu,
        put: &mut impl FnMut(&[u32]) -> (wgpu::Buffer, Range<u64>),
    ) -> Result<(wgpu::Buffer, Range<u64>, u32), String> {
        let width = width.max(1);
        Ok(match *items {
            Items::Words(w) => {
                let (b, at) = put(w);
                (b, at, (w.len() / width) as u32)
            }
            Items::Kept(r) if r.is_on(here) => {
                let (b, words) = r.parts();
                (b.clone(), 0..b.size(), (words / width) as u32)
            }
            Items::Kept(r) => {
                let mut bytes = vec![0u8; r.bytes()];
                if crate::read(r, &mut bytes).is_err() {
                    return Err(crate::lost::stopped(r).into());
                }
                let w: Vec<u32> = (bytes.as_chunks::<4>().0.iter())
                    .map(|b| u32::from_le_bytes(*b))
                    .collect();
                let (b, at) = put(&w);
                (b, at, (w.len() / width) as u32)
            }
        })
    }
    let (vb, vat, count) = source(&vertices, layout.vertex.len(), g, &mut put)?;
    let ib = if layout.instance.is_empty() {
        None
    } else {
        Some(source(&instances, layout.instance.len(), g, &mut put)?)
    };
    let times = ib.as_ref().map_or(1, |(_, _, n)| *n);
    // Every index names a vertex there is (spec 14.24).
    let indices = match draw.indices {
        Some(Items::Words(ix)) => {
            if let Some(past) = ix.iter().find(|k| **k >= count) {
                return Err(format!(
                    "index {past} is past the last of the {count} vertices"
                ));
            }
            Some((put(ix), ix.len() as u32))
        }
        Some(kept) => {
            let (b, at, n) = source(&kept, 1, g, &mut put)?;
            Some(((b, at), n))
        }
        None => None,
    };
    // Commands (spec 15.7), read where they are, or from the CPU; without
    // indices they draw the numbers 0, 1, 2, … as indices.
    let commands = match &draw.commands {
        Some(c) if crate::indirect::on_gpu(g) => {
            let (b, at, n) = source(c, crate::indirect::WIDTH, g, &mut put)?;
            Some(crate::indirect::Commands::Gpu(b, at, n))
        }
        Some(c) => {
            let words = match c {
                Items::Words(w) => w.to_vec(),
                Items::Kept(r) => crate::indirect::read_back(r),
            };
            let corners = indices.as_ref().map_or(count, |(_, n)| *n);
            let each = crate::indirect::direct(&words, corners, ib.as_ref().map(|(_, _, n)| *n));
            Some(crate::indirect::Commands::Cpu(each))
        }
        None => None,
    };
    let indices = match (indices, &commands) {
        (None, Some(_)) => Some((crate::indirect::numbers(g, count), count)),
        (ix, _) => ix,
    };
    // A clip that leaves nothing draws nothing.
    let Some([cx, cy, cw, ch]) = clipped(state.clip, target.size) else {
        return Ok(());
    };
    if draw.lists.len() != layout.lists {
        let (n, given) = (layout.lists, draw.lists.len());
        return Err(format!(
            "this pipeline reads {n} lists, and the draw gives {given}"
        ));
    }
    // The shared value's words, then each list's items: an empty one
    // still binds a word, as a buffer can't be empty, and its length,
    // 0, keeps it from being read.
    let group = m
        .shared
        .as_ref()
        .map(|l| -> Result<wgpu::BindGroup, String> {
            let mut buffers = vec![put(shared)];
            for list in draw.lists {
                let (b, at, _) = match list {
                    Items::Words([]) => source(&Items::Words(&[0]), 1, g, &mut put)?,
                    list => source(list, 1, g, &mut put)?,
                };
                buffers.push((b, at));
            }
            let entries: Vec<wgpu::BindGroupEntry> = (buffers.iter().enumerate())
                .map(|(k, (b, at))| wgpu::BindGroupEntry {
                    binding: k as u32,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: b,
                        offset: at.start,
                        size: wgpu::BufferSize::new(at.end - at.start),
                    }),
                })
                .collect();
            Ok(g.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("kavach shared"),
                layout: l,
                entries: &entries,
            }))
        });
    let group = group.transpose()?;
    let pictures = std::iter::once((target.view, target.resolve))
        .chain(target.also.iter().map(|p| (p.view, p.resolve)));
    let colors: Vec<_> = pictures
        .map(|(view, resolve_target)| {
            Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })
        })
        .collect();
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("kavach draw"),
        color_attachments: &colors,
        depth_stencil_attachment: depth.map(|(view, fresh, fresh_mask)| {
            wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: layout.depth.then_some(wgpu::Operations {
                    load: if fresh {
                        wgpu::LoadOp::Clear(1.0)
                    } else {
                        wgpu::LoadOp::Load
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: (state.mask != Mask::Off).then_some(wgpu::Operations {
                    load: if fresh_mask {
                        wgpu::LoadOp::Clear(0)
                    } else {
                        wgpu::LoadOp::Load
                    },
                    store: wgpu::StoreOp::Store,
                }),
            }
        }),
        ..Default::default()
    });
    pass.set_pipeline(&m.pipeline);
    pass.set_scissor_rect(cx, cy, cw, ch);
    pass.set_stencil_reference(1);
    if let Some(group) = &group {
        pass.set_bind_group(0, group, &[]);
    }
    if let Some(group) = &textures {
        pass.set_bind_group(1, group, &[]);
    }
    pass.set_vertex_buffer(0, vb.slice(vat));
    if let Some((ib, at, _)) = ib {
        pass.set_vertex_buffer(1, ib.slice(at));
    }
    match (indices, commands) {
        (Some(((buffer, at), n)), commands) => {
            pass.set_index_buffer(buffer.slice(at), wgpu::IndexFormat::Uint32);
            match commands {
                Some(c) => crate::indirect::draw(&mut pass, c),
                None => pass.draw_indexed(0..n, 0, 0..times),
            }
        }
        (None, _) => pass.draw(0..count, 0..times),
    }
    Ok(())
}

/// The length of the list of textures a draw of `given` textures through
/// pipeline `n` on `g` gives its fragment fn: 0 when it takes none; or
/// why the GPU can't read it (spec 15.3).
fn list_length(g: &Gpu, n: i64, given: usize) -> Result<u32, String> {
    let Some(len) = crate::pipelines::list_of(n, given) else {
        return Ok(0);
    };
    let most = crate::features::texture_list(
        &g.device.limits(),
        g.device
            .features()
            .contains(crate::features::texture_lists()),
    );
    match u32::try_from(len) {
        Ok(0) => {
            Err("this draw gives its fragment fn's list no textures: give it one at least".into())
        }
        Ok(n) if n <= most => Ok(n),
        _ if most == 0 => Err(
            "this GPU can't read a list of textures in one draw: `gpu.limits().texture_list` is 0"
                .into(),
        ),
        _ => Err(format!(
            "this draw gives a list of {len} textures, and this GPU reads at most {most} (`gpu.limits().texture_list`)"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::clipped;

    #[test]
    fn a_clip_is_cut_to_the_picture() {
        assert_eq!(clipped(None, (8, 6)), Some([0, 0, 8, 6]));
        assert_eq!(clipped(Some([2, 1, 3, 2]), (8, 6)), Some([2, 1, 3, 2]));
        assert_eq!(clipped(Some([6, 4, 10, 10]), (8, 6)), Some([6, 4, 2, 2]));
        assert_eq!(clipped(Some([9, 0, 3, 3]), (8, 6)), None, "past the edge");
        assert_eq!(clipped(Some([1, 1, 0, 4]), (8, 6)), None, "no width");
        assert_eq!(clipped(Some([u32::MAX, 0, u32::MAX, 1]), (8, 6)), None);
    }
}
