// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The resampler (spec 14.27): a sound at another rate than the device's
//! is played at the device's rate through a windowed sinc of 16 frames
//! around where the voice is. The weights are a table made once, before
//! the mixer's first period, for 128 places between two frames; a place
//! between two of them blends their weights. Nothing here allocates.

use std::f64::consts::PI;
use std::sync::OnceLock;

/// Frames on each side of the place played.
pub(crate) const HALF: usize = 8;

/// Frames the filter reads: frame `k - (HALF - 1) + j` for tap `j`, where
/// the place is between frames `k` and `k + 1`.
pub(crate) const TAPS: usize = 2 * HALF;

/// Places between two frames with weights of their own.
const PHASES: usize = 128;

/// Where the filter cuts, as a part of half the sound's rate: what is
/// above is the alias a rate change would make.
const CUTOFF: f64 = 0.9;

/// The Kaiser window's shape: about 63 dB between what passes and what
/// is cut.
const BETA: f64 = 6.0;

type Table = [[f32; TAPS]; PHASES + 1];

fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(make)
}

/// Makes the table now, off the real-time thread.
pub(crate) fn warm() {
    table();
}

/// The modified Bessel function of the first kind, order 0, by its
/// series: the Kaiser window's.
fn bessel0(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..40 {
        term *= (x / (2.0 * f64::from(k))).powi(2);
        sum += term;
    }
    sum
}

/// The weights of every phase, each row adding up to 1 so a steady
/// sound stays as loud.
fn make() -> Table {
    let mut t = [[0.0f32; TAPS]; PHASES + 1];
    for (p, row) in t.iter_mut().enumerate() {
        let frac = p as f64 / PHASES as f64;
        let mut weights = [0.0f64; TAPS];
        for (j, w) in weights.iter_mut().enumerate() {
            // How far tap `j`'s frame is from the place played.
            let d = j as f64 - (HALF as f64 - 1.0) - frac;
            let x = CUTOFF * d;
            let sinc = if x.abs() < 1e-12 {
                1.0
            } else {
                (PI * x).sin() / (PI * x)
            };
            let r = d / HALF as f64;
            let window = if r.abs() >= 1.0 {
                0.0
            } else {
                bessel0(BETA * (1.0 - r * r).sqrt()) / bessel0(BETA)
            };
            *w = sinc * window;
        }
        let sum: f64 = weights.iter().sum();
        for (out, w) in row.iter_mut().zip(weights) {
            *out = (w / sum) as f32;
        }
    }
    t
}

/// The weight of each tap at place `t` (0 to 1) between frames `k` and
/// `k + 1`: tap `j` weighs frame `k - (HALF - 1) + j`.
#[inline]
pub(crate) fn weights(t: f32) -> [f32; TAPS] {
    let table = table();
    let at = t.clamp(0.0, 1.0) * PHASES as f32;
    let p = (at as usize).min(PHASES - 1);
    let f = at - p as f32;
    let (a, b) = (&table[p], &table[p + 1]);
    std::array::from_fn(|j| a[j] + (b[j] - a[j]) * f)
}

/// The left and right at place `t` (0 to 1) between frames `k` and
/// `k + 1`, where `frame(j)` gives frame `k - (HALF - 1) + j`.
#[inline]
pub(crate) fn blend(t: f32, frame: impl Fn(usize) -> (f32, f32)) -> (f32, f32) {
    let (mut l, mut r) = (0.0f32, 0.0f32);
    for (j, w) in weights(t).into_iter().enumerate() {
        let (x, y) = frame(j);
        l += w * x;
        r += w * y;
    }
    (l, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_row_adds_up_to_one_and_the_whole_frames_weigh_most() {
        let t = table();
        for row in t.iter() {
            let sum: f32 = row.iter().sum();
            assert!((sum - 1.0).abs() < 1e-5);
        }
        // On a frame, that frame weighs most; at the next, the next.
        let top = |row: &[f32; TAPS]| (0..TAPS).max_by(|&a, &b| row[a].total_cmp(&row[b]));
        assert_eq!(top(&t[0]), Some(HALF - 1));
        assert_eq!(top(&t[PHASES]), Some(HALF));
    }

    #[test]
    fn a_steady_sound_stays_steady() {
        for t in [0.0, 0.3, 0.5, 0.99] {
            let (l, r) = blend(t, |_| (0.5, -0.25));
            assert!((l - 0.5).abs() < 1e-5 && (r + 0.25).abs() < 1e-5, "{t}");
        }
    }
}
