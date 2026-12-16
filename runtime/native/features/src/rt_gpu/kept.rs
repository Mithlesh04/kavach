// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists kept in GPU memory (spec 15.7, decisions 0055 and 0172): which
//! lists have their items there, bringing them back when the CPU reads
//! them, items set on the CPU sent over, and letting go of them when the
//! program does, or when GPU memory is full. A list kept in one task
//! stays kept in the task that gets it (spec 15.7).

use super::{as_bytes, as_bytes_mut, finish_late, slot};
use crate::heap::{obj, release};
use crate::rt::panic_with;

#[path = "kept_table.rs"]
mod table;

use table::{forget_all, tick, with};

/// The most ranges of items set and not sent yet: past it, they go over.
const MOST_RANGES: usize = 64;

/// A list kept in GPU memory while the program holds it, so a later GPU
/// call reads it there instead of copying it over again (spec 15.7).
/// Each list is held (one reference), so a change copies it first,
/// except setting items (`written.rs`), which the GPU's copy gets too. A
/// list a `map` made may be only there (`stale`: its items here aren't
/// written yet) until `fetch` brings it back; the compiler fetches it
/// before any other read (`gpu_stay.rs`).
struct Kept {
    list: i64,
    items: kavach_runtime_gpu::Resident,
    stale: bool,
    /// A slice not made yet (spec 15.4): `items` are its list's, and its
    /// item `i` is their item `start + i * step`. A `map`, `filter`,
    /// `sum`, `min` or `max` reads it there.
    view: Option<View>,
    /// When a GPU call last used it: the oldest leaves first.
    used: u64,
    /// Items set on the CPU and not sent yet, as ranges of their numbers.
    dirty: Vec<(usize, usize)>,
    /// Frames not shown yet that draw it: its items there stay as they
    /// are, and it stays, until they are shown.
    frames: Vec<i64>,
    /// For a list of indices: the largest, once a draw checked it.
    most: Option<u32>,
}

impl Kept {
    fn new(
        list: i64,
        items: kavach_runtime_gpu::Resident,
        stale: bool,
        view: Option<View>,
    ) -> Kept {
        Kept {
            list,
            items,
            stale,
            view,
            used: tick(),
            dirty: Vec::new(),
            frames: Vec::new(),
            most: None,
        }
    }

    /// Whether only the table holds it now: the program let go of it.
    fn let_go(&self) -> bool {
        obj(self.list).rc == 1 && self.frames.is_empty()
    }
}

/// Where a slice's items are in its list's: from item `start`, every
/// `step`th, each item `width` words.
#[derive(Clone, Copy)]
pub(super) struct View {
    pub start: usize,
    pub step: i64,
    pub width: usize,
}

/// `list`'s items in GPU memory, when they are kept there, with the
/// items set since sent over. A slice not made yet is made now.
pub(crate) fn resident(list: i64) -> Option<kavach_runtime_gpu::Resident> {
    let items = made_now(list, 0)?;
    flush(list);
    Some(items)
}

/// `list`'s items in GPU memory, as `resident`, without sending the items
/// set since; noted as used now. A panic for items lost names `line`.
fn made_now(list: i64, line: i32) -> Option<kavach_runtime_gpu::Resident> {
    drop_lost(list, line);
    let (items, view) = with(|r| {
        let k = r.iter_mut().find(|k| k.list == list)?;
        k.used = tick();
        Some((k.items.clone(), k.view))
    })?;
    let Some(view) = view else {
        return Some(items);
    };
    let made = made(list, &items, view);
    with(|r| {
        if let Some(k) = r.iter_mut().find(|k| k.list == list) {
            k.items = made.clone();
            k.view = None;
        }
    });
    Some(made)
}

/// Lets go of `list`'s items in GPU memory when that GPU was lost (spec
/// 15.6), so the CPU's copy is sent again; when they were only there,
/// the program can't go on: a panic naming the loss and `line`, the
/// program's line that reads them (0 when no line is known).
fn drop_lost(list: i64, line: i32) {
    let lost = with(|kept| {
        let at = (kept.iter()).position(|k| k.list == list && k.items.is_lost())?;
        if kept[at].stale {
            return Some(None);
        }
        Some(Some(kept.remove(at)))
    });
    match lost {
        Some(Some(k)) => release(k.list),
        Some(None) => panic_with(kavach_runtime_gpu::lost::LIST_LOST, line),
        None => {}
    }
}

