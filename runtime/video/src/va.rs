// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! VA-API on Linux (decision 0331): `libva.so.2` and `libva-drm.so.2`
//! loaded the first time a program makes an encoder or decoder, so
//! `kavach` starts without them, and a `Display`: one GPU's driver with
//! the configs, contexts, surfaces and buffers made on it, all let go
//! with it. A machine without the libraries, a render node or a driver
//! gets an error, which becomes `VideoError.Unavailable`. The calls into
//! the libraries, and reading the memory they map, are the only `unsafe`
//! code for Linux in this crate, each with a `SAFETY:` comment
//! (AGENTS.md section 8).

#![allow(unsafe_code)]

use super::va_types::*;
use libloading::Library;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::fs::File;
use std::os::fd::AsRawFd;
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

mod images;

type Dpy = *mut c_void;
type Callback = unsafe extern "C" fn(*mut c_void, *const c_char);

/// The functions taken from the libraries, which stay loaded for good.
struct Api {
    _va: Library,
    _drm: Library,
    get_display_drm: unsafe extern "C" fn(c_int) -> Dpy,
    set_error_callback:
        unsafe extern "C" fn(Dpy, Option<Callback>, *mut c_void) -> Option<Callback>,
    set_info_callback: unsafe extern "C" fn(Dpy, Option<Callback>, *mut c_void) -> Option<Callback>,
    initialize: unsafe extern "C" fn(Dpy, *mut c_int, *mut c_int) -> c_int,
    terminate: unsafe extern "C" fn(Dpy) -> c_int,
    error_str: unsafe extern "C" fn(c_int) -> *const c_char,
    max_entrypoints: unsafe extern "C" fn(Dpy) -> c_int,
    query_entrypoints: unsafe extern "C" fn(Dpy, c_int, *mut c_int, *mut c_int) -> c_int,
    get_config_attributes:
        unsafe extern "C" fn(Dpy, c_int, c_int, *mut ConfigAttrib, c_int) -> c_int,
    create_config:
        unsafe extern "C" fn(Dpy, c_int, c_int, *mut ConfigAttrib, c_int, *mut c_uint) -> c_int,
    destroy_config: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    create_surfaces: unsafe extern "C" fn(
        Dpy,
        c_uint,
        c_uint,
        c_uint,
        *mut c_uint,
        c_uint,
        *mut c_void,
        c_uint,
    ) -> c_int,
    destroy_surfaces: unsafe extern "C" fn(Dpy, *mut c_uint, c_int) -> c_int,
    create_context: unsafe extern "C" fn(
        Dpy,
        c_uint,
        c_int,
        c_int,
        c_int,
        *mut c_uint,
        c_int,
        *mut c_uint,
    ) -> c_int,
    destroy_context: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    create_buffer:
        unsafe extern "C" fn(Dpy, c_uint, c_int, c_uint, c_uint, *mut c_void, *mut c_uint) -> c_int,
    destroy_buffer: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    map_buffer: unsafe extern "C" fn(Dpy, c_uint, *mut *mut c_void) -> c_int,
    unmap_buffer: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    begin_picture: unsafe extern "C" fn(Dpy, c_uint, c_uint) -> c_int,
    render_picture: unsafe extern "C" fn(Dpy, c_uint, *mut c_uint, c_int) -> c_int,
    end_picture: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    sync_surface: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    derive_image: unsafe extern "C" fn(Dpy, c_uint, *mut Image) -> c_int,
    create_image: unsafe extern "C" fn(Dpy, *mut ImageFormat, c_int, c_int, *mut Image) -> c_int,
    destroy_image: unsafe extern "C" fn(Dpy, c_uint) -> c_int,
    get_image: unsafe extern "C" fn(Dpy, c_uint, c_int, c_int, c_uint, c_uint, c_uint) -> c_int,
    put_image: unsafe extern "C" fn(
        Dpy,
        c_uint,
        c_uint,
        c_int,
        c_int,
        c_uint,
        c_uint,
        c_int,
        c_int,
        c_uint,
        c_uint,
    ) -> c_int,
}

/// The libraries, loaded once; or why they can't be.
fn api() -> Result<&'static Api, String> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(load).as_ref().map_err(Clone::clone)
}

