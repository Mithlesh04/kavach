// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The generator's promises: the same seed gives the same program, and
//! the programs it makes pass the checker. A program may still be
//! refused for arithmetic the compiler knows always panics (spec 1.8),
//! which the generator doesn't try to rule out; nothing else.

use crate::{case_seed, program};
use kavach_driver::{Options, compile};

#[test]
fn a_seed_always_gives_the_same_program() {
    for n in 0..20 {
        assert_eq!(
            program::generate(case_seed(7, n)),
            program::generate(case_seed(7, n))
        );
    }
    assert_ne!(
        program::generate(case_seed(7, 0)),
        program::generate(case_seed(7, 1))
    );
}

#[test]
fn generated_programs_pass_the_checker() {
    let (mut clean, mut wrong) = (0, Vec::new());
    let total = 300;
    for n in 0..total {
        let src = program::generate(case_seed(1, n));
        let c = compile(&src, "case.kav", Options::default());
        if !c.has_errors() {
            clean += 1;
            continue;
        }
        let msgs = c.render();
        let lines: Vec<&str> = msgs.lines().collect();
        let other = (0..lines.len()).find(|i| {
            let l = lines[*i];
            l.starts_with("error") && !l.contains("always panics") && !l.contains("always breaks")
        });
        if let Some(i) = other {
            let shown = lines[i..(i + 6).min(lines.len())].join("\n");
            wrong.push(format!("case {n}: {shown}"));
        }
    }
    wrong.truncate(25);
    assert!(
        wrong.is_empty(),
        "{} programs refused:\n{}",
        wrong.len(),
        wrong.join("\n---\n")
    );
    assert!(
        clean * 10 >= total * 7,
        "only {clean} of {total} programs compile"
    );
}
