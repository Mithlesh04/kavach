// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program's own `Shared` and `Channel` (spec 1.15, decision 0308): made
//! by their names, so one error where the name is the file's own, and
//! Kavach's in every other file.

use kavach_driver::{Message, Options, Severity, Source, compile_sources};

/// The errors of a program of several files, the first its entry. A
/// module `geo` is a package of its own.
fn errors(files: &[(&str, &str)]) -> Vec<Message> {
    let source = |(module, text): &(&str, &str)| Source {
        path: format!("src/{module}.kav"),
        module: module.to_string(),
        text: text.to_string(),
        package: if *module == "geo" { "geo" } else { "" }.to_string(),
    };
    let all = compile_sources(files.iter().map(source).collect(), Options::default());
    (all.messages.into_iter())
        .filter(|m| m.severity == Severity::Error)
        .collect()
}

const HELP: &str = "make the built-in one in a file that doesn't declare its own";

#[test]
fn making_the_built_in_one_beside_an_own_one_is_one_error() {
    for own in [
        "type NAME {\n    by: String\n}\n",
        "type NAME<T> {\n    by: T\n}\n",
        "type NAME = One | Two\n",
        "interface NAME {\n    fn size(self) -> Int\n}\n",
    ] {
        for (name, makes) in [
            (
                "Channel",
                "const (put, take) = Channel<String>(capacity: 2)",
            ),
            (
                "Channel",
                "const ends = Channel<Int>(capacity: 2, one_sender: true)",
            ),
            ("Shared", "const count = Shared(0)"),
            ("Shared", "const count = Shared<Int>(0)"),
        ] {
            let own = own.replace("NAME", name);
            let src = format!("{own}\nfn main() {{\n    {makes}\n}}\n");
            let found = errors(&[("main", &src)]);
            let whose = match own.starts_with("interface") {
                true => "the interface",
                false => "your type",
            };
            let here = format!("`{name}` here is {whose} from line 1, not the built-in `{name}`");
            assert!(
                matches!(found.as_slice(), [m] if m.text.contains(&here) && m.text.contains(HELP)),
                "{src}\n{found:?}"
            );
        }
    }
}

const TV: &str = "pub type Channel {\n    pub name: String\n}\n";
const ENDS: &str = "    const (put, take) = Channel<String>(capacity: 2)\n    put.put(\"a\")\n    print(take.try_take())\n";

#[test]
fn other_files_have_the_built_in_one() {
    // Beside `tv.Channel`, and beside another package's.
    for module in ["tv", "geo"] {
        let public = if module == "geo" { "pub(out)" } else { "pub" };
        let tv = TV.replacen("pub", public, 1);
        let main = format!(
            "use {module}\n\nfn main() {{\n{ENDS}    const c: {module}.Channel = {module}.Channel(name: \"b\")\n    print(c.name)\n}}\n"
        );
        let found = errors(&[("main", &main), (module, &tv)]);
        assert!(found.is_empty(), "{main}\n{found:?}");
        // Another package's never takes the bare name (10.2).
        let alone = format!(
            "use {module}.{{Channel}}\n\nfn main() {{\n    print(Channel(name: \"b\").name)\n}}\n"
        );
        let found = errors(&[("main", &alone), (module, &tv)]);
        assert_eq!(found.len(), usize::from(module == "geo"), "{found:?}");
    }
    // Brought in alone, the name is the program's there too.
    let main = format!("use tv.{{Channel}}\n\nfn main() {{\n{ENDS}}}\n");
    let found = errors(&[("main", &main), ("tv", TV)]);
    assert!(
        matches!(found.as_slice(), [m] if m.text.contains("your type from line 1 of src/tv.kav") && m.text.contains(HELP)),
        "{found:?}"
    );
    // `tv.Channel(…)` can't be meant as Kavach's: only its field is wrong.
    let main = "use tv\n\nfn main() {\n    print(tv.Channel(capacity: 2).name)\n}\n";
    let found = errors(&[("main", main), ("tv", TV)]);
    assert!(
        (found.iter()).all(|m| !m.text.contains("can't be made")) && !found.is_empty(),
        "{found:?}"
    );
}
