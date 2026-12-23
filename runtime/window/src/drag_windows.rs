// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The system's drag out on Windows (spec 14.22.7, decision 0203): OLE's
//! `DoDragDrop`, with a data object and a drop source of our own. And
//! where a file dragged in is (spec 14.22.3, decision 0315).
//!
//! This file is one of the two places in `runtime/window` where
//! `unsafe` is allowed, with `menus_windows.rs`. Every `unsafe` block
//! has a `SAFETY:` comment. All of it runs on the event loop's thread,
//! which owns the windows.

#![allow(unsafe_code)]

use std::cell::Cell;
use std::mem::ManuallyDrop;
use windows::Win32::Foundation::{
    DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, DV_E_FORMATETC, E_NOTIMPL,
    GlobalFree, HGLOBAL, OLE_E_ADVISENOTSUPPORTED, S_OK,
};
use windows::Win32::System::Com::{
    DATADIR_GET, DVASPECT_CONTENT, FORMATETC, IAdviseSink, IDataObject, IDataObject_Impl,
    IEnumFORMATETC, IEnumSTATDATA, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::{
    CF_HDROP, CF_UNICODETEXT, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_MOVE, DROPEFFECT_NONE,
    DoDragDrop, IDropSource, IDropSource_Impl, OleInitialize, OleUninitialize,
};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::SHCreateStdEnumFmtEtc;
use windows::core::{BOOL, Error, HRESULT, Ref, Result, implement};

use crate::drag::{file_list_bytes, outcome, utf16_bytes};
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

/// Drags `files` (full paths) and `text` until the person drops them or
/// gives up: `DRAG_COPIED`, `DRAG_MOVED` or `DRAG_CANCELLED`. Runs on
/// the event loop's thread; files are offered to be copied only.
pub(crate) fn drag(files: &[String], text: &str) -> i64 {
    let mut formats = Vec::new();
    if !files.is_empty() {
        formats.push((CF_HDROP.0, file_list_bytes(files)));
    }
    if !text.is_empty() {
        formats.push((CF_UNICODETEXT.0, utf16_bytes(text)));
    }
    let allowed = if files.is_empty() {
        DROPEFFECT_COPY | DROPEFFECT_MOVE
    } else {
        DROPEFFECT_COPY
    };
    let data: IDataObject = Data { formats }.into();
    let source: IDropSource = Source {
        held: Cell::new(false),
    }
    .into();
    // SAFETY: OleInitialize takes no pointer here. `winit` called it on
    // this thread already, for files dropped on its windows; this call
    // only adds to the count, and OleUninitialize below takes it back.
    let ole = unsafe { OleInitialize(None) }.is_ok();
    let mut effect = DROPEFFECT_NONE;
    // SAFETY: this is the thread that owns the windows, and OLE is set
    // up on it; `data` and `source` are live COM objects of this file,
    // and `effect` outlives the call, which writes it once.
    let hr = unsafe { DoDragDrop(&data, &source, allowed, &mut effect) };
    if ole {
        // SAFETY: balances the OleInitialize above, on the same thread.
        unsafe { OleUninitialize() };
    }
    outcome(hr == DRAGDROP_S_DROP, effect.0)
}

/// What is dragged: each clipboard format given, with its bytes.
#[implement(IDataObject)]
struct Data {
    formats: Vec<(u16, Vec<u8>)>,
}

impl Data {
    /// The bytes of the format `f` asks for, in global memory as asked.
    fn find(&self, f: *const FORMATETC) -> Option<&[u8]> {
        // SAFETY: OLE gives a FORMATETC pointer, valid for the call or
        // null; `as_ref` gives `None` for null.
        let f = unsafe { f.as_ref() }?;
        let global = f.tymed & TYMED_HGLOBAL.0 as u32 != 0;
        let content = f.dwAspect == DVASPECT_CONTENT.0;
        (self.formats.iter())
            .find(|(cf, _)| *cf == f.cfFormat && global && content)
            .map(|(_, bytes)| bytes.as_slice())
    }
}

/// The FORMATETC of a clipboard format `cf`, in global memory.
fn format_etc(cf: u16) -> FORMATETC {
    FORMATETC {
        cfFormat: cf,
        ptd: std::ptr::null_mut(),
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
    }
}

/// A copy of `bytes` in movable global memory, which the program that
/// takes it frees (`ReleaseStgMedium`).
fn global_copy(bytes: &[u8]) -> Result<HGLOBAL> {
    // SAFETY: GlobalAlloc takes no pointer; a failure is an `Err`.
    let h = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len()) }?;
    // SAFETY: `h` is the block just allocated; GlobalLock gives its
    // address, or null on failure.
    let p = unsafe { GlobalLock(h) }.cast::<u8>();
    if p.is_null() {
        let why = Error::from_thread();
        // SAFETY: `h` is ours, never locked and never handed out.
        let _ = unsafe { GlobalFree(Some(h)) };
        return Err(why);
    }
    // SAFETY: `p` points to the block's `bytes.len()` writable bytes,
    // which don't overlap `bytes`.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) };
    // SAFETY: `h` was locked once, above. It gives "false" when the
    // block is unlocked, as here, so its answer is not an error.
    let _ = unsafe { GlobalUnlock(h) };
    Ok(h)
}

