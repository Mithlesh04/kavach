// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.tensor`'s operations on the GPU (spec 15.10, decisions 0254 and
//! 0255): the runtime side of `GpuTensor`, `matrix.gpu_id<T, U>(a, b,
//! plan)`, and `GpuTensorWhere`, `matrix.where_id<T>(mask, a, b, plan)`.
//! It runs the operation's kernel (`kavach_runtime_gpu::tensor`) when one
//! of its lists is in GPU memory, or with `KAVACH_GPU=on` or `check`, and
//! gives the result's list, only in GPU memory until the CPU reads it
//! (the compiler fetches it first, `compiler/passes/src/gpu_tensors.rs`);
//! or 0 (`none`) for the CPU to do it: another item type, a plan the GPU
//! doesn't take, no GPU, or a kernel that stopped, so the CPU panics with
//! its own message. With `check`, the GPU's numbers wait for the CPU's
//! (`GpuCheck`). Sums, means and variances of `Float32`s and the places
//! `argmin` and `argmax` give come back at once: the CPU rounds the
//! first, and no tensor operation on the GPU takes an `Int`.

use super::kept::{keep, resident};
use super::{PENDING, slot, with_kernel_bytes};
use crate::heap::{list_len_items_pub, obj, release, shape};
use crate::rt::type_of;
use crate::shapes::items_of;
use kavach_kir::{Shape, Type};
use kavach_runtime_gpu::tensor::{INFO_WORDS, Item, LANE_WORDS, MOST_DIMS};
use kavach_runtime_gpu::tensor::{kernel, may_stop, op_name};
use kavach_runtime_gpu::{Items, Resident};

#[path = "tensor_rounding.rs"]
mod rounding;

/// `matrix.gpu_id<T, U>(a, b, plan)`: the result's list, or 0.
pub(super) fn tensor(a: i64, b: i64, plan: i64, code: i64) -> i64 {
    let made = match shape(type_of(code)) {
        Shape::Optional(t) => on_gpu(&[a, b], &words_of(plan), *t),
        _ => None,
    };
    for l in [plan, a, b] {
        release(l);
    }
    made.unwrap_or(0)
}

/// `matrix.where_id<T>(mask, a, b, plan)`: the result's list, of `a`'s
/// type, or 0.
pub(super) fn picked(mask: i64, a: i64, b: i64, plan: i64) -> i64 {
    let made = on_gpu(&[mask, a, b], &words_of(plan), obj(a).ty());
    for l in [plan, mask, a, b] {
        release(l);
    }
    made.unwrap_or(0)
}

fn words_of(plan: i64) -> Vec<i64> {
    items_of(plan).iter().map(|s| *s as i64).collect()
}

/// The operation `plan` names on `lists`, giving a list of type
/// `list_ty`, on the GPU when it goes there.
fn on_gpu(lists: &[i64], plan: &[i64], list_ty: Type) -> Option<i64> {
    let mode = kavach_runtime_core::gpu_mode();
    let op = *plan.first()?;
    if mode == "off" {
        return None;
    }
    // The operand whose items the operation works on: `where`'s second.
    let main = lists[usize::from(op == 50)];
    let from = item_of(crate::flat::item_type(obj(main).ty()))?;
    let to = match shape(list_ty) {
        Shape::List(t) => item_of(*t)?,
        _ => return None,
    };
    let (wgsl, reads) = kernel(op, from, to)?;
    let lists = &lists[..reads];
    // Lists of 32-bit numbers and of `Bool`s only.
    let kinds: Vec<Type> = lists
        .iter()
        .map(|l| crate::flat::item_type(obj(*l).ty()))
        .collect();
    if kinds
        .iter()
        .any(|t| item_of(*t).is_none_or(|i| i == Item::I64))
    {
        return None;
    }
    let lens: Vec<usize> = lists.iter().map(|l| list_len_items_pub(*l)).collect();
    let (n, out_words) = sizes(op, to, &plan[1..], &lens)?;
    let mut on: Vec<Option<Resident>> = lists.iter().map(|l| resident(*l)).collect();
    let checking = mode == "check";
    if !(mode == "on" || checking || on.iter().any(Option::is_some)) {
        return None;
    }
    // Lists sent over stay there for the next operation.
    let sending: Vec<bool> = (0..reads)
        .map(|k| on[k].is_none() && !lists[..k].contains(&lists[k]) && !(op == 14 && k == 1))
        .collect();
    let mut info: Vec<u32> = plan[1..].iter().map(|v| *v as u32).collect();
    info.resize(INFO_WORDS - 2 - reads, 0);
    let mut sent: Vec<Vec<u8>> = (lists.iter().zip(&on).zip(&lens).zip(&kinds))
        .map(|(((l, r), len), t)| match r {
            Some(_) => Vec::new(),
            None => with_kernel_bytes(*l, *t, *len, <[u8]>::to_vec),
        })
        .collect();
    // `var` reads each lane's mean, worked out first.
    if op == 14 {
        let (data, means) = means(on[0].as_ref(), &sent[0], n, plan)?;
        (on[0], sent[1]) = (Some(data), means);
    }
    let zeros = vec![0u8; out_words * 4];
    let mut items: Vec<Items> = (on.iter().zip(&sent))
        .map(|(r, bytes)| match r {
            Some(r) => Items::Resident(r),
            None => Items::Bytes(bytes),
        })
        .collect();
    items.push(Items::Bytes(&zeros));
    let late = !may_stop(op, from, to);
    let held = kavach_runtime_gpu::run(&wgsl, n, &items, &info, late).ok()?;
    drop(items);
    for (k, l) in lists.iter().enumerate() {
        if sending[k] {
            keep(*l, held[k].clone(), false);
        }
    }
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!("kavach: a tensor's `{}` ran on the GPU", op_name(op));
    }
    let result = &held[reads];
    let word = crate::flat::item_type(list_ty);
    if matches!(op, 10 | 13 | 14) && from == Item::F32 {
        let by = match op {
            10 => 1,
            13 => plan[2],
            _ => plan[2] - plan[4],
        };
        return rounding::rounded(result, n, list_ty, by, checking);
    }
    if checking || to == Item::I64 {
        let mut words = vec![0u8; out_words * 4];
        kavach_runtime_gpu::read(result, &mut words).ok()?;
        let step = if to == Item::I64 { 8 } else { 4 };
        let slots: Vec<u64> = (words.chunks_exact(step))
            .map(|b| slot(u32::from_le_bytes([b[0], b[1], b[2], b[3]]), word))
            .collect();
        if checking {
            PENDING.with(|p| p.borrow_mut().push_back((slots, word, 1)));
            return None;
        }
        return Some(crate::heap::alloc_slots(list_ty, 0, slots));
    }
    let size = crate::flat::item_size(list_ty);
    let made = crate::heap::new_list_raw(list_ty, 0, vec![0; (n * size).div_ceil(8)], n);
    keep(made, result.clone(), true);
    Some(made)
}

