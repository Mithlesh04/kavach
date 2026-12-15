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

/// Messages spec 13.6's table gives `check` on purpose: a `Decimal`'s
/// numbers out of their range (a maintainer, 2026-12-10).
const CHECK_ON_PURPOSE: &[&str] = &["`digits` is from", "`places` is from"];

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
        if first.code == "check" && !CHECK_ON_PURPOSE.iter().any(|t| first.text.starts_with(t)) {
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

/// The same error says how to bring the module in, where `src/` is not the
/// answer: a file in no project, and a standard module without its `std.`.
#[test]
fn a_missing_module_says_how_to_bring_it_in() {
    let lone = std::env::temp_dir().join("kavach-lone-file.kav");
    let main = |module: &str| {
        let src = format!("use {module}\n\nfn main() {{\n    print({module}.total())\n}}\n");
        compile(&src, &lone.to_string_lossy(), Options::default())
            .messages
            .first()
            .map(|m| (m.code, m.text.clone()))
            .expect("an error")
    };
    let (code, text) = main("maths");
    assert_eq!(code, "unknown-name");
    assert!(
        text.starts_with("there is no module `maths`: this file is in no project")
            && text.contains("`kavach new my-app`"),
        "{text}"
    );
    let (code, text) = main("json");
    assert_eq!(code, "unknown-name");
    assert!(text.contains("write `use std.json`"), "{text}");
}

/// Changing a `pub(read)` field outside its module, and making a record
/// with one there, are `private` mistakes (spec 13.6, 10.1).
#[test]
fn pub_read_mistakes_are_private() {
    let main = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../tests/conformance/10-modules/pub-read-fields-change-only-in-their-module/src/main.kav",
    );
    let sources = kavach_driver::project_sources(&main).expect("the project");
    let c = kavach_driver::compile_sources(sources, Options::default());
    let errors: Vec<_> = (c.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 6, "one for each marked line");
    for e in errors {
        assert_eq!(e.code, "private", "{}", e.text);
    }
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
            "type S = A(n: Int) | B\n\nfn main() {\n    print(S.C(n: 1))\n}\n",
            "`S` has no variant `C`",
            "unknown-name",
        ),
        (
            "type S = A | B\n\nfn main() {\n    const s: S = S.C\n    print(s)\n}\n",
            "`S` has no variant `C`",
            "unknown-name",
        ),
        (
            "type S = A | B\n\ntype L = R | G\n\nfn main() {\n    match S.A {\n        S.A => print(1)\n        L.R => print(2)\n        _ => print(3)\n    }\n}\n",
            "is a variant of `L`, but this value is `S`",
            "type-mismatch",
        ),
        (
            "type P {\n    n: Int\n}\n\nfn main() {\n    print(P.make(1))\n}\n",
            "has no function `make`",
            "no-method",
        ),
        (
            "fn main() {\n    print(Int.make(1))\n}\n",
            "has no function `make`",
            "no-method",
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

/// The first warning's code and text for `src`.
fn first_warning(src: &str) -> (&'static str, String) {
    let c = compile(src, "main.kav", Options::default());
    let first = (c.messages.iter())
        .find(|m| m.severity == Severity::Warning)
        .unwrap_or_else(|| panic!("no warning for:\n{src}"));
    (first.code, first.text.clone())
}

/// The code of each common mistake, as spec 13.6's table names it: a
/// program, words of its first error, and that error's code.
#[test]
fn common_mistakes_have_the_codes_the_spec_names() {
    let cases = [
        (
            "type E = Bad\n\nfn f() -> Int {\n    fail E.Bad\n}\n\nfn main() {\n    print(f())\n}\n",
            "has no `!` in its signature",
            "can-fail",
        ),
        (
            "fn bump(inout n: Int) {\n    n += 1\n}\n\nfn main() {\n    const _g = bump\n}\n",
            "can't be a function value",
            "wrong-place",
        ),
        (
            "fn f(n: Int) -> Int {\n    n\n}\n\nfn main() {\n    print(f(\"a\"))\n}\n",
            "expected `Int`, found `String`",
            "type-mismatch",
        ),
        (
            "fn main() {\n    print(true + 1)\n}\n",
            "expected a number, found `Bool`",
            "operators",
        ),
        (
            "fn main() {\n    const xs = [1]\n    print(xs.first() + 1)\n}\n",
            "it may be `none`",
            "type-mismatch",
        ),
        (
            "fn main() {\n    print({\"a\": 1} < {\"b\": 2})\n}\n",
            "needs values with an order",
            "operators",
        ),
        (
            "fn main() {\n    let b = TextBuilder()\n    b.push('a')\n    print(b.to_string())\n}\n",
            "takes a `String` or a `StrView`",
            "type-mismatch",
        ),
        (
            "fn main() {\n    const big: Int = 9223372036854775807 + 1\n    print(big)\n}\n",
            "doesn't fit in `Int`",
            "always-fails",
        ),
        (
            "fn main() {\n    let x = 1\n    if x = 4 {\n        print(x)\n    }\n}\n",
            "`=` sets a variable",
            "not-kavach",
        ),
        (
            "fn main() {\n    const size: UInt8 = 3\n    print(-size)\n}\n",
            "has no sign",
            "operators",
        ),
        (
            "fn main() {\n    print(Int(true))\n}\n",
            "can't convert `Bool` to `Int`",
            "type-mismatch",
        ),
        (
            "fn main() {\n    const s: Stream<Int> = [1, 2]\n    print(s.count(x => x > 0))\n    print(s.count(x => x > 1))\n}\n",
            "a stream is read once",
            "read-once",
        ),
        (
            "fn main() {\n    const s: Stream<Int> = [1, 2]\n    print(s == [1, 2])\n}\n",
            "`==` on a stream needs every item",
            "operators",
        ),
        (
            "fn main() {\n    const xs = List<Int>.capacity(5)\n    print(xs.len())\n}\n",
            "the limit is known while compiling",
            "literal",
        ),
        (
            "fn main() {\n    const xs: [Int]<max: 99999999999> = []\n    print(xs.len())\n}\n",
            "a limit is from 0 to 4,294,967,294",
            "literal",
        ),
        (
            "fn main() {\n    const xs = [1, 2, 3]\n    print(xs[0:3:0])\n}\n",
            "the step of a slice can't be 0",
            "always-fails",
        ),
        (
            "fn main() {\n    const room = 0\n    const (_s, _r) = Channel<Int>(capacity: room)\n}\n",
            "capacity must be at least 1",
            "literal",
        ),
        (
            "fn main() {\n    let xs = [1]\n    xs.append(2)\n    print(xs)\n}\n",
            "Kavach's is `push(x)`",
            "not-kavach",
        ),
        (
            "fn main() {\n    print(\"tea\".length)\n}\n",
            "Kavach's is the method `len()`",
            "not-kavach",
        ),
        (
            "fn main() {\n    const rate: Decimal = 1.5\n    print(rate ** 2)\n}\n",
            "not on `Decimal`",
            "operators",
        ),
        (
            "fn half(x: Int = -4) -> Int\n    require x > 0\n{\n    x / 2\n}\n\nfn main() {\n    print(half())\n}\n",
            "always breaks `require x > 0`",
            "always-fails",
        ),
        (
            "use std.tensor\n\nfn main() {\n    const m = tensor.of([1.0, 2.0])\n    print(2.0 * m)\n}\n",
            "goes on the left of `*`",
            "operators",
        ),
        (
            "fn main() {\n    const xs = [1, 2]\n    if 1 in xs {\n        print(1)\n    }\n}\n",
            "write `xs.contains(x)`",
            "not-kavach",
        ),
        (
            "fn main() {\n    const settings = {\"port\": 1}\n    const [port = 0] = settings\n    print(port)\n}\n",
            "a dict pattern is written with braces",
            "syntax",
        ),
        (
            "fn add(a: Int, b: Int) -> Int {\n    a + b\n}\n\nfn main() {\n    const f = add\n    print(f(a: 1, b: 2))\n}\n",
            "whose parameters have no names",
            "arguments",
        ),
        (
            "type Shape = Rect(width: Int, height: Int) | Dot\n\nfn main() {\n    match Shape.Dot {\n        Shape.Rect(height, w) => print(height + w)\n        Shape.Dot => print(0)\n    }\n}\n",
            "takes the field of that name",
            "arguments",
        ),
        (
            "fn main() {\n    fn double(n: Int) -> Int {\n        n * 2\n    }\n    print(double(4))\n}\n",
            "can't be declared inside a function",
            "wrong-place",
        ),
        (
            "fn main() {\n    const (_s, r) = Channel<Int>(capacity: 1)\n    select {\n        r.try_take() => print(1),\n    }\n}\n",
            "a `select` arm waits with",
            "select",
        ),
        (
            "fn main() {\n    const (s, _r) = Channel<Int>(capacity: 1)\n    select {\n        s.put(1) => print(1),\n        else => print(2),\n    }\n}\n",
            "this `else` never runs",
            "select",
        ),
        (
            "fn half(n: Int) -> Int {\n    require n > 0\n    n / 2\n}\n\nfn main() {\n    print(half(4))\n}\n",
            "goes in the function's signature",
            "contract",
        ),
        (
            "fn twice(n: Int) -> Int {\n    invariant n > 0\n    n * 2\n}\n\nfn main() {\n    print(twice(4))\n}\n",
            "goes in a type's body",
            "contract",
        ),
        (
            "fn show(n: Int) -> Int\n    ensure result == n\n    uses Console\n{\n    print(n)\n    n\n}\n\nfn main() {\n    print(show(4))\n}\n",
            "`uses` must come before `ensure`",
            "contract",
        ),
    ];
    for (src, words, code) in cases {
        let (got, text) = first_error(src, "main.kav");
        assert!(text.contains(words), "{text}\n{src}");
        assert_eq!(got, code, "{text}");
    }
    let warnings = [
        (
            "deprecated \"use g instead\" fix g()\nfn f() -> Int {\n    1\n}\n\nfn g() -> Int {\n    2\n}\n\nfn main() {\n    print(f())\n}\n",
            "is deprecated",
            "deprecated",
        ),
        (
            "fn main() {\n    const x = 5\n    match x {\n        _ => print(1)\n        3 => print(2)\n    }\n}\n",
            "this arm never matches",
            "never-runs",
        ),
        (
            "fn main() {\n    const xs = [1]\n    print(xs.first().unwrap())\n}\n",
            "unwrap",
            "unwrap",
        ),
    ];
    for (src, words, code) in warnings {
        let (got, text) = first_warning(src);
        assert!(text.contains(words), "{text}\n{src}");
        assert_eq!(got, code, "{text}");
    }
}
