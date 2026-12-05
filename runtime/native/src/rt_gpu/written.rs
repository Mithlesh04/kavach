// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Items set on a list kept in GPU memory, and a draw's lists kept there
//! (spec 15.7, decision 0172). `xs[i] = v` and `xs[a:b:step] = ys`
//! change a kept list in place when only the program and the runtime
//! hold it; the items set go to the GPU before its next use there, and
//! nothing comes back for them. A list a draw used stays there too, so
//! drawing it again unchanged sends nothing.

use super::kept::{self, for_write, keep, mark};
use super::{as_bytes, with_kernel_bytes, word};
use crate::heap::{items_of, obj, release, shape};
use kavach_kir::{Shape, Type};

/// Hooks setting items into kept lists (`rt_maps::list_set`), once.
pub(super) fn hook() {
    let _ = crate::rt_maps::KEPT_SET.set((before_set, mark));
}

/// Before `list[i] = v` on a list held more than once: the list to set
/// in place, when `list` is kept in GPU memory, or `None` for the usual
/// copy. One that can't change in place, with its items only in GPU
/// memory, is copied there.
fn before_set(list: i64, i: i64) -> Option<i64> {
    let n = crate::heap::list_len_items_pub(list);
    if i < 0 || i as usize >= n {
        // The CPU's copy panics, with its items brought back first.
        super::fetch(list);
        return None;
    }
    let (items, stale, in_place) = for_write(list)?;
    if in_place {
        return Some(list);
    }
    if !stale {
        return None;
    }
    // Held twice, read in place by a slice not made yet, or drawn by a
    // frame not shown yet: a copy, made on the GPU where its items are.
    kept::flush(list);
    let ty = obj(list).ty();
    let width = match crate::flat::item_size(ty) {
        4 => 1,
        _ => crate::flat::width(ty),
    };
    let copy = (width > 0)
        .then(|| kavach_runtime_gpu::slice(&items, 0, 1, n, width).ok())
        .flatten();
    let Some(copy) = copy else {
        super::fetch(list);
        return None;
    };
    let made = match width {
        1 => crate::heap::new_list_raw(ty, 0, vec![0; n.div_ceil(2)], n),
        w => crate::heap::alloc_words(ty, vec![0; n * w]),
    };
    keep(made, copy, true);
    release(list);
    Some(made)
}

/// Sends items `ranges` of `list`, from the CPU, over `items`.
pub(super) fn send(list: i64, items: &kavach_runtime_gpu::Resident, ranges: &[(usize, usize)]) {
    let ty = obj(list).ty();
    let item = crate::flat::item_type(ty);
    let width = match crate::flat::item_size(ty) {
        4 => 1,
        _ => crate::flat::width(ty).max(1),
    };
    for &(from, to) in ranges {
        let bytes: Vec<u8> = match (crate::flat::item_size(ty), crate::flat::width(ty)) {
            (4, _) => as_bytes(crate::heap::slots(list))[from * 4..to * 4].to_vec(),
            (_, w @ 1..) => (crate::heap::slots(list)[from * w..to * w].iter())
                .enumerate()
                .flat_map(|(j, s)| word(*s, crate::flat::field_type(item, j % w)).to_le_bytes())
                .collect(),
            _ => (items_of(list)[from..to].iter())
                .flat_map(|s| word(*s, item).to_le_bytes())
                .collect(),
        };
        kavach_runtime_gpu::write(items, from * width, &bytes);
    }
}

/// `list`'s items in GPU memory for a draw in frame `frame`: kept there,
/// or sent now and kept, so drawing it again unchanged sends nothing.
/// `None` for one drawn from words each time: records of more than 8
/// fields (not kept flat), an empty list, or no GPU.
pub(crate) fn for_draw(list: i64, frame: i64) -> Option<kavach_runtime_gpu::Resident> {
    let items = match kept::resident(list) {
        Some(items) => items,
        None => {
            let ty = obj(list).ty();
            let item = crate::flat::item_type(ty);
            let record = matches!(shape(item), Shape::Record { .. });
            if record && crate::flat::width(ty) == 0 {
                return None;
            }
            let n = crate::heap::list_len_items_pub(list);
            let items = with_kernel_bytes(list, item, n, kavach_runtime_gpu::send)?;
            if std::env::var_os("KAVACH_PAR_LOG").is_some() {
                eprintln!("kavach: a draw sent a list of {n} items to the GPU, which keeps it");
            }
            keep(list, items.clone(), false);
            items
        }
    };
    kept::drawn_in(list, frame);
    Some(items)
}

/// Checks kept index list `list` against `vertices` vertices: once, until
/// its items change. The first index past them is the panic's.
pub(crate) fn check_indices(list: i64, vertices: usize) -> Result<(), String> {
    let most = match kept::most(list) {
        Some(m) => m,
        None => {
            let m = indices(list).into_iter().max().unwrap_or(0);
            kept::set_most(list, m);
            m
        }
    };
    if (most as usize) < vertices {
        return Ok(());
    }
    let past = indices(list).into_iter().find(|k| *k as usize >= vertices);
    Err(format!(
        "index {} is past the last of the {vertices} vertices",
        past.unwrap_or(most)
    ))
}

/// The items of index list `list`, read on the CPU.
fn indices(list: i64) -> Vec<u32> {
    super::fetch(list);
    let item = match shape(obj(list).ty()) {
        Shape::List(t) => *t,
        _ => Type::I64,
    };
    let n = crate::heap::list_len_items_pub(list);
    with_kernel_bytes(list, item, n, |b| {
        (b.as_chunks::<4>().0.iter())
            .map(|w| u32::from_le_bytes(*w))
            .collect()
    })
}
