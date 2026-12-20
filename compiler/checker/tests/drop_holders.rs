// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which values may be or hold a `Drop` value (spec 6.1): an `inout`
//! argument that can't is lent to its call, so it changes in place there.

const TYPES: &str = "
type Guard: Drop {
    name: String

    fn drop(self) uses Console {
        print(self.name)
    }
}

interface Named {
    fn name(self) -> String
}

interface Plain {
    fn name(self) -> String
}

interface Boxed {
    fn name(self) -> String
}

type Door: Named {
    guard: Guard

    fn name(self) -> String {
        self.guard.name
    }
}

type Wall: Plain, Named {
    text: String

    fn name(self) -> String {
        self.text
    }
}

type Case<T>: Boxed {
    item: T

    fn name(self) -> String {
        \"case\"
    }
}

type Tree {
    title: String
    kids: [Tree]
    parent: Plain?
}

type House {
    trees: [Tree]
    front: Named
}

type Button {
    label: String
    on_click: fn() -> String
}

type Stop = Closed(door: Door) | Other

type Log {
    last: Error?
}
";

/// The parameters of `all` whose types may hold a `Drop` value, in order,
/// in a program of `types`, `all(params)` and the functions `more`.
fn holding(types: &str, params: &str, more: &str) -> Vec<String> {
    let src = format!("{types}\nfn all<T>({params}) {{\n}}\n\n{more}\nfn main() {{\n}}\n");
    let c = kavach_driver::compile(&src, "main.kav", Default::default());
    assert!(!c.has_errors(), "{}", c.render());
    let at = src.find("fn all").expect("`all`") as u32;
    let end = at + params.len() as u32 + 10;
    let mut found: Vec<(u32, String)> = (c.resolution.defs.iter().enumerate())
        .filter_map(|(d, def)| Some((def.span?.start, def.name.clone(), c.local_types.get(&d)?)))
        .filter(|(start, _, _)| (at..end).contains(start))
        .filter(|(_, _, t)| c.drop_holders.may_hold(t, &|_| true))
        .map(|(start, name, _)| (start, name))
        .collect();
    found.sort();
    found.into_iter().map(|(_, name)| name).collect()
}

const PARAMS: &str = "guard: Guard, guards: [Guard], by_name: {String: Guard}, maybe: Guard?, \
    pair: (Int, Guard), shared: Shared<Guard>, door: Door, named: Named, boxed: Boxed, \
    house: House, case_of_guard: Case<Guard>, stop: Stop, any: T, \
    n: Int, texts: [String], wall: Wall, plain: Plain, tree: Tree, case_of_int: Case<Int>, \
    button: Button, click: fn() -> String, log: Log";

const ALWAYS: [&str; 13] = [
    "guard",
    "guards",
    "by_name",
    "maybe",
    "pair",
    "shared",
    "door",
    "named",
    "boxed",
    "house",
    "case_of_guard",
    "stop",
    "any",
];

#[test]
fn a_type_holds_one_through_its_fields_and_what_implements_it() {
    // Lambdas that keep nothing, a number, another lambda, or only take a
    // `Guard`, leave functions without one.
    let more = "fn lambdas(n: Int, next: fn() -> Int) -> [fn() -> Int] {
    const names = [Guard(name: \"a\")].map(g => g.name)
    [() => 1, () => n + names.len(), () => next()]
}

fn check(n: Int) -> Int ! String {
    if n > 1 { fail \"too many\" }
    n
}
";
    assert_eq!(holding(TYPES, PARAMS, more), ALWAYS);
}

#[test]
fn a_function_holds_one_when_any_lambda_keeps_one() {
    for (how, more) in [
        (
            "a variable",
            "fn keep(door: Door) -> fn() -> String {\n    () => door.guard.name\n}\n",
        ),
        (
            "a variable of its own lambda",
            "fn keep() -> fn(Guard) -> (fn() -> String) {\n    (g: Guard) => () => g.name\n}\n",
        ),
        (
            "`self`",
            "extend Door {\n    fn keep(self) -> fn() -> String {\n        () => self.guard.name\n    }\n}\n",
        ),
    ] {
        let found = holding(TYPES, PARAMS, more);
        let functions = ["button", "click"].map(String::from);
        assert!(
            functions.iter().all(|f| found.contains(f)),
            "{how}: {found:?}"
        );
        assert!(!found.contains(&"tree".to_string()), "{how}: {found:?}");
    }
}

#[test]
fn an_error_holds_one_when_any_failure_gives_one() {
    let more =
        "fn check(g: Guard) -> Int ! Error {\n    fail Stop.Closed(door: Door(guard: g))\n}\n";
    let found = holding(TYPES, PARAMS, more);
    assert_eq!(found[..13], ALWAYS);
    assert_eq!(found[13..], ["log"]);
}

/// With no type that implements `Drop`, nothing holds one, not even a
/// value of a type parameter's type.
#[test]
fn nothing_holds_one_in_a_program_without_drop() {
    let types = TYPES.replace("type Guard: Drop", "type Guard");
    let more = "fn keep(door: Door) -> fn() -> String {\n    () => door.guard.name\n}\n";
    assert!(holding(&types, PARAMS, more).is_empty());
}
