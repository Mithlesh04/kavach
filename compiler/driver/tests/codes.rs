// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every message has a code saying its kind (spec 13.6), given where the
//! message is made (decision 0165). No error the conformance tests expect
//! is the catch-all `check`: a new message names its kind.

use kavach_driver::{Options, Severity, compile};
use std::path::Path;

/// The single-file conformance tests that expect a compile error.
fn compile_error_tests() -> Vec<std::path::PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/conformance");
    let mut found = Vec::new();
    for chapter in std::fs::read_dir(&root).expect("the conformance tests") {
        let Ok(files) = std::fs::read_dir(chapter.expect("a chapter").path()) else {
            continue;
        };
        for file in files {
            let path = file.expect("a file").path();
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if path.extension().is_some_and(|e| e == "kav")
                && text.lines().any(|l| l == "// expect compile error")
            {
                found.push(path);
            }
        }
    }
    found
}

#[test]
fn every_expected_error_has_a_known_kind() {
    let tests = compile_error_tests();
    assert!(tests.len() > 100, "found {} tests", tests.len());
    let mut unknown = Vec::new();
    for path in tests {
        let src = std::fs::read_to_string(&path).expect("the test");
        let name = path.to_string_lossy().to_string();
        let c = compile(&src, &name, Options::default());
        let Some(first) = c.messages.iter().find(|m| m.severity == Severity::Error) else {
            continue;
        };
        if first.code == "check" {
            unknown.push(format!("{name}: {}", first.text));
        }
    }
    assert!(
        unknown.is_empty(),
        "give these messages their kind where they are made:\n{}",
        unknown.join("\n")
    );
}

#[test]
fn another_languages_habit_says_so_even_in_the_parser() {
    for src in [
        "fn main() {\n    let mut n = 1\n    print(n)\n}\n",
        "fn main() {\n    const x = 1;\n    print(x)\n}\n",
    ] {
        let c = compile(src, "main.kav", Options::default());
        assert_eq!(
            c.messages.first().map(|m| m.code),
            Some("not-kavach"),
            "{src}"
        );
    }
}

#[test]
fn syntax_errors_say_so() {
    let src = "fn main() {\n    print(1\n}\n";
    let c = compile(src, "main.kav", Options::default());
    assert_eq!(c.messages.first().map(|m| m.code), Some("syntax"));
}

/// A module that doesn't exist is an unknown name (spec 13.6).
#[test]
fn a_missing_module_is_an_unknown_name() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/10-modules/a-modules-members-are-what-it-offers/src");
    let main = root.join("main.kav");
    let mut sources = kavach_driver::project_sources(&main).expect("the project");
    sources[0].text = "use money\n\nfn main() {\n    print(money.total())\n}\n".to_string();
    let c = kavach_driver::compile_sources(sources, Options::default());
    let first = c.messages.first().expect("an error");
    assert!(
        first.text.starts_with("there is no module `money`"),
        "{}",
        first.text
    );
    assert_eq!(first.code, "unknown-name");
}

/// The first error's code and text for `src`, compiled as `name`.
fn first_error(src: &str, name: &str) -> (&'static str, String) {
    let c = compile(src, name, Options::default());
    let first = (c.messages.iter())
        .find(|m| m.severity == Severity::Error)
        .unwrap_or_else(|| panic!("no error for:\n{src}"));
    (first.code, first.text.clone())
}

/// Messages whose code is the row of spec 13.6's table that says what
/// they are about: each case is a program, words of its first error,
/// and that error's code.
#[test]
fn each_message_has_the_code_its_kind_is_given_in_the_spec() {
    let embeds = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/10-modules/main.kav")
        .to_string_lossy()
        .to_string();
    let cases = [
        (
            "fn f(x: Shap) {}\n\nfn main() {}\n",
            "is not a known type",
            "unknown-name",
        ),
        (
            "fn main() {\n    match 1 {\n        Missing => print(1)\n        _ => print(2)\n    }\n}\n",
            "is not a variant of any type",
            "unknown-name",
        ),
        (
            "type Color = Red | Green\n\nfn main() {\n    match Color.Red {\n        Color.Blue => print(1)\n        _ => print(2)\n    }\n}\n",
            "has no variant",
            "unknown-name",
        ),
        (
            "fn f() {}\n\nfn main() {\n    f = 1\n}\n",
            "can't be assigned to",
            "cannot-change",
        ),
        (
            "type Color = Red | Red\n\nfn main() {}\n",
            "already a variant of",
            "duplicate",
        ),
        (
            "type P {\n    x: Int\n    x: Int\n}\n\nfn main() {}\n",
            "declared twice",
            "duplicate",
        ),
        (
            "fn main() {\n    print((x: 1, x: 2))\n}\n",
            "written twice",
            "duplicate",
        ),
        (
            "fn f(p: (x: Int, x: Int)) {}\n\nfn main() {}\n",
            "written twice",
            "duplicate",
        ),
        (
            "type B {\n    n: Int\n\n    fn size(self) -> Int { self.n }\n    fn size(self) -> Int { self.n }\n}\n\nfn main() {}\n",
            "written twice",
            "duplicate",
        ),
        (
            "fn main() {\n    print(Int.max)\n}\n",
            "isn't Kavach",
            "not-kavach",
        ),
        (
            "fn main() {\n    print(Int.size)\n}\n",
            "has no `size`",
            "no-field",
        ),
        (
            "fn f(n: Int) {\n    print(Decimal<digits: n, places: 0>(1))\n}\n\nfn main() {}\n",
            "known while compiling",
            "check",
        ),
        (
            "use std.json\n\nfn main() ! Error {\n    print(try json.decode<fn(Int) -> Int>(\"1\"))\n}\n",
            "can't be read from JSON",
            "type-mismatch",
        ),
        (
            "fn keep(xs: [Int]) -> [Int] {\n    xs\n}\n\nfn main() {\n    print(keep([1].freeze()))\n}\n",
            "where a plain type is written",
            "type-mismatch",
        ),
        (
            "fn main() {\n    print(embed(\"\"))\n}\n",
            "the path is empty",
            "embedded-file",
        ),
        (
            "fn main() {\n    print(embed_dir(\"README.md\"))\n}\n",
            "`embed_dir` takes a folder",
            "embedded-file",
        ),
    ];
    for (src, words, code) in cases {
        let (got, text) = first_error(src, &embeds);
        assert!(text.contains(words), "{text}\n{src}");
        assert_eq!(got, code, "{text}");
    }
}

/// A test file with no module beside it is `check`: none of 13.6's
/// other rows is about it.
#[test]
fn a_test_file_with_no_module_is_another_kind() {
    use kavach_driver::Source;
    let sources = vec![
        Source::single("main.kav", "fn main() {}\n"),
        Source::single("orders.test.kav", "test \"t\" {\n    assert 1 == 1\n}\n"),
    ];
    let c = kavach_driver::compile_sources(sources, Options::default());
    let first = (c.messages.iter()).find(|m| m.severity == Severity::Error);
    let first = first.expect("an error");
    assert!(first.text.contains("holds the tests of"), "{}", first.text);
    assert_eq!(first.code, "check");
}
