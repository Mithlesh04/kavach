// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pictures in and out of a VA-API display (decision 0331): an
//! encoder's packet read from its coded buffer, and NV12 pictures
//! written to a surface and read back from one, through images `libva`
//! maps. Its `unsafe` code reads the memory `libva` maps, each use with
//! a `SAFETY:` comment (AGENTS.md section 8).

#![allow(unsafe_code)]

use super::super::va_types::*;
use super::{Display, zeroed};
use std::ffi::{c_int, c_void};
use std::ptr::null_mut;

impl Display {
    /// The bytes an encoder wrote into coded buffer `id`.
    pub(crate) fn coded(&self, id: u32) -> Result<Vec<u8>, String> {
        let mut at: *mut c_void = null_mut();
        // SAFETY: `id` is a coded buffer made on this display.
        let status = unsafe { (self.api.map_buffer)(self.dpy, id, &mut at) };
        self.check(status, "reading an encoded picture")?;
        let mut out = Vec::new();
        let mut hops = 0;
        while !at.is_null() && hops < 64 {
            // SAFETY: a mapped coded buffer is a list of
            // `VACodedBufferSegment`s, each `size` bytes at `buf`, valid
            // until the buffer is unmapped below.
            let seg = unsafe { *(at as *const CodedSegment) };
            if !seg.buf.is_null() {
                // SAFETY: as above.
                let bytes =
                    unsafe { std::slice::from_raw_parts(seg.buf as *const u8, seg.size as usize) };
                out.extend_from_slice(bytes);
            }
            (at, hops) = (seg.next, hops + 1);
        }
        // SAFETY: mapped above; nothing read from it after this.
        unsafe { (self.api.unmap_buffer)(self.dpy, id) };
        Ok(out)
    }

    /// An image of `surface`'s memory (derived), or else a new NV12
    /// image the size of the surface (`copied` true).
    fn image(&self, surface: u32, width: u32, height: u32) -> Result<(Image, bool), String> {
        let mut image: Image = zeroed();
        // SAFETY: `surface` was made on this display; `image` is written.
        let status = unsafe { (self.api.derive_image)(self.dpy, surface, &mut image) };
        if status == SUCCESS && image.format.fourcc == FOURCC_NV12 {
            return Ok((image, false));
        }
        if status == SUCCESS {
            // SAFETY: derived above, not used again.
            unsafe { (self.api.destroy_image)(self.dpy, image.image_id) };
        }
        let mut format: ImageFormat = zeroed();
        (format.fourcc, format.byte_order, format.bits_per_pixel) = (FOURCC_NV12, 1, 12);
        // SAFETY: `format` and `image` are live; `image` is written.
        let status = unsafe {
            (self.api.create_image)(
                self.dpy,
                &mut format,
                width as c_int,
                height as c_int,
                &mut image,
            )
        };
        self.check(status, "making a VA-API image")?;
        Ok((image, true))
    }

    /// Calls `f` with `image`'s mapped bytes, then lets the image go.
    fn mapped<R>(&self, image: &Image, f: impl FnOnce(&mut [u8]) -> R) -> Result<R, String> {
        let mut at: *mut c_void = null_mut();
        // SAFETY: the image's buffer was made on this display.
        let status = unsafe { (self.api.map_buffer)(self.dpy, image.buf, &mut at) };
        let result = self.check(status, "mapping a VA-API image").map(|()| {
            // SAFETY: a mapped image is `data_size` bytes, readable and
            // writable, used only by us until it is unmapped below.
            let mem =
                unsafe { std::slice::from_raw_parts_mut(at as *mut u8, image.data_size as usize) };
            f(mem)
        });
        // SAFETY: mapped above, if `status` says so; the image is then
        // let go, and neither is used again.
        unsafe {
            if status == SUCCESS {
                (self.api.unmap_buffer)(self.dpy, image.buf);
            }
        }
        result
    }

    fn drop_image(&self, image: &Image) {
        // SAFETY: an image made on this display, not used again.
        unsafe { (self.api.destroy_image)(self.dpy, image.image_id) };
    }

    /// Writes the NV12 picture `nv12` (`width` × `height`, no padding)
    /// into `surface`.
    pub(crate) fn upload(
        &self,
        surface: u32,
        nv12: &[u8],
        width: u32,
        height: u32,
    ) -> Result<(), String> {
        let (image, copied) = self.image(surface, width, height)?;
        let wrote = self.mapped(&image, |mem| {
            planes_in(mem, &image, nv12, width as usize, height as usize)
        });
        let mut result =
            wrote.and_then(|ok| ok.ok_or_else(|| "a VA-API image is too small".to_string()));
        if result.is_ok() && copied {
            // SAFETY: the surface and image were made on this display.
            let status = unsafe {
                (self.api.put_image)(
                    self.dpy,
                    surface,
                    image.image_id,
                    0,
                    0,
                    width,
                    height,
                    0,
                    0,
                    width,
                    height,
                )
            };
            result = self.check(status, "writing a picture to the GPU");
        }
        self.drop_image(&image);
        result
    }

    /// The part `area` (x, y, width, height) of `surface`'s picture, as
    /// NV12 with no padding, once the GPU has finished it.
    pub(crate) fn download(
        &self,
        surface: u32,
        size: (u32, u32),
        area: [usize; 4],
    ) -> Result<Vec<u8>, String> {
        self.sync(surface)?;
        let (image, copied) = self.image(surface, size.0, size.1)?;
        let mut result = Ok(());
        if copied {
            // SAFETY: the surface and image were made on this display.
            let status = unsafe {
                (self.api.get_image)(self.dpy, surface, 0, 0, size.0, size.1, image.image_id)
            };
            result = self.check(status, "reading a picture from the GPU");
        }
        let read = result.and_then(|()| self.mapped(&image, |mem| planes_out(mem, &image, area)));
        self.drop_image(&image);
        read?.ok_or_else(|| "a VA-API image is too small".into())
    }
}

/// Copies `nv12` into an image's mapped memory, row by row.
fn planes_in(
    mem: &mut [u8],
    image: &Image,
    nv12: &[u8],
    width: usize,
    height: usize,
) -> Option<()> {
    let (p, o) = (
        image.pitches.map(|v| v as usize),
        image.offsets.map(|v| v as usize),
    );
    let row = width.div_ceil(2) * 2;
    for y in 0..height {
        let at = o[0] + y * p[0];
        mem.get_mut(at..at + width)?
            .copy_from_slice(nv12.get(y * width..(y + 1) * width)?);
    }
    let chroma = &nv12[width * height..];
    for y in 0..height.div_ceil(2) {
        let at = o[1] + y * p[1];
        mem.get_mut(at..at + row)?
            .copy_from_slice(chroma.get(y * row..(y + 1) * row)?);
    }
    Some(())
}

/// Copies part `area` of an image's mapped memory out as NV12.
fn planes_out(mem: &[u8], image: &Image, area: [usize; 4]) -> Option<Vec<u8>> {
    let (p, o) = (
        image.pitches.map(|v| v as usize),
        image.offsets.map(|v| v as usize),
    );
    let [x, y, width, height] = area;
    let (x, row) = (x / 2 * 2, width.div_ceil(2) * 2);
    let mut out = Vec::with_capacity(width * height * 3 / 2 + row);
    for k in 0..height {
        let at = o[0] + (y + k) * p[0] + x;
        out.extend_from_slice(mem.get(at..at + width)?);
    }
    for k in 0..height.div_ceil(2) {
        let at = o[1] + (y / 2 + k) * p[1] + x;
        out.extend_from_slice(mem.get(at..at + row)?);
    }
    Some(out)
}
