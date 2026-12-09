// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Textures a kernel stores into (spec 15.7): `t.store(x, y, colour)`
//! sets a pixel of a `gpu.texture` of four channels in the GPU's copy:
//! through a storage view of its first layer when the GPU runs the
//! kernel (`run.rs`), or pixel by pixel when the CPU does. Such a
//! texture is made `Rgba8Unorm`, which a kernel writes as the sRGB bytes
//! the kernel works out, and is read through an sRGB view (`texture.rs`).
//! Its mipmaps are made again before its next draw.

use crate::Gpu;
use crate::texture::{Kept, textures};

/// The format of a texture a kernel writes: its sRGB bytes as they are.
pub(crate) const WRITTEN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Whether `g` can make textures a kernel writes: ones read through a
/// view of another format, which OpenGL can't.
pub(crate) fn can_write(g: &Gpu) -> bool {
    (g.adapter.get_downlevel_capabilities().flags).contains(wgpu::DownlevelFlags::VIEW_FORMATS)
}

/// Why a kernel can't store into texture `k`, if it can't.
fn refused(k: &Kept) -> Option<&'static str> {
    match &k.texture {
        _ if k.depths => Some(NOT_MADE),
        None => Some(NOT_MADE),
        Some(_) if k.channels != 4 => {
            Some("a kernel stores only into a texture of four channels of 8 bits (spec 15.7)")
        }
        Some(t) if t.format() != WRITTEN => {
            Some("this GPU can't write textures: it is reached through OpenGL (spec 15.7)")
        }
        Some(_) => None,
    }
}

const NOT_MADE: &str = "a kernel stores only into a texture `gpu.texture` made, not a canvas's or a compressed one (spec 15.7)";

/// The device that holds texture `n`, by its number.
pub(crate) fn device_of(n: i64) -> Option<usize> {
    textures().all.get(&n).map(|k| k.gpu.index)
}

/// A storage view of the first layer of each texture of `ids`, for a
/// kernel on `g`, each to have its mipmaps made again; `None` when one
/// can't be written there (another GPU's, or one `refused`), and the
/// CPU runs the kernel, whose `store` says why.
pub(crate) fn for_run(g: &Gpu, ids: &[i64]) -> Option<Vec<wgpu::TextureView>> {
    let mut t = textures();
    let mut views = Vec::new();
    for n in ids {
        let k = t.all.get_mut(n)?;
        if !k.gpu.is(g) || refused(k).is_some() {
            return None;
        }
        k.stored = true;
        let texture = k.texture.as_ref()?;
        views.push(texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(WRITTEN),
            usage: Some(wgpu::TextureUsages::STORAGE_BINDING),
            dimension: Some(wgpu::TextureViewDimension::D2),
            mip_level_count: Some(1),
            array_layer_count: Some(1),
            ..Default::default()
        }));
    }
    Some(views)
}

/// Sets pixel `at` (counted row by row from the top left) of texture
/// `n`'s first layer to `rgba`, four sRGB bytes from the lowest, in the
/// GPU's copy: a kernel's `store` on the CPU (spec 15.7). One on a lost
/// GPU is gone, so nothing changes (spec 14.24.6).
pub fn store(n: i64, at: i64, rgba: i64) -> Result<(), String> {
    let mut t = textures();
    let k = t.all.get_mut(&n).ok_or("the texture is gone")?;
    if let Some(why) = refused(k) {
        return Err(why.into());
    }
    let (Some(texture), Ok(at)) = (&k.texture, u32::try_from(at)) else {
        return Err("a pixel outside the texture".into());
    };
    if k.gpu.is_lost() {
        return Ok(());
    }
    let width = texture.width();
    k.gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d {
                x: at % width,
                y: at / width,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        &(rgba as u32).to_le_bytes(),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4),
            rows_per_image: Some(1),
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    k.stored = true;
    Ok(())
}
