// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Programs where one function of built code serves values of one generic
//! type with different limits (spec 2.1): the type's `display`, its
//! `drop`, and its `invariant`s for values read from JSON. When the
//! limits matter to it, the program isn't built; when they don't, it runs
//! as in the interpreter.

/// Each program's name, whether it is refused, and its code.
pub const PROGRAMS: &[(&str, bool, &str)] = &[
    (
        "a display that adds",
        true,
        "type Pair<T: Number>: Display {
    a: T
    b: T

    fn display(self) -> String { `{self.a + self.b}` }
}

fn main() {
    const small: Int<range: 0..=10> = 4
    const large: Int = 80
    print(Pair(a: small, b: small), Pair(a: large, b: large))
}",
    ),
    (
        "a display that calls a method that adds",
        true,
        "type Pair<T: Number>: Display {
    a: T
    b: T

    fn total(self) -> T { self.a + self.b }

    fn display(self) -> String { `{self.total()}` }
}

type Row {
    pair: Pair<Int<range: 0..=100>>
}

fn main() {
    const large: Int = 80
    print(Pair(a: large, b: large), Row(pair: Pair(a: 4, b: 5)))
}",
    ),
    (
        "a display that only shows",
        false,
        "type Pair<T: Number>: Display {
    a: T
    b: T

    fn label(self) -> String { `<{self.a}, {self.b}>` }

    fn display(self) -> String { self.label() }
}

fn main() {
    const small: Int<range: 0..=10> = 4
    const large: Int = 80
    print(Pair(a: small, b: small), Pair(a: large, b: large))
}",
    ),
    (
        "a display of one type of number",
        false,
        "type Pair<T: Number>: Display {
    a: T
    b: T

    fn display(self) -> String { `{self.a + self.b}` }
}

fn main() {
    const small: Int<range: 0..=10> = 4
    print(Pair(a: small, b: small), [Pair(a: small, b: 6)])
}",
    ),
    (
        "a drop that adds",
        true,
        "type Pair<T: Number>: Drop {
    a: T
    b: T

    fn drop(self) { print(self.a + self.b) }
}

fn main() {
    const small: Int<range: 0..=10> = 4
    const large: Int = 80
    const _one = Pair(a: small, b: small)
    const _two = Pair(a: large, b: large)
}",
    ),
    (
        "an invariant of values read from JSON",
        true,
        r#"use std.json

type Pair<T: Number> {
    a: T
    b: T

    invariant a + b >= 0
}

fn main() ! JsonError {
    print(try json.decode<Pair<Int>>(`\{"a": 80, "b": 80}`))
    print(try json.decode<Pair<Int<range: 0..=100>>>(`\{"a": 8, "b": 9}`))
}"#,
    ),
];
