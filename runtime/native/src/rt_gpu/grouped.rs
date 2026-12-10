// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Reductions per key on the GPU (spec 15.5, decisions 0240 and 0241):
//! the runtime side of `GpuGroupSum`, and the table every such kernel
//! fills (`compiler/backend/wgsl/src/grouped.rs` says its form), read
//! here; `keyed.rs` makes counts and first rows from it. Like `sum`, they
//! run only on rows already in GPU memory (unless `KAVACH_GPU=on`). A
//! sum per key gives the dict, keys in the order first seen; or 0 for
//! the CPU to work it out. The CPU also does a whole-number sum one of
//! whose parts leaves its type, so a real overflow panics at the right
//! item.

use super::{captures_of, fetch, message, resident, slot, with_kernel_bytes};
use crate::heap::{obj, release, shape, with_str};
use crate::rt::{panic_with, type_of};
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::math::exact::ExactSum;
use kavach_runtime_gpu::{GpuError, Items, float_keys, slot_words, sums_per_key};

/// The 16-bit pieces of each part of a `Float32` sum.
const LIMBS: usize = 18;

/// The table a kernel of keys filled: its words, and each slot's width.
pub(super) struct Table {
    words: Vec<u32>,
    stride: usize,
    float_keys: bool,
}

impl Table {
    /// Each key's first place, its word and its slot's words after the
    /// first two, in the order first seen. A `Float32` key of `0.0`
    /// whose first item was `-0.0` is `-0.0`.
    pub(super) fn keys(&self) -> Vec<(u32, u32, &[u32])> {
        let mut found = Vec::new();
        for (s, slot) in self.words.chunks_exact(self.stride).enumerate() {
            let key = match (s, slot[0]) {
                (_, 0) => continue,
                (0, _) => u32::MAX,
                (_, k) => k - 1,
            };
            let last = slot[self.stride - 1];
            let key = match self.float_keys && key == 0 && last == slot[1] {
                true => 0x8000_0000,
                false => key,
            };
            found.push((!slot[1], key, &slot[2..]));
        }
        found.sort_unstable_by_key(|f| f.0);
        found
    }
}

/// The CPU does the call: it reads `list`'s rows, and lets go of it.
pub(super) fn cpu(list: i64, line: i32) -> i64 {
    fetch(list, line);
    release(list);
    0
}

