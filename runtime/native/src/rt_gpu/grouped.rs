// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A sum per key on the GPU (spec 15.5, decision 0240): the runtime side
//! of `GpuGroupSum`. Like `sum`, it runs only on rows already in GPU
//! memory (unless `KAVACH_GPU=on`). It gives the dict, made here from
//! the table the kernel filled (`compiler/backend/wgsl/src/grouped.rs`
//! says its form), keys in the order first seen; or 0 for the CPU to
//! work it out. The CPU also does a whole-number sum one of whose parts
//! leaves its type, so a real overflow panics at the right item.

use super::{captures_of, fetch, message, resident, slot, with_kernel_bytes};
use crate::heap::{obj, release, shape, with_str};
use crate::rt::{panic_with, type_of};
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::math::exact::ExactSum;
use kavach_runtime_gpu::{GpuError, Items, slot_words, sums_per_key};

/// The 16-bit pieces of each part of a `Float32` sum.
const LIMBS: usize = 18;

pub(super) fn group_sum(list: i64, closures: i64, text: i64, code: i64, line: i32) -> i64 {
    let kernel = with_str(text, str::to_string);
    release(text);
    let n = crate::heap::list_len_items_pub(list);
    let mode = kavach_runtime_core::gpu_mode();
    let on_gpu = resident(list);
    let wanted = !kernel.is_empty()
        && n > 0
        && !matches!(mode.as_str(), "off" | "check")
        && (on_gpu.is_some() || mode == "on");
    let captures = if wanted {
        captures_of(closures)
    } else {
        Vec::new()
    };
    release(closures);
    // The CPU reads the rows unless the GPU gives the dict.
    let cpu = |list: i64| {
        fetch(list, line);
        release(list);
        0
    };
    let map_ty = match shape(type_of(code)) {
        Shape::Optional(t) => *t,
        _ => type_of(code),
    };
    let (Shape::Map(key_ty, sum_ty), true, Some(stride)) =
        (shape(map_ty), wanted, slot_words(&kernel))
    else {
        return cpu(list);
    };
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
        Ok(table) => match sums(&table, stride, *sum_ty) {
            Some(pairs) => {
                release(list);
                let mut map = crate::rt_maps::kv_map_new(crate::rt::type_code(map_ty));
                for (k, v) in pairs {
                    let (k, v) = (slot(k, *key_ty) as i64, slot(v, *sum_ty) as i64);
                    map = crate::rt_maps::map_or_shared(RtOp::MapInsert, map, k, v, 0, 0);
                }
                map
            }
            None => cpu(list),
        },
        // Code 2: a key found no slot; the CPU does it.
        Err(GpuError::Unavailable | GpuError::Stopped { code: 2, .. }) => cpu(list),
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

/// Each key's word and its sum's word, in the order first seen, from the
/// kernel's table of `stride`-word slots; `None` when a whole-number sum
/// must be added on the CPU.
fn sums(table: &[u32], stride: usize, sum_ty: Type) -> Option<Vec<(u32, u32)>> {
    let mut found = Vec::new();
    for (s, slot) in table.chunks_exact(stride).enumerate() {
        let key = match (s, slot[0]) {
            (_, 0) => continue,
            (0, _) => u32::MAX,
            (_, k) => k - 1,
        };
        let value = match sum_ty {
            Type::F32 => float_sum(&slot[2..]).to_bits(),
            _ => whole_sum(&slot[2..], sum_ty == Type::I32)?,
        };
        found.push((!slot[1], key, value));
    }
    found.sort_unstable_by_key(|f| f.0);
    Some(found.into_iter().map(|(_, k, v)| (k, v)).collect())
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
fn float_sum(w: &[u32]) -> f32 {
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
