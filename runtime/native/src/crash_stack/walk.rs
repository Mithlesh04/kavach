// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The stack walk under `crash_stack.rs`, one for each system: each
//! return address on this thread's stack, and the start of the function
//! holding a code address.

/// The registers `RtlCaptureContext` fills. Windows writes them with
/// instructions that fault unless they are on a 16-byte boundary, which
/// `windows-sys` doesn't say: its struct landed on one by luck.
#[cfg(all(windows, target_arch = "x86_64"))]
#[repr(C, align(16))]
struct Registers(windows_sys::Win32::System::Diagnostics::Debug::CONTEXT);

/// Calls `visit` with each return address on this thread's stack and the
/// stack pointer there, innermost first, until it gives false: walked
/// with the unwind tables, the program's own and those the JIT registered
/// (`unwind_tables.rs`), as an exception would unwind. The walk stops at
/// a frame it can't undo: a frame with no unwind entry after the first
/// (JIT code whose table wasn't registered), or a step that leaves the
/// stack pointer outside this thread's stack or doesn't move it up.
#[cfg(all(windows, target_arch = "x86_64"))]
#[allow(unsafe_code)]
pub(super) fn walk(visit: &mut dyn FnMut(usize, usize) -> bool) {
    use windows_sys::Win32::System::Diagnostics::Debug::{
        RtlCaptureContext, RtlLookupFunctionEntry, RtlVirtualUnwind,
    };
    let (mut low, mut high) = (0usize, 0usize);
    // SAFETY: writes this thread's stack bounds into the two locals.
    unsafe {
        windows_sys::Win32::System::Threading::GetCurrentThreadStackLimits(&mut low, &mut high)
    };
    // SAFETY: `CONTEXT` is plain data, all zeros a valid value.
    let mut registers = Registers(unsafe { std::mem::zeroed() });
    let ctx = &mut registers.0;
    // SAFETY: fills `ctx`, aligned as the call needs, with this point's
    // registers.
    unsafe { RtlCaptureContext(ctx) };
    let mut first = true;
    while ctx.Rip != 0 && visit(ctx.Rip as usize, ctx.Rsp as usize) {
        let before = ctx.Rsp as usize;
        let mut base = 0u64;
        // SAFETY: looks the address up in the unwind tables; reads only.
        let entry = unsafe { RtlLookupFunctionEntry(ctx.Rip, &mut base, std::ptr::null_mut()) };
        if entry.is_null() {
            // A leaf function, whose return address is on top of the
            // stack: only the frame the walk starts in may be one. Any
            // later frame without an entry can't be undone.
            if !first || !on_stack(before, 8, low, high) {
                break;
            }
            // SAFETY: the eight bytes at `Rsp` are inside this thread's
            // stack, checked just above.
            ctx.Rip = unsafe { (ctx.Rsp as *const u64).read() };
            ctx.Rsp += 8;
        } else {
            let (mut data, mut frame) = (std::ptr::null_mut(), 0u64);
            // SAFETY: undoes one frame of `ctx` as its unwind codes say;
            // `Rsp` is inside this thread's stack (checked after each
            // step), and the frame it reads lies above it.
            unsafe {
                RtlVirtualUnwind(
                    0,
                    base,
                    ctx.Rip,
                    entry,
                    ctx,
                    &mut data,
                    &mut frame,
                    std::ptr::null_mut(),
                )
            };
        }
        first = false;
        if !moved_up(before, ctx.Rsp as usize, low, high) {
            break;
        }
    }
}

/// Whether `len` bytes at `at` are inside the stack from `low` to `high`.
#[cfg_attr(not(all(windows, target_arch = "x86_64")), allow(dead_code))]
fn on_stack(at: usize, len: usize, low: usize, high: usize) -> bool {
    at >= low && at.checked_add(len).is_some_and(|end| end <= high)
}

/// Whether one step of the walk took the stack pointer from `before` up
/// to `after`, with room for a return address still inside the stack: a
/// frame always pops something, so a step that doesn't is a table that
/// doesn't match the code.
#[cfg_attr(not(all(windows, target_arch = "x86_64")), allow(dead_code))]
fn moved_up(before: usize, after: usize, low: usize, high: usize) -> bool {
    after > before && on_stack(after, 8, low, high)
}

#[cfg(all(windows, not(target_arch = "x86_64")))]
pub(super) fn walk(_: &mut dyn FnMut(usize, usize) -> bool) {}

/// The base of the image holding code address `pc`: this executable's,
/// for the runtime's own functions.
#[cfg(windows)]
pub(super) fn image_base(pc: usize) -> Option<usize> {
    function_start(pc).map(|(_, base)| base)
}

/// The start of the function holding `pc`, and its image's base.
#[cfg(windows)]
#[allow(unsafe_code)]
pub(super) fn function_start(pc: usize) -> Option<(usize, usize)> {
    let mut base = 0u64;
    // SAFETY: looks `pc` up in the loaded images' unwind tables; reads only.
    let entry = unsafe {
        windows_sys::Win32::System::Diagnostics::Debug::RtlLookupFunctionEntry(
            pc as u64,
            &mut base,
            std::ptr::null_mut(),
        )
    };
    if entry.is_null() {
        return None;
    }
    // SAFETY: a non-null entry points into an image's function table.
    let begin = unsafe { (*entry).BeginAddress };
    Some((base as usize + begin as usize, base as usize))
}

