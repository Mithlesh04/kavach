// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `list.map(f)` on the GPU (spec 15.2, decision 0044): the runtime side
//! of `GpuMap`. It gives the mapped list, or 0 (`none`) when the CPU
//! should run the `map`: no kernel, a short list, no GPU, or
//! `KAVACH_GPU=off`. A kernel's panic becomes the CPU's message.

use crate::display::{f32_of, f32_slot};
use crate::heap::{alloc_slots, items_of, obj, release, shape, slot_types, with_str};
use crate::rt::{panic_with, type_of};
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::format_float;

mod choice;
mod filter;
mod groups;
mod kept;
pub(crate) mod later;
mod range;
mod reduce;
mod run;
mod slice;
mod written;

use kept::{bring_back, drawn, fetch, forget, keep, take_alone, view_of, viewed};
pub(crate) use kept::{resident, shown};
pub(crate) use written::{check_indices, for_draw};

/// The least work worth sending to an open GPU, in nanoseconds of the
/// CPU: below it, starting the GPU costs more than it saves.
const WORTH_NS: u64 = 2_000_000;

/// About how long opening the GPU takes: while it opens, only work that
/// would take the CPU longer waits for it.
const OPENING_NS: u64 = 300_000_000;

/// Whether `n` items of `kernel`'s work are worth the GPU (spec 15.2):
/// the kernel's header line `// work <n>` is its work per item.
fn worth_it(kernel: &str, n: usize) -> bool {
    // The CPU's time, at about 0.1 ns per unit of work: measured from
    // 0.05 (short loops it vectorizes) to 0.35 (light work, where memory
    // is the limit), with long dependent loops at 0.2.
    let cpu = kavach_runtime_gpu::cpu_ns(n, kavach_runtime_gpu::work_per_item(kernel));
    match kavach_runtime_gpu::ready() {
        true => cpu >= WORTH_NS,
        false => cpu >= OPENING_NS,
    }
}

crate::rt_data::entry!(kv_rt_gpu, |op, a, b, c, code, line| match op {
    RtOp::GpuMap | RtOp::GpuMapStay => map(a, b, c, code, line, op == RtOp::GpuMapStay),
    RtOp::GpuFetch => fetch(a, line),
    RtOp::GpuSum | RtOp::GpuMin | RtOp::GpuMax => reduce::reduce(op, a, b, c, code, line),
    RtOp::GpuReduced => reduce::reduced(),
    RtOp::GpuSumLater | RtOp::GpuMinLater | RtOp::GpuMaxLater => {
        later::add(op, a, b, c, code, line)
    }
    RtOp::GpuLaterNew => later::new_queue(),
    RtOp::GpuLaterNext => later::next(a, b),
    RtOp::GpuLaterValue => later::value(),
    RtOp::GpuLaterList => later::list(),
    RtOp::GpuSlice => slice::slice(a, b, code, line, false),
    RtOp::GpuSliceStay => slice::slice(a, b, code, line, true),
    RtOp::GpuFilter => filter::filter(a, b, c, code, line, false),
    RtOp::GpuFilterStay => filter::filter(a, b, c, code, line, true),
    RtOp::GpuCheck => check(a, line),
    RtOp::GpuWarm => warm(a),
    RtOp::GpuPlace => choice::place(a, line),
    RtOp::GpuStart => choice::start(a, b, c),
    RtOp::GpuRun | RtOp::GpuRunStay => run::run(a, b, c, line, op == RtOp::GpuRunStay),
    _ if groups::is_group(op) => groups::op(op, a, b, c, code, line),
    RtOp::GpuAtomicAdd | RtOp::GpuAtomicMin | RtOp::GpuAtomicMax | RtOp::GpuCompareExchange => {
        run::atomic(op, a, b, c, code, line)
    }
    RtOp::GpuFeatures => run::features(code),
    RtOp::GpuSubgroup => run::subgroup(a, b, line),
    _ => 0,
});

