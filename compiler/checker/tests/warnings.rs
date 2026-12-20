// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Warnings: code that works but rarely means what it says (spec 1.8,
//! 3.3, 5.2), on the right line, and none where the code is fine.

use kavach_checker::{Options, check};

/// The checker's warnings for `src`, as "line: start of the message".
fn warnings(src: &str) -> Vec<String> {
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    assert!(checked.errors.is_empty(), "{:?}", checked.errors);
    let line = |start: u32| src[..start as usize].matches('\n').count() + 1;
    checked
        .warnings
        .iter()
        .map(|w| {
            let words: Vec<&str> = w.message.split_whitespace().take(4).collect();
            format!("{}: {}", line(w.span.start), words.join(" "))
        })
        .collect()
}

#[test]
fn comparisons_that_rarely_mean_what_they_say() {
    let main = |body: &str| format!("fn main() {{\n{body}\n}}");
    let cases: &[(&str, &[&str])] = &[
        // `==` on floats worked out while running.
        (
            "let a = 0.1\nprint(a + 0.2 == 0.3)",
            &["3: `==` on floats compares"],
        ),
        (
            "let a = 0.1\nprint(a != 0.3)",
            &["3: `!=` on floats compares"],
        ),
        (
            "let a = 0.1\nprint(0.0 <= a == a)",
            &["3: `==` on floats compares"],
        ),
        // Fine: a whole number, two constants, `near`, other types.
        ("let a = 0.1\nprint(a == 0.0)", &[]),
        ("print(0.1 + 0.2 == 0.3)", &[]),
        ("let a = 0.1\nprint(a.near(0.3))", &[]),
        ("let s = \"a\"\nprint(s == \"a\")", &[]),
        // `x % 2 == 1` on a signed number.
        ("let n = -3\nprint(n % 2 == 1)", &["3: `x % 2 =="]),
        ("let n = -3\nprint(1 != n % 2)", &["3: `x % 2 !="]),
        ("let n = -3\nprint(n % 2 != 0)", &[]),
        ("const u: UInt8 = 3\nprint(u % 2 == 1)", &[]),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(body, want)| {
            let got = warnings(&main(body));
            (got != *want).then(|| format!("body: {body:?}\n  want: {want:?}\n   got: {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// The float `==` warning is an operator's rule (1.8), so its code is
/// `operators`, as `x % 2 == 1`'s is (spec 13.6).
#[test]
fn float_equality_warns_with_the_operators_code() {
    let src = "fn main() {\nlet a = 0.1\nprint(a == 0.3)\nlet n = -3\nprint(n % 2 == 1)\n}";
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    let codes: Vec<&str> = checked.warnings.iter().map(|w| w.code.as_str()).collect();
    assert_eq!(codes, ["operators", "operators"], "{:?}", checked.warnings);
}

#[test]
fn try_and_catch_on_what_cant_fail() {
    let src = "fn two() -> Int {\n  2\n}\n\nfn main() {\n  print(two() catch 0)\n}";
    assert_eq!(warnings(src), ["6: `catch` does nothing here:"]);
    let fails = "fn read(t: String) -> Int ! ParseError {\n  try Int(t)\n}\n\nfn main() {\n  print(read(\"4\") catch 0)\n}";
    assert_eq!(warnings(fails), Vec::<String>::new());
}

/// A conversion of a constant the compiler reads, which fits, can't
/// fail (spec 2.1); one of a value known only while running can.
#[test]
fn conversions_under_catch() {
    let main = |body: &str| format!("fn main() {{\n{body}\n}}");
    let warns = ["2: `catch` does nothing here:"];
    let cases: &[(&str, &[&str])] = &[
        ("print(Int(\"2\") catch 0)", &warns),
        ("print(Int(2) catch 0)", &warns),
        ("print(Int8(100) catch 0)", &warns),
        ("print(Int(2.5) catch 0)", &warns),
        ("print(UInt<bits: 12>(\"4095\") catch 0)", &warns),
        ("const x = 300\nprint(Int8(x) catch 0)", &[]),
        ("const f = 2.5\nprint(Int(f) catch 0)", &[]),
        ("const s = \"7\"\nprint(Int(s) catch 0)", &[]),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(body, want)| {
            let got = warnings(&main(body));
            (got != *want).then(|| format!("body: {body:?}\n  want: {want:?}\n   got: {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn changes_to_a_copy_inside_a_lambda_or_task() {
    let main = |body: &str| format!("fn main() {{\n{body}\n}}");
    let cases: &[(&str, &[&str])] = &[
        (
            "let count = 0\nconst f = () => {\ncount += 1\n}\nf()\nprint(count)",
            &["4: `count` is a copy"],
        ),
        (
            "let xs = [1]\nconst t = spawn {\nxs[0] = 2\nxs.len()\n}\nprint(t.wait() catch _ => 0)",
            &["4: `xs` is a copy"],
        ),
        // Fine: a variable of the lambda's own, and a change outside one.
        (
            "const f = () => {\nlet mine = 0\nmine += 1\nmine\n}\nprint(f())",
            &[],
        ),
        ("let count = 0\ncount += 1\nprint(count)", &[]),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(body, want)| {
            let got = warnings(&main(body));
            (got != *want).then(|| format!("body: {body:?}\n  want: {want:?}\n   got: {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// A copy taken out of a list, dict or field, changed and never read
/// again (spec 6.1).
#[test]
fn changes_to_a_copy_that_nothing_reads() {
    let main = |body: &str| {
        format!(
            "type T {{\nid: Int\ntags: [String]\n}}\nfn main() {{\nlet ts = [T(id: 1, tags: [])]\nlet d = {{\"a\": [1]}}\n{body}\nprint(ts, d)\n}}"
        )
    };
    let cases: &[(&str, &[&str])] = &[
        ("let t = ts[0]\nt.id = 2", &["9: `t` is a copy"]),
        (
            "let t = ts[0]\nprint(t)\nt.tags.push(\"b\")",
            &["10: `t` is a copy"],
        ),
        (
            "let t = ts.find(x => x.id == 1) ?? T(id: 0, tags: [])\nt.id = t.id + 1",
            &["9: `t` is a copy"],
        ),
        (
            "let xs = d[\"a\"] ?? []\nxs.push(2)",
            &["9: `xs` is a copy"],
        ),
        (
            "for i in 0..ts.len() {\nlet t = ts[i]\nt.id = i\n}",
            &["10: `t` is a copy"],
        ),
        (
            "let tags = ts[0].tags\ntags += [\"b\"]",
            &["9: `tags` is a copy"],
        ),
        // Read later, put back, given back, or read in the same loop.
        ("let t = ts[0]\nt.id = 2\nprint(t)", &[]),
        ("let t = ts[0]\nt.id = 2\nts[0] = t", &[]),
        (
            "let t = ts[0]\nfor i in 0..3 {\nprint(t.id)\nt.id = i\n}",
            &[],
        ),
        ("let t = ts[0]\nwhile t.id < 5 {\nt.id += 1\n}", &[]),
        (
            "const f = () => {\nlet t = ts[0]\nt.id = 2\nt\n}\nprint(f())",
            &[],
        ),
        // A lambda may run later; another value is no copy of the item.
        (
            "let t = ts[0]\nconst f = () => t.id\nt.id = 2\nprint(f())",
            &[],
        ),
        ("let t = ts[0]\nt = T(id: 3, tags: [])", &[]),
        ("let n = [1, 2]\nn.push(3)", &[]),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(body, want)| {
            let got = warnings(&main(body));
            (got != *want).then(|| format!("body: {body:?}\n  want: {want:?}\n   got: {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// A type's own `drop` reads the value after its last change (spec 6.1).
#[test]
fn a_changed_copy_with_a_drop_is_read_by_it() {
    let src = "type Log: Drop {\n  lines: Int\n  fn drop(self) {\n    print(self.lines)\n  }\n}\nfn main() {\n  const logs = [Log(lines: 1)]\n  let l = logs[0]\n  l.lines = 2\n}";
    assert_eq!(warnings(src), Vec::<String>::new());
}

#[test]
fn a_repeated_record_arm_is_named_as_a_record() {
    let src = "type P {\n  x: Int\n}\nfn f(p: P) -> Int {\n  match p {\n    P(x) => x\n    P(x) => x + 1\n  }\n}";
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    let messages: Vec<&str> = checked
        .warnings
        .iter()
        .map(|w| w.message.as_str())
        .collect();
    assert!(
        messages
            .iter()
            .any(|m| m.contains("every value of that record type first")),
        "{messages:?}"
    );
}

#[test]
fn an_is_check_known_while_compiling_names_the_value() {
    // The value's own name, and "an" before a vowel (spec 2.15).
    let cases = [
        (
            "fn main() {\n  const n = 3\n  print(n is Int)\n}",
            "`n` is an `Int`, so this is always true (spec 2.15)",
        ),
        (
            "fn main() {\n  const s = \"a\"\n  print(s is Int)\n}",
            "`s` is a `String`, so this is always false (spec 2.15)",
        ),
        (
            "fn two() -> Int {\n  2\n}\n\nfn main() {\n  print(two() is Int)\n}",
            "the result of `two` is an `Int`, so this is always true (spec 2.15)",
        ),
    ];
    for (src, want) in cases {
        let mut parsed = kavach_parser::parse(src);
        let resolved = kavach_resolver::resolve(&parsed.file);
        let checked = check(&mut parsed.file, &resolved, src, Options::default());
        let messages: Vec<&str> = (checked.warnings.iter())
            .map(|w| w.message.as_str())
            .collect();
        assert_eq!(messages, [want], "{src}");
    }
}
