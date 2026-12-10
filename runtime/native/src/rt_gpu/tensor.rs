// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.tensor`'s operations on the GPU (spec 15.10, decision 0254): the
//! runtime side of `GpuTensor`, `matrix.gpu_id<T>(a, b, plan)`. It runs
//! the operation's kernel (`kavach_runtime_gpu::tensor`) when one of its
//! lists is in GPU memory, or with `KAVACH_GPU=on` or `check`, and gives
//! the result's list, kept there and brought back; or 0 (`none`) for the
//! CPU to do it: another item type, a plan the GPU doesn't take, no GPU,
//! or a kernel that stopped, so the CPU panics with its own message.
//! With `check`, the GPU's numbers wait for the CPU's (`GpuCheck`).

use super::kept::{bring_back, keep, resident};
use super::{PENDING, as_bytes, as_bytes_mut, slot};
use crate::heap::{list_len_items_pub, release, shape};
use crate::rt::type_of;
use crate::shapes::items_of;
use kavach_kir::{Shape, Type};
use kavach_runtime_gpu::tensor::{INFO_WORDS, Item, LANE_WORDS, MOST_DIMS, kernel, op_name};
use kavach_runtime_gpu::{Items, Resident};

/// `matrix.gpu_id<T>(a, b, plan)`: the result's list, or 0.
pub(super) fn tensor(a: i64, b: i64, plan: i64, code: i64) -> i64 {
    let words: Vec<i64> = items_of(plan).iter().map(|s| *s as i64).collect();
    release(plan);
    let made = on_gpu(a, b, &words, code).unwrap_or(0);
    release(a);
    release(b);
    made
}

/// The operation `plan` names, on the GPU when it goes there.
fn on_gpu(a: i64, b: i64, plan: &[i64], code: i64) -> Option<i64> {
    let list_ty = match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => return None,
    };
    let (word, item) = match shape(list_ty) {
        Shape::List(t) => (*t, item_of(*t)?),
        _ => return None,
    };
    let mode = kavach_runtime_core::gpu_mode();
    let op = *plan.first()?;
    if mode == "off" {
        return None;
    }
    let (wgsl, reads) = kernel(op, item)?;
    let lists = &[a, b][..reads];
    // Packed lists of 32-bit numbers only: their words are the kernel's.
    if (lists.iter()).any(|l| crate::flat::item_size(crate::heap::obj(*l).ty()) != 4) {
        return None;
    }
    let lens: Vec<usize> = lists.iter().map(|l| list_len_items_pub(*l)).collect();
    let (n, out_words) = sizes(op, item, &plan[1..], &lens)?;
    let on: Vec<Option<Resident>> = lists.iter().map(|l| resident(*l)).collect();
    let checking = mode == "check";
    if !(mode == "on" || checking || on.iter().any(Option::is_some)) {
        return None;
    }
    let mut info: Vec<u32> = plan[1..].iter().map(|v| *v as u32).collect();
    info.resize(INFO_WORDS - 2 - reads, 0);
    let zeros = vec![0u8; out_words * 4];
    let mut items: Vec<Items> = (lists.iter().zip(&on).zip(&lens))
        .map(|((l, r), len)| match r {
            Some(r) => Items::Resident(r),
            None => Items::Bytes(&as_bytes(crate::heap::slots(*l))[..len * 4]),
        })
        .collect();
    items.push(Items::Bytes(&zeros));
    let held = kavach_runtime_gpu::run(&wgsl, n, &items, &info, false).ok()?;
    drop(items);
    // Lists sent over stay there for the next operation.
    for (k, l) in lists.iter().enumerate() {
        if on[k].is_none() && !lists[..k].contains(l) {
            keep(*l, held[k].clone(), false);
        }
    }
    if std::env::var_os("KAVACH_PAR_LOG").is_some() {
        eprintln!("kavach: a tensor's `{}` ran on the GPU", op_name(op));
    }
    let result = &held[reads];
    if op == 10 && item == Item::F32 {
        return Some(rounded(result, n, list_ty, checking));
    }
    if checking {
        let mut words = vec![0u8; n * 4];
        kavach_runtime_gpu::read(result, &mut words).ok()?;
        let slots = (words.chunks_exact(4))
            .map(|b| slot(u32::from_le_bytes(b.try_into().unwrap_or_default()), word))
            .collect();
        PENDING.with(|p| p.borrow_mut().push_back((slots, word, 1)));
        return None;
    }
    let made = crate::heap::new_list_raw(list_ty, 0, vec![0; n.div_ceil(2)], n);
    bring_back(made, result);
    keep(made, result.clone(), false);
    Some(made)
}

/// The GPU's item type for list items of type `t`.
fn item_of(t: Type) -> Option<Item> {
    match t {
        Type::F32 => Some(Item::F32),
        Type::I32 => Some(Item::I32),
        Type::U32 => Some(Item::U32),
        _ => None,
    }
}

/// How many threads operation `op` runs and how many words its result
/// takes, for lists of `lens` items, when `plan` fits them; `None` for a
/// plan the GPU doesn't take, so no thread reads past a list.
fn sizes(op: i64, item: Item, plan: &[i64], lens: &[usize]) -> Option<(usize, usize)> {
    let p: Vec<usize> = (plan.iter())
        .map(|v| u32::try_from(*v).ok().map(|v| v as usize))
        .collect::<Option<_>>()?;
    let product = |xs: &[usize]| xs.iter().try_fold(1usize, |acc, x| acc.checked_mul(*x));
    let (n, out) = match (op, &p[..]) {
        (1..=5, [d, rest @ ..]) if *d <= MOST_DIMS && rest.len() == 3 * d => {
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
        (6, []) => (lens[0], lens[0]),
        (30, [batch, rows, cols]) if product(&[*batch, *rows, *cols])? == lens[0] => {
            (lens[0], lens[0])
        }
        (10..=12, [outer, len, inner]) if *len > 0 && product(&p)? == lens[0] => {
            let n = outer.checked_mul(*inner)?;
            let wide = op == 10 && item == Item::F32;
            (n, if wide { n.checked_mul(LANE_WORDS)? } else { n })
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

/// The list of `n` `Float32` sums along an axis, each lane's exact parts
/// in `parts` rounded once on the CPU (spec 15.10); with `checking`,
/// they wait for the CPU's, and 0 comes back.
fn rounded(parts: &Resident, n: usize, list_ty: Type, checking: bool) -> i64 {
    let mut bytes = vec![0u8; n * LANE_WORDS * 4];
    if kavach_runtime_gpu::read(parts, &mut bytes).is_err() {
        return 0;
    }
    let words: Vec<u32> = (bytes.chunks_exact(4))
        .map(|b| u32::from_le_bytes(b.try_into().unwrap_or_default()))
        .collect();
    let sums: Vec<f32> = (words.chunks_exact(LANE_WORDS))
        .map(super::grouped::float_sum)
        .collect();
    if checking {
        let slots = sums.iter().map(|s| slot(s.to_bits(), Type::F32)).collect();
        PENDING.with(|p| p.borrow_mut().push_back((slots, Type::F32, 1)));
        return 0;
    }
    let mut packed = vec![0u64; n.div_ceil(2)];
    let out = as_bytes_mut(&mut packed);
    for (k, s) in sums.iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&s.to_le_bytes());
    }
    crate::heap::new_list_raw(list_ty, 0, packed, n)
}