thread_local! {
    /// With `KAVACH_GPU=check`: the GPU's lists, each with its item type
    /// and words per item, waiting in order for the CPU's to compare with.
    static PENDING: std::cell::RefCell<std::collections::VecDeque<(Vec<u64>, Type, usize)>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

/// Panics for the first item that stopped in a `map` that didn't wait
/// for the GPU (decision 0061), now that the program reads what it made,
/// waits for the GPU, or ends.
fn finish_late() {
    if let Some((code, a, b, line, kernel)) = kavach_runtime_gpu::finish() {
        panic_with(&message(code, a, b, &kernel), line as i32)
    }
}

/// The type of word `j` of items of type `t`, `width` words each: a
/// record's or tuple's field, even when it has only one.
pub(super) fn word_type(t: Type, j: usize, width: usize) -> Type {
    match shape(t) {
        Shape::Record { .. } | Shape::Tuple(_) => crate::flat::field_type(t, j % width),
        _ => t,
    }
}

/// `KAVACH_GPU=check` (spec 15.2): the CPU's `list` against the GPU's,
/// floats compared with `near`; gives `list`.
fn check(list: i64, line: i32) -> i64 {
    let Some((gpu, t, width)) = PENDING.with(|p| p.borrow_mut().pop_front()) else {
        return list;
    };
    // Records and tuples are compared field by field, in the flat list's
    // words or each item's own, even with one field; other items one by
    // one.
    let ty = obj(list).ty();
    let cpu: Vec<u64> = if boxed_records(ty) {
        (items_of(list).iter())
            .flat_map(|r| crate::heap::slots(*r as i64).to_vec())
            .collect()
    } else if crate::flat::width(ty) > 0 {
        let words = crate::heap::list_len_items_pub(list) * width;
        crate::heap::slots(list)[..words].to_vec()
    } else {
        items_of(list).iter().copied().collect()
    };
    let type_at = |j: usize| word_type(t, j, width);
    let same = |j: usize, a: u64, b: u64| match type_at(j) {
        Type::F32 => {
            let (x, y) = (f32_of(a as i64), f32_of(b as i64));
            kavach_runtime_core::float32_near(x, y) || (x.is_nan() && y.is_nan())
        }
        _ => a == b,
    };
    let differ = (cpu.iter().zip(&gpu).enumerate()).position(|(j, (c, g))| !same(j, *c, *g));
    if let Some(j) = differ {
        let (i, t) = (j / width, type_at(j));
        let show = |s: u64| crate::display::display(s as i64, t, false);
        let (c, g) = (show(cpu[j]), show(gpu[j]));
        drop(cpu);
        panic_with(
            &format!("KAVACH_GPU=check: item {i} is {g} on the GPU and {c} on the CPU"),
            line,
        );
    }
    list
}

/// Opens the GPU and compiles `kernels` (joined by `\0`) on a background
/// thread; a `map` that comes first waits for it.
fn warm(kernels: i64) -> i64 {
    let text = with_str(kernels, str::to_string);
    release(kernels);
    if kavach_runtime_core::gpu_mode() == "off" {
        return 0;
    }
    // `KAVACH_GPU` naming a device that isn't there stops the program
    // now (spec 15.6).
    choice::check_launch();
    static SETTLE: std::sync::Once = std::sync::Once::new();
    SETTLE.call_once(|| crate::rt_end::at_exit(settle));
    kavach_runtime_gpu::in_background(move || {
        for kernel in text.split('\0') {
            kavach_runtime_gpu::prepare(kernel);
        }
    });
    0
}

/// The program ends: first the GPU's driver finishes what threads of
/// ours do in it (compiling kernels, opening a device for later), as a
/// process ended in the middle can hang there. A driver that doesn't
/// return in 10 s is left as it is.
fn settle() {
    if !kavach_runtime_gpu::settle(std::time::Duration::from_secs(10))
        && std::env::var_os("KAVACH_PAR_LOG").is_some()
    {
        eprintln!("kavach: a GPU's driver was still busy after 10 s; the program ends anyway");
    }
}

/// The values the kernel's closures captured, as `info` holds them after
/// the item count (`compiler/backend/wgsl`): field `k` of the closure is
/// `info[k]`, and field 0, the function, is never read. For a chain of
/// `map`s (a pair of closures), the second's follow the first's.
fn captures_of(closure: i64) -> Vec<u32> {
    let one = |c: i64| -> Vec<u32> {
        let fields = items_of(c);
        let words: Vec<u32> = fields
            .iter()
            .zip(slot_types(c))
            .map(|(s, t)| word(*s, t))
            .skip(1)
            .collect();
        words
    };
    match shape(obj(closure).ty()) {
        Shape::Tuple(_) => items_of(closure)
            .iter()
            .flat_map(|c| one(*c as i64))
            .collect(),
        _ => one(closure),
    }
}

/// Slot `s` of type `t` as one word for a kernel.
pub(crate) fn word(s: u64, t: Type) -> u32 {
    match t {
        Type::F32 => f32_of(s as i64).to_bits(),
        _ => s as u32,
    }
}

/// Kernel word `w` as a slot of type `t`.
fn slot(w: u32, t: Type) -> u64 {
    match t {
        Type::I32 => w as i32 as i64 as u64,
        Type::F32 => f32_slot(f32::from_bits(w)) as u64,
        Type::Bool => u64::from(w != 0),
        _ => u64::from(w),
    }
}

/// `words` as their bytes, in memory order (little-endian).
pub(super) fn as_bytes(words: &[u64]) -> &[u8] {
    // SAFETY: any `u64` is 8 valid bytes, `u8` needs no alignment, and the
    // slice borrows `words` for its whole life.
    unsafe { std::slice::from_raw_parts(words.as_ptr().cast(), words.len() * 8) }
}

/// `words` as their bytes, to write.
fn as_bytes_mut(words: &mut [u64]) -> &mut [u8] {
    // SAFETY: as in `as_bytes`, and any 8 bytes are a valid `u64`.
    unsafe { std::slice::from_raw_parts_mut(words.as_mut_ptr().cast(), words.len() * 8) }
}

/// The `n` items of `list`, of type `item`, as a kernel's 32-bit words
/// (little-endian), given to `f`: a packed list of 32-bit items
/// (decision 0045) is in that form already, and isn't copied.
pub(crate) fn with_kernel_bytes<R>(
    list: i64,
    item: Type,
    n: usize,
    f: impl FnOnce(&[u8]) -> R,
) -> R {
    let ty = obj(list).ty();
    if crate::flat::item_size(ty) == 4 {
        return f(&as_bytes(crate::heap::slots(list))[..n * 4]);
    }
    // A flat list of tuples or records: their fields, one word each, item
    // after item, as the kernel reads them.
    if let (w @ 1.., false) = (crate::flat::row_width(ty), crate::flat::is_text(ty)) {
        let bytes: Vec<u8> = crate::heap::slots(list)[..n * w]
            .iter()
            .enumerate()
            .flat_map(|(j, s)| word(*s, crate::flat::field_type(item, j % w)).to_le_bytes())
            .collect();
        return f(&bytes);
    }
    // Records of more than 8 fields: one object an item, read field by
    // field.
    let boxed = boxed_records(ty);
    let bytes: Vec<u8> = (items_of(list).iter())
        .flat_map(|s| match boxed {
            true => record_words(*s as i64),
            false => vec![word(*s, item)],
        })
        .flat_map(u32::to_le_bytes)
        .collect();
    f(&bytes)
}

/// Whether list type `ty` holds records or tuples one object an item, as
/// those of more than 8 fields are: never kept flat (`flat-lists.md`), so
/// never kept in GPU memory either (spec 15.1).
pub(crate) fn boxed_records(ty: Type) -> bool {
    let item = crate::flat::item_type(ty);
    let fields = matches!(shape(item), Shape::Record { .. } | Shape::Tuple(_));
    fields && crate::flat::row_width(ty) == 0
}

/// A record's or tuple's fields, one word each; none for `none` (0).
pub(crate) fn record_words(record: i64) -> Vec<u32> {
    if record == 0 {
        return Vec::new();
    }
    (crate::heap::slots(record).iter().enumerate())
        .map(|(i, s)| word(*s, crate::shapes::slot_type(record, i)))
        .collect()
}

/// `stay`: the result may stay in GPU memory only, as every read of it
/// fetches it first. `list` may be a range's ends instead (`range.rs`).
fn map(list: i64, closure: i64, text: i64, code: i64, line: i32, stay: bool) -> i64 {
    let kernel = with_str(text, str::to_string);
    release(text);
    let range = range::range_of(list);
    let n = match range {
        Some((_, n)) => n,
        None => crate::heap::list_len_items_pub(list),
    };
    let mode = kavach_runtime_core::gpu_mode();
    let checking = mode == "check";
    let wanted = mode == "on" || checking || (mode != "off" && worth_it(&kernel, n));
    // An empty list has nothing to send: a GPU buffer can't be empty.
    if kernel.is_empty() || !wanted || n == 0 {
        // The CPU reads it next.
        if range.is_none() {
            fetch(list, line);
        }
        release(list);
        release(closure);
        return 0;
    }
    let item = match shape(obj(list).ty()) {
        Shape::List(t) => *t,
        _ => Type::Unit,
    };
    let captures = captures_of(closure);
    release(closure);
    let captures = &captures[..];
    let list_ty = match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => type_of(code),
    };
    let result = match shape(list_ty) {
        Shape::List(t) => *t,
        _ => Type::Unit,
    };
    // A packed result (decision 0045) takes the kernel's words straight
    // into its buffer; any other is made from them. A record or tuple
    // result is `width` words per item (the kernel's `// out` line).
    let width = kavach_runtime_gpu::out_width(&kernel);
    let direct = !checking && width == 1 && crate::flat::item_size(list_ty) == 4;
    // A flat list of records stays too: its fields come back on `fetch`.
    // Records kept one object an item never stay (`boxed_records`).
    let boxed = boxed_records(list_ty);
    let stay = stay && (direct || (!checking && width > 1 && !boxed));
    let mut out = vec![0u64; (n * width).div_ceil(2)];
    let bytes = &mut as_bytes_mut(&mut out)[..n * width * 4];
    // A slice not made yet (spec 15.4) is read where its list's items are.
    // A range's ends (`range.rs`) are neither.
    let view = range.is_none().then(|| view_of(list)).flatten();
    let on_gpu = match (&view, range) {
        (None, None) => resident(list),
        _ => None,
    };
    // The list's holders are this call, the `map`'s own copy of it
    // (`lower_gpu.rs`: the local it is held in, or `ps` of `ps =
    // ps.map(f)`, which the result replaces) and `keep`. With no other,
    // nothing can read its items again, so the GPU writes its results
    // over them, unless a slice not made yet reads them, or a frame not
    // shown yet draws them.
    let alone = obj(list).rc == 3;
    let over = stay && alone && !drawn(list) && on_gpu.as_ref().is_some_and(|r| !viewed(r));
    // A slice read in place that nothing else holds is let go of after.
    let read_in_place = view.is_some() && alone && !checking;
    let res = match (range, view, on_gpu) {
        // No items to send: the kernel works out each number.
        (Some((start, _)), _, _) => {
            kavach_runtime_gpu::map_range(&kernel, start, captures, bytes, stay)
        }
        (None, Some((whole, v)), _) => kavach_runtime_gpu::map_slice(
            &kernel, &whole, v.start, v.step, v.width, captures, bytes, stay,
        ),
        (None, None, Some(on_gpu)) => {
            let items = kavach_runtime_gpu::Items::Resident(&on_gpu);
            kavach_runtime_gpu::map(&kernel, items, captures, bytes, stay, over)
        }
        (None, None, None) => with_kernel_bytes(list, item, n, |items| {
            let items = kavach_runtime_gpu::Items::Bytes(items);
            kavach_runtime_gpu::map(&kernel, items, captures, bytes, stay, false)
        }),
    };
    // Results too big for one pass came back into `out` (spec 15.2):
    // none stay on the GPU to be fetched.
    let stay = stay && matches!(&res, Ok(k) if k.results.is_some());
    if (over || read_in_place) && res.is_ok() {
        forget(list);
    }
    if !stay {
        finish_late();
    }
    if let Ok(kavach_runtime_gpu::Kept {
        items: Some(on_gpu),
        ..
    }) = &res
        && !boxed_records(obj(list).ty())
    {
        keep(list, on_gpu.clone(), false);
    }
    // The CPU runs it next, or too with `KAVACH_GPU=check`.
    if (res.is_err() || checking) && range.is_none() {
        fetch(list, line);
    }
    release(list);
    match res {
        Ok(kept) if !checking => {
            let made = match direct {
                true => crate::heap::new_list_raw(list_ty, 0, out, n),
                // A flat list of records or tuples: their fields, slot by
                // slot; when they stay on the GPU, `fetch` writes them.
                false if stay => crate::heap::alloc_words(list_ty, vec![0; n * width]),
                false if crate::flat::width(list_ty) > 0 || boxed => {
                    let fields: Vec<u64> = (0..n * width)
                        .map(|j| {
                            let w = crate::flat::get_item(&out, j, 4) as u32;
                            slot(w, crate::flat::field_type(result, j % width))
                        })
                        .collect();
                    // Records of more than 8 fields: an object each.
                    match boxed {
                        true => {
                            let items = crate::flat::box_all(result, &fields, width);
                            alloc_slots(list_ty, 0, items)
                        }
                        false => crate::heap::alloc_words(list_ty, fields),
                    }
                }
                false => {
                    let slots =
                        (0..n).map(|i| slot(crate::flat::get_item(&out, i, 4) as u32, result));
                    alloc_slots(list_ty, 0, slots.collect())
                }
            };
            if let (Some(on_gpu), false) = (kept.results, boxed) {
                keep(made, on_gpu, stay);
            }
            made
        }
        Ok(_) => {
            // The CPU runs it too, and `check` compares the two.
            let slots: Vec<u64> = (0..n * width)
                .map(|j| {
                    slot(
                        crate::flat::get_item(&out, j, 4) as u32,
                        word_type(result, j, width),
                    )
                })
                .collect();
            PENDING.with(|p| p.borrow_mut().push_back((slots, result, width)));
            0
        }
        Err(kavach_runtime_gpu::GpuError::Unavailable) => 0,
        // The line inside the `gpu fn` where the item stopped, as on the
        // CPU; the `map`'s when the kernel didn't say.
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

/// The CPU's message for what stopped an item (codes: `compiler/backend/wgsl`).
fn message(code: u32, a: u32, b: u32, kernel: &str) -> String {
    let int = |t: u32, w: u32| {
        if t == 1 {
            (w as i32).to_string()
        } else {
            w.to_string()
        }
    };
    let name = |t: u32| match t {
        1 => "Int32",
        2 => "UInt32",
        _ => "Float32",
    };
    match code {
        20 => "division by zero".to_string(),
        // An item out of range, in a kernel (spec 15.7).
        29 => kavach_runtime_core::list_index_panic(i128::from(a as i32), b as usize),
        91 => format!("integer overflow: -({}) doesn't fit in Int32", a as i32),
        11..=82 => {
            let op = ["+", "-", "*", "/", "%", "**", "<<", ">>"][(code / 10 - 1) as usize];
            let t = code % 10;
            format!(
                "integer overflow: {} {op} {} doesn't fit in {}",
                int(t, a),
                int(t, b),
                name(t)
            )
        }
        300..=399 => {
            let (from, to) = ((code / 10) % 10, code % 10);
            let value = match from {
                3 => format_float(f64::from(f32::from_bits(a))),
                t => int(t, a),
            };
            format!("{value} doesn't fit in {}", name(to))
        }
        _ => kernel
            .lines()
            .find_map(|l| l.strip_prefix(&format!("// stop {code}: ")))
            .unwrap_or("a gpu fn panicked")
            .to_string(),
    }
}
