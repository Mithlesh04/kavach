// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Checking a long list written out takes time that grows with its items,
//! not with their square: four times the items take about four times as
//! long, where a search of the whole line or of every literal for each
//! item would take sixteen.

use kavach_driver::{Options, compile};
use std::time::{Duration, Instant};

/// What makes item `i` of a list, as source.
type Item = fn(usize) -> String;

/// The shortest of three checks of a list of `n` items on one line.
fn check_time(n: usize, item: Item) -> Duration {
    let items: Vec<String> = (0..n).map(item).collect();
    let src = format!(
        "type Stop {{\n    id: Int\n    name: String\n}}\n\nconst xs = [{}]\n\nfn main() {{\n    print(xs.len())\n}}\n",
        items.join(", ")
    );
    let once = || {
        let start = Instant::now();
        let compiled = compile(&src, "long.kav", Options::default());
        let errors = compiled.messages.iter().filter(|m| m.code != "unused");
        assert_eq!(errors.count(), 0, "{:?}", compiled.messages.first());
        start.elapsed()
    };
    (0..3).map(|_| once()).min().unwrap()
}

#[test]
fn four_times_the_items_take_about_four_times_as_long() {
    let kinds: [(&str, Item); 3] = [
        ("numbers", |i| i.to_string()),
        ("texts", |i| format!("\"t{i}\"")),
        ("records", |i| format!("Stop(id: {i}, name: \"t{i}\")")),
    ];
    for (kind, item) in kinds {
        let (short, long) = (check_time(20_000, item), check_time(80_000, item));
        assert!(
            long < short * 9,
            "a list of {kind}: {short:?} for 20,000, {long:?} for 80,000"
        );
    }
}