fn load() -> Result<Api, String> {
    // SAFETY: libva's initialisers only set up its own state; both are
    // loaded once, here, and never unloaded (`Api` lives in a static).
    let va = unsafe { Library::new("libva.so.2") }.map_err(unloaded)?;
    // SAFETY: as above, for libva's DRM part, which needs libva itself.
    let drm = unsafe { Library::new("libva-drm.so.2") }.map_err(unloaded)?;
    let (v, d) = (&va, &drm);
    // SAFETY: each field's type is that function's C signature in
    // libva 2's `va.h` and `va_drm.h` (`VADisplay` a pointer, `VAStatus`,
    // enums and `VAGenericID`s `int` and `unsigned int`), and the pointers
    // are used only while the libraries, kept in `Api`, stay loaded.
    unsafe {
        Ok(Api {
            get_display_drm: symbol(d, c"vaGetDisplayDRM")?,
            set_error_callback: symbol(v, c"vaSetErrorCallback")?,
            set_info_callback: symbol(v, c"vaSetInfoCallback")?,
            initialize: symbol(v, c"vaInitialize")?,
            terminate: symbol(v, c"vaTerminate")?,
            error_str: symbol(v, c"vaErrorStr")?,
            max_entrypoints: symbol(v, c"vaMaxNumEntrypoints")?,
            query_entrypoints: symbol(v, c"vaQueryConfigEntrypoints")?,
            get_config_attributes: symbol(v, c"vaGetConfigAttributes")?,
            create_config: symbol(v, c"vaCreateConfig")?,
            destroy_config: symbol(v, c"vaDestroyConfig")?,
            create_surfaces: symbol(v, c"vaCreateSurfaces")?,
            destroy_surfaces: symbol(v, c"vaDestroySurfaces")?,
            create_context: symbol(v, c"vaCreateContext")?,
            destroy_context: symbol(v, c"vaDestroyContext")?,
            create_buffer: symbol(v, c"vaCreateBuffer")?,
            destroy_buffer: symbol(v, c"vaDestroyBuffer")?,
            map_buffer: symbol(v, c"vaMapBuffer")?,
            unmap_buffer: symbol(v, c"vaUnmapBuffer")?,
            begin_picture: symbol(v, c"vaBeginPicture")?,
            render_picture: symbol(v, c"vaRenderPicture")?,
            end_picture: symbol(v, c"vaEndPicture")?,
            sync_surface: symbol(v, c"vaSyncSurface")?,
            derive_image: symbol(v, c"vaDeriveImage")?,
            create_image: symbol(v, c"vaCreateImage")?,
            destroy_image: symbol(v, c"vaDestroyImage")?,
            get_image: symbol(v, c"vaGetImage")?,
            put_image: symbol(v, c"vaPutImage")?,
            _va: va,
            _drm: drm,
        })
    }
}

/// Function `name` of `library`, as a pointer of type `T`.
///
/// # Safety
///
/// `T` must be the function's own signature, and the pointer must not be
/// called once `library` is unloaded.
unsafe fn symbol<T: Copy>(library: &Library, name: &CStr) -> Result<T, String> {
    // SAFETY: passed on to the caller, as above.
    unsafe { library.get::<T>(name.to_bytes_with_nul()) }
        .map(|f| *f)
        .map_err(unloaded)
}

fn unloaded(e: libloading::Error) -> String {
    format!("VA-API's library can't be loaded ({e}); install libva and the GPU's VA-API driver")
}

/// Takes libva's messages, so they don't reach the program's output.
unsafe extern "C" fn quiet(_: *mut c_void, _: *const c_char) {}

/// A C structure of integers with every byte zero (`Plain` promises
/// that is one of its values).
pub(crate) fn zeroed<T: Plain>() -> T {
    // SAFETY: `Plain` types are `repr(C)` structures of integers and
    // arrays of them, for which all-zero bytes are a value.
    unsafe { std::mem::zeroed() }
}

/// One GPU's VA-API driver, and what was made on it.
pub(crate) struct Display {
    api: &'static Api,
    dpy: Dpy,
    _card: File,
    configs: Vec<u32>,
    contexts: Vec<u32>,
    surfaces: Vec<u32>,
    buffers: Vec<u32>,
    /// Parameter buffers for the next picture.
    pending: Vec<u32>,
}

// SAFETY: a VA display may be used from any thread; the store's lock
// lets one thread at a time use the encoder or decoder that owns it.
unsafe impl Send for Display {}

