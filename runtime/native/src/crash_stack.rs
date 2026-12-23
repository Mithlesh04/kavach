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
use walk::{function_start, image_base, walk};

mod walk;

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
/// The eight bytes before it are read only when they are mapped
/// (`prefix_mapped`). A Kavach function's prefix is right before it in
/// the same section, so its bytes always are.
#[allow(unsafe_code)]
fn prefix_number(start: usize) -> Option<usize> {
    if !prefix_mapped(start) {
        return None;
    }
    // SAFETY: `start` is a function's start in this executable's code,
    // and the eight bytes before it are mapped (`prefix_mapped`).
    let (magic, number) = unsafe {
        let p = (start - 8) as *const u32;
        (p.read_unaligned(), p.add(1).read_unaligned())
    };
    (magic == MAGIC).then_some(number as usize)
}

/// Whether the eight bytes before function start `start` are mapped. An
/// ELF executable maps each loaded segment by itself, and one linked with
/// `-z separate-code` may leave the page before its code unmapped: so the
/// bytes must be in the segment that holds `start`. Where a function
/// starts on a page doesn't matter: the code before it is mapped too.
#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
fn prefix_mapped(start: usize) -> bool {
    extern "C" fn each(
        info: *mut libc::dl_phdr_info,
        _: usize,
        data: *mut std::ffi::c_void,
    ) -> std::ffi::c_int {
        // SAFETY: the loader gives a valid `info` for one image, whose
        // `dlpi_phnum` headers are at `dlpi_phdr`; `data` is
        // `prefix_mapped`'s `seen`, which only this call uses.
        let (info, seen) = unsafe { (&*info, &mut *data.cast::<(usize, bool)>()) };
        let headers = match info.dlpi_phdr.is_null() {
            true => &[][..],
            // SAFETY: see above.
            false => unsafe {
                std::slice::from_raw_parts(info.dlpi_phdr, usize::from(info.dlpi_phnum))
            },
        };
        let base = info.dlpi_addr as usize;
        let segments = headers
            .iter()
            .filter(|h| h.p_type == libc::PT_LOAD)
            .map(|h| {
                let low = base.wrapping_add(h.p_vaddr as usize);
                low..low.saturating_add(h.p_memsz as usize)
            });
        match prefix_in(seen.0, segments) {
            Some(mapped) => {
                seen.1 = mapped;
                1
            }
            None => 0,
        }
    }
    let mut seen = (start, false);
    // SAFETY: calls `each` for each loaded image, with `seen`, which
    // outlives the call.
    unsafe { libc::dl_iterate_phdr(Some(each), std::ptr::from_mut(&mut seen).cast()) };
    seen.1
}

/// Elsewhere the image is mapped whole, as on Windows, so the bytes
/// before any function are readable: its code, or the headers before the
/// first one. Unknown systems read none on a page's first bytes.
#[cfg(not(target_os = "linux"))]
fn prefix_mapped(start: usize) -> bool {
    cfg!(windows) || start % 4096 >= 8
}

/// Of the address ranges `segments`, whether the one holding `start`
/// holds the eight bytes before it too; `None` when none holds `start`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn prefix_in(
    start: usize,
    mut segments: impl Iterator<Item = std::ops::Range<usize>>,
) -> Option<bool> {
    let segment = segments.find(|s| s.contains(&start))?;
    Some(start.checked_sub(8).is_some_and(|b| b >= segment.start))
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

    /// A function that starts on a page has its prefix read, as any other:
    /// only the start of a loaded segment has none before it (the panic
    /// trace of a task whose thunk started on a page lost its line).
    #[test]
    fn a_prefix_is_read_where_its_segment_holds_it() {
        let segments = || [0x1000..0x3000, 0xf060..0xcb920].into_iter();
        // (function start, its prefix is mapped; None: no segment holds it)
        for (start, mapped) in [
            (0x1b000, Some(true)),
            (0x1b010, Some(true)),
            (0x2000, Some(true)),
            (0xf068, Some(true)),
            (0xf060, Some(false)),
            (0x1004, Some(false)),
            (0x1008, Some(true)),
            (0x3000, None),
            (0x4, None),
        ] {
            assert_eq!(prefix_in(start, segments()), mapped, "{start:#x}");
        }
        assert_eq!(prefix_in(4, std::iter::once(0..0x10)), Some(false));
        // This program's own functions, wherever they are.
        if cfg!(target_os = "linux") {
            assert!(prefix_mapped(prefix_number as *const () as usize));
            assert!(!prefix_mapped(8));
        }
    }
}
