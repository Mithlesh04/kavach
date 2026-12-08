// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `fs.map(path, at:, len:)` (spec 14.3): a file, or part of it, mapped
//! into memory, read only, as the bytes of a `Bytes` value
//! (`Data::Mapped`). The system loads each page when it is first read;
//! the mapping is let go with the last holder.

#![allow(unsafe_code)]

use std::sync::Arc;

/// Where a mapping of part of a file may start: a multiple of every
/// system's page size and of Windows' 64 KB allocation granularity.
const ALIGN: u64 = 64 * 1024;

/// A file's pages in the program's memory, read only. Empty parts have
/// no mapping (`at` is null, `len` 0), as no system maps zero bytes.
pub struct Mapping {
    at: *const u8,
    len: usize,
    /// The mapped bytes before `at`, from the aligned start of the part.
    skip: usize,
    /// The program's own read-only data (an embedded file, spec 10.16),
    /// never unmapped.
    fixed: bool,
}

// SAFETY: the pages are read only and nobody in the program writes them;
// unmapping happens once, in `drop`, when no holder is left.
unsafe impl Send for Mapping {}
// SAFETY: as above: shared reads of read-only memory.
unsafe impl Sync for Mapping {}

impl Mapping {
    /// The mapped bytes. Another program can change them between two
    /// reads, so a check of them holds only for a copy made first and then
    /// checked (`rt_bytes::text_of`); no code may check them in place and
    /// then trust a second read.
    pub fn bytes(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: `at` points to `len` mapped bytes that stay mapped until
        // `drop`, readable while the file is as long as it was (a file
        // another program cuts shorter makes a read past its new end a
        // bus error, which ends the program). This bends one of Rust's
        // rules: a `&[u8]` promises its bytes don't change while it lives,
        // and another program can change a mapped file's (spec 14.3). That
        // matters only to code that checks the bytes and then trusts a
        // second read, as the compiler may assume both reads agree. None
        // does: text is copied first, then checked (unsafe audit (a) 4),
        // and the other users read each byte once or copy them: the font,
        // image, audio and texture decoders, `display`, equality, hashing,
        // slicing, base64 and `to_vec`.
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }
}

/// `fs.map_part(path, at, len)`: the part, a `Bytes` of type `code`, or
/// 0 with the `FsError` set. A `len` below 0 maps the rest of the file.
pub fn map_op(path: i64, at: i64, len: i64, code: i64) -> i64 {
    crate::rt_tasks::turn();
    let shown = crate::shapes::str_of(path);
    crate::heap::release(path);
    let path = shown;
    if !crate::rt_scopes::allowed(&path) {
        return crate::rt_files::denied(&path);
    }
    crate::reads::note(kavach_kir::RtOp::FsMap, &path, "");
    let len = if len < 0 { i64::MAX } else { len };
    // Under `kavach test`'s `Fs` fake, a copy of the part (spec 11.2).
    let mapped = match crate::rt_fake_fs::map(&path, at, len) {
        Some(part) => part.map(|d| crate::rt_bytes::new_bytes(d, crate::rt::type_of(code))),
        None => {
            map(&path, at, len).map(|m| crate::rt_bytes::new_mapped(m, crate::rt::type_of(code)))
        }
    };
    match mapped {
        Ok(bytes) => bytes,
        Err(e) => crate::rt_std::fail("map", &path, e),
    }
}

/// Maps the bytes `at..at + len` of the file at `path`, clamped to it as
/// a slice is (spec 2.19).
pub fn map(path: &str, at: i64, len: i64) -> std::io::Result<Arc<Mapping>> {
    let file = std::fs::File::open(path)?;
    let meta = file.metadata()?;
    if meta.is_dir() {
        return Err(std::io::ErrorKind::IsADirectory.into());
    }
    let (start, end) = kavach_runtime_core::files::readers::span(meta.len(), at, len);
    let too_big = |_| std::io::Error::other("too big to map");
    let len = usize::try_from(end - start).map_err(too_big)?;
    if len == 0 {
        return Ok(Arc::new(Mapping {
            at: std::ptr::null(),
            len: 0,
            skip: 0,
            fixed: false,
        }));
    }
    let from = start - start % ALIGN;
    let skip = (start - from) as usize;
    let base = sys::map(&file, from, skip + len)?;
    Ok(Arc::new(Mapping {
        // SAFETY: `skip` is less than the `skip + len` bytes just mapped.
        at: unsafe { base.add(skip) },
        len,
        skip,
        fixed: false,
    }))
}

impl Mapping {
    /// The program's own `len` bytes at `at`, read in place.
    ///
    /// # Safety
    /// `at` points to `len` bytes that live as long as the program and
    /// never change: an embedded file the code generator wrote.
    pub unsafe fn fixed(at: *const u8, len: usize) -> Mapping {
        Mapping {
            at,
            len,
            skip: 0,
            fixed: true,
        }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        if self.len != 0 && !self.fixed {
            // SAFETY: `at` is `skip` bytes into the mapping `map` made.
            let base = unsafe { self.at.sub(self.skip) };
            sys::unmap(base, self.skip + self.len);
        }
    }
}

#[cfg(unix)]
mod sys {
    use std::os::fd::AsRawFd;

    pub fn map(file: &std::fs::File, from: u64, len: usize) -> std::io::Result<*const u8> {
        let offset = libc::off_t::try_from(from).map_err(|_| std::io::Error::other("too far"))?;
        // SAFETY: a new read-only, shared mapping of `len` bytes of an open
        // file from `from`, a multiple of the page size; the file can be
        // closed after, the mapping keeps its own reference.
        let at = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                len,
                libc::PROT_READ,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                offset,
            )
        };
        if at == libc::MAP_FAILED {
            return Err(std::io::Error::last_os_error());
        }
        Ok(at as *const u8)
    }

    pub fn unmap(at: *const u8, len: usize) {
        // SAFETY: `at` and `len` are a mapping made by `map`, unmapped once.
        unsafe { libc::munmap(at as *mut libc::c_void, len) };
    }
}

#[cfg(windows)]
mod sys {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Memory::{
        CreateFileMappingW, FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
        PAGE_READONLY, UnmapViewOfFile,
    };

    pub fn map(file: &std::fs::File, from: u64, len: usize) -> std::io::Result<*const u8> {
        // SAFETY: a read-only mapping object of an open file, the size of
        // the whole file (0, 0), with no name and default security.
        let mapping = unsafe {
            CreateFileMappingW(
                file.as_raw_handle(),
                std::ptr::null(),
                PAGE_READONLY,
                0,
                0,
                std::ptr::null(),
            )
        };
        if mapping.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: a read-only view of `len` bytes of that mapping from
        // `from`, a multiple of the 64 KB allocation granularity. The view
        // keeps the mapping object alive, so its handle closes now.
        let (high, low) = ((from >> 32) as u32, from as u32);
        let view = unsafe { MapViewOfFile(mapping, FILE_MAP_READ, high, low, len) };
        let failed = view.Value.is_null().then(std::io::Error::last_os_error);
        // SAFETY: `mapping` is a handle made above, closed once.
        unsafe { CloseHandle(mapping) };
        match failed {
            Some(e) => Err(e),
            None => Ok(view.Value as *const u8),
        }
    }

    pub fn unmap(at: *const u8, _len: usize) {
        let view = MEMORY_MAPPED_VIEW_ADDRESS {
            Value: at as *mut core::ffi::c_void,
        };
        // SAFETY: `at` is a view made by `map`, unmapped once.
        unsafe { UnmapViewOfFile(view) };
    }
}
