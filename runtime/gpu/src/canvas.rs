// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Canvases (spec 14.24.1): pictures off the screen, of bytes or of
//! floats (decision 0215), read back or sampled as a texture.

use crate::devices::{gpu, no_gpu};
use crate::draw::{Kind, Place, add, drawing, samples_ok};
use crate::render::Picture;
use std::collections::HashMap;
use std::sync::Arc;

/// What a canvas keeps for each pixel, as `std.gpu`'s `PixelFormat` numbers
/// them: 0 sRGB bytes, 1 16-bit floats, 2 11- and 10-bit floats.
pub fn format_of(n: i64) -> wgpu::TextureFormat {
    match n {
        1 => wgpu::TextureFormat::Rgba16Float,
        2 => wgpu::TextureFormat::Rg11b10Ufloat,
        _ => wgpu::TextureFormat::Rgba8UnormSrgb,
    }
}

/// A canvas `width` × `height` pixels of `samples` a pixel, in `format`
/// (`format_of`), cleared to transparent black: its number, or why there
/// is none (spec 14.24.1).
pub fn canvas(width: u32, height: u32, samples: u32, format: i64) -> Result<i64, String> {
    let samples = samples_ok(samples)?;
    let most = crate::texture::MOST;
    if !(1..=most).contains(&width) || !(1..=most).contains(&height) {
        return Err(format!(
            "a canvas is 1 to {most} pixels wide and high, not {width} × {height}"
        ));
    }
    let g = gpu().ok_or_else(no_gpu)?;
    let format = format_of(format);
    if format == wgpu::TextureFormat::Rg11b10Ufloat
        && !(g.device.features()).contains(wgpu::Features::RG11B10UFLOAT_RENDERABLE)
    {
        return Err("this GPU can't draw into a canvas of Float11: use Float16".into());
    }
    let texture = g.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kavach canvas"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = Arc::new(texture.create_view(&wgpu::TextureViewDescriptor::default()));
    Ok(add(Place {
        gpu: g,
        kind: Kind::Canvas { texture, view },
        format,
        samples,
        multi: None,
        depth: None,
    }))
}

/// Canvas `n`'s pixels as its last frame shown left them, row by row
/// from the top: four bytes a pixel in sRGB, or, for a canvas of floats,
/// four little-endian `f32`s a pixel, linear, the opacity of one with
/// none 1.
pub fn canvas_pixels(n: i64) -> Result<Vec<u8>, String> {
    let (g, texture, format) = match drawing().places.get(&n) {
        Some(Place {
            gpu,
            kind: Kind::Canvas { texture, .. },
            format,
            ..
        }) => (*gpu, texture.clone(), *format),
        _ => return Err("the canvas is gone".into()),
    };
    if g.is_lost() {
        return Err(crate::lost::LOST.into());
    }
    let size = format.block_copy_size(None).unwrap_or(4);
    let bytes = crate::picture::read_back(g, &texture, size)?;
    Ok(match format {
        wgpu::TextureFormat::Rgba16Float => (bytes.as_chunks::<2>().0.iter())
            .flat_map(|h| half(u16::from_le_bytes(*h)).to_le_bytes())
            .collect(),
        wgpu::TextureFormat::Rg11b10Ufloat => (bytes.as_chunks::<4>().0.iter())
            .flat_map(|p| {
                let v = u32::from_le_bytes(*p);
                let parts = [
                    unsigned(v & 0x7FF, 6),
                    unsigned((v >> 11) & 0x7FF, 6),
                    unsigned(v >> 22, 5),
                    1.0,
                ];
                parts.into_iter().flat_map(f32::to_le_bytes)
            })
            .collect(),
        _ => bytes,
    })
}

/// Canvas `n` as a texture for fragment fns to read: its number.
pub fn canvas_texture(n: i64, nearest: bool) -> Result<i64, String> {
    match drawing().places.get(&n) {
        Some(Place {
            gpu,
            kind: Kind::Canvas { view, .. },
            ..
        }) => {
            let sampling = crate::texture::Sampling {
                nearest,
                ..Default::default()
            };
            Ok(crate::texture::keep(
                gpu,
                Arc::clone(view),
                None,
                sampling,
                4,
            ))
        }
        _ => Err("the canvas is gone".into()),
    }
}

/// Canvas `n`'s depths as a texture a fragment fn compares with (spec
/// 15.3): its number. They start at 1, the farthest.
pub fn canvas_depths(n: i64) -> Result<i64, String> {
    let mut d = drawing();
    let place = d.places.get_mut(&n).ok_or("the canvas is gone")?;
    if !matches!(place.kind, Kind::Canvas { .. }) || place.samples != 1 {
        return Err("only a canvas of 1 sample a pixel gives its depths".into());
    }
    let (size, g) = (place.size(), place.gpu);
    if place.depth.is_none() {
        let view = crate::texture::depth(g, size.0, size.1, 1);
        let mut encoder = (g.device).create_command_encoder(&Default::default());
        clear_depths(&mut encoder, &view);
        g.queue.submit([encoder.finish()]);
        place.depth = Some((view, size));
    }
    let Some((view, _)) = &place.depth else {
        return Err(no_gpu());
    };
    let depths = view.texture().create_view(&wgpu::TextureViewDescriptor {
        aspect: wgpu::TextureAspect::DepthOnly,
        ..Default::default()
    });
    Ok(crate::texture::keep_depths(g, Arc::new(depths)))
}