#[cfg(all(unix, any(target_env = "gnu", target_os = "macos")))]
unsafe extern "C" {
    /// The unwinder's: the start of the function holding `pc`, from its
    /// unwind tables.
    fn _Unwind_FindEnclosingFunction(pc: *mut std::ffi::c_void) -> *mut std::ffi::c_void;
    /// The unwinder's walk: `seen` is called for each frame, with `data`,
    /// until it gives other than 0.
    fn _Unwind_Backtrace(
        seen: extern "C" fn(*mut std::ffi::c_void, *mut std::ffi::c_void) -> i32,
        data: *mut std::ffi::c_void,
    ) -> i32;
    /// Where the frame being looked at goes on, and its stack pointer.
    fn _Unwind_GetIP(context: *mut std::ffi::c_void) -> usize;
    fn _Unwind_GetCFA(context: *mut std::ffi::c_void) -> usize;
}

#[cfg(all(unix, any(target_env = "gnu", target_os = "macos")))]
#[allow(unsafe_code)]
pub(super) fn walk(mut visit: &mut dyn FnMut(usize, usize) -> bool) {
    extern "C" fn seen(context: *mut std::ffi::c_void, data: *mut std::ffi::c_void) -> i32 {
        // SAFETY: `data` is `walk`'s `visit`, which outlives the walk and
        // only this call uses; `context` is the unwinder's, for a frame.
        let (visit, ip, sp) = unsafe {
            let visit = &mut *data.cast::<&mut dyn FnMut(usize, usize) -> bool>();
            (visit, _Unwind_GetIP(context), _Unwind_GetCFA(context))
        };
        i32::from(!visit(ip, sp))
    }
    // SAFETY: walks this thread's stack, calling `seen` for each frame.
    unsafe { _Unwind_Backtrace(seen, std::ptr::from_mut(&mut visit).cast()) };
}

#[cfg(all(unix, any(target_env = "gnu", target_os = "macos")))]
#[allow(unsafe_code)]
pub(super) fn function_start(pc: usize) -> Option<(usize, usize)> {
    // SAFETY: looks `pc` up in the unwind tables; reads only.
    let start = unsafe { _Unwind_FindEnclosingFunction(pc as *mut _) } as usize;
    (start != 0).then(|| (start, image_base(start).unwrap_or(0)))
}

/// The base of the image holding code address `pc`, from the dynamic
/// loader (the unwinder doesn't find every function's own start).
#[cfg(all(unix, any(target_env = "gnu", target_os = "macos")))]
#[allow(unsafe_code)]
pub(super) fn image_base(pc: usize) -> Option<usize> {
    // SAFETY: `Dl_info` is plain data, all zeros a valid value.
    let mut info: libc::Dl_info = unsafe { std::mem::zeroed() };
    // SAFETY: `dladdr` fills `info` for an address in a loaded image.
    let found = unsafe { libc::dladdr(pc as *const _, &mut info) };
    (found != 0).then_some(info.dli_fbase as usize)
}

#[cfg(not(any(windows, all(unix, any(target_env = "gnu", target_os = "macos")))))]
pub(super) fn walk(_: &mut dyn FnMut(usize, usize) -> bool) {}

#[cfg(not(any(windows, all(unix, any(target_env = "gnu", target_os = "macos")))))]
pub(super) fn function_start(_: usize) -> Option<(usize, usize)> {
    None
}

#[cfg(not(any(windows, all(unix, any(target_env = "gnu", target_os = "macos")))))]
pub(super) fn image_base(_: usize) -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_walk_stays_on_the_stack_and_moves_up() {
        let (low, high) = (0x1000, 0x2000);
        // (before, after, keeps walking)
        for (before, after, ok) in [
            (0x1100, 0x1180, true),
            (0x1100, 0x1100, false),
            (0x1100, 0x10f0, false),
            (0x1100, 0x1ff8, true),
            (0x1100, 0x2000, false),
            (0x1100, 0x2008, false),
            (0x1100, usize::MAX, false),
        ] {
            assert_eq!(
                moved_up(before, after, low, high),
                ok,
                "{before:#x} -> {after:#x}"
            );
        }
        assert!(on_stack(0x1ff8, 8, low, high));
        assert!(!on_stack(0x1ffc, 8, low, high));
        assert!(!on_stack(0xff8, 8, low, high));
        assert!(!on_stack(usize::MAX - 2, 8, low, high));
    }

    /// Wherever the compiler puts them: the start is on the boundary, and
    /// the system's struct starts there.
    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn the_registers_are_on_a_16_byte_boundary() {
        assert_eq!(std::mem::align_of::<Registers>(), 16);
        assert_eq!(std::mem::offset_of!(Registers, 0), 0);
    }

    #[test]
    fn the_walk_ends_on_this_threads_stack() {
        let count = || {
            let (mut frames, mut last) = (0, 0);
            walk(&mut |_, sp| {
                assert!(sp >= last, "{sp:#x} after {last:#x}");
                last = sp;
                frames += 1;
                true
            });
            frames
        };
        let frames = std::thread::spawn(count).join().unwrap();
        if cfg!(any(windows, target_env = "gnu", target_os = "macos")) {
            assert!(frames > 1, "{frames}");
        }
        assert!(frames <= 128);
    }
}
