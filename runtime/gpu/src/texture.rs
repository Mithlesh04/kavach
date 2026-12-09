// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Textures (spec 15.3): pictures a `gpu fragment fn` reads with
//! `sample`, kept on the GPU by number, each with how it is sampled
//! (`sampler.rs`). A texture has four channels (sRGB colours and
//! opacity) or one (spec 14.24.1), of 8 bits or 16 (values), and part of
//! it can be changed. It has one layer or more, and six square ones are a
//! cube map; a fragment fn reads each texture as one picture, by layer,
//! as a cube, or as a canvas's depths (`View`). A kernel stores into one
//! of four channels of 8 bits (`store.rs`).

use crate::Gpu;
use crate::devices::gpu;
pub use crate::layout::{View, read_views};
pub use crate::sampler::{Edges, Sampling};
pub use crate::store::store;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// The largest width or height a texture may have (spec 14.24).
pub const MOST: u32 = 8192;

/// The most layers a texture may have (spec 15.3).
pub const MOST_LAYERS: u32 = 256;

/// A texture kept by number: what draws read, and what it is.
pub(crate) struct Kept {
    /// The device it is on: one lost takes it along (spec 14.24.6).
    pub(crate) gpu: &'static Gpu,
    /// Its first layer, the one picture.
    pub(crate) view: Arc<wgpu::TextureView>,
    /// All its layers, and the cube of six square ones: `None` for a
    /// canvas's or a compressed texture.
    layers: Option<wgpu::TextureView>,
    cube: Option<wgpu::TextureView>,
    /// Kept for changing part of it; `None` for compressed blocks.
    pub(crate) texture: Option<wgpu::Texture>,
    /// Sampled to the nearest pixel or blended, and past its edges.
    sampling: Sampling,
    /// Bytes a pixel: 1 or 4, or 2 or 8 for 16-bit parts.
    pub(crate) channels: u32,
    /// A canvas's depths, compared with, not sampled (spec 15.3).
    pub(crate) depths: bool,
    /// A kernel stored into it: its mipmaps are made again before its
    /// next draw (spec 15.7).
    pub(crate) stored: bool,
}

#[derive(Default)]
pub(crate) struct Textures {
    pub(crate) all: HashMap<i64, Kept>,
    next: i64,
}

/// Keeps a texture: its number.
pub(crate) fn keep(
    gpu: &'static Gpu,
    view: Arc<wgpu::TextureView>,
    texture: Option<wgpu::Texture>,
    sampling: Sampling,
    channels: u32,
) -> i64 {
    let mut t = textures();
    t.next += 1;
    let n = t.next;
    t.all.insert(
        n,
        Kept {
            gpu,
            view,
            layers: None,
            cube: None,
            texture,
            sampling,
            channels,
            depths: false,
            stored: false,
        },
    );
    n
}

/// Keeps a canvas's depths, `view` of their depth aspect, as a texture
/// a fragment fn compares with (spec 15.3): its number.
pub(crate) fn keep_depths(gpu: &'static Gpu, view: Arc<wgpu::TextureView>) -> i64 {
    let n = keep(gpu, view, None, Sampling::default(), 1);
    if let Some(k) = textures().all.get_mut(&n) {
        k.depths = true;
    }
    n
}

/// Whether each texture of `ids` is a canvas's depths.
pub(crate) fn are_depths(ids: &[i64]) -> Vec<bool> {
    let t = textures();
    (ids.iter())
        .map(|n| t.all.get(n).is_some_and(|k| k.depths))
        .collect()
}

/// The views of `texture`'s layers: its first, all of them, and the cube
/// when they are six square ones; sRGB for one a kernel writes as bytes
/// (`store.rs`).
fn views(
    texture: &wgpu::Texture,
) -> (
    wgpu::TextureView,
    wgpu::TextureView,
    Option<wgpu::TextureView>,
) {
    let of = |dimension, layers| {
        texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(texture.format().add_srgb_suffix()),
            // Sampled only: an sRGB view can't be written by a kernel.
            usage: Some(wgpu::TextureUsages::TEXTURE_BINDING),
            dimension: Some(dimension),
            array_layer_count: Some(layers),
            ..Default::default()
        })
    };
    let n = texture.depth_or_array_layers();
    let cube = (n == 6 && texture.width() == texture.height())
        .then(|| of(wgpu::TextureViewDimension::Cube, 6));
    (
        of(wgpu::TextureViewDimension::D2, 1),
        of(wgpu::TextureViewDimension::D2Array, n),
        cube,
    )
}

