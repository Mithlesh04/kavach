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

/// Generic code is tested with the first two built-in types that meet
/// each type parameter's bounds, named with them; with none, it is
/// listed as not generated (spec 11.2).
#[test]
fn generic_code_is_filled_with_built_in_types() {
    let describe = "interface Describe {\n    fn describe(self) -> String\n}\n\n\
        fn show<T: Describe>(x: T) -> String {\n    x.describe()\n}\n";
    let extended = format!(
        "{describe}\nextend Int: Describe {{\n    fn describe(self) -> String {{ \"n\" }}\n}}\n"
    );
    let cases: [(&str, &[&str], &[&str]); 6] = [
        (
            "fn same<T>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Int>  ", "✓ same<String>  "],
            &[],
        ),
        (
            "fn same<T: Number>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Int>  ", "✓ same<Float>  "],
            &["String"],
        ),
        (
            "fn same<T: Floating>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Float>  ", "✓ same<Float32>  "],
            &["Int"],
        ),
        (
            describe,
            &["not generated: show: generic, and no built-in type meets the bounds of its `T`"],
            &["✓ show"],
        ),
        (&extended, &["✓ show<Int>  "], &["String>"]),
        // A method's `where` bound narrows the type's own.
        (
            "type Pair<T: Number> {
    a: T

                 fn half(self) -> T where T: Floating {
        self.a / 2.0
    }
}
",
            &["✓ Pair<Float>.half  ", "✓ Pair<Float32>.half  "],
            &["Pair<Int>"],
        ),
    ];
    for (src, want, never) in cases {
        let compiled = kavach_driver::compile(src, "generic.kav", Default::default());
        assert!(!compiled.has_errors(), "{}", compiled.render());
        let out = crate::test(&compiled, &Default::default()).stdout;
        for w in want {
            assert!(out.contains(w), "{src}\n{out}");
        }
        for n in never {
            assert!(!out.contains(n), "{src}\n{out}");
        }
    }
}