/// The kernel `text` run over `list` with `closures`, or `None` for the
/// CPU to do the call: no kernel, the list not in GPU memory, no GPU,
/// or a key that found no slot. Lets go of `closures` and `text`;
/// `list` stays the caller's. A kernel's panic is the CPU's.
pub(super) fn table_of(list: i64, closures: i64, text: i64, line: i32) -> Option<Table> {
    let kernel = with_str(text, str::to_string);
    release(text);
    let n = crate::heap::list_len_items_pub(list);
    let mode = kavach_runtime_core::gpu_mode();
    let on_gpu = resident(list);
    let wanted = !kernel.is_empty()
        && n > 0
        && !matches!(mode.as_str(), "off" | "check")
        && (on_gpu.is_some() || mode == "on");
    // `unique()` has no closure: 0.
    let captures = match wanted && closures != 0 {
        true => captures_of(closures),
        false => Vec::new(),
    };
    if closures != 0 {
        release(closures);
    }
    let stride = slot_words(&kernel).filter(|_| wanted)?;
    let item = match shape(obj(list).ty()) {
        Shape::List(t) => *t,
        _ => Type::Unit,
    };
    let res = match &on_gpu {
        Some(r) => sums_per_key(
            &kernel,
            Items::Resident(r),
            (n, r.bytes() / 4 / n),
            &captures,
        ),
        None => with_kernel_bytes(list, item, n, |b| {
            sums_per_key(&kernel, Items::Bytes(b), (n, b.len() / 4 / n), &captures)
        }),
    };
    // It waited for the GPU: an earlier `map` that didn't is done too.
    super::finish_late();
    match res {
        Ok(words) => Some(Table {
            words,
            stride,
            float_keys: float_keys(&kernel),
        }),
        // Code 2: a key found no slot; the CPU does it.
        Err(GpuError::Unavailable | GpuError::Stopped { code: 2, .. }) => None,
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

/// The dict type of a GPU op's result, code `code` (an optional dict),
/// and its key's and value's types.
pub(super) fn dict_type(code: i64) -> Option<(Type, Type, Type)> {
    let map_ty = match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => type_of(code),
    };
    match shape(map_ty) {
        Shape::Map(k, v) => Some((map_ty, *k, *v)),
        _ => None,
    }
}

/// A new dict of type `map_ty` with `pairs` of key words and value slots,
/// in their order.
pub(super) fn dict_of(map_ty: Type, key_ty: Type, pairs: Vec<(u32, u64)>) -> i64 {
    let mut map = crate::rt_maps::kv_map_new(crate::rt::type_code(map_ty));
    for (k, v) in pairs {
        let k = slot(k, key_ty) as i64;
        map = crate::rt_maps::map_or_shared(RtOp::MapInsert, map, k, v as i64, 0, 0);
    }
    map
}

pub(super) fn group_sum(list: i64, closures: i64, text: i64, code: i64, line: i32) -> i64 {
    let Some((map_ty, key_ty, sum_ty)) = dict_type(code) else {
        release(closures);
        release(text);
        return cpu(list, line);
    };
    let Some(table) = table_of(list, closures, text, line) else {
        return cpu(list, line);
    };
    let mut pairs = Vec::new();
    for (_, k, w) in table.keys() {
        let value = match sum_ty {
            Type::F32 => float_sum(w).to_bits(),
            _ => match whole_sum(w, sum_ty == Type::I32) {
                Some(v) => v,
                None => return cpu(list, line),
            },
        };
        pairs.push((k, slot(value, sum_ty)));
    }
    release(list);
    dict_of(map_ty, key_ty, pairs)
}

/// A 64-bit count: its low word, then its high one.
fn count(w: &[u32]) -> u64 {
    u64::from(w[0]) | u64::from(w[1]) << 32
}

/// The sum of the part above zero and the part below, when neither
/// leaves the type: then no running sum, in any order, does.
fn whole_sum(w: &[u32], signed: bool) -> Option<u32> {
    let (above, below) = (count(&w[0..2]), count(&w[2..4]));
    let (most, least) = match signed {
        true => (i32::MAX as u64, 1u64 << 31),
        false => (u64::from(u32::MAX), 0),
    };
    (above <= most && below <= least).then(|| (above as i64 - below as i64) as u32)
}

/// The exact sum of a `Float32` slot, rounded once as the CPU's is: its
/// flags and pieces fed into the same `ExactSum` as exact `Float`s.
pub(super) fn float_sum(w: &[u32]) -> f32 {
    let mut sum = ExactSum::compact();
    let flags = w[0];
    for (bit, x) in [(1, f64::NAN), (2, f64::INFINITY), (4, f64::NEG_INFINITY)] {
        if flags & bit != 0 {
            sum.add(x);
        }
    }
    // A value other than `-0.0` makes the sum of zeros `0.0`.
    sum.add(if flags & 8 != 0 { 0.0 } else { -0.0 });
    for k in 0..LIMBS {
        let at = 16 * k as i32 - 149;
        for (part, sign) in [(1 + 2 * k, 1.0), (1 + 2 * (LIMBS + k), -1.0)] {
            let c = count(&w[part..part + 2]);
            for (half, shift) in [(c & 0xffff_ffff, 0), (c >> 32, 32)] {
                if half != 0 {
                    sum.add(sign * half as f64 * power_of_two(at + shift));
                }
            }
        }
    }
    sum.value32()
}

/// `2^e`, for `e` in the range of normal `Float`s.
fn power_of_two(e: i32) -> f64 {
    f64::from_bits(((1023 + e) as u64) << 52)
}

#[cfg(test)]
mod tests {
    use super::{float_sum, whole_sum};

    /// A `Float32` slot's words from its values, as the kernel adds them.
    fn slot_of(values: &[f32]) -> Vec<u32> {
        let mut w = vec![0u32; 1 + 4 * super::LIMBS];
        for v in values {
            let b = v.to_bits();
            let (e, m) = ((b >> 23) & 0xff, b & 0x7f_ffff);
            if e == 0xff {
                w[0] |= if m != 0 {
                    1
                } else if b >> 31 != 0 {
                    4
                } else {
                    2
                };
                continue;
            }
            if b != 0x8000_0000 {
                w[0] |= 8;
            }
            if b & 0x7fff_ffff == 0 {
                continue;
            }
            let (mant, p) = if e == 0 {
                (m, 0)
            } else {
                (m | 0x80_0000, e - 1)
            };
            let shifted = u64::from(mant) << (p % 16);
            let base = 1 + if b >> 31 != 0 { 2 * super::LIMBS } else { 0 };
            for j in 0..3 {
                let piece = (shifted >> (16 * j)) & 0xffff;
                let at = base + 2 * (p as usize / 16 + j);
                let c = super::count(&w[at..at + 2]) + piece;
                w[at] = c as u32;
                w[at + 1] = (c >> 32) as u32;
            }
        }
        w
    }

    #[test]
    fn float_sums_round_once_as_the_cpus_do() {
        let cases: [&[f32]; 6] = [
            &[0.1, 0.2, 0.3],
            &[1e30, 1.0, -1e30],
            &[-0.0, -0.0],
            &[-0.0, 0.0],
            &[f32::MAX, f32::MAX],
            &[1e-45, 3.5, -2.25, f32::MIN_POSITIVE],
        ];
        for values in cases {
            let mut cpu = kavach_runtime_core::math::exact::ExactSum::compact();
            values.iter().for_each(|v| cpu.add(f64::from(*v)));
            assert_eq!(
                float_sum(&slot_of(values)).to_bits(),
                cpu.value32().to_bits(),
                "{values:?}"
            );
        }
        assert!(float_sum(&slot_of(&[1.0, f32::NAN])).is_nan());
        assert!(float_sum(&slot_of(&[f32::INFINITY, f32::NEG_INFINITY])).is_nan());
    }

    #[test]
    fn whole_sums_go_to_the_cpu_when_a_part_leaves_the_type() {
        // 7 above zero, 3 below.
        assert_eq!(whole_sum(&[7, 0, 3, 0], true), Some(4));
        assert_eq!(whole_sum(&[0, 0, 1 << 31, 0], true), Some(i32::MIN as u32));
        assert_eq!(whole_sum(&[1 << 31, 0, 1, 0], true), None);
        assert_eq!(whole_sum(&[u32::MAX, 0, 0, 0], false), Some(u32::MAX));
        assert_eq!(whole_sum(&[0, 1, 0, 0], false), None);
    }
}
