// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Checking a long list written out takes time that grows with its items,
//! not with their square: a search of the whole line, or of every literal,
//! for each item took minutes where the check takes seconds.

use kavach_driver::{Options, compile};
use std::time::{Duration, Instant};

/// Far more than the check takes, also on a busy machine (about 7 seconds
/// on a quiet one), and far less than the search took (over 180).
const MOST: Duration = Duration::from_secs(60);

#[test]
fn two_lists_of_200_000_items_are_checked_in_seconds() {
    let items = |item: fn(usize) -> String| (0..200_000).map(item).collect::<Vec<_>>().join(", ");
    let src = format!(
        "const numbers = [{}]\nconst texts = [{}]\n\nfn main() {{\n    print(numbers.len(), texts.len())\n}}\n",
        items(|i| i.to_string()),
        items(|i| format!("\"t{i}\""))
    );
    let start = Instant::now();
    let compiled = compile(&src, "long.kav", Options::default());
    let took = start.elapsed();
    assert!(
        compiled.messages.is_empty(),
        "{:?}",
        compiled.messages.first()
    );
    assert!(took < MOST, "the check took {took:?}");
}