/// The GPU's item type for list items of type `t`.
fn item_of(t: Type) -> Option<Item> {
    match t {
        Type::F32 => Some(Item::F32),
        Type::I32 => Some(Item::I32),
        Type::U32 => Some(Item::U32),
        Type::Bool => Some(Item::Bool),
        Type::I64 => Some(Item::I64),
        _ => None,
    }
}

/// How many threads operation `op` runs and how many words its result
/// takes, for lists of `lens` items, when `plan` fits them; `None` for a
/// plan the GPU doesn't take, so no thread reads past a list.
fn sizes(op: i64, to: Item, plan: &[i64], lens: &[usize]) -> Option<(usize, usize)> {
    let p: Vec<usize> = (plan.iter())
        .map(|v| u32::try_from(*v).ok().map(|v| v as usize))
        .collect::<Option<_>>()?;
    let product = |xs: &[usize]| xs.iter().try_fold(1usize, |acc, x| acc.checked_mul(*x));
    let (n, out) = match (op, &p[..]) {
        (1..=5 | 40..=47 | 50, [d, rest @ ..])
            if *d <= MOST_DIMS && rest.len() == (lens.len() + 1) * d =>
        {
            let out = &rest[..*d];
            let n = product(out)?;
            for (k, len) in lens.iter().enumerate() {
                let steps = &rest[(k + 1) * d..(k + 2) * d];
                let far = (out.iter().zip(steps)).try_fold(0usize, |acc, (s, st)| {
                    acc.checked_add(s.checked_sub(1)?.checked_mul(*st)?)
                })?;
                if far >= *len {
                    return None;
                }
            }
            (n, n)
        }
        (6 | 48 | 52, []) => (lens[0], lens[0]),
        (51, []) if lens[1] == 2 => (lens[0], lens[0]),
        (30, [batch, rows, cols]) if product(&[*batch, *rows, *cols])? == lens[0] => {
            (lens[0], lens[0])
        }
        (10..=16, [outer, len, inner, rest @ ..])
            if *len > 0 && product(&[*outer, *len, *inner])? == lens[0] =>
        {
            let n = outer.checked_mul(*inner)?;
            // `var` divides by more than 0.
            if op == 14 && !rest.first().is_some_and(|c| c < len) {
                return None;
            }
            let words = match (op, to) {
                (15 | 16, _) => 2,
                (10 | 13 | 14, Item::F32) => LANE_WORDS,
                _ => 1,
            };
            (n, n.checked_mul(words)?)
        }
        (20, [m, k, q])
            if *k > 0 && product(&[*m, *k])? == lens[0] && product(&[*k, *q])? == lens[1] =>
        {
            let n = m.checked_mul(*q)?;
            (n, n)
        }
        _ => return None,
    };
    (n > 0 && out <= u32::MAX as usize).then_some((n, out))
}

/// Each lane's mean of the `Float32`s `data` (in GPU memory, or else
/// `bytes`) by `plan`, `var`'s, worked out on the GPU and rounded once:
/// the data there, and the means' words.
fn means(
    data: Option<&Resident>,
    bytes: &[u8],
    n: usize,
    plan: &[i64],
) -> Option<(Resident, Vec<u8>)> {
    let (wgsl, _) = kernel(13, Item::F32, Item::F32)?;
    let parts = vec![0u8; n * LANE_WORDS * 4];
    let data = data.map_or(Items::Bytes(bytes), Items::Resident);
    let mut info: Vec<u32> = plan[1..4].iter().map(|v| *v as u32).collect();
    info.resize(INFO_WORDS - 3, 0);
    let held =
        kavach_runtime_gpu::run(&wgsl, n, &[data, Items::Bytes(&parts)], &info, false).ok()?;
    let means = rounding::means(&held[1], n, plan[2])?;
    Some((held[0].clone(), means))
}
