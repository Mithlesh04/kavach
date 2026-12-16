// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A matrix's combinations (tests/usage/format.md, "A matrix"): the
//! covering array its `strength` asks for, made by a fixed algorithm
//! (in-parameter-order), so the same file always gives the same
//! combinations; then one combination per bad value, with good values on
//! every other axis. A `range` axis makes each of them once per number.
//! Each combination becomes a table row for
//! `show::expand`, so a combination is read and run as a row is.

use super::case::{self, Row};
use super::covering::covering;
use std::collections::BTreeMap;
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

impl AxisValue {
    /// A value that is one word, and no fields.
    fn word(axis: &str, word: String, own: bool) -> AxisValue {
        AxisValue {
            vars: BTreeMap::from([(axis.to_string(), word.clone())]),
            name: word,
            bad: Table::new(),
            own,
        }
    }
}

/// One axis: the values the file gives, or a `range` of whole numbers.
struct Axis {
    name: String,
    values: Vec<AxisValue>,
    range: Option<(i64, usize)>,
}

/// A matrix's combinations, each made when it is asked for, so a matrix
/// of a million holds no more than its axes.
pub(super) struct Combos {
    matrix: Table,
    axes: Vec<Axis>,
    /// The combinations of the axes that are no range, each axis's value
    /// by its number; a range axis's place holds 0.
    picks: Vec<Vec<usize>>,
}

impl Combos {
    pub(super) fn read(text: &str, matrix: &Table, values: &[Table]) -> Combos {
        let empty = Table::new();
        let axes_table = matrix
            .get("axes")
            .and_then(Value::as_table)
            .unwrap_or(&empty);
        let axes: Vec<Axis> = axis_order(text, axes_table)
            .into_iter()
            .map(|name| {
                let range = range(&axes_table[&name]);
                let values = match range {
                    Some(_) => Vec::new(),
                    None => axis_values(&name, &axes_table[&name], values),
                };
                Axis {
                    name,
                    values,
                    range,
                }
            })
            .collect();
        let strength = match matrix.get("strength").and_then(Value::as_str) {
            Some("each") => 1,
            Some("3-wise") => 3,
            Some("full") => usize::MAX,
            _ => 2,
        };
        Combos {
            matrix: matrix.clone(),
            picks: picks(&axes, strength),
            axes,
        }
    }

    /// The sizes of the range axes, in order, each at most `seeds`.
    fn ranges(&self, seeds: usize) -> Vec<usize> {
        let sizes = self.axes.iter().filter_map(|a| a.range);
        sizes.map(|(_, size)| size.min(seeds)).collect()
    }

    /// How many combinations there are with at most `seeds` numbers of
    /// each range axis.
    pub(super) fn len(&self, seeds: usize) -> usize {
        self.picks.len() * self.each(seeds)
    }

    /// How many times each combination of the other axes is made: a
    /// `range` axis is made in full whatever the strength.
    pub(super) fn each(&self, seeds: usize) -> usize {
        (self.ranges(seeds).iter()).fold(1, |n, &size| n.saturating_mul(size))
    }

    /// The number, in the whole matrix, of the `n`th combination of those
    /// with at most `seeds` numbers of each range axis.
    pub(super) fn at(&self, mut n: usize, seeds: usize) -> usize {
        let (kept, whole) = (self.ranges(seeds), self.ranges(usize::MAX));
        let (mut number, mut step) = (0, 1);
        for (kept, whole) in kept.iter().zip(&whole).rev() {
            number += n % kept * step;
            n /= kept;
            step *= whole;
        }
        n * step + number
    }

    /// The `n`th combination of the whole matrix: a row, and the table it
    /// is expanded with (a bad value's `expect_` keys in place of the
    /// matrix's).
    pub(super) fn get(&self, n: usize) -> (Table, Row) {
        let each = self.each(usize::MAX).max(1);
        let (pick, mut left) = (&self.picks[n / each], n % each);
        let mut numbers = BTreeMap::new();
        for (a, axis) in self.axes.iter().enumerate().rev() {
            if let Some((first, size)) = axis.range {
                let number = first + i64::try_from(left % size).unwrap_or(0);
                left /= size;
                numbers.insert(a, AxisValue::word(&axis.name, number.to_string(), false));
            }
        }
        let chosen: Vec<(&str, &AxisValue)> = (self.axes.iter().enumerate())
            .map(|(a, axis)| {
                let value = numbers.get(&a).unwrap_or_else(|| &axis.values[pick[a]]);
                (axis.name.as_str(), value)
            })
            .collect();
        combination(&self.matrix, &chosen)
    }
}

/// `{ range = [0, 1000] }`: the first number, and how many there are up
/// to the last, which is left out.
pub(super) fn range(axis: &Value) -> Option<(i64, usize)> {
    let range = axis.as_table()?.get("range")?;
    let ends: Vec<i64> = (range.as_array().into_iter().flatten())
        .filter_map(Value::as_integer)
        .collect();
    match ends[..] {
        [first, end] => Some((first, usize::try_from(end.checked_sub(first)?).unwrap_or(0))),
        _ => Some((0, 0)),
    }
}

