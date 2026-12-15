// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which names a program may reuse (spec 1.15), as tables: every built-in
//! name in every kind of declaration, names declared twice, and the help
//! line under an error about a name that hides another. What is allowed
//! runs in `tools/cli/tests/names.rs`.

use kavach_driver::{Message, Options, Severity, Source, compile, compile_sources};
use kavach_resolver::{CAPABILITIES, PRELUDE_FUNCTIONS, PRELUDE_TYPES};

fn errors(src: &str) -> Vec<Message> {
    let c = compile(src, "main.kav", Options::default());
    only_errors(c.messages)
}

fn only_errors(all: Vec<Message>) -> Vec<Message> {
    (all.into_iter())
        .filter(|m| m.severity == Severity::Error)
        .collect()
}

/// The errors of a program of several files, the first its entry.
fn errors_of(files: &[(&str, &str)]) -> Vec<Message> {
    let source = |(module, text): &(&str, &str)| Source {
        path: format!("src/{}.kav", module.replace('.', "/")),
        module: module.to_string(),
        text: text.to_string(),
        package: String::new(),
    };
    let sources = files.iter().map(source).collect();
    only_errors(compile_sources(sources, Options::default()).messages)
}

/// Each program gives an error of kind `duplicate` with the words.
fn all_refused(programs: Vec<(String, String)>) {
    let mut wrong = Vec::new();
    for (src, words) in &programs {
        let found = errors(src);
        if !(found.iter()).any(|m| m.code == "duplicate" && m.text.contains(words.as_str())) {
            let texts: Vec<&str> = found.iter().map(|m| m.text.as_str()).collect();
            wrong.push(format!("{src}\n  wanted: {words}\n  got: {texts:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        programs.len(),
        wrong.join("\n")
    );
}

#[test]
fn no_program_declares_a_builtin_function() {
    let forms = [
        "fn NAME(x: Int) -> Int {\n    x\n}\n\nfn main() {}\n",
        "pub fn NAME(x: Int) -> Int {\n    x\n}\n\nfn main() {}\n",
        "extern c \"c\" {\n    fn NAME(x: Int) -> Int\n}\n\nfn main() {}\n",
        "fn main() {\n    const NAME = (x: Int) => x + 1\n}\n",
        "fn each(NAME: fn(Int) -> Int) -> Int {\n    NAME(1)\n}\n\nfn main() {}\n",
        "fn each(NAME: (fn(Int) -> Int)?) -> Bool {\n    NAME == none\n}\n\nfn main() {}\n",
    ];
    let mut programs = Vec::new();
    for name in PRELUDE_FUNCTIONS {
        for form in forms {
            let words = format!("`{name}` is built into Kavach");
            programs.push((form.replace("NAME", name), words));
        }
    }
    assert!(programs.len() >= 72, "{}", programs.len());
    all_refused(programs);
}

#[test]
fn no_program_declares_a_builtin_type_or_capability() {
    let forms = [
        "type NAME {\n    n: Int\n}\n\nfn main() {}\n",
        "type NAME = One | Two\n\nfn main() {}\n",
        "type NAME = distinct Int\n\nfn main() {}\n",
        "interface NAME {\n    fn size(self) -> Int\n}\n\nfn main() {}\n",
        "capability NAME {\n    fn go(n: Int) -> Int ! Refused\n}\n\ntype Refused = Denied(reason: String)\n\nfn main() {}\n",
        "agent NAME {\n    on go() {}\n}\n\nfn main() {}\n",
        "fn same<NAME>(x: NAME) -> NAME {\n    x\n}\n\nfn main() {}\n",
        "type Box<NAME> {\n    item: NAME\n}\n\nfn main() {}\n",
    ];
    let mut programs = Vec::new();
    for (i, name) in PRELUDE_TYPES.iter().chain(CAPABILITIES).enumerate() {
        // Each name in two of the forms, each form with many names.
        for form in [forms[i % forms.len()], forms[(i + 3) % forms.len()]] {
            let words = format!("`{name}` is built into Kavach");
            programs.push((form.replace("NAME", name), words));
        }
    }
    for name in ["Fs", "Net", "Env", "Ai", "String", "Task", "Error"] {
        for form in forms {
            let words = format!("`{name}` is built into Kavach");
            programs.push((form.replace("NAME", name), words));
        }
    }
    all_refused(programs);
}

#[test]
fn one_scope_holds_a_name_once() {
    let declared = [
        "fn area() -> Int {\n    1\n}\n",
        "const area = 1\n",
        "use std.math as area\n",
        "literal area: String check area_ok\n",
    ];
    let types = [
        "type Item {\n    n: Int\n}\n",
        "type Item = One | Two\n",
        "interface Item {\n    fn size(self) -> Int\n}\n",
        "agent Item {\n    on go() {}\n}\n",
    ];
    let mut programs = Vec::new();
    for group in [declared, types] {
        for a in 0..group.len() {
            for b in (a + 1)..group.len() {
                let name = if group == declared { "area" } else { "Item" };
                programs.push((
                    format!("{}\n{}\nfn main() {{}}\n", group[a], group[b]),
                    format!("`{name}` is already declared in this scope"),
                ));
            }
        }
    }
    for (src, name) in [
        ("fn f(a: Int, a: Int) -> Int {\n    a\n}\n", "a"),
        ("fn f<T, T>(a: T) -> T {\n    a\n}\n", "T"),
        ("const (a, a) = (1, 2)\nprint(a)\n", "a"),
        ("const f = (a: Int, a: Int) => a\nprint(f(1, 2))\n", "a"),
        ("fn f() {\n    const a = 1\n    let a = 2\n}\n", "a"),
    ] {
        let words = format!("`{name}` is already declared in this scope");
        programs.push((src.to_string(), words));
    }
    all_refused(programs);
}

#[test]
fn a_use_never_replaces_a_name() {
    let orders = "pub fn total() -> Int {\n    2\n}\n\npub type Item {\n    pub n: Int\n}\n";
    let cases = [
        (
            "use orders.{total}\n\nfn total() -> Int {\n    1\n}\n\nfn main() {}\n",
            "`use orders.total as orders_total`",
        ),
        (
            "use orders\n\nfn orders() -> Int {\n    1\n}\n\nfn main() {}\n",
            "`orders` is already declared in this file",
        ),
        (
            "use orders.{Item}\nuse stock.{Item}\n\nfn main() {}\n",
            "`use stock.Item as stock_Item`",
        ),
        (
            "use orders.total as units\nuse stock.{units}\n\nfn main() {}\n",
            "`units` is already declared in this file",
        ),
        (
            "use shop.part\nuse depot.part\n\nfn main() {}\n",
            "`use depot.part as depot_part`",
        ),
        (
            "use math\nuse std.math\n\nfn main() {}\n",
            "`math` is already declared in this file",
        ),
    ];
    for (main, words) in cases {
        let found = errors_of(&[
            ("main", main),
            ("orders", orders),
            (
                "stock",
                "pub type Item {\n    pub n: Int\n}\n\npub fn units() -> Int {\n    3\n}\n",
            ),
            ("shop.part", orders),
            ("depot.part", orders),
            ("math", orders),
        ]);
        assert!(
            (found.iter()).any(|m| m.code == "duplicate" && m.text.contains(words)),
            "{main}\n{found:?}"
        );
    }
    // The same thing brought in twice is one meaning.
    let twice = "use orders.{total}\nuse orders.{total}\n\nfn main() {\n    print(total())\n}\n";
    let found = errors_of(&[("main", twice), ("orders", orders)]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn a_bare_builtin_name_stays_kavachs() {
    let log = "pub fn print(text: String) -> Int {\n    text.len()\n}\n";
    let through = "use log\n\nfn main() {\n    const n: Int = log.print(\"a\")\n    print(n)\n}\n";
    let found = errors_of(&[("main", through), ("log", log)]);
    assert!(found.is_empty(), "{found:?}");
    // In its own file, and in one that offers it on, `print` is built in:
    // it takes several values.
    let wraps = "pub fn print(text: String) {\n    print(\"log\", text, 1)\n}\n";
    let found = errors_of(&[
        ("main", "use log\n\nfn main() {\n    log.print(\"a\")\n}\n"),
        ("log", wraps),
    ]);
    assert!(found.is_empty(), "{found:?}");
    let offers = "pub use log.{print}\n\npub fn show() {\n    print(\"a\", 1)\n}\n";
    let main = "use facade\n\nfn main() {\n    facade.show()\n    facade.print(\"a\")\n}\n";
    let found = errors_of(&[("main", main), ("facade", offers), ("log", wraps)]);
    assert!(found.is_empty(), "{found:?}");
    for (main, log) in [
        ("use log.{print}\n\nfn main() {}\n", log),
        ("use log.print\n\nfn main() {}\n", log),
        (
            "use log.write as print\n\nfn main() {}\n",
            "pub fn write() {}\n",
        ),
        (
            "use log.Line as Task\n\nfn main() {}\n",
            "pub type Line {\n    pub n: Int\n}\n",
        ),
        ("use log\n\nfn main() {}\n", "fn print() {}\n"),
        ("use std.log.{debug}\n\nfn main() {}\n", log),
    ] {
        let found = errors_of(&[("main", main), ("log", log)]);
        assert!(
            (found.iter()).any(|m| m.code == "duplicate" && m.text.contains("built into Kavach")),
            "{main}\n{found:?}"
        );
    }
}

#[test]
fn an_error_says_what_a_hiding_name_is() {
    let cases = [
        (
            "use std.math\n\nfn main() {\n    let math = 5\n    print(math.sqrt(4.0))\n}\n",
            "help: `math` here is the variable from line 4, not the module `std.math`",
        ),
        (
            "fn main() {\n    const env = \"prod\"\n    print(env(\"HOME\"))\n}\n",
            "help: `env` here is the variable from line 2, not Kavach's built-in `env`",
        ),
        (
            "const env = \"prod\"\n\nfn main() {\n    print(env(\"HOME\"))\n}\n",
            "help: `env` here is the constant from line 1, not Kavach's built-in `env`",
        ),
        (
            "fn total() -> Int {\n    3\n}\n\nfn f(total: Int) -> Int {\n    total()\n}\n\nfn main() {}\n",
            "help: `total` here is the parameter from line 5, not the function from line 1",
        ),
        (
            "fn main() {\n    const x = \"a\"\n    if x == \"a\" {\n        const x = 1\n        print(x.upper())\n    }\n}\n",
            "help: `x` here is the variable from line 4, not the variable from line 2",
        ),
        (
            "fn f(n: String) {\n    for n in 0..2 {\n        print(n.upper())\n    }\n}\n\nfn main() {}\n",
            "help: `n` here is the variable from line 2, not the parameter from line 1",
        ),
        (
            "type Item {\n    n: Int\n}\n\nfn f<Item>(x: Item) -> Int {\n    x.n\n}\n\nfn main() {\n    const y: Item = 5\n}\n",
            "",
        ),
        (
            "const result = \"a\"\n\nfn f(n: Int) -> Int\n    ensure result.upper() == \"A\"\n{\n    n\n}\n\nfn main() {}\n",
            "help: `result` here is the value the function returns, not the constant from line 1",
        ),
    ];
    for (src, words) in cases {
        let found = errors(src);
        assert!(!found.is_empty(), "{src}");
        assert!(found.iter().any(|m| m.text.contains(words)), "{found:?}");
    }
    // No line where nothing is hidden.
    let found = errors("fn main() {\n    const x = 1\n    print(x.upper())\n}\n");
    assert!(
        found.iter().all(|m| !m.text.contains("here is")),
        "{found:?}"
    );
    // One in another file is named with its file.
    let found = errors_of(&[
        (
            "main",
            "use orders.{total}\n\nfn main() {\n    const total = 1\n    print(total())\n}\n",
        ),
        ("orders", "\npub fn total() -> Int {\n    2\n}\n"),
    ]);
    let words = "not the function from line 2 of src/orders.kav";
    assert!(found.iter().any(|m| m.text.contains(words)), "{found:?}");
}

#[test]
fn names_of_types_and_results() {
    all_refused(vec![
        (
            "type Order {\n    n: Int\n}\n\nfn main() {\n    let Order = 5\n}\n".into(),
            "`Order` is a type, so a variable can't have its name".into(),
        ),
        (
            "fn main() {\n    for String in 0..2 {}\n}\n".into(),
            "`String` is a type, so a variable can't have its name".into(),
        ),
        (
            "fn f(result: Int) -> Int\n    ensure result > 0\n{\n    result\n}\n\nfn main() {}\n"
                .into(),
            "a parameter of this function can't be named `result`".into(),
        ),
    ]);
    // Without an `ensure`, and in the body, it is an ordinary name.
    for src in [
        "fn f(result: Int) -> Int {\n    result\n}\n\nfn main() {\n    print(f(1))\n}\n",
        "fn f(n: Int) -> Int\n    ensure result > n\n{\n    const result = n + 1\n    result\n}\n\nfn main() {\n    print(f(1))\n}\n",
    ] {
        let found = errors(src);
        assert!(found.is_empty(), "{found:?}");
    }
}

#[test]
fn a_spot_read_two_ways_names_both() {
    for (src, words) in [
        (
            "fn main() {\n    const select = true\n    if select {\n        print(\"yes\")\n    }\n}\n",
            "to use the variable, write `(select)`",
        ),
        (
            "fn main() {\n    const select = 3\n    match select {\n        3 => print(\"three\")\n        _ => print(\"no\")\n    }\n}\n",
            "to use the variable, write `(select)`",
        ),
        (
            "test\"abc\"\n\nfn main() {}\n",
            "not a literal of the tag `test`",
        ),
    ] {
        let found = errors(src);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].text.contains(words), "{found:?}");
    }
    let found = errors(
        "fn main() {\n    const select = true\n    if (select) {\n        print(\"yes\")\n    }\n}\n",
    );
    assert!(found.is_empty(), "{found:?}");
}
