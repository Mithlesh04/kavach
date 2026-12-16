// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The covering array of a matrix (tests/usage/format.md, `strength`),
//! made by a fixed algorithm, in-parameter-order, so the same sizes
//! always give the same rows.

use std::collections::BTreeSet;

/// Rows of value indexes in which every `t` values of every `t` axes
/// appear together at least once: in-parameter-order (IPOG). Axes are
/// added one at a time; each row takes the value that covers the most
/// tuples not yet covered, and rows are added for the tuples left.
pub(super) fn covering(sizes: &[usize], t: usize) -> Vec<Vec<usize>> {
    if sizes.contains(&0) {
        return Vec::new();
    }
    if t == 1 {
        let n = sizes.iter().copied().max().unwrap_or(1);
        return (0..n)
            .map(|i| sizes.iter().map(|&s| i % s).collect())
            .collect();
    }
    let t = t.min(sizes.len());
    let mut rows: Vec<Vec<Option<usize>>> = product(&sizes[..t])
        .into_iter()
        .map(|r| r.into_iter().map(Some).collect())
        .collect();
    for k in t..sizes.len() {
        let mut left: BTreeSet<(Vec<usize>, Vec<usize>)> = BTreeSet::new();
        for axes in subsets(k, t - 1) {
            let fixed: Vec<usize> = axes.iter().map(|&a| sizes[a]).collect();
            for mut vals in product(&fixed) {
                for v in 0..sizes[k] {
                    let mut all = axes.clone();
                    all.push(k);
                    vals.push(v);
                    left.insert((all, vals.clone()));
                    vals.pop();
                }
            }
        }
        let covers = |row: &[Option<usize>], (axes, vals): &(Vec<usize>, Vec<usize>)| {
            axes.iter().zip(vals).all(|(&a, &v)| row[a] == Some(v))
        };
        for row in rows.iter_mut() {
            let mut best = (0, 0);
            for v in 0..sizes[k] {
                row.push(Some(v));
                let n = left.iter().filter(|tuple| covers(row, tuple)).count();
                row.pop();
                if n > best.1 {
                    best = (v, n);
                }
            }
            row.push(Some(best.0));
            left.retain(|tuple| !covers(row, tuple));
        }
        for (axes, vals) in left {
            let fits = |row: &Vec<Option<usize>>| {
                axes.iter()
                    .zip(&vals)
                    .all(|(&a, &v)| row[a].is_none_or(|have| have == v))
            };
            let at = match rows.iter().position(fits) {
                Some(at) => at,
                None => {
                    rows.push(vec![None; k + 1]);
                    rows.len() - 1
                }
            };
            for (&a, &v) in axes.iter().zip(&vals) {
                rows[at][a] = Some(v);
            }
        }
    }
    rows.into_iter()
        .map(|r| r.into_iter().map(|v| v.unwrap_or(0)).collect())
        .collect()
}

/// Every combination of values of axes with these sizes, in order.
fn product(sizes: &[usize]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new()];
    for &size in sizes {
        out = out
            .into_iter()
            .flat_map(|r| {
                (0..size).map(move |v| {
                    let mut r = r.clone();
                    r.push(v);
                    r
                })
            })
            .collect();
    }
    out
}

/// Every set of `n` axes out of the first `k`, in order.
fn subsets(k: usize, n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    (0..k)
        .flat_map(|last| {
            subsets(last, n - 1).into_iter().map(move |mut s| {
                s.push(last);
                s
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether every `t` values of every `t` axes meet in some row.
    fn covers_all(rows: &[Vec<usize>], sizes: &[usize], t: usize) -> bool {
        subsets(sizes.len(), t).iter().all(|axes| {
            let fixed: Vec<usize> = axes.iter().map(|&a| sizes[a]).collect();
            product(&fixed).iter().all(|vals| {
                rows.iter()
                    .any(|r| axes.iter().zip(vals).all(|(&a, &v)| r[a] == v))
            })
        })
    }

    #[test]
    fn every_strength_covers_what_it_promises() {
        for sizes in [
            vec![2, 3],
            vec![3, 3, 3],
            vec![2, 4, 3, 2],
            vec![5, 1, 2, 3, 2],
        ] {
            for t in 1..=3.min(sizes.len()) {
                let rows = covering(&sizes, t);
                assert!(covers_all(&rows, &sizes, t), "{sizes:?} t={t}");
                assert_eq!(rows, covering(&sizes, t), "the same every time");
            }
            let full = covering(&sizes, usize::MAX);
            assert_eq!(full.len(), sizes.iter().product::<usize>());
        }
        assert!(
            covering(&[3, 3, 3, 3], 2).len() < 27,
            "pairwise is smaller than full"
        );
    }
}