/// The combinations `strength` asks for of the axes that are no range,
/// then one per bad value.
fn picks(axes: &[Axis], strength: usize) -> Vec<Vec<usize>> {
    let good: Vec<Vec<usize>> = (axes.iter())
        .map(|axis| {
            let good: Vec<usize> = (0..axis.values.len())
                .filter(|&i| axis.values[i].bad.is_empty())
                .collect();
            if good.is_empty() {
                (0..axis.values.len()).collect()
            } else {
                good
            }
        })
        .collect();
    let plain: Vec<usize> = (0..axes.len())
        .filter(|&a| axes[a].range.is_none())
        .collect();
    let sizes: Vec<usize> = plain.iter().map(|&a| good[a].len()).collect();
    let mut picks: Vec<Vec<usize>> = covering(&sizes, strength)
        .into_iter()
        .map(|row| {
            let mut pick = vec![0; axes.len()];
            for (&a, &v) in plain.iter().zip(&row) {
                pick[a] = good[a][v];
            }
            pick
        })
        .collect();
    // One combination per bad value, the first one's good values elsewhere.
    let first: Vec<usize> = good
        .iter()
        .map(|g| g.first().copied().unwrap_or(0))
        .collect();
    for (a, axis) in axes.iter().enumerate() {
        for (v, value) in axis.values.iter().enumerate() {
            if !value.bad.is_empty() && !good[a].contains(&v) {
                let mut pick = first.clone();
                pick[a] = v;
                picks.push(pick);
            }
        }
    }
    picks
}

/// The most fields that may use one another in a row: a field that uses
/// itself stops here.
const MAX_CHAIN: usize = 8;

/// The table and row of one combination.
fn combination(matrix: &Table, chosen: &[(&str, &AxisValue)]) -> (Table, Row) {
    let values: Vec<&AxisValue> = chosen.iter().map(|(_, v)| *v).collect();
    let raw: BTreeMap<String, String> = values.iter().flat_map(|v| v.vars.clone()).collect();
    // A field may use another axis's field, which may use a third's: each
    // pass fills the fields as written with what the last pass gave.
    let mut vars = raw;
    for _ in 0..MAX_CHAIN {
        let last = vars.clone();
        for value in values.iter().filter(|v| v.own) {
            for (key, text) in &value.vars {
                vars.insert(key.clone(), case::fill(text, &last));
            }
        }
        if vars == last {
            break;
        }
    }
    let id = (chosen.iter())
        .map(|(axis, v)| format!("{axis}={}", case::id_part(&v.name)))
        .collect::<Vec<_>>()
        .join(",");
    let mut table = matrix.clone();
    for value in &values {
        if value.bad.keys().any(|k| k.starts_with("expect_")) {
            table.retain(|k, _| !k.starts_with("expect_"));
        }
    }
    for value in &values {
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

/// The fields, `{axis}` and `{axis.field}`, of an axis taken from
/// `values.toml`; none when it picks no entry.
pub(super) fn value_fields(axis: &str, value: &Value, values: &[Table]) -> Vec<String> {
    let found = axis_values(axis, value, values);
    (found.into_iter().flat_map(|v| v.vars.into_keys())).collect()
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
            None => AxisValue::word(axis, case::text(item), true),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let combos = Combos::read(text, &matrix, &[]);
        let found: Vec<(Table, Row)> = (0..combos.len(1)).map(|n| combos.get(n)).collect();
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

    #[test]
    fn a_range_is_made_in_full_and_named_in_the_id() {
        let text = r#"template = "{shape} {seed}"
strength = "each"
[axes]
shape = ["box", "ball", { name = "none", code = "x", expect_panic = "" }]
seed = { range = [5, 1005] }
size = ["1", "2"]
"#;
        let matrix = case::parse(text).unwrap();
        let combos = Combos::read(text, &matrix, &[]);
        // Two combinations and one bad value, each a thousand times.
        assert_eq!(combos.len(usize::MAX), 3000);
        let id = |n: usize| combos.get(n).1.id;
        assert_eq!(id(0), "shape=box,seed=5,size=1");
        assert_eq!(id(999), "shape=box,seed=1004,size=1");
        assert_eq!(id(1000), "shape=ball,seed=5,size=2");
        assert_eq!(combos.get(1234).1.vars["seed"], "239");
        assert!(combos.get(2001).0.contains_key("expect_panic"));
        // The first 10 seeds of each keep their numbers in the whole.
        assert_eq!(combos.len(10), 30);
        assert_eq!(combos.at(9, 10), 9);
        assert_eq!(combos.at(10, 10), 1000);
        assert_eq!(id(combos.at(29, 10)), "shape=none,seed=14,size=1");
        let ids: std::collections::BTreeSet<String> = (0..3000).map(id).collect();
        assert_eq!(ids.len(), 3000);
    }

    #[test]
    fn two_ranges_meet_in_full() {
        let text = "[axes]\na = { range = [0, 3] }\nb = { range = [0, 4] }\n";
        let combos = Combos::read(text, &case::parse(text).unwrap(), &[]);
        assert_eq!(combos.len(usize::MAX), 12);
        assert_eq!(combos.get(11).1.id, "a=2,b=3");
        let kept: Vec<String> = (0..combos.len(2))
            .map(|n| combos.get(combos.at(n, 2)).1.id)
            .collect();
        assert_eq!(kept, ["a=0,b=0", "a=0,b=1", "a=1,b=0", "a=1,b=1"]);
        // A range that ends before it starts has no numbers.
        let text = "[axes]\na = { range = [3, 0] }\n";
        assert_eq!(
            Combos::read(text, &case::parse(text).unwrap(), &[]).len(9),
            0
        );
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
        let (_, row) = Combos::read(text, &table, &[]).get(0);
        assert_eq!(row.vars["place.code"], "if `{x}` == 7 { {y} }");
    }
}
