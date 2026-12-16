// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a panic lets go of in code built by Cranelift (decision 0160):
//! the system calls `kv_unwind_frame` for each frame it unwinds whose
//! function keeps heap values in it
//! (`compiler/backend/cranelift/src/cleanup.rs`). Its tables say where:
//! how many places, then each one's distance in bytes from the frame's
//! address. A place holds an object's address, or 0 for none.

use std::ffi::c_void;

/// Lets go of what the frame at `frame` holds, as `table` says.
///
/// # Safety
/// `table` is what the compiler wrote for the function whose frame, not
/// yet given back, is at `frame`.
#[allow(unsafe_code)]
unsafe fn let_go(table: *const i32, frame: usize) {
    if table.is_null() {
        return;
    }
    // SAFETY: the table is a count and as many places; each is a word in
    // the frame, which its function wrote before any call that panics: an
    // object it owns, or 0. The frame never runs again, so it can't let
    // go of it too.
    unsafe {
        let count = table.read_unaligned();
        for k in 0..count as usize {
            let at = table.add(1 + k).read_unaligned();
            let place = frame.wrapping_add_signed(at as isize) as *const i64;
            crate::heap::release(place.read());
        }
    }
}

#[cfg(unix)]
#[allow(unsafe_code)]
unsafe extern "C" {
    fn _Unwind_GetGR(context: *mut c_void, register: i32) -> usize;
    fn _Unwind_GetLanguageSpecificData(context: *mut c_void) -> *const i32;
}

/// The frame pointer's number in the unwind tables.
#[cfg(unix)]
const FRAME_POINTER: i32 = if cfg!(target_arch = "aarch64") { 29 } else { 6 };

/// The personality of such a function: only its cleanup, and only while
/// the frame is unwound (phase 2).
///
/// # Safety
/// Called by the system's unwinder, for a frame whose tables name it.
#[cfg(unix)]
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C" fn kv_unwind_frame(
    _version: i32,
    phase: i32,
    _language: u64,
    _exception: *mut c_void,
    context: *mut c_void,
) -> i32 {
    const CLEANUP_PHASE: i32 = 2;
    const CONTINUE_UNWIND: i32 = 8;
    if phase & CLEANUP_PHASE != 0 {
        // SAFETY: `context` is the unwinder's, for this frame: its tables
        // and its frame pointer are the function's own.
        unsafe {
            let table = _Unwind_GetLanguageSpecificData(context);
            let_go(table, _Unwind_GetGR(context, FRAME_POINTER));
        }
    }
    CONTINUE_UNWIND
}

/// What Windows tells a frame's handler, as far as it is read here
/// (`DISPATCHER_CONTEXT` on x64).
#[cfg(windows)]
#[repr(C)]
pub struct Dispatcher {
    control_pc: u64,
    image_base: u64,
    function_entry: *const c_void,
    establisher_frame: u64,
    target_ip: u64,
    context_record: *const c_void,
    language_handler: *const c_void,
    handler_data: *const i32,
}

/// The handler of such a function: only its cleanup, and only while the
/// frame is unwound.
///
/// # Safety
/// Called by the system, for a frame whose unwind codes name it.
#[cfg(windows)]
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C" fn kv_unwind_frame(
    record: *const windows_sys::Win32::System::Diagnostics::Debug::EXCEPTION_RECORD,
    frame: *const c_void,
    _context: *mut c_void,
    dispatcher: *const Dispatcher,
) -> i32 {
    // `EXCEPTION_UNWINDING` and `EXCEPTION_EXIT_UNWIND`.
    const UNWINDING: u32 = 0x2 | 0x4;
    const CONTINUE_SEARCH: i32 = 1;
    // SAFETY: the system gives the exception, the frame's address and the
    // data after the handler's in the function's unwind codes: its places.
    unsafe {
        if (*record).ExceptionFlags & UNWINDING != 0 {
            let_go((*dispatcher).handler_data, frame as usize);
        }
    }
    CONTINUE_SEARCH
}

/// `places` kept as long as the program runs: its address, for the
/// unwind tables of code the JIT made.
pub fn kept(places: &[u8]) -> usize {
    places.to_vec().leak().as_ptr() as usize
}

/// The running code frees what it held as a panic unwinds it: the leak
/// check counts what a panicking task left.
pub fn frees_on_panic() {
    if cfg!(any(windows, target_os = "linux")) {
        crate::rt_task_errors::kv_frees_on_panic.store(1, std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    /// Each place's object is let go of once, and an empty place left.
    #[test]
    #[allow(unsafe_code)]
    fn a_frame_lets_go_of_what_its_places_hold() {
        let held = crate::heap::new_text("held", kavach_kir::Type::Ref(0));
        crate::heap::retain(held);
        let frame = [0i64, held, 7];
        let table = [2i32, -24, -16];
        let end = frame.as_ptr() as usize + std::mem::size_of_val(&frame);
        // SAFETY: the table names the first two words of `frame`.
        unsafe { super::let_go(table.as_ptr(), end) };
        assert_eq!(crate::heap::obj(held).rc, 1);
        crate::heap::release(held);
    }
}
