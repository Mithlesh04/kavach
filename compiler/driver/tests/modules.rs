// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a `use` path means in a program of several modules (spec 10.2).

use kavach_driver::{Options, Severity, Source, compile_sources};

/// The errors of a program of these modules, the first its entry.
fn errors(files: &[(&str, &str, &str)]) -> Vec<String> {
    let source = |(path, module, text): &(&str, &str, &str)| Source {
        path: path.to_string(),
        module: module.to_string(),
        text: text.to_string(),
        package: String::new(),
    };
    let compiled = compile_sources(files.iter().map(source).collect(), Options::default());
    (compiled.messages.into_iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| m.text)
        .collect()
}

/// `use value.first` is the name `first` of the module `value`, also when
/// the program has a module `first`.
#[test]
fn a_name_of_a_module_is_no_other_module() {
    let main =
        "use value.first\nuse value.first as one\n\nfn main() {\n    print(first + one)\n}\n";
    let found = errors(&[
        ("src/main.kav", "main", main),
        ("src/first.kav", "first", "pub const x = 1\n"),
        ("src/value.kav", "value", "pub const first = 7\n"),
    ]);
    assert!(found.is_empty(), "{found:?}");
}

/// In the library `shapes`, `use shapes.circle` is its module `circle`
/// (spec 10.12).
#[test]
fn a_library_writes_its_own_name_first() {
    let root = "use shapes.circle\n\npub fn area(r: Float) -> Float {\n    circle.area(r)\n}\n";
    let found = errors(&[
        ("src/lib.kav", "shapes", root),
        (
            "src/circle.kav",
            "circle",
            "pub fn area(r: Float) -> Float {\n    3.0 * r * r\n}\n",
        ),
    ]);
    assert!(found.is_empty(), "{found:?}");
}