pub(crate) fn textures() -> MutexGuard<'static, Textures> {
    static TEXTURES: OnceLock<Mutex<Textures>> = OnceLock::new();
    TEXTURES
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// Why `pixels` can't be `layers` pictures `width` × `height` of
/// `channels` bytes a pixel, if they can't.
fn check(
    (width, height, layers): (u32, u32, u32),
    channels: u32,
    pixels: &[u8],
) -> Result<(), String> {
    if !(1..=MOST).contains(&width) || !(1..=MOST).contains(&height) {
        return Err(format!(
            "a texture is 1 to {MOST} pixels wide and high, not {width} × {height}"
        ));
    }
    if !(1..=MOST_LAYERS).contains(&layers) {
        return Err(format!(
            "a texture has 1 to {MOST_LAYERS} layers, not {layers}"
        ));
    }
    let want = u64::from(width) * u64::from(height) * u64::from(channels) * u64::from(layers);
    if pixels.len() as u64 != want {
        return Err(format!(
            "{width} × {height} pixels take {want} bytes, and {} were given",
            pixels.len()
        ));
    }
    Ok(())
}

/// A texture `width` × `height` pixels of `pixels`, four bytes each (red,
/// green, blue and opacity, in sRGB), row by row from the top: its
/// number, or why there is none.
pub fn texture(width: u32, height: u32, pixels: &[u8]) -> Result<i64, String> {
    texture_of((width, height, 1), pixels, 4, Sampling::default(), false)
}

/// A texture of `channels` bytes a pixel (4, as `texture` takes, or 1,
/// a value from 0 to 1 each, not a colour; or 8 or 2, 16-bit parts, each
/// its low byte first, values as they are), sampled as `sampling` says,
/// `size` its width, height and layers, one after another in `pixels`,
/// with `mipmaps` the GPU makes or not: its number, or why there is none
/// (spec 14.24.1, 15.3).
pub fn texture_of(
    size: (u32, u32, u32),
    pixels: &[u8],
    channels: u32,
    sampling: Sampling,
    mipmaps: bool,
) -> Result<i64, String> {
    check(size, channels, pixels)?;
    let (width, height, layers) = size;
    let g = gpu().ok_or("this machine has no GPU")?;
    // Four channels a kernel may store into (spec 15.7): kept as their
    // bytes, read as sRGB.
    let written = channels == 4 && crate::store::can_write(g);
    // Sampled as linear colors, which the screen's sRGB turns back; one
    // channel, and 16-bit parts, are values, as they are.
    let format = match (channels, written) {
        (1, _) => wgpu::TextureFormat::R8Unorm,
        (2, _) => wgpu::TextureFormat::R16Unorm,
        (8, _) => wgpu::TextureFormat::Rgba16Unorm,
        (_, true) => crate::store::WRITTEN,
        _ => wgpu::TextureFormat::Rgba8UnormSrgb,
    };
    if !g.device.features().contains(format.required_features()) {
        return Err("this GPU can't read textures of 16-bit parts".into());
    }
    let size = wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: layers,
    };
    let texture = g.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kavach texture"),
        size,
        mip_level_count: if mipmaps {
            crate::mips::levels(width, height)
        } else {
            1
        },
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        // Mipmaps are drawn from the level before (`mips.rs`).
        usage: wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | if mipmaps {
                wgpu::TextureUsages::RENDER_ATTACHMENT
            } else {
                wgpu::TextureUsages::empty()
            }
            | if written {
                wgpu::TextureUsages::STORAGE_BINDING
            } else {
                wgpu::TextureUsages::empty()
            },
        view_formats: if written {
            &[wgpu::TextureFormat::Rgba8UnormSrgb]
        } else {
            &[]
        },
    });
    g.queue.write_texture(
        texture.as_image_copy(),
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(channels * width),
            rows_per_image: Some(height),
        },
        size,
    );
    crate::mips::make(g, &texture);
    sent(g);
    let (view, all, cube) = views(&texture);
    let n = keep(g, Arc::new(view), Some(texture), sampling, channels);
    if let Some(k) = textures().all.get_mut(&n) {
        (k.layers, k.cube) = (Some(all), cube);
    }
    Ok(n)
}

/// Sends the copies to the GPU now, from the task that made the texture,
/// not with the next frame: a frame drawing it later never waits for them
/// (spec 14.24).
fn sent(g: &crate::Gpu) {
    g.queue.submit(std::iter::empty());
}

/// Changes the part of texture `n` from pixel `(x, y)`, `width` ×
/// `height` pixels, to `pixels`, row by row from the top; or why not.
/// Draws already sent keep what they read (spec 14.24.1). One on a lost
/// GPU is gone, so nothing changes (spec 14.24.6).
pub fn update(n: i64, at: (u32, u32), size: (u32, u32), pixels: &[u8]) -> Result<(), String> {
    // Out of the table before the copy, so draws in other tasks don't wait.
    let (g, texture, channels) = {
        let t = textures();
        let kept = t.all.get(&n).ok_or("the texture is gone")?;
        let texture = (kept.texture.clone()).ok_or("a compressed texture can't be changed")?;
        (kept.gpu, texture, kept.channels)
    };
    let ((x, y), (w, h)) = (at, size);
    check((w, h, 1), channels, pixels)?;
    if u64::from(x) + u64::from(w) > u64::from(texture.width())
        || u64::from(y) + u64::from(h) > u64::from(texture.height())
    {
        return Err(format!(
            "{w} × {h} pixels at ({x}, {y}) go past the texture's {} × {}",
            texture.width(),
            texture.height()
        ));
    }
    if g.is_lost() {
        return Ok(());
    }
    g.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture: &texture,
            mip_level: 0,
            origin: wgpu::Origin3d { x, y, z: 0 },
            aspect: wgpu::TextureAspect::All,
        },
        pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(channels * w),
            rows_per_image: Some(h),
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    crate::mips::make(g, &texture);
    Ok(())
}