/// `list`, a slice not made yet, and the items of its list it reads in
/// place.
pub(super) fn view_of(list: i64) -> Option<(kavach_runtime_gpu::Resident, View)> {
    drop_lost(list, 0);
    with(|r| {
        let k = r.iter().find(|k| k.list == list)?;
        Some((k.items.clone(), k.view?))
    })
}

/// Whether a slice not made yet reads `items` in place, so a `map`
/// mustn't write its results over them.
pub(super) fn viewed(items: &kavach_runtime_gpu::Resident) -> bool {
    with(|r| r.iter().any(|k| k.view.is_some() && k.items.shares(items)))
}

/// Slice `list`, read in place from `items` by `view`, made in GPU memory.
fn made(
    list: i64,
    items: &kavach_runtime_gpu::Resident,
    view: View,
) -> kavach_runtime_gpu::Resident {
    let n = crate::heap::list_len_items_pub(list);
    kavach_runtime_gpu::slice(items, view.start, view.step, n, view.width)
        .unwrap_or_else(|_| panic_with(kavach_runtime_gpu::lost::stopped(items), 0))
}

/// `k`'s items, a slice made first if it isn't yet.
fn whole(k: &Kept) -> kavach_runtime_gpu::Resident {
    match k.view {
        Some(view) => made(k.list, &k.items, view),
        None => k.items.clone(),
    }
}

/// Whether `list` is kept, with its items in GPU memory.
pub(super) fn is_kept(list: i64) -> bool {
    with(|r| r.iter().any(|k| k.list == list))
}

/// Keeps `list`, whose items a `gpu.run` had as `items` (spec 15.7);
/// `changed`, it set them, so they are only there now.
pub(super) fn after_run(list: i64, items: kavach_runtime_gpu::Resident, changed: bool) {
    let found = with(|r| {
        let k = r.iter_mut().find(|k| k.list == list)?;
        k.items = items.clone();
        k.stale |= changed;
        k.used = tick();
        if changed {
            k.most = None;
        }
        Some(())
    });
    if found.is_none() {
        keep(list, items, changed);
    }
}

/// Whether `list`'s items are only in GPU memory, not written here yet.
pub(super) fn only_on_gpu(list: i64) -> bool {
    with(|r| r.iter().any(|k| k.list == list && k.stale))
}

/// Keeps `list` (now held here too) with its items in GPU memory,
/// letting go of the oldest beyond the limits. One only there comes
/// back first, unless nothing else holds it.
pub(super) fn keep(list: i64, items: kavach_runtime_gpu::Resident, stale: bool) {
    keep_kept(Kept::new(list, items, stale, None));
}

/// Keeps slice `list`, only in GPU memory, as `view` of `items`, its
/// list's: made only when something other than a `map` reads it.
pub(super) fn keep_view(list: i64, items: kavach_runtime_gpu::Resident, view: View) {
    keep_kept(Kept::new(list, items, true, Some(view)));
}

fn keep_kept(new: Kept) {
    static FREE_AT_EXIT: std::sync::Once = std::sync::Once::new();
    FREE_AT_EXIT.call_once(|| {
        crate::rt_end::at_exit(finish_late);
        crate::rt_end::free_at_end(forget_all);
        kavach_runtime_gpu::on_full(make_room);
        super::written::hook();
    });
    crate::rc::retain(new.list);
    sweep();
    with(|r| r.push(new));
}

/// Lets go of the lists the program let go of; gives whether any.
fn sweep() -> bool {
    let gone: Vec<Kept> = with(|kept| {
        let (gone, held) = std::mem::take(kept).into_iter().partition(Kept::let_go);
        *kept = held;
        gone
    });
    let any = !gone.is_empty();
    for k in gone {
        release(k.list);
    }
    any
}