impl Display {
    /// The first GPU render node whose driver starts.
    pub(crate) fn open() -> Result<Display, String> {
        let api = api()?;
        let mut why = "the machine has no GPU render node (/dev/dri/renderD*)".to_string();
        for n in 128..136 {
            let path = format!("/dev/dri/renderD{n}");
            let Ok(card) = File::options().read(true).write(true).open(&path) else {
                continue;
            };
            // SAFETY: the descriptor is open, and `card` keeps it open as
            // long as the display, which owns it.
            let dpy = unsafe { (api.get_display_drm)(card.as_raw_fd()) };
            if dpy.is_null() {
                continue;
            }
            let (mut major, mut minor) = (0, 0);
            // SAFETY: `dpy` is the display just made; `quiet` ignores its
            // arguments; the numbers are written to two live `int`s.
            let status = unsafe {
                (api.set_error_callback)(dpy, Some(quiet), null_mut());
                (api.set_info_callback)(dpy, Some(quiet), null_mut());
                (api.initialize)(dpy, &mut major, &mut minor)
            };
            if status == SUCCESS {
                return Ok(Display {
                    api,
                    dpy,
                    _card: card,
                    configs: Vec::new(),
                    contexts: Vec::new(),
                    surfaces: Vec::new(),
                    buffers: Vec::new(),
                    pending: Vec::new(),
                });
            }
            why = format!("no VA-API driver starts for {path} ({})", text(api, status));
            // SAFETY: `dpy` failed to start and is used no more.
            unsafe { (api.terminate)(dpy) };
        }
        Err(why)
    }

    fn check(&self, status: c_int, what: &str) -> Result<(), String> {
        match status {
            SUCCESS => Ok(()),
            _ => Err(format!("{what} failed ({})", text(self.api, status))),
        }
    }

    /// The entry points the driver has for `profile`.
    pub(crate) fn entrypoints(&self, profile: i32) -> Vec<i32> {
        // SAFETY: `dpy` is a started display.
        let max = unsafe { (self.api.max_entrypoints)(self.dpy) }.max(0);
        let mut list = vec![0; max as usize];
        let mut count = 0;
        // SAFETY: `list` holds the most entry points the driver gives,
        // and `count` is written with how many it gave.
        let status = unsafe {
            (self.api.query_entrypoints)(self.dpy, profile, list.as_mut_ptr(), &mut count)
        };
        list.truncate(if status == SUCCESS {
            count.max(0) as usize
        } else {
            0
        });
        list
    }

    /// The value of config attribute `kind`, if the driver has it.
    pub(crate) fn attribute(&self, profile: i32, entry: i32, kind: i32) -> Option<u32> {
        let mut a = ConfigAttrib { kind, value: 0 };
        // SAFETY: one attribute, at a live `ConfigAttrib`.
        let status =
            unsafe { (self.api.get_config_attributes)(self.dpy, profile, entry, &mut a, 1) };
        (status == SUCCESS && a.value != NOT_SUPPORTED).then_some(a.value)
    }

    pub(crate) fn config(
        &mut self,
        profile: i32,
        entry: i32,
        attribs: &[ConfigAttrib],
    ) -> Result<u32, String> {
        let mut list = attribs.to_vec();
        let mut id = 0;
        // SAFETY: `list` holds `len` attributes, and `id` is written.
        let status = unsafe {
            (self.api.create_config)(
                self.dpy,
                profile,
                entry,
                list.as_mut_ptr(),
                list.len() as c_int,
                &mut id,
            )
        };
        self.check(status, "making a VA-API config")?;
        self.configs.push(id);
        Ok(id)
    }

    /// `count` surfaces of 4:2:0 pictures, `width` × `height`.
    pub(crate) fn surfaces(
        &mut self,
        width: u32,
        height: u32,
        count: usize,
    ) -> Result<Vec<u32>, String> {
        let mut ids = vec![INVALID; count];
        // SAFETY: `ids` has room for `count` surfaces; no attributes.
        let status = unsafe {
            (self.api.create_surfaces)(
                self.dpy,
                YUV420,
                width,
                height,
                ids.as_mut_ptr(),
                count as c_uint,
                null_mut(),
                0,
            )
        };
        self.check(status, "making VA-API surfaces")?;
        self.surfaces.extend(&ids);
        Ok(ids)
    }

