// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tensor kernels (spec 15.10): every one is good WGSL, checked with no
//! GPU; on a real GPU (a software one will do; skipped without one) each
//! gives what the CPU's loop gives.

use super::{INFO_WORDS, Item, LANE_WORDS, kernel};
use crate::{GpuError, Items, available, read, run, wgsl_errors};

const CODES: [i64; 11] = [1, 2, 3, 4, 5, 6, 10, 11, 12, 20, 30];
const ITEMS: [Item; 3] = [Item::F32, Item::I32, Item::U32];

#[test]
fn every_kernel_is_good_wgsl() {
    for code in CODES {
        for item in ITEMS {
            let Some((wgsl, _)) = kernel(code, item) else {
                assert!(code == 5 && item == Item::F32, "{code} {item:?}");
                continue;
            };
            if let Some(e) = wgsl_errors(&wgsl) {
                panic!("{code} {item:?}:\n{e}\n{wgsl}");
            }
        }
    }
    assert!(kernel(7, Item::I32).is_none());
}

/// Operation `code` on `lists` of words, giving `out` words of `n`
/// threads, with `plan` after its code.
fn go(
    code: i64,
    item: Item,
    lists: &[&[u32]],
    n: usize,
    plan: &[u32],
    out: usize,
) -> Result<Vec<u32>, GpuError> {
    let (wgsl, reads) = kernel(code, item).unwrap();
    assert_eq!(reads, lists.len());
    let bytes: Vec<Vec<u8>> = (lists.iter())
        .map(|l| l.iter().flat_map(|w| w.to_le_bytes()).collect())
        .collect();
    let zeros = vec![0u8; out * 4];
    let mut items: Vec<Items> = bytes.iter().map(|b| Items::Bytes(b)).collect();
    items.push(Items::Bytes(&zeros));
    let mut info = plan.to_vec();
    info.resize(INFO_WORDS - 2 - reads, 0);
    let held = run(&wgsl, n, &items, &info, false)?;
    let mut back = vec![0u8; out * 4];
    read(&held[reads], &mut back)?;
    Ok(back
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b))
        .collect())
}

fn f(xs: &[f32]) -> Vec<u32> {
    xs.iter().map(|x| x.to_bits()).collect()
}

fn i(xs: &[i32]) -> Vec<u32> {
    xs.iter().map(|x| *x as u32).collect()
}

#[test]
fn operations_give_the_cpus_numbers() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    // [2, 3] + [3]: the row broadcast down.
    let a = f(&[1.5, -2.0, 3.25, 0.1, 1e30, -0.0]);
    let b = f(&[0.2, 2.0, -3.25]);
    let plan = [2, 2, 3, 3, 1, 0, 1];
    let got = go(1, Item::F32, &[&a, &b], 6, &plan, 6).unwrap();
    let want: Vec<f32> = (0..6)
        .map(|k| f32::from_bits(a[k]) + f32::from_bits(b[k % 3]))
        .collect();
    assert_eq!(got, f(&want));
    // [2, 1] * [1, 3] of whole numbers.
    let (a, b) = (i(&[3, -4]), i(&[1, 2, -5]));
    let plan = [2, 2, 3, 1, 0, 0, 1];
    let got = go(3, Item::I32, &[&a, &b], 6, &plan, 6).unwrap();
    assert_eq!(got, i(&[3, 6, -15, -4, -8, 20]));
    // -a, its sign turned even for `NaN`.
    let a = f(&[1.0, -0.0, f32::NAN]);
    let got = go(6, Item::F32, &[&a], 3, &[], 3).unwrap();
    assert_eq!(got, a.iter().map(|w| w ^ 0x8000_0000).collect::<Vec<_>>());
    // [2, 3] @ [3, 2], in order.
    let (a, b) = (i(&[1, 2, 3, 4, 5, 6]), i(&[7, 8, 9, 10, 11, 12]));
    let got = go(20, Item::I32, &[&a, &b], 4, &[2, 3, 2], 4).unwrap();
    assert_eq!(got, i(&[58, 64, 139, 154]));
    // The transpose of two [2, 3] matrices.
    let a: Vec<u32> = (0..12).collect();
    let got = go(30, Item::U32, &[&a], 12, &[2, 2, 3], 12).unwrap();
    assert_eq!(got, vec![0, 3, 1, 4, 2, 5, 6, 9, 7, 10, 8, 11]);
}

#[test]
fn lanes_reduce_in_the_cpus_order() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    // [2, 3] along axis 1: two lanes of three, NaN last.
    let a = f(&[2.0, f32::NAN, -1.0, 0.0, -0.0, 5.0]);
    let min = go(11, Item::F32, &[&a], 2, &[2, 3, 1], 2).unwrap();
    assert_eq!(min, f(&[-1.0, 0.0]), "-0.0 is not below 0.0");
    let max = go(12, Item::F32, &[&a], 2, &[2, 3, 1], 2).unwrap();
    assert!(f32::from_bits(max[0]).is_nan() && max[1] == 5.0f32.to_bits());
    // Along axis 0 of [2, 3]: three lanes of two.
    let a = i(&[1, -2, 3, 4, 5, -6]);
    let sum = go(10, Item::I32, &[&a], 3, &[1, 2, 3], 3).unwrap();
    assert_eq!(sum, i(&[5, 3, -3]));
    // A `Float32` lane's exact parts, which the CPU rounds once.
    let a = f(&[1e30, 1.0, -1e30, 0.5]);
    let parts = go(10, Item::F32, &[&a], 1, &[1, 4, 1], LANE_WORDS).unwrap();
    assert_eq!(parts[0], 8, "a value other than -0.0, no NaN or infinity");
    assert!(parts[1..].iter().any(|w| *w != 0));
}

#[test]
fn whole_number_overflow_stops_the_kernel() {
    if !available() {
        eprintln!("no GPU: skipped");
        return;
    }
    let (a, b) = (i(&[i32::MAX, 1]), i(&[1, 1]));
    let plan = [1, 2, 1, 1];
    assert!(matches!(
        go(1, Item::I32, &[&a, &b], 2, &plan, 2),
        Err(GpuError::Stopped { .. })
    ));
    let (a, b) = (vec![7u32, 1], vec![0u32, 1]);
    assert!(matches!(
        go(4, Item::U32, &[&a, &b], 2, &plan, 2),
        Err(GpuError::Stopped { .. })
    ));
}
