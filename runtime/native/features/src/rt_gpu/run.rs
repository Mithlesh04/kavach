// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu.run(f, n, …)` on the GPU (spec 15.7): the runtime side of
//! `GpuRun`. It runs the kernel where its lists are, and they stay there:
//! a list it sets has its items only in GPU memory until the CPU reads
//! it. It gives 1 when the GPU ran it, or 0 for the CPU to run it, with
//! its lists brought back first: with no GPU or no kernel, with
//! `KAVACH_GPU=off`, for little work on lists the CPU holds, or when a
//! list it sets is held elsewhere too (a variable, a slice not made yet,
//! a frame not shown yet), as the GPU would change it for them too.

use super::kept::{self, drawn, fetch, resident, viewed};
use super::{PENDING, finish_late, message, slot, with_kernel_bytes, word, word_type, worth_it};
use crate::heap::{obj, release, shape, slot_types, with_str};
use crate::rt::panic_with;
use crate::shapes::items_of;
use kavach_kir::{RtOp, Shape, Type};

/// `values`, the kernel's address, the count and its values; `lists`,
/// its lists; `text`, its WGSL. With `stay`, the lists it sets may stay
/// in GPU memory only (`gpu_stay.rs`); else they come back at once.
pub(super) fn run(values: i64, lists: i64, text: i64, line: i32, stay: bool) -> i64 {
    let kernel = with_str(text, str::to_string);
    release(text);
    let n = items_of(values).get(1).map_or(0, |s| *s as usize);
    let held: Vec<i64> = items_of(lists).iter().map(|s| *s as i64).collect();
    let done = |ran: i64| {
        if ran == 0 {
            for &l in &held {
                fetch(l, line);
            }
        }
        release(values);
        release(lists);
        ran
    };
    // Nothing to run: the CPU's loop would do nothing too.
    if n == 0 {
        return done(1);
    }
    let mode = kavach_runtime_core::gpu_mode();
    let Some(kinds) = kavach_runtime_gpu::run_lists(&kernel) else {
        return done(0);
    };
    let fits = kinds.len() == held.len()
        && (held.iter().zip(&kinds)).all(|(&l, &(written, width))| {
            words_per_item(l) == Some(width) && (!written || alone(l))
        });
    // A kernel storing into textures runs where they are (spec 15.7).
    let textures = !kavach_runtime_gpu::run_textures(&kernel).is_empty();
    let on_gpu = textures || held.iter().any(|&l| kept::is_kept(l));
    let wanted = match mode.as_str() {
        "off" => false,
        "on" | "check" => true,
        _ => on_gpu || worth_it(&kernel, n),
    };
    if !fits || !wanted {
        return done(0);
    }
    let info = info_words(values);
    // A kernel with atomics or subgroups isn't compared: its results
    // depend on how its numbers run (spec 15.7, 15.8); nor one storing
    // into textures, which both would set (spec 15.7).
    if mode == "check" && !textures && !kavach_runtime_gpu::run_varies(&kernel) {
        check(&kernel, n, &held, &info, line);
        return done(0);
    }
    // Each list where it is: in GPU memory, or sent now.
    let mut sent = Vec::new();
    let mut on: Vec<Option<kavach_runtime_gpu::Resident>> = Vec::new();
    for &l in &held {
        let r = resident(l);
        if r.is_none() {
            let item = crate::flat::item_type(obj(l).ty());
            let len = crate::heap::list_len_items_pub(l);
            sent.push(match wide(obj(l).ty()) {
                // `Int`s and `UInt64`s as they are, two words each.
                true => super::as_bytes(&crate::heap::slots(l)[..len]).to_vec(),
                false => with_kernel_bytes(l, item, len, <[u8]>::to_vec),
            });
        }
        on.push(r);
    }
    let mut bytes = sent.iter();
    let items: Vec<kavach_runtime_gpu::Items> = (on.iter())
        .map(|r| match r {
            Some(r) => kavach_runtime_gpu::Items::Resident(r),
            None => kavach_runtime_gpu::Items::Bytes(bytes.next().map_or(&[], Vec::as_slice)),
        })
        .collect();
    match kavach_runtime_gpu::run(&kernel, n, &items, &info, stay) {
        Ok(kept) => {
            let log = std::env::var_os("KAVACH_PAR_LOG").is_some();
            for (&l, r) in held.iter().zip(&on) {
                if log && r.is_none() {
                    let len = crate::heap::list_len_items_pub(l);
                    eprintln!(
                        "kavach: a gpu.run sent a list of {len} items to the GPU, which keeps it"
                    );
                }
            }
            for ((&l, r), &(written, _)) in held.iter().zip(kept).zip(&kinds) {
                // A list of 64-bit items comes back at once: it isn't kept
                // in GPU memory (spec 15.8).
                if wide(obj(l).ty()) {
                    kept::bring_back(l, &r);
                    continue;
                }
                kept::after_run(l, r, written);
                if written && !stay {
                    fetch(l, line);
                }
            }
            done(1)
        }
        Err(kavach_runtime_gpu::GpuError::Unavailable) => done(0),
        Err(kavach_runtime_gpu::GpuError::Stopped {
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

/// The 32-bit words of each item of list `l` as a kernel reads them: 1 for
/// a packed list of 32-bit numbers, a record's fields for a flat list of
/// records; `None` for any other list.
fn words_per_item(l: i64) -> Option<usize> {
    let ty = obj(l).ty();
    if crate::flat::item_size(ty) == 4 {
        return Some(1);
    }
    if wide(ty) {
        return Some(2);
    }
    let width = crate::flat::row_width(ty);
    (width > 0 && !crate::flat::is_text(ty)).then_some(width)
}

/// Whether only the variable it is in and the run hold list `l` (the
/// runtime's own hold doesn't count), so the GPU may set its items in
/// place: no slice not made yet reads it, and no frame not shown yet
/// draws it.
fn alone(l: i64) -> bool {
    // A view's numbers are a mapped file's, read only (decision 0184).
    if crate::mapped_lists::is_view(l) {
        return false;
    }
    let kept = kept::is_kept(l);
    let holders = 2 + usize::from(kept);
    if obj(l).rc > holders || drawn(l) {
        return false;
    }
    !kept || resident(l).is_none_or(|r| !viewed(&r))
}

/// The kernel's values as words, after its address and the count: one
/// for a number or `Bool`, a record's or tuple's fields one by one.
fn info_words(values: i64) -> Vec<u32> {
    let mut words = Vec::new();
    let slots = items_of(values);
    for (s, t) in slots.iter().zip(slot_types(values)).skip(2) {
        match shape(t) {
            Shape::Tuple(_) | Shape::Record { .. } => {
                let fields = items_of(*s as i64);
                for (f, ft) in fields.iter().zip(slot_types(*s as i64)) {
                    words.push(word(*f, ft));
                }
            }
            _ => words.push(word(*s, t)),
        }
    }
    words
}

/// `KAVACH_GPU=check` (spec 15.7): the kernel runs on the GPU over copies
/// of its lists, and each list's items there wait for `GpuCheck` to
/// compare them with the CPU's, in order, once the CPU has run it.
fn check(kernel: &str, n: usize, held: &[i64], info: &[u32], line: i32) {
    let sent: Vec<Vec<u8>> = (held.iter())
        .map(|&l| {
            fetch(l, line);
            let item = crate::flat::item_type(obj(l).ty());
            let len = crate::heap::list_len_items_pub(l);
            with_kernel_bytes(l, item, len, <[u8]>::to_vec)
        })
        .collect();
    let items: Vec<kavach_runtime_gpu::Items> = (sent.iter())
        .map(|b| kavach_runtime_gpu::Items::Bytes(b))
        .collect();
    let ran = match kavach_runtime_gpu::run(kernel, n, &items, info, false) {
        Ok(ran) => ran,
        Err(kavach_runtime_gpu::GpuError::Unavailable) => return,
        Err(kavach_runtime_gpu::GpuError::Stopped {
            code,
            a,
            b,
            line: at,
        }) => {
            let at = i32::try_from(at).ok().filter(|l| *l > 0).unwrap_or(line);
            panic_with(&message(code, a, b, kernel), at)
        }
    };
    finish_late();
    for (&l, r) in held.iter().zip(ran) {
        let mut bytes = vec![0u8; r.bytes()];
        if kavach_runtime_gpu::read(&r, &mut bytes).is_err() {
            return;
        }
        let item = crate::flat::item_type(obj(l).ty());
        let width = words_per_item(l).unwrap_or(1);
        let slots: Vec<u64> = (bytes.as_chunks::<4>().0.iter().enumerate())
            .map(|(j, b)| slot(u32::from_le_bytes(*b), word_type(item, j, width)))
            .collect();
        PENDING.with(|p| p.borrow_mut().push_back((slots, item, width)));
    }
}

/// The value a kernel's atomic leaves in its item on the CPU (spec
/// 15.7): `old` plus `v` (checked as `+` is), the smaller or the larger,
/// or `new` when `old` is `v`, the one expected. `code` is the item's
/// type, `Int32` or `UInt32`, or `Int` or `UInt64` (spec 15.8).
pub(super) fn atomic(op: RtOp, old: i64, v: i64, new: i64, code: i64, line: i32) -> i64 {
    let ty = crate::rt::type_of(code);
    if matches!(ty, Type::I64 | Type::U64) {
        return atomic64(op, old, v, new, ty == Type::I64, line);
    }
    let signed = ty == Type::I32;
    let (a, b) = (old as u32, v as u32);
    match op {
        RtOp::GpuAtomicAdd if signed => match (a as i32).checked_add(b as i32) {
            Some(sum) => i64::from(sum),
            None => panic_with(&message(11, a, b, ""), line),
        },
        RtOp::GpuAtomicAdd => match a.checked_add(b) {
            Some(sum) => i64::from(sum),
            None => panic_with(&message(12, a, b, ""), line),
        },
        RtOp::GpuAtomicMin if signed => i64::from((a as i32).min(b as i32)),
        RtOp::GpuAtomicMin => i64::from(a.min(b)),
        RtOp::GpuAtomicMax if signed => i64::from((a as i32).max(b as i32)),
        RtOp::GpuAtomicMax => i64::from(a.max(b)),
        _ if a == b => new,
        _ => old,
    }
}

/// Whether list type `ty` holds `Int`s or `UInt64`s, which only a
/// kernel's 64-bit atomics change on the GPU (spec 15.8).
pub(super) fn wide(ty: Type) -> bool {
    matches!(crate::flat::item_type(ty), Type::I64 | Type::U64)
}

/// `atomic` on an item of `Int`s (`signed`) or `UInt64`s: a panic when
/// the program's GPU has no 64-bit atomics (spec 15.8).
fn atomic64(op: RtOp, old: i64, v: i64, new: i64, signed: bool, line: i32) -> i64 {
    if !kavach_runtime_gpu::features::atomics64() {
        let call = match op {
            RtOp::GpuAtomicAdd => "atomic_add",
            RtOp::GpuAtomicMin => "atomic_min",
            RtOp::GpuAtomicMax => "atomic_max",
            _ => "compare_exchange",
        };
        panic_with(
            &kavach_runtime_core::gpu_feature_panic(call, "atomics64"),
            line,
        );
    }
    let (a, b) = (old as u64, v as u64);
    let overflow = |shown: String| -> ! {
        panic_with(
            &format!(
                "integer overflow: {shown} doesn't fit in {}",
                if signed { "Int" } else { "UInt64" }
            ),
            line,
        )
    };
    match op {
        RtOp::GpuAtomicAdd if signed => old
            .checked_add(v)
            .unwrap_or_else(|| overflow(format!("{old} + {v}"))),
        RtOp::GpuAtomicAdd => a
            .checked_add(b)
            .unwrap_or_else(|| overflow(format!("{a} + {b}"))) as i64,
        RtOp::GpuAtomicMin if signed => old.min(v),
        RtOp::GpuAtomicMin => a.min(b) as i64,
        RtOp::GpuAtomicMax if signed => old.max(v),
        RtOp::GpuAtomicMax => a.max(b) as i64,
        _ if a == b => new,
        _ => old,
    }
}

/// What the program's GPU has (spec 15.8): a list of `code`'s type, 1 or
/// 0 for each field of `GpuFeatures`.
pub(super) fn features(code: i64) -> i64 {
    let flags = kavach_runtime_gpu::features::features();
    let slots = flags.into_iter().map(|f| f as u64).collect();
    crate::heap::alloc_slots(crate::rt::type_of(code), 0, slots)
}

/// Subgroup call `which` (`RtOp::SUBGROUP_CALLS`' place) of `x` on the CPU,
/// where each number is a subgroup of one (spec 15.8): `x`, or 0 for an
/// exclusive sum; a panic when the program's GPU has no subgroups.
pub(super) fn subgroup(x: i64, which: i64, line: i32) -> i64 {
    if !kavach_runtime_gpu::features::subgroups() {
        let call = RtOp::SUBGROUP_CALLS[which.clamp(0, 5) as usize];
        panic_with(
            &kavach_runtime_core::gpu_feature_panic(call, "subgroups"),
            line,
        );
    }
    if which == 1 { 0 } else { x }
}