impl IDataObject_Impl for Data_Impl {
    fn GetData(&self, f: *const FORMATETC) -> Result<STGMEDIUM> {
        let bytes = self.find(f).ok_or(Error::from(DV_E_FORMATETC))?;
        Ok(STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 {
                hGlobal: global_copy(bytes)?,
            },
            pUnkForRelease: ManuallyDrop::new(None),
        })
    }

    fn GetDataHere(&self, _: *const FORMATETC, _: *mut STGMEDIUM) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn QueryGetData(&self, f: *const FORMATETC) -> HRESULT {
        if self.find(f).is_some() {
            S_OK
        } else {
            DV_E_FORMATETC
        }
    }

    fn GetCanonicalFormatEtc(&self, _: *const FORMATETC, _: *mut FORMATETC) -> HRESULT {
        E_NOTIMPL
    }

    fn SetData(&self, _: *const FORMATETC, _: *const STGMEDIUM, _: BOOL) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn EnumFormatEtc(&self, direction: u32) -> Result<IEnumFORMATETC> {
        if direction != DATADIR_GET.0 as u32 {
            return Err(E_NOTIMPL.into());
        }
        let all: Vec<FORMATETC> = self.formats.iter().map(|(cf, _)| format_etc(*cf)).collect();
        // SAFETY: the shell copies the FORMATETCs of `all`, whose `ptd`
        // pointers are null, into the enumerator it gives.
        unsafe { SHCreateStdEnumFmtEtc(&all) }
    }

    fn DAdvise(&self, _: *const FORMATETC, _: u32, _: Ref<IAdviseSink>) -> Result<u32> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }

    fn DUnadvise(&self, _: u32) -> Result<()> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }

    fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
        Err(OLE_E_ADVISENOTSUPPORTED.into())
    }
}

/// When the drag ends: on Escape, or when the left button is let go. A
/// button never seen held gives up, so a click stays a click (spec
/// 14.22.7: called with no button held, nothing starts).
#[implement(IDropSource)]
struct Source {
    held: Cell<bool>,
}

impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, keys: MODIFIERKEYS_FLAGS) -> HRESULT {
        let down = keys.0 & MK_LBUTTON.0 != 0;
        self.held.set(self.held.get() || down);
        match (escape.as_bool(), down, self.held.get()) {
            (true, _, _) | (false, false, false) => DRAGDROP_S_CANCEL,
            (false, true, _) => S_OK,
            (false, false, true) => DRAGDROP_S_DROP,
        }
    }

    fn GiveFeedback(&self, _: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

/// Where the pointer is in window `w`, in pixels from its inside's top
/// left: while a file is dragged over it, where the file is.
pub(crate) fn pointer_in(w: &winit::window::Window) -> Option<(f64, f64)> {
    let hwnd = crate::menus_windows::hwnd_of(w)?;
    let mut at = POINT::default();
    // SAFETY: `at` outlives the call, which only writes it.
    unsafe { GetCursorPos(&mut at) }.ok()?;
    // SAFETY: `hwnd` is a live window of this thread; `at` outlives the
    // call, which changes it in place.
    unsafe { ScreenToClient(hwnd, &mut at) }.ok().ok()?;
    Some((f64::from(at.x), f64::from(at.y)))
}
