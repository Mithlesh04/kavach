// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit --panics` (spec 11.10): every place of the program that
//! can panic, and what generated calls and contracts show of it. Exit
//! code 1 when one crashes, so CI can refuse it.

use kavach_driver::Compiled;
use kavach_interp::{Known, PanicPlace, TestOptions};
use std::process::ExitCode;

/// The widest a column of code gets before the rest isn't lined up.
const WIDEST: usize = 40;

/// The places of the program at `path` that can panic, and whether an
/// agent's scenarios fail.
pub(crate) fn places(path: &str, c: &Compiled) -> (Vec<PanicPlace>, bool) {
    let settings = &c.config.test;
    let opts = TestOptions {
        // The same cases each time, so a release check doesn't change its
        // answer: `kavach test` is what tries new ones.
        seed: 1,
        cases: settings.cases,
        step_budget: settings.budget_ms().unwrap_or(1_000) * 1_000,
        project: crate::project::of_file(path),
        ..TestOptions::default()
    };
    kavach_interp::panic_places(c, &opts)
}

pub(crate) fn audit_panics(path: &str, c: &Compiled, json: bool) -> ExitCode {
    let (places, agent_failed) = places(path, c);
    let mut rows = Vec::new();
    let mut counts = [0; 3];
    for p in &places {
        let (n, mark, list, what) = match &p.known {
            Known::Crashes(how) => (0, "✗", "crashes", format!("crashes {how}")),
            Known::Safe(why) => (1, "✓", "safe", why.clone()),
            Known::NotReached => {
                let what = "never reached by generated tests".to_string();
                (2, "?", "never reached", what)
            }
        };
        counts[n] += 1;
        let (file, line) = c.location(p.at.start);
        let file = kavach_driver::relative_path(std::path::Path::new(&file));
        if json {
            let what = format!("{}: {what}", p.code);
            print!(
                "{}",
                kavach_ai::audit_json(list, Some((&file, line)), &what)
            );
        }
        rows.push((format!("{file}:{line}"), &p.code, format!("{mark} {what}")));
    }
    if !json {
        let places = rows.iter().map(|r| r.0.chars().count()).max();
        let codes = rows.iter().map(|r| r.1.chars().count()).max();
        let (places, codes) = (places.unwrap_or(0), codes.unwrap_or(0).min(WIDEST));
        for (place, code, what) in &rows {
            println!("{place:places$}   {code:codes$}   {what}");
        }
        let [crash, safe, missed] = counts;
        match rows.len() {
            0 => println!("no place can panic: no index, division, unwrap, panic or require"),
            1 => println!("1 place can panic   {crash} ✗   {safe} ✓   {missed} ?"),
            n => println!("{n} places can panic   {crash} ✗   {safe} ✓   {missed} ?"),
        }
        if let Some((place, ..)) = rows.iter().find(|r| r.2.starts_with('✗')) {
            println!("how to fix one: kavach fix {place}");
        }
    }
    if agent_failed {
        eprintln!("note: an agent's scenarios fail: `kavach test` shows how (spec 11.6)");
    }
    ExitCode::from(u8::from(counts[0] > 0))
}
