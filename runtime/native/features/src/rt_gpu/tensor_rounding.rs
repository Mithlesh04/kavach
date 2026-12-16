// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Float32` sums, means and variances along an axis on the GPU (spec
//! 15.10): each lane's exact parts, which the kernel added, divided by
//! the lane's count and rounded once here, as `std.tensor.exact`'s
//! `rounded` does on the CPU (spec 14.33), so the bits are the CPU's.

use super::super::{PENDING, as_bytes_mut, slot};
use kavach_kir::Type;
use kavach_runtime_gpu::Resident;
use kavach_runtime_gpu::tensor::LANE_WORDS;

/// The 16-bit pieces each sign of a lane counts (`grouped.rs`'s too).
const LIMBS: usize = 18;

/// The 64-bit limbs of a lane's sum: 64 bits below 2^-149, for the
/// division, up to past the largest count of the largest piece.
const WIDE: usize = 8;

/// The list of `n` lanes' values, each lane's exact parts in `parts`
/// divided by `by` and rounded once; with `checking`, they wait for the
/// CPU's, and `None` comes back.
pub(super) fn rounded(
    parts: &Resident,
    n: usize,
    list_ty: Type,
    by: i64,
    checking: bool,
) -> Option<i64> {
    let mut bytes = vec![0u8; n * LANE_WORDS * 4];
    kavach_runtime_gpu::read(parts, &mut bytes).ok()?;
    let words: Vec<u32> = (bytes.as_chunks::<4>().0.iter())
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    let values: Vec<f32> = (words.as_chunks::<LANE_WORDS>().0.iter())
        .map(|lane| divided(lane, u64::try_from(by).unwrap_or(1).max(1)))
        .collect();
    if checking {
        let slots = values
            .iter()
            .map(|s| slot(s.to_bits(), Type::F32))
            .collect();
        PENDING.with(|p| p.borrow_mut().push_back((slots, Type::F32, 1)));
        return None;
    }
    let mut packed = vec![0u64; n.div_ceil(2)];
    let out = as_bytes_mut(&mut packed);
    for (k, v) in values.iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    Some(crate::heap::new_list_raw(list_ty, 0, packed, n))
}

/// The words of `n` lanes' means, each lane's `len` numbers' exact parts
/// in `parts` rounded once.
pub(super) fn means(parts: &Resident, n: usize, len: i64) -> Option<Vec<u8>> {
    let mut bytes = vec![0u8; n * LANE_WORDS * 4];
    kavach_runtime_gpu::read(parts, &mut bytes).ok()?;
    let by = u64::try_from(len).ok()?.max(1);
    Some(
        (bytes.as_chunks::<{ LANE_WORDS * 4 }>().0.iter())
            .flat_map(|lane| {
                let words: Vec<u32> = (lane.as_chunks::<4>().0.iter())
                    .map(|b| u32::from_le_bytes(*b))
                    .collect();
                divided(&words, by).to_le_bytes()
            })
            .collect(),
    )
}

/// A lane's exact sum, from its words `w` (flags, then the counts above
/// zero and below), divided by `by` and rounded once to a `Float32`, ties
/// to even.
pub(super) fn divided(w: &[u32], by: u64) -> f32 {
    let flags = w[0];
    let (nan, up, down) = (flags & 1 != 0, flags & 2 != 0, flags & 4 != 0);
    if nan || (up && down) {
        return f32::NAN;
    }
    if up || down {
        return if up { f32::INFINITY } else { f32::NEG_INFINITY };
    }
    // Whole units of 2^-149, shifted up 64 bits.
    let (mut above, mut below) = ([0u64; WIDE], [0u64; WIDE]);
    for k in 0..LIMBS {
        add_at(&mut above, count(&w[1 + 2 * k..]), 64 + 16 * k);
        add_at(&mut below, count(&w[1 + 2 * (LIMBS + k)..]), 64 + 16 * k);
    }
    let negative = (above.iter().rev()).lt(below.iter().rev());
    let mut q = if negative {
        minus(&below, &above)
    } else {
        minus(&above, &below)
    };
    let mut rest: u128 = 0;
    for limb in q.iter_mut().rev() {
        let now = (rest << 64) | u128::from(*limb);
        *limb = (now / u128::from(by)) as u64;
        rest = now % u128::from(by);
    }
    let Some(top) = (0..WIDE * 64).rev().find(|b| bit(&q, *b)) else {
        // Only `-0.0`s give `-0.0`.
        return if flags & 8 == 0 { -0.0 } else { 0.0 };
    };
    // The lowest bit kept: 24 below the top, but none below 2^-149.
    let low = top.saturating_sub(23).max(64);
    let mut mant: u64 = (low..=top)
        .rev()
        .fold(0, |m, b| m * 2 + u64::from(bit(&q, b)));
    let sticky = rest != 0 || (0..low.saturating_sub(1)).any(|b| bit(&q, b));
    if low > 0 && bit(&q, low - 1) && (sticky || mant % 2 == 1) {
        mant += 1;
    }
    let e = low as i32 - 64 - 149;
    let value = (mant as f64 * f64::from_bits(((1023 + e) as u64) << 52)) as f32;
    if negative { -value } else { value }
}