/// GPU memory of device `device` is full (spec 15.7): the lists the
/// program let go of leave it, or else the one used longest ago, copied
/// back first if the CPU has no copy. Gives whether one left.
fn make_room(device: usize) -> bool {
    if sweep() {
        return true;
    }
    let oldest = with(|kept| {
        let at = (kept.iter().enumerate())
            .filter(|(_, k)| {
                k.frames.is_empty() && k.items.device() == device && !k.items.is_lost()
            })
            .min_by_key(|(_, k)| k.used)?
            .0;
        Some(kept.remove(at))
    });
    let Some(k) = oldest else {
        return false;
    };
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        let n = crate::heap::list_len_items_pub(k.list);
        eprintln!("kavach: GPU {device}'s memory is full: a list of {n} items leaves it");
    }
    if k.stale {
        super::written::send(k.list, &k.items, &k.dirty);
        bring_back(k.list, &whole(&k));
    }
    release(k.list);
    true
}

/// Sends `list`'s items set on the CPU since its last GPU use.
pub(super) fn flush(list: i64) {
    let dirty = with(|r| {
        let k = r
            .iter_mut()
            .find(|k| k.list == list && !k.dirty.is_empty())?;
        Some((k.items.clone(), std::mem::take(&mut k.dirty)))
    });
    if let Some((items, dirty)) = dirty {
        super::written::send(list, &items, &dirty);
    }
}

/// What setting an item of kept `list` finds: its items in GPU memory
/// (a slice not made yet is made now), whether they are only there, and
/// whether they may change in place: nothing else holds the list (the
/// table's hold doesn't count), no slice not made yet reads them, and no
/// frame not shown yet draws them.
pub(super) fn for_write(list: i64) -> Option<(kavach_runtime_gpu::Resident, bool, bool)> {
    let items = made_now(list, 0)?;
    let (stale, drawn) = with(|r| {
        let k = r.iter().find(|k| k.list == list)?;
        Some((k.stale, !k.frames.is_empty()))
    })?;
    let in_place = obj(list).rc == 2 && !drawn && !viewed(&items);
    Some((items, stale, in_place))
}

/// Notes item `i` of kept `list` set on the CPU, to send before its next
/// GPU use; many ranges go now.
pub(super) fn mark(list: i64, i: usize) {
    let full = with(|r| {
        let Some(k) = r.iter_mut().find(|k| k.list == list) else {
            return false;
        };
        k.most = None;
        match k.dirty.last_mut() {
            Some(d) if d.0 <= i && i < d.1 => {}
            Some(d) if d.1 == i => d.1 += 1,
            Some(d) if d.0 == i + 1 => d.0 = i,
            _ => k.dirty.push((i, i + 1)),
        }
        k.dirty.len() > MOST_RANGES
    });
    if full {
        flush(list);
    }
}

/// Notes kept `list` drawn in `frame`, not shown yet.
pub(super) fn drawn_in(list: i64, frame: i64) {
    with(|r| {
        if let Some(k) = r.iter_mut().find(|k| k.list == list)
            && !k.frames.contains(&frame)
        {
            k.frames.push(frame);
        }
    });
}

/// Frame `frame` was shown or let go of: its draws are sent.
pub(crate) fn shown(frame: i64) {
    with(|r| {
        for k in r.iter_mut() {
            k.frames.retain(|f| *f != frame);
        }
    });
}

/// Whether a frame not shown yet draws `list`.
pub(super) fn drawn(list: i64) -> bool {
    with(|r| r.iter().any(|k| k.list == list && !k.frames.is_empty()))
}

/// The largest of kept index list `list`, once a draw checked it.
pub(super) fn most(list: i64) -> Option<u32> {
    with(|r| r.iter().find(|k| k.list == list)?.most)
}

/// Notes `most` as the largest of kept index list `list`.
pub(super) fn set_most(list: i64, most: u32) {
    with(|r| {
        if let Some(k) = r.iter_mut().find(|k| k.list == list) {
            k.most = Some(most);
        }
    });
}

/// `list`, with its items written here if they were only on the GPU;
/// `line`, the program's line that reads it, or 0.
pub(super) fn fetch(list: i64, line: i32) -> i64 {
    if !only_on_gpu(list) {
        return list;
    }
    // Made and sent outside the table: making room may change it.
    let Some(items) = made_now(list, line) else {
        return list;
    };
    flush(list);
    with(|r| {
        if let Some(k) = r.iter_mut().find(|k| k.list == list) {
            k.stale = false;
        }
    });
    bring_back(list, &items);
    list
}

