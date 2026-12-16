// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The functions running at a panic, for crash reports (spec 14.30,
//! decision 0118) and the calls that led to it (`call_places.rs`). The stack is walked with the system's own unwinder, and
//! each frame's function is found from its exact start, which the unwind
//! tables give. A frame is Kavach's when that start is in the table a
//! Cranelift build or `run --native` gives (`set_functions`), or, for an
//! LLVM build, when the start is just after LLVM `prefix` data of
//! `MAGIC` and the function's number: that takes no function's address,
//! so the optimizer is free as before. Nothing runs until a panic.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// What LLVM writes before each function's entry, with its number.
pub const MAGIC: u32 = 0x4356_414B;

/// Every function by number, as the text `set_functions` takes; and, when
/// they are known, function starts and their numbers.
struct Table {
    names: Cow<'static, str>,
    starts: Vec<usize>,
    /// `starts` in order, each with its number, made when one is looked for.
    sorted: OnceLock<Vec<(usize, usize)>>,
}

impl Table {
    /// Function `n`'s name and the program line it starts on.
    fn name(&self, n: usize) -> Option<(&str, i32)> {
        let l = self.names.lines().nth(n)?;
        Some(match l.rsplit_once('\t') {
            Some((name, line)) => (name, line.parse().unwrap_or(0)),
            None => (l, 0),
        })
    }

    /// The Kavach function that return address `ip` is in: its number, and
    /// how far from its start. `mine` is this executable's image.
    fn function(&self, ip: usize, mine: Option<usize>) -> Option<(usize, u32)> {
        // A return address is just after its call: one byte back is in
        // the calling function, even when the call ends it.
        let (start, base) = function_start(ip.saturating_sub(1))?;
        let sorted = self.sorted.get_or_init(|| {
            let mut all: Vec<_> = self.starts.iter().copied().zip(0..).collect();
            all.sort_unstable();
            all
        });
        let number = match sorted.binary_search_by_key(&start, |s| s.0) {
            Ok(i) => sorted[i].1,
            // Only this executable's functions have prefix data to read.
            Err(_) if sorted.is_empty() && Some(base) == mine => prefix_number(start)?,
            Err(_) => return None,
        };
        Some((number, u32::try_from(ip - start).ok()?))
    }
}

static TABLE: OnceLock<Table> = OnceLock::new();

/// Sets the functions: `names` has a line `name<TAB>line` for each, by
/// number; `starts` the address of each, or none (LLVM's `prefix` data).
/// Both are kept as they are, and put in order only when a crash report
/// names a frame: a program's start does little work for a function.
pub fn set_functions(names: impl Into<Cow<'static, str>>, starts: &[usize]) {
    let names = names.into();
    let starts = starts.to_vec();
    let _ = TABLE.set(Table {
        names,
        starts,
        sorted: OnceLock::new(),
    });
}

/// `set_functions` for generated code: `starts` is null or `n` addresses.
///
/// # Safety
/// `names` points to `names_len` bytes of UTF-8, and `starts` is null or
/// points to `n` addresses; both live as long as the program (generated
/// code's tables).
#[unsafe(no_mangle)]
#[allow(unsafe_code)]
pub unsafe extern "C-unwind" fn kv_set_functions(
    names: *const u8,
    names_len: usize,
    starts: *const usize,
    n: usize,
) {
    let starts: Vec<usize> = if starts.is_null() {
        Vec::new()
    } else {
        // SAFETY: generated code passes its table of `n` addresses, which
        // lives as long as the program; read unaligned, as data may be.
        (0..n)
            .map(|i| unsafe { starts.add(i).read_unaligned() })
            .collect()
    };
    // SAFETY: the caller's promise above.
    let names: &'static str = unsafe { crate::rt::text(names, names_len) };
    set_functions(names, &starts);
}

/// The Kavach functions running now, innermost first, each as `name
/// (file:line)` with where it is defined.
pub fn running() -> Vec<String> {
    let Some(table) = TABLE.get() else {
        return Vec::new();
    };
    let mine = image_base(kv_set_functions as *const () as usize);
    let (mut out, mut walked) = (Vec::new(), 0);
    walk(&mut |ip, _| {
        if let Some((n, _)) = table.function(ip, mine)
            && let Some((name, line)) = table.name(n)
        {
            let (path, line) = crate::rt::location(line);
            out.push(format!("{name} ({path}:{line})"));
        }
        walked += 1;
        walked < 128
    });
    out
}

/// A Kavach function found on the stack: its number, how many bytes from
/// its start its call returns to, and the stack pointer at the call.
pub(crate) struct Seen {
    pub(crate) function: usize,
    pub(crate) offset: u32,
    pub(crate) sp: usize,
}

