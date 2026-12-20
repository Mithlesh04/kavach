// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Messages that name the program's own types and counts read right:
//! "an `Int`", "no values", the type that was written. One row each: a
//! program and a piece of its one error's text.

use kavach_checker::{Options, check};

/// The messages from parsing, resolving and checking `src`.
fn messages(src: &str) -> Vec<String> {
    let mut parsed = kavach_parser::parse(src);
    let resolved = kavach_resolver::resolve(&parsed.file);
    let checked = check(&mut parsed.file, &resolved, src, Options::default());
    let syntax = parsed.errors.iter().map(|e| e.message.clone());
    let later = (resolved.errors.iter())
        .chain(&checked.errors)
        .map(|e| e.message.clone());
    syntax.chain(later).collect()
}

const USER: &str = "type User {\n    id: Int\n    name: String\n}\n";

#[test]
fn messages_name_what_was_written() {
    let partial_ticket = format!(
        "{USER}type Ticket {{\n    id: String\n    seat: Int\n}}\nfn main() {{\n    const anna = User(id: 1, name: \"Anna\")\n    const changes: partial Ticket = (id: \"B-12\")\n    print(anna with changes)\n}}\n"
    );
    let partial_product = format!(
        "{USER}type Product {{\n    id: Int\n    title: String\n}}\nfn rename(u: User, changes: (partial Product)) -> User {{\n    u with changes\n}}\nfn main() {{\n    print(rename(User(id: 1, name: \"Anna\"), (title: \"Soda\")))\n}}\n"
    );
    let cases: Vec<(String, &str)> = vec![
        (
            "fn main() {\n    let a = 0\n    let b = 0\n    const n: Int = 5\n    (a, b) = n\n    print(a + b)\n}".into(),
            "the right side is an `Int`, not a tuple",
        ),
        (partial_ticket, "field `id` is an `Int` in `User`, and a `String?` in the changes"),
        (
            partial_product,
            "`User` has no field `title`, and the changes, `partial Product`",
        ),
        (
            "type Batch<T, size: Int> {\n    items: [T]\n}\nfn main() {\n    const b: Batch<String, size: Int> = Batch<String, size: 2>(items: [\"soda\"])\n    print(b.items)\n}".into(),
            "as `Batch<Int, size: 3>`",
        ),
        (
            "type Shelf<T> {\n    items: [T]\n}\nextend<U> Shelf<Int> {\n    fn count(self) -> Int {\n        self.items.len()\n    }\n}\nfn main() {\n    print(Shelf(items: [2, 3]).count())\n}".into(),
            "as `extend<U> Shelf<U>`",
        ),
        (
            "type Names = [String]\nfn main() {\n    provide Names = [\"Anna\", \"Liam\"] {\n        print(\"hello\")\n    }\n}".into(),
            "as `type Names { value: [String] }`",
        ),
        (
            "interface Priced {\n    fn price(self, count: Int) -> Int\n}\ntype Muffin: Priced {\n    euros: Int\n\n    fn price(self) -> Int {\n        self.euros\n    }\n}\nfn main() {\n    print(Muffin(euros: 3).price())\n}".into(),
            "`Muffin.price` takes no values, and `Priced.price` takes 1 value",
        ),
        (
            "interface Shelf {\n    fn first<T>(self, items: [T]) -> T?\n}\ntype Kiosk: Shelf {\n    name: String\n\n    fn first(self, items: [String]) -> String? {\n        items.first()\n    }\n}\nfn main() {\n    print(Kiosk(name: \"Berlin\").first([\"soda\"]))\n}".into(),
            "`Kiosk.first` has no type parameters, and `Shelf.first` has 1 type parameter",
        ),
        (
            "fn wrap<T>(x: T, n: Int) -> Int {\n    if n == 0 {\n        return 0\n    }\n    1 + unwrap([x], n - 1)\n}\nfn unwrap<T>(x: T, n: Int) -> Int {\n    wrap(x, n)\n}\nfn main() {\n    print(wrap(1, 3))\n}".into(),
            "gives `unwrap` `[T]` for its parameter `T` (the `T` in `[T]` is this function's)",
        ),
    ];
    let wrong: Vec<String> = (cases.iter())
        .filter_map(|(src, want)| {
            let got = messages(src);
            let right = got.len() == 1 && got[0].contains(want);
            (!right).then(|| format!("want one message with {want:?}, got {got:?} in:\n{src}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}
