// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The code each mistake gets (spec 13.6's "Which code a mistake gets"):
//! one row per mistake, with the line and the code its one error has.

use kavach_checker::{Options, check};

/// The errors from parsing, resolving and checking `src`, as "line: code".
fn codes(src: &str) -> Vec<String> {
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    let line = |start: u32| src[..start as usize].matches('\n').count() + 1;
    let syntax = parsed.errors.iter().map(|e| (e.span.start, e.code));
    let later = (resolved.errors.iter())
        .chain(&checked.errors)
        .map(|e| (e.span.start, e.code));
    syntax
        .chain(later)
        .map(|(start, code)| format!("{}: {}", line(start), code.as_str()))
        .collect()
}

#[test]
fn each_mistake_gets_its_code() {
    let cases: &[(&str, &[&str])] = &[
        (
            "const big: Decimal<digits: 80_000, places: 2> = 1.5\nfn main() {\n  print(big)\n}",
            &["1: check"],
        ),
        (
            "const odd: Decimal<digits: 2, places: 3> = 0.5\nfn main() {\n  print(odd)\n}",
            &["1: check"],
        ),
        (
            "fn show(n: Int) {\n  const price: Decimal<digits: n, places: 2> = 4.50\n  print(price)\n}\nfn main() {\n  show(5)\n}",
            &["2: literal"],
        ),
    ];
    for (src, want) in cases {
        assert_eq!(codes(src), *want, "in:\n{src}");
    }
}