/// Records, on `encoder`, every depth of `view` set to 1, the farthest.
pub(crate) fn clear_depths(encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("kavach depths"),
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    }));
}

/// Whether `place`, a canvas, or its depths, is one of the textures
/// `textures`: a canvas read while it is drawn into.
pub(crate) fn is_read(place: Option<&Place>, textures: &[i64]) -> bool {
    let Some(place) = place else {
        return false;
    };
    let Kind::Canvas { texture, .. } = &place.kind else {
        return false;
    };
    let depths = place.depth.as_ref().map(|(v, _)| v.texture());
    (textures.iter()).any(|t| {
        crate::texture::is_of(*t, texture) || depths.is_some_and(|d| crate::texture::is_of(*t, d))
    })
}

/// Makes each canvas of `also` ready to be drawn into: its picture of
/// several samples a pixel, when it has them.
pub(crate) fn ready_also(places: &mut HashMap<i64, Place>, also: &[i64]) -> Result<(), String> {
    for n in also {
        let place = places.get_mut(n).ok_or(GONE)?;
        let size = place.size();
        if place.samples > 1 && place.multi.as_ref().is_none_or(|(_, s)| *s != size) {
            let multi = crate::draw::multisampled(place.gpu, place.format, size, place.samples);
            place.multi = Some((multi, size));
        }
    }
    Ok(())
}

/// The pictures of the canvases `also` that a frame of `own` draws into
/// too, made ready (`ready_also`): each as big as `own`, with as many
/// samples a pixel (spec 14.24.1).
pub(crate) fn also_pictures<'p>(
    places: &'p HashMap<i64, Place>,
    own: &Place,
    also: &[i64],
) -> Result<Vec<Picture<'p>>, String> {
    (also.iter())
        .map(|n| {
            let place = places.get(n).ok_or(GONE)?;
            let Kind::Canvas { view, .. } = &place.kind else {
                return Err(GONE.into());
            };
            if !place.gpu.is(own.gpu) {
                return Err(crate::lost::LOST.into());
            }
            if place.size() != own.size() || place.samples != own.samples {
                return Err("the canvases of one frame are of one size and samples".into());
            }
            Ok(match &place.multi {
                Some((multi, _)) => Picture {
                    view: multi,
                    resolve: Some(view),
                    format: place.format,
                },
                None => Picture {
                    view,
                    resolve: None,
                    format: place.format,
                },
            })
        })
        .collect()
}

/// Why a canvas of a frame can't be drawn into.
const GONE: &str = "a canvas of this frame is gone";

/// A 16-bit float's value: a sign, 5 bits of exponent and 10 of
/// fraction.
fn half(bits: u16) -> f32 {
    let magnitude = unsigned(u32::from(bits & 0x7FFF), 10);
    if bits & 0x8000 == 0 {
        magnitude
    } else {
        -magnitude
    }
}

/// The value of a float of no sign, 5 bits of exponent and `fraction`
/// bits of fraction, as GPUs keep them (an 11-bit float has 6, a 10-bit
/// float 5, a 16-bit float 10 after its sign).
fn unsigned(bits: u32, fraction: u32) -> f32 {
    let (exponent, part) = (bits >> fraction, bits & ((1 << fraction) - 1));
    let scale = (1u32 << fraction) as f32;
    match exponent {
        0 => part as f32 / scale * 2f32.powi(-14),
        31 if part == 0 => f32::INFINITY,
        31 => f32::NAN,
        e => (1.0 + part as f32 / scale) * 2f32.powi(e as i32 - 15),
    }
}

#[cfg(test)]
mod tests {
    use super::{format_of, half, unsigned};

    #[test]
    fn small_floats_read_as_gpus_keep_them() {
        let table: [(f32, f32); 7] = [
            (half(0x3C00), 1.0),
            (half(0xC000), -2.0),
            (half(0x4100), 2.5),
            (half(0x7BFF), 65504.0),
            (half(0x0001), 2f32.powi(-24)),
            // 11-bit: 2.5 is 1.25 × 2, the fraction .25 in 6 bits.
            (unsigned((16 << 6) | 16, 6), 2.5),
            // 10-bit: 0.25 is 2 to the -2.
            (unsigned(13 << 5, 5), 0.25),
        ];
        for (got, want) in table {
            assert_eq!(got, want);
        }
        assert_eq!(unsigned(31 << 6, 6), f32::INFINITY);
        assert!(unsigned((31 << 6) | 1, 6).is_nan());
    }

    #[test]
    fn formats_are_numbered_as_std_gpu_numbers_them() {
        use wgpu::TextureFormat::{Rg11b10Ufloat, Rgba8UnormSrgb, Rgba16Float};
        let table = [
            (0, Rgba8UnormSrgb),
            (1, Rgba16Float),
            (2, Rg11b10Ufloat),
            (9, Rgba8UnormSrgb),
        ];
        for (n, format) in table {
            assert_eq!(format_of(n), format, "{n}");
        }
    }
}