/// A texture of the compressed blocks in KTX2 file `bytes` (`ktx2.rs`),
/// uploaded as they are with their mip levels, read past its edges as
/// `edges` says: its number, width and height; or why not, as
/// `GpuError`'s variant and reason: `BadTexture` for a file that can't be
/// read, `Unavailable` for a GPU that can't.
pub fn compressed(bytes: &[u8], edges: Edges) -> Result<(i64, u32, u32), (&'static str, String)> {
    let t = crate::ktx2::read(bytes).map_err(|why| ("BadTexture", why))?;
    let g = gpu().ok_or(("Unavailable", "this machine has no GPU".to_string()))?;
    if !g.device.features().contains(t.format.required_features()) {
        return Err((
            "Unavailable",
            format!(
                "this GPU can't read {:?} textures: give it BC on a desktop, ASTC on a phone",
                t.format
            ),
        ));
    }
    let size = wgpu::Extent3d {
        width: t.width,
        height: t.height,
        depth_or_array_layers: 1,
    };
    let texture = g.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kavach compressed texture"),
        size,
        mip_level_count: t.levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: t.format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let block = t.format.block_copy_size(None).unwrap_or(16);
    for (k, level) in t.levels.iter().enumerate() {
        let blocks = |v: u32| (v >> k).max(1).div_ceil(4);
        let (bx, by) = (blocks(t.width), blocks(t.height));
        g.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: k as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            level,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bx * block),
                rows_per_image: Some(by),
            },
            wgpu::Extent3d {
                width: bx * 4,
                height: by * 4,
                depth_or_array_layers: 1,
            },
        );
    }
    sent(g);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampling = Sampling {
        nearest: false,
        edges,
    };
    Ok((
        keep(g, Arc::new(view), None, sampling, 4),
        t.width,
        t.height,
    ))
}

/// Each texture of `ids`, as a draw on `g` reads it, as `wanted` says:
/// its view and how it is sampled. One made on a GPU since lost is an error (spec 14.24.6).
pub(crate) fn for_draw(
    g: &Gpu,
    ids: &[i64],
    wanted: &[View],
) -> Result<Vec<(wgpu::TextureView, Sampling)>, String> {
    let mut t = textures();
    // Mipmaps of a texture a kernel stored into, made again (spec 15.7).
    for n in ids {
        if let Some(k) = t.all.get_mut(n).filter(|k| k.stored && k.gpu.is(g)) {
            k.stored = false;
            if let Some(texture) = &k.texture {
                crate::mips::make(g, texture);
            }
        }
    }
    (ids.iter().zip(wanted).enumerate())
        .map(|(at, (n, view))| {
            let k = t.all.get(n).ok_or("a texture of this draw is gone")?;
            if !k.gpu.is(g) {
                return Err(crate::lost::TEXTURE_LOST.into());
            }
            let picked = match view {
                View::Flat | View::Depth | View::List => Some((*k.view).clone()),
                View::Layers => k.layers.clone(),
                View::Cube => k.cube.clone(),
            };
            let picked = picked.ok_or_else(|| match view {
                View::Cube => format!(
                    "texture {} of this draw is read as a cube map, and isn't 6 square layers",
                    at + 1
                ),
                _ => format!(
                    "texture {} of this draw is read by layer, and a canvas's or a compressed texture has none",
                    at + 1
                ),
            })?;
            Ok((picked, k.sampling))
        })
        .collect()
}

/// Whether texture `n` reads `texture`: a canvas, or its depths, read
/// while it is drawn into.
pub(crate) fn is_of(n: i64, texture: &wgpu::Texture) -> bool {
    textures()
        .all
        .get(&n)
        .is_some_and(|k| k.view.texture() == texture)
}

/// Lets texture `n` go. A draw already recorded keeps it until it is sent.
pub fn drop_texture(n: i64) {
    textures().all.remove(&n);
}

/// A depth and mask buffer on `g`, `width` × `height` pixels, of
/// `samples` a pixel, for pipelines with depth or a mask (spec 14.24.1);
/// one of a sample a pixel can be read as a texture too (spec 15.3).
pub(crate) fn depth(g: &Gpu, width: u32, height: u32, samples: u32) -> wgpu::TextureView {
    let texture = g.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("kavach depth"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH,
        usage: if samples == 1 {
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
        } else {
            wgpu::TextureUsages::RENDER_ATTACHMENT
        },
        view_formats: &[],
    });
    texture.create_view(&wgpu::TextureViewDescriptor::default())
}

/// The format of every depth buffer: depths, and the mask's mark.
pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;