/// The 64-bit count at `w[0]`, low word first.
fn count(w: &[u32]) -> u64 {
    u64::from(w[0]) | u64::from(w[1]) << 32
}

/// Adds `x << shift` into `limbs`.
fn add_at(limbs: &mut [u64; WIDE], x: u64, shift: usize) {
    let (at, off) = (shift / 64, shift % 64);
    let parts = [x << off, if off == 0 { 0 } else { x >> (64 - off) }];
    for (k, part) in parts.into_iter().enumerate() {
        let mut carry = part;
        for limb in &mut limbs[at + k..] {
            let (sum, over) = limb.overflowing_add(carry);
            *limb = sum;
            carry = u64::from(over);
            if carry == 0 {
                break;
            }
        }
    }
}

/// `a - b`, where `a` is the larger.
fn minus(a: &[u64; WIDE], b: &[u64; WIDE]) -> [u64; WIDE] {
    let mut out = [0u64; WIDE];
    let mut borrow = 0u64;
    for k in 0..WIDE {
        let (d, o1) = a[k].overflowing_sub(b[k]);
        let (d, o2) = d.overflowing_sub(borrow);
        out[k] = d;
        borrow = u64::from(o1 || o2);
    }
    out
}

fn bit(limbs: &[u64; WIDE], b: usize) -> bool {
    (limbs[b / 64] >> (b % 64)) & 1 == 1
}

#[cfg(test)]
mod tests {
    use super::{LIMBS, divided};

    /// A lane's words from its values, as the kernel adds them.
    fn lane(values: &[f32]) -> Vec<u32> {
        let mut w = vec![0u32; 1 + 4 * LIMBS];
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
            let base = 1 + if b >> 31 != 0 { 2 * LIMBS } else { 0 } + 2 * (p / 16) as usize;
            for k in 0..3 {
                let piece = (shifted >> (16 * k)) & 0xffff;
                let at = base + 2 * k;
                let c = (u64::from(w[at]) | u64::from(w[at + 1]) << 32) + piece;
                (w[at], w[at + 1]) = (c as u32, (c >> 32) as u32);
            }
        }
        w
    }

    #[test]
    fn sums_divided_round_once_as_the_cpus_do() {
        let sums: [&[f32]; 5] = [
            &[0.1, 0.2, 0.3],
            &[1e30, 1.0, -1e30],
            &[f32::MAX, f32::MAX],
            &[1e-45, 3.5, -2.25, f32::MIN_POSITIVE],
            &[-7.5, 2.0],
        ];
        for values in sums {
            let mut cpu = kavach_runtime_core::math::exact::ExactSum::compact();
            values.iter().for_each(|v| cpu.add(f64::from(*v)));
            assert_eq!(divided(&lane(values), 1).to_bits(), cpu.value32().to_bits());
        }
        // Means: exact quotients, and one that rounds.
        assert_eq!(divided(&lane(&[1.0, 2.0]), 2), 1.5);
        assert_eq!(divided(&lane(&[1.0, 1.0, 2.0]), 3), (4.0f64 / 3.0) as f32);
        assert_eq!(
            divided(&lane(&[-1.0, -2.0, -4.0]), 3),
            (-7.0f64 / 3.0) as f32
        );
        assert_eq!(
            divided(&lane(&[1e-45, 0.0]), 2),
            0.0,
            "half the least, to even"
        );
        assert_eq!(
            divided(&lane(&[4e-45, 0.0]), 2),
            3e-45,
            "1.5 of the least, to even"
        );
        // Zeros keep the CPU's sign.
        assert!(divided(&lane(&[-0.0, -0.0]), 2).is_sign_negative());
        assert!(divided(&lane(&[1.0, -1.0]), 2).is_sign_positive());
        assert!(divided(&lane(&[1.0, f32::NAN]), 2).is_nan());
        assert_eq!(divided(&lane(&[f32::INFINITY, 1.0]), 2), f32::INFINITY);
    }
}
