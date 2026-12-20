// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Number rules of spec 2.1 the checker enforces: a whole number written
//! alone is a float only where one goes, and known values that always panic (a conversion that doesn't
//! fit, a `Decimal` divided by a known zero, fixed places that overflow,
//! `clamp` with its bounds the wrong way round) are compile errors.

use kavach_checker::{Options, check};

/// The errors from parsing, resolving and checking `src`, as "line: message".
fn errors(src: &str) -> Vec<String> {
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    let line = |start: u32| src[..start as usize].matches('\n').count() + 1;
    let syntax = parsed.errors.iter().map(|e| (e.span.start, &e.message));
    let later = (resolved.errors.iter())
        .chain(&checked.errors)
        .map(|e| (e.span.start, &e.message));
    syntax
        .chain(later)
        .map(|(start, message)| format!("{}: {message}", line(start)))
        .collect()
}

fn in_main(body: &str) -> String {
    format!("fn main() {{\n{body}\n}}")
}

#[test]
fn a_whole_number_is_a_float_only_where_one_goes() {
    let point = "a whole number is taken as a float only where a `Float` or a `Float32` itself is expected, or beside one: write it with a point";
    let cases: &[(&str, &[String])] = &[
        ("fn f(x: Float) -> Float {\n  x * 2\n}", &[]),
        ("fn f(x: Float) -> Float {\n  2 * x\n}", &[]),
        ("fn f(x: Float) -> Bool {\n  0 < x < 1\n}", &[]),
        ("fn f() -> Float {\n  Float(2)\n}", &[]),
        ("fn f() -> Float32 {\n  -12\n}", &[]),
        ("fn f() -> Decimal {\n  2\n}", &[]),
        ("fn f<T: Number>(x: T) -> T {\n  x * 2\n}", &[]),
        ("fn f() -> Float {\n  let a = 2.5\n  a * 2\n}", &[]),
        (
            "fn half<T: Floating>(x: T) -> T {\n  x * 0.5\n}\nfn f() -> Float {\n  half(3)\n}",
            &["5: expected a `Float`, and `half(3)` is an `Int`: a whole number written before it settled this type: write that one with a point, as `1.0` (spec 2.1)".into()],
        ),
        (
            "fn f(x: Float) -> Float {\n  x * (if x > 1 { 1 } else { 2.5 })\n}",
            &[format!("2: expected a `Float`, and `1` is an `Int`: {point}, `1.0` (spec 2.1)")],
        ),
    ];
    for (src, want) in cases {
        assert_eq!(&errors(src), want, "{src}");
    }
}

#[test]
fn known_values_that_always_panic_are_errors() {
    let cases: &[(&str, &[&str])] = &[
        (
            "  const c = 300\n  print(Int8(c))",
            &["3: this always panics: 300 doesn't fit in Int8 (spec 2.1)"],
        ),
        (
            "  print(Int8(300.5))",
            &["2: this always panics: 300.5 doesn't fit in Int8 (spec 2.1)"],
        ),
        (
            "  print(Int8('é'))",
            &["2: this always panics: é doesn't fit in Int8 (spec 2.1)"],
        ),
        (
            "  print(UInt8(-1))",
            &["2: this always panics: -1 doesn't fit in UInt8 (spec 2.1)"],
        ),
        ("  print(Int8(127.9))\n  print(Int8('a'))", &[]),
        (
            "  print(Decimal<digits: 4, places: 2>(100))",
            &["2: this always panics: 100 doesn't fit in Decimal<digits: 4, places: 2> (spec 2.1)"],
        ),
        (
            "  print(Char(55296))",
            &["2: this always panics: 55296 is not a character's code point (spec 2.1)"],
        ),
        (
            "  const a: Decimal = 12.50\n  print(a % 0)",
            &[
                "3: this always panics: division by zero. Divide by something that can't be 0 (spec 1.8)",
            ],
        ),
        (
            "  const a: Decimal<digits: 4, places: 2> = 99.99\n  print(a + 0.01)",
            &[
                "3: this always panics: decimal overflow: 99.99 + 0.01 doesn't fit in Decimal<digits: 4, places: 2> (spec 2.1)",
            ],
        ),
        (
            "  const a: Decimal<digits: 4, places: 2> = 99.99\n  print(a - 0.01)",
            &[],
        ),
        (
            "  const n = 5\n  print(n.clamp(10, 0))",
            &["3: this always panics: contract failed: `clamp` needs `lo <= hi` (spec 14.2)"],
        ),
        ("  const n = 5\n  print(n.clamp(0, 10))", &[]),
        // A whole number's operator methods, as their operators (spec 1.8).
        (
            "  const v: Int16 = -32768\n  print(v.abs())",
            &["3: this always panics: integer overflow: -(-32768) doesn't fit in Int16 (spec 1.8)"],
        ),
        (
            "  const v: Int8 = -128\n  print(v.neg())",
            &["3: this always panics: integer overflow: -(-128) doesn't fit in Int8 (spec 1.8)"],
        ),
        (
            "  const v = 9223372036854775807\n  print(v.add(1))",
            &[
                "3: this always panics: integer overflow: 9223372036854775807 + 1 doesn't fit in Int (spec 1.8)",
            ],
        ),
        (
            "  const v: Int8 = 2\n  print(v.pow(7))",
            &["3: this always panics: integer overflow: 2 ** 7 doesn't fit in Int8 (spec 1.8)"],
        ),
        (
            "  const v = 3\n  print(v.pow(-1))",
            &[
                "3: this always panics: 3 ** -1: a whole number to a negative power isn't whole; use floats (spec 1.8)",
            ],
        ),
        (
            "  const v: Int8 = -5\n  print(v.abs())\n  print(v.neg())\n  print(v.add(1))\n  print(v.pow(2))",
            &[],
        ),
    ];
    for (body, want) in cases {
        let src = in_main(body);
        assert_eq!(errors(&src), *want, "{src}");
    }
    // Under `try`, it fails while running instead.
    let src = "fn f() -> Int8 ! SizeError {\n  try Int8(300)\n}";
    assert_eq!(errors(src), Vec::<String>::new());
}

#[test]
fn a_tuple_has_two_items_or_more() {
    let src = in_main("  print((5,))");
    let want = "2: a tuple has two items or more: write the value without `(…,)` (spec 2.3)";
    assert_eq!(errors(&src), [want]);
}