/// Calls `visit` with each Kavach function running now, innermost first,
/// until it gives false. The walk stays on the stack it starts on: a
/// task's goes on into its host's, whose frames it leaves out.
pub(crate) fn kavach_frames(visit: &mut dyn FnMut(Seen) -> bool) {
    let Some(table) = TABLE.get() else {
        return;
    };
    let mine = image_base(kv_set_functions as *const () as usize);
    // A deep recursion returns to a few places, over and over.
    let mut known: HashMap<usize, Option<(usize, u32)>> = HashMap::new();
    let mut last = 0;
    walk(&mut |ip, sp| {
        if sp < last {
            return false;
        }
        last = sp;
        let found = *(known.entry(ip)).or_insert_with(|| table.function(ip, mine));
        match found {
            Some((function, offset)) => visit(Seen {
                function,
                offset,
                sp,
            }),
            None => true,
        }
    });
}

/// The number in the `prefix` data before the function at `start`, if
/// it has Kavach's.
///
/// On Windows the image is mapped whole, so the eight bytes before any
/// function are readable: its code, or the headers before the first one.
/// An ELF executable maps each segment by itself, and one linked with
/// `-z separate-code` may leave the page before its code unmapped: so
/// there the bytes are read only when they are on the function's own
/// page. A Kavach function's prefix is right before it in the same
/// section, so only one that starts exactly on a page is missed, and the
/// report leaves it out.
#[allow(unsafe_code)]
fn prefix_number(start: usize) -> Option<usize> {
    const PAGE: usize = 4096;
    if cfg!(not(windows)) && start % PAGE < 8 {
        return None;
    }
    // SAFETY: `start` is a function's start in this executable's code,
    // and the eight bytes before it are mapped (see above).
    let (magic, number) = unsafe {
        let p = (start - 8) as *const u32;
        (p.read_unaligned(), p.add(1).read_unaligned())
    };
    (magic == MAGIC).then_some(number as usize)
}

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
fn walk(visit: &mut dyn FnMut(usize, usize) -> bool) {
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
fn walk(_: &mut dyn FnMut(usize, usize) -> bool) {}

/// The base of the image holding code address `pc`: this executable's,
/// for the runtime's own functions.
#[cfg(windows)]
fn image_base(pc: usize) -> Option<usize> {
    function_start(pc).map(|(_, base)| base)
}

/// The start of the function holding `pc`, and its image's base.
#[cfg(windows)]
#[allow(unsafe_code)]
fn function_start(pc: usize) -> Option<(usize, usize)> {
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
fn walk(mut visit: &mut dyn FnMut(usize, usize) -> bool) {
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
fn function_start(pc: usize) -> Option<(usize, usize)> {
    // SAFETY: looks `pc` up in the unwind tables; reads only.
    let start = unsafe { _Unwind_FindEnclosingFunction(pc as *mut _) } as usize;
    (start != 0).then(|| (start, image_base(start).unwrap_or(0)))
}

/// The base of the image holding code address `pc`, from the dynamic
/// loader (the unwinder doesn't find every function's own start).
#[cfg(all(unix, any(target_env = "gnu", target_os = "macos")))]
#[allow(unsafe_code)]
fn image_base(pc: usize) -> Option<usize> {
    // SAFETY: `Dl_info` is plain data, all zeros a valid value.
    let mut info: libc::Dl_info = unsafe { std::mem::zeroed() };
    // SAFETY: `dladdr` fills `info` for an address in a loaded image.
    let found = unsafe { libc::dladdr(pc as *const _, &mut info) };
    (found != 0).then_some(info.dli_fbase as usize)
}

#[cfg(not(any(windows, all(unix, any(target_env = "gnu", target_os = "macos")))))]
fn walk(_: &mut dyn FnMut(usize, usize) -> bool) {}

#[cfg(not(any(windows, all(unix, any(target_env = "gnu", target_os = "macos")))))]
fn function_start(_: usize) -> Option<(usize, usize)> {
    None
}

#[cfg(not(any(windows, all(unix, any(target_env = "gnu", target_os = "macos")))))]
fn image_base(_: usize) -> Option<usize> {
    None
}

/// The name table `set_functions` takes, for `functions`: each one's own
/// name (`shown_name`) and the program line it starts on.
pub fn names_text(functions: &[kavach_kir::Function]) -> String {
    functions
        .iter()
        .map(|f| format!("{}\t{}\n", shown_name(&f.name), f.line))
        .collect()
}

/// A function's own name, as a crash report and the symbol file beside a
/// built program (spec 10.5) show it: a method's without its type, as the
/// interpreter knows it.
pub fn shown_name(name: &str) -> &str {
    let last = name.rsplit(' ').next().unwrap_or(name);
    last.rsplit('.').next().unwrap_or(last)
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
