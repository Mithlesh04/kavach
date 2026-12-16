// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `list.filter(f)` on the GPU (spec 15.2): the runtime side of
//! `GpuFilter` and `GpuFilterStay`. Like `sum`, it runs only on a list
//! already in GPU memory (unless `KAVACH_GPU=on`): copying a list over
//! costs more than the CPU's pass. It gives the new list, or 0 for the
//! CPU to filter it; the kept items may stay in GPU memory only, as a
//! `map`'s do. Records and tuples (spec 15.5): the GPU gives the places
//! of the rows it keeps, and the rows are taken here, from the list.

use super::{captures_of, fetch, keep, message, resident, view_of, with_kernel_bytes};
use crate::heap::{obj, release, shape, with_str};
use crate::rt::{panic_with, type_of};
use kavach_kir::{Shape, Type};
use kavach_runtime_gpu::{GpuError, Items};

pub(super) fn filter(list: i64, closure: i64, text: i64, code: i64, line: i32, stay: bool) -> i64 {
    let mut kernel = with_str(text, str::to_string);
    release(text);
    let n = crate::heap::list_len_items_pub(list);
    let mode = kavach_runtime_core::gpu_mode();
    // A slice not made yet is read where its list's items are.
    let view = view_of(list).filter(|_| kernel.contains(kavach_runtime_gpu::ITEM_AT));
    let on_gpu = match &view {
        Some((whole, _)) => Some(whole.clone()),
        None => resident(list),
    };
    let ty = obj(list).ty();
    let places = kavach_runtime_gpu::gives_places(&kernel);
    let wanted = !kernel.is_empty()
        && n > 0
        && (places || crate::flat::item_size(ty) == 4)
        && !matches!(mode.as_str(), "off" | "check")
        && (on_gpu.is_some() || mode == "on");
    let mut captures = if wanted {
        captures_of(closure)
    } else {
        Vec::new()
    };
    release(closure);
    let in_place = wanted && view.is_some();
    if let (true, Some((_, v))) = (wanted, view) {
        kernel = kavach_runtime_gpu::in_place(&kernel, captures.len()).unwrap_or_default();
        captures.extend(kavach_runtime_gpu::slice_words(v.start, v.step, n));
    }
    if !wanted {
        // The CPU reads it next.
        fetch(list, line);
        release(list);
        return 0;
    }
    let item = match shape(ty) {
        Shape::List(t) => *t,
        _ => Type::Unit,
    };
    let res = match on_gpu {
        Some(r) => {
            let width = r.bytes() / 4 / n;
            kavach_runtime_gpu::filter(&kernel, Items::Resident(&r), (n, width), &captures, stay)
        }
        None => with_kernel_bytes(list, item, n, |b| {
            let width = b.len() / 4 / n;
            kavach_runtime_gpu::filter(&kernel, Items::Bytes(b), (n, width), &captures, stay)
        }),
    };
    // It waited for the GPU: an earlier `map` that didn't is done too.
    super::finish_late();
    match res {
        Ok((len, kept, words)) => {
            // A slice read in place sent its whole list, not its items.
            if let (Some(sent), false) = (kept.items, in_place) {
                keep(list, sent, false);
            }
            if places {
                let at = words.unwrap_or_default();
                return take_rows(list, &at, len, line);
            }
            release(list);
            let list_ty = match shape(type_of(code)) {
                Shape::Optional(t) => *t,
                _ => type_of(code),
            };
            let mut slots = vec![0u64; len.div_ceil(2)];
            if let Some(words) = &words {
                super::as_bytes_mut(&mut slots)[..len * 4].copy_from_slice(words);
            }
            let made = crate::heap::new_list_raw(list_ty, 0, slots, len);
            if let Some(on_gpu) = kept.results {
                keep(made, on_gpu, words.is_none());
            }
            made
        }
        Err(GpuError::Unavailable) => {
            fetch(list, line);
            release(list);
            0
        }
        Err(GpuError::Stopped {
            code,
            a,
            b,
            line: at,
        }) => {
            let at = i32::try_from(at).ok().filter(|l| *l > 0).unwrap_or(line);
            panic_with(&message(code, a, b, &kernel), at)
        }
    }
}

/// The rows of `list` at the `len` places in `at` (little-endian words),
/// in order, as a new list of its type; lets go of `list`.
pub(super) fn take_rows(list: i64, at: &[u8], len: usize, line: i32) -> i64 {
    // The CPU reads the list's rows now.
    fetch(list, line);
    let ty = obj(list).ty();
    let places = (at.as_chunks::<4>().0.iter().take(len)).map(|w| u32::from_le_bytes(*w) as usize);
    let made = match crate::flat::width(ty) {
        // A flat list: each row's fields, side by side.
        w @ 1.. => {
            let words: Vec<u64> = crate::flat::with_rows(list, |rows| {
                places
                    .flat_map(|i| rows[i * w..(i + 1) * w].iter().copied())
                    .collect()
            });
            crate::heap::alloc_words(ty, words)
        }
        // One object a row: shared by both lists.
        _ => {
            let slots = crate::heap::slots(list);
            let picked: Vec<u64> = places.map(|i| slots[i]).collect();
            let item = match shape(ty) {
                Shape::List(t) => *t,
                _ => Type::Unit,
            };
            crate::rt_text::list_of(&picked, item, crate::rt::type_code(ty))
        }
    };
    release(list);
    made
}