    pub(crate) fn context(
        &mut self,
        config: u32,
        width: u32,
        height: u32,
        targets: &[u32],
    ) -> Result<u32, String> {
        let mut list = targets.to_vec();
        let mut id = 0;
        // SAFETY: `list` holds `len` surfaces made on this display.
        let status = unsafe {
            (self.api.create_context)(
                self.dpy,
                config,
                width as c_int,
                height as c_int,
                1,
                list.as_mut_ptr(),
                list.len() as c_int,
                &mut id,
            )
        };
        self.check(status, "making a VA-API context")?;
        self.contexts.push(id);
        Ok(id)
    }

    fn create(
        &mut self,
        context: u32,
        kind: i32,
        size: usize,
        data: *const c_void,
    ) -> Result<u32, String> {
        let mut id = INVALID;
        // SAFETY: `data` is null or points at `size` readable bytes, which
        // libva copies before it returns.
        let status = unsafe {
            (self.api.create_buffer)(
                self.dpy,
                context,
                kind,
                size as c_uint,
                1,
                data.cast_mut(),
                &mut id,
            )
        };
        if let Err(e) = self.check(status, "making a VA-API buffer") {
            self.drop_pending();
            return Err(e);
        }
        Ok(id)
    }

    /// A buffer of `kind` holding `value`, for the next picture.
    pub(crate) fn param<T: Plain>(
        &mut self,
        context: u32,
        kind: i32,
        value: &T,
    ) -> Result<(), String> {
        let id = self.create(context, kind, size_of::<T>(), (value as *const T).cast())?;
        self.pending.push(id);
        Ok(())
    }

    /// A buffer of `kind` holding `bytes`, for the next picture.
    pub(crate) fn data(&mut self, context: u32, kind: i32, bytes: &[u8]) -> Result<(), String> {
        let id = self.create(context, kind, bytes.len(), bytes.as_ptr().cast())?;
        self.pending.push(id);
        Ok(())
    }

    /// A buffer for an encoder's output, of `size` bytes, kept with the display.
    pub(crate) fn coded_buffer(&mut self, context: u32, size: usize) -> Result<u32, String> {
        let id = self.create(context, CODED, size, null())?;
        self.buffers.push(id);
        Ok(id)
    }

    /// Lets go of the buffers made for a picture never handed over.
    pub(crate) fn drop_pending(&mut self) {
        for id in std::mem::take(&mut self.pending) {
            // SAFETY: a buffer made on this display, not used again.
            unsafe { (self.api.destroy_buffer)(self.dpy, id) };
        }
    }

    /// Hands the pending buffers to `context` for a picture into `target`.
    pub(crate) fn picture(&mut self, context: u32, target: u32) -> Result<(), String> {
        let mut ids = self.pending.clone();
        // SAFETY: `context` and `target` were made on this display, and
        // `ids` holds `len` buffers made on it for this context.
        let status = unsafe {
            let mut s = (self.api.begin_picture)(self.dpy, context, target);
            if s == SUCCESS {
                s = (self.api.render_picture)(
                    self.dpy,
                    context,
                    ids.as_mut_ptr(),
                    ids.len() as c_int,
                );
                let end = (self.api.end_picture)(self.dpy, context);
                s = if s == SUCCESS { end } else { s };
            }
            s
        };
        self.drop_pending();
        self.check(status, "a VA-API picture")
    }

    pub(crate) fn sync(&self, surface: u32) -> Result<(), String> {
        // SAFETY: a surface made on this display.
        let status = unsafe { (self.api.sync_surface)(self.dpy, surface) };
        self.check(status, "waiting for the GPU's video hardware")
    }
}

/// libva's words for `status`.
fn text(api: &Api, status: c_int) -> String {
    // SAFETY: `vaErrorStr` takes any status and gives a static, NUL-ended
    // string (or null, checked).
    let s = unsafe { (api.error_str)(status) };
    if s.is_null() {
        return format!("status {status}");
    }
    // SAFETY: as above.
    unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned()
}

impl Drop for Display {
    fn drop(&mut self) {
        self.drop_pending();
        // SAFETY: everything here was made on this display and is used no
        // more; the display ends last.
        unsafe {
            for &id in &self.buffers {
                (self.api.destroy_buffer)(self.dpy, id);
            }
            for &id in &self.contexts {
                (self.api.destroy_context)(self.dpy, id);
            }
            if !self.surfaces.is_empty() {
                (self.api.destroy_surfaces)(
                    self.dpy,
                    self.surfaces.as_mut_ptr(),
                    self.surfaces.len() as c_int,
                );
            }
            for &id in &self.configs {
                (self.api.destroy_config)(self.dpy, id);
            }
            (self.api.terminate)(self.dpy);
        }
    }
}
