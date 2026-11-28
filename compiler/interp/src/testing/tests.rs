// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The report of `kavach test` on whole programs (spec 11.7, 11.10).

/// An overflow is reported with the smallest failing input, the message
/// of that input, and advice for the operator and type that overflowed;
/// one function is "1 function".
#[test]
fn an_overflow_is_reported_from_its_smallest_input() {
    let src = "fn double(n: Int) -> Int {\n    n * 2\n}\n";
    let compiled = kavach_driver::compile(src, "double.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default()).stdout;
    let panicked = out
        .lines()
        .find(|l| l.starts_with("✗ double: panicked"))
        .unwrap_or("");
    let overflowed = panicked
        .split("integer overflow: ")
        .nth(1)
        .and_then(|m| m.split(" * 2").next())
        .unwrap_or("?");
    let input = out
        .lines()
        .find_map(|l| l.trim().strip_prefix("smallest failing input: n = "))
        .unwrap_or("??");
    assert_eq!(overflowed, input, "{out}");
    assert!(panicked.ends_with("doesn't fit in Int)"), "{out}");
    assert!(
        out.contains("Use `a.checked_mul(b)` instead of `a * b`"),
        "{out}"
    );
    assert!(!out.contains("wider type"), "{out}");
    assert!(
        out.contains("\n1 function   0 ✓   1 ✗   0 weakly tested\n"),
        "{out}"
    );
}