/// Brings back every list of this program's only in GPU memory, before
/// the runtime reads `value`, which may hold one: a tensor whose numbers
/// a GPU operation left there (spec 15.10). Gives `value`.
pub(super) fn fetch_all(value: i64) -> i64 {
    let stale: Vec<i64> = with(|r| r.iter().filter(|k| k.stale).map(|k| k.list).collect());
    for list in stale {
        fetch(list, 0);
    }
    value
}

/// Copies `items` from GPU memory into `list`'s own: as they are for a
/// packed list of 32-bit items, field by field for a flat list of
/// records or tuples.
pub(super) fn bring_back(list: i64, items: &kavach_runtime_gpu::Resident) {
    finish_late();
    let n = crate::heap::list_len_items_pub(list);
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!("kavach: a list of {n} items came back from the GPU");
    }
    let ty = obj(list).ty();
    let width = crate::flat::row_width(ty);
    // `Bool`s, one word each there (`with_kernel_bytes`), packed here.
    if let size @ (1 | 2) = crate::flat::item_size(ty) {
        let mut bytes = vec![0u8; n * 4];
        if kavach_runtime_gpu::read(items, &mut bytes).is_err() {
            panic_with(kavach_runtime_gpu::lost::stopped(items), 0);
        }
        let words = crate::heap::slots_mut(list);
        for (i, w) in bytes.as_chunks::<4>().0.iter().enumerate() {
            crate::flat::set_item(words, i, size, u64::from(u32::from_le_bytes(*w)));
        }
        return;
    }
    if width == 0 {
        // Two words an item for `Int`s and `UInt64`s (spec 15.8).
        let size = if super::run::wide(ty) { 8 } else { 4 };
        let bytes = &mut as_bytes_mut(crate::heap::slots_mut(list))[..n * size];
        if kavach_runtime_gpu::read(items, bytes).is_err() {
            panic_with(kavach_runtime_gpu::lost::stopped(items), 0);
        }
        return;
    }
    let mut words = vec![0u64; (n * width).div_ceil(2)];
    if kavach_runtime_gpu::read(items, &mut as_bytes_mut(&mut words)[..n * width * 4]).is_err() {
        panic_with(kavach_runtime_gpu::lost::stopped(items), 0);
    }
    // Each field's type once, then item by item: 4 million fields come
    // back in a few milliseconds, not twenty (benchmarks/gpu).
    let item = crate::flat::item_type(ty);
    let types: Vec<kavach_kir::Type> = (0..width)
        .map(|k| crate::flat::field_type(item, k))
        .collect();
    let bytes = &as_bytes(&words)[..n * width * 4];
    let slots = &mut crate::heap::slots_mut(list)[..n * width];
    for (fields, came) in slots
        .chunks_exact_mut(width)
        .zip(bytes.chunks_exact(4 * width))
    {
        for ((s, b), t) in fields.iter_mut().zip(came.as_chunks::<4>().0).zip(&types) {
            *s = slot(u32::from_le_bytes(*b), *t);
        }
    }
}

/// `list`'s items in GPU memory, out of the table, when only the table and
/// its caller hold it: whoever holds it now brings it back if it must
/// (and nothing lets go of it to make room). With whether they are only
/// there.
pub(super) fn take_alone(list: i64) -> Option<(kavach_runtime_gpu::Resident, bool)> {
    drop_lost(list, 0);
    if obj(list).rc != 2 || drawn(list) {
        return None;
    }
    flush(list);
    let kept = with(|kept| {
        let at = kept.iter().position(|k| k.list == list)?;
        Some(kept.remove(at))
    })?;
    release(kept.list);
    Some((whole(&kept), kept.stale))
}

/// Lets go of `list`'s items in GPU memory, which a `map` wrote over.
pub(super) fn forget(list: i64) {
    let kept = with(|kept| {
        let at = kept.iter().position(|k| k.list == list)?;
        Some(kept.remove(at))
    });
    if let Some(k) = kept {
        release(k.list);
    }
}
