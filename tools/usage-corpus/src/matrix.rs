// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A matrix's combinations (tests/usage/format.md, "A matrix"): the
//! covering array its `strength` asks for, made by a fixed algorithm
//! (in-parameter-order), so the same file always gives the same
//! combinations; then one combination per bad value, with good values on
//! every other axis. Each combination becomes a table row for
//! `show::expand`, so a combination is read and run as a row is.

use super::case::{self, Row};
use std::collections::{BTreeMap, BTreeSet};
use toml::{Table, Value};

/// One value of an axis: its name for the ID, and its fields.
struct AxisValue {
    name: String,
    /// `{axis}` and `{axis.field}`, as written.
    vars: BTreeMap<String, String>,
    /// Its own `expect_` keys, `known_bug` and `known_bug_on`: a bad value.
    bad: Table,
    /// Its fields were written in the matrix, so they may name other axes.
    own: bool,
}

/// A matrix's combinations: each a row, and the table it is expanded with
/// (a bad value's `expect_` keys in place of the matrix's).
pub(super) fn combinations(text: &str, matrix: &Table, values: &[Table]) -> Vec<(Table, Row)> {
    let empty = Table::new();
    let axes_table = matrix
        .get("axes")
        .and_then(Value::as_table)
        .unwrap_or(&empty);
    let axes: Vec<(String, Vec<AxisValue>)> = axis_order(text, axes_table)
        .into_iter()
        .map(|name| {
            let found = axis_values(&name, &axes_table[&name], values);
            (name, found)
        })
        .collect();
    let good: Vec<Vec<usize>> = (axes.iter())
        .map(|(_, vals)| {
            let good: Vec<usize> = (0..vals.len())
                .filter(|&i| vals[i].bad.is_empty())
                .collect();
            if good.is_empty() {
                (0..vals.len()).collect()
            } else {
                good
            }
        })
        .collect();
    let strength = match matrix.get("strength").and_then(Value::as_str) {
        Some("each") => 1,
        Some("3-wise") => 3,
        Some("full") => usize::MAX,
        _ => 2,
    };
    let sizes: Vec<usize> = good.iter().map(Vec::len).collect();
    let mut picks: Vec<Vec<usize>> = covering(&sizes, strength)
        .into_iter()
        .map(|row| row.iter().enumerate().map(|(a, &v)| good[a][v]).collect())
        .collect();
    // One combination per bad value, the first one's good values elsewhere.
    let first: Vec<usize> = good
        .iter()
        .map(|g| g.first().copied().unwrap_or(0))
        .collect();
    for (a, (_, vals)) in axes.iter().enumerate() {
        for (v, value) in vals.iter().enumerate() {
            if !value.bad.is_empty() && !good[a].contains(&v) {
                let mut pick = first.clone();
                pick[a] = v;
                picks.push(pick);
            }
        }
    }
    picks
        .into_iter()
        .map(|pick| combination(matrix, &axes, &pick))
        .collect()
}

/// The most fields that may use one another in a row: a field that uses
/// itself stops here.
const MAX_CHAIN: usize = 8;

/// The table and row of one combination.
fn combination(matrix: &Table, axes: &[(String, Vec<AxisValue>)], pick: &[usize]) -> (Table, Row) {
    let chosen: Vec<&AxisValue> = (axes.iter().zip(pick))
        .map(|((_, vals), &v)| &vals[v])
        .collect();
    let raw: BTreeMap<String, String> = chosen.iter().flat_map(|v| v.vars.clone()).collect();
    // A field may use another axis's field, which may use a third's: each
    // pass fills the fields as written with what the last pass gave.
    let mut vars = raw;
    for _ in 0..MAX_CHAIN {
        let last = vars.clone();
        for value in chosen.iter().filter(|v| v.own) {
            for (key, text) in &value.vars {
                vars.insert(key.clone(), case::fill(text, &last));
            }
        }
        if vars == last {
            break;
        }
    }
    let id = (axes.iter().zip(&chosen))
        .map(|((axis, _), v)| format!("{axis}={}", case::id_part(&v.name)))
        .collect::<Vec<_>>()
        .join(",");
    let mut table = matrix.clone();
    for value in &chosen {
        if value.bad.keys().any(|k| k.starts_with("expect_")) {
            table.retain(|k, _| !k.starts_with("expect_"));
        }
    }
    for value in &chosen {
        for (key, item) in &value.bad {
            table.insert(key.clone(), item.clone());
        }
    }
    (table, Row { id, vars })
}

