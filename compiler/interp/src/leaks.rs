// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The report of `Shared` values still alive when a program ends (spec
//! 6.2).

use kavach_driver::Compiled;

/// The `Shared` values made at `offsets` that were never freed, one line
/// per place (spec 6.2).
pub(crate) fn leak_report(program: &Compiled, offsets: &[u32]) -> String {
    let mut places: Vec<(String, usize)> = offsets
        .iter()
        .map(|&at| program.shown_location(at))
        .collect();
    places.sort();
    let mut report = String::new();
    for (i, place) in places.iter().enumerate() {
        if i > 0 && places[i - 1] == *place {
            continue;
        }
        let n = places.iter().filter(|p| *p == place).count();
        let shown = format!("{}:{}", place.0, place.1);
        report.push_str(&kavach_runtime_core::leak_message(n, &shown));
        report.push('\n');
    }
    if !report.is_empty() {
        report.push_str(kavach_runtime_core::LEAK_HINT);
        report.push('\n');
    }
    report
}