/// The axes in the order the file writes them: TOML tables are sorted.
fn axis_order(text: &str, axes: &Table) -> Vec<String> {
    let mut order = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        let line = line.trim_end();
        if line.starts_with('[') && !line.starts_with("[[") {
            inside = line == "[axes]";
            continue;
        }
        let key = line.split('=').next().unwrap_or("").trim();
        if inside
            && !line.starts_with(' ')
            && axes.contains_key(key)
            && !order.iter().any(|k| k == key)
        {
            order.push(key.to_string());
        }
    }
    for key in axes.keys() {
        if !order.contains(key) {
            order.push(key.clone());
        }
    }
    order
}

/// An axis's values: words, tables of fields, or `from = "values"`.
fn axis_values(axis: &str, value: &Value, values: &[Table]) -> Vec<AxisValue> {
    if let Some(from) = value.as_table() {
        let pick: Table = from
            .iter()
            .filter(|(k, _)| *k != "from")
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let picked = case::rows(
            &{
                let mut t = Table::new();
                t.insert("rows_from".into(), Value::String("values".into()));
                t.insert("where".into(), Value::Table(pick));
                t
            },
            values,
        );
        return picked
            .into_iter()
            .map(|row| AxisValue {
                vars: std::iter::once((axis.to_string(), row.id.clone()))
                    .chain(
                        row.vars
                            .iter()
                            .map(|(f, v)| (format!("{axis}.{f}"), v.clone())),
                    )
                    .collect(),
                name: row.id,
                bad: Table::new(),
                own: false,
            })
            .collect();
    }
    let items = value.as_array().cloned().unwrap_or_default();
    items
        .iter()
        .enumerate()
        .map(|(n, item)| match item.as_table() {
            Some(fields) => {
                let name = fields
                    .get("name")
                    .map(case::text)
                    .unwrap_or_else(|| n.to_string());
                let mut vars = BTreeMap::from([(axis.to_string(), name.clone())]);
                let mut bad = Table::new();
                for (field, v) in fields {
                    if field.starts_with("expect_")
                        || field == "known_bug"
                        || field == "known_bug_on"
                    {
                        bad.insert(field.clone(), v.clone());
                    } else {
                        vars.insert(format!("{axis}.{field}"), case::text(v));
                    }
                }
                AxisValue {
                    name,
                    vars,
                    bad,
                    own: true,
                }
            }
            None => {
                let word = case::text(item);
                AxisValue {
                    vars: BTreeMap::from([(axis.to_string(), word.clone())]),
                    name: word,
                    bad: Table::new(),
                    own: true,
                }
            }
        })
        .collect()
}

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

    #[test]
    fn bad_values_get_one_combination_each() {
        let text = r#"template = "{bind} {fill.code}"
expect_output = ["{fill.code}"]
[axes]
fill = [
  { name = "one", code = "[{bind}]" },
  { name = "past", code = "300", expect_panic = "" },
]
bind = ["let", "const"]
"#;
        let matrix = case::parse(text).unwrap();
        let found = combinations(text, &matrix, &[]);
        let ids: Vec<&str> = found.iter().map(|(_, r)| r.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "fill=one,bind=let",
                "fill=one,bind=const",
                "fill=past,bind=let"
            ]
        );
        assert_eq!(found[1].1.vars["fill.code"], "[const]");
        assert!(found[2].0.contains_key("expect_panic"));
        assert!(!found[2].0.contains_key("expect_output"));
    }

    /// `{place.code}` uses `{op.code}`, which uses `{ty.sample}`; doubled
    /// braces become one at any depth.
    #[test]
    fn a_field_uses_a_field_that_uses_another() {
        let text = r#"template = "{place.code}"
[axes]
ty = [{ name = "int", sample = "7" }]
op = [{ name = "same", code = "`{{x}}` == {ty.sample}" }]
place = [{ name = "if", code = "if {op.code} { {{y}} }" }]"#;
        let table: Table = text.parse().unwrap();
        let (_, row) = &combinations(text, &table, &[])[0];
        assert_eq!(row.vars["place.code"], "if `{x}` == 7 { {y} }");
    }
}
