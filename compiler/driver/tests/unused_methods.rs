// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which methods get the "never called" warning (spec 10.1): those no call
//! reaches, whatever else has their name. Every way to reach one is here.

use kavach_driver::{Options, Source, compile_sources};

/// The methods of `files` (the first is the entry) said to be unused.
fn unused(files: &[(&str, &str)]) -> Vec<String> {
    let source = |(module, text): &(&str, &str)| Source {
        path: format!("src/{module}.kav"),
        module: module.to_string(),
        text: text.to_string(),
        package: String::new(),
    };
    let c = compile_sources(files.iter().map(source).collect(), Options::default());
    (c.messages.iter())
        .filter(|m| m.code == "unused" && m.text.contains("call"))
        .map(|m| m.text.split('`').nth(1).unwrap_or_default().to_string())
        .collect()
}

const TYPES: &str = "interface Pays {
    fn pay(self, n: Int) -> Int
}

type Card: Pays {
    n: Int

    fn pay(self, n: Int) -> Int { self.n - n }
    fn tested(self) -> Int { self.n }
    fn valid(self) -> Bool { self.n > 0 }
    fn total(self) -> Int { self.n }
    fn held(self) -> Int { self.n }
    fn spare(self) -> Int { self.n }
}

type Purse {
    n: Int

    fn pay(self) -> Int { self.n }
    fn total(self) -> Int { self.n }
    fn held(self) -> Int { self.n }
    fn half(n: Int) -> Int { n / 2 }
    fn made() -> Purse { Purse(n: 1) }
    fn chained(self) -> Purse { self }
}

extend Purse {
    fn added(self) -> Int { self.n }
    fn total_added(self) -> Int { self.n }
}

extend Int {
    fn total(self) -> Int { self }
}

type Pile<T> {
    items: [T]

    fn top(self) -> T? { self.items.last() }
    fn total(self) -> Int { self.items.len() }
}

fn paid<T: Pays>(x: T) -> Int {
    x.pay(1)
}

fn checked(c: Card) -> Int
    require c.valid()
{
    c.n
}

test \"a card\" {
    assert Card(n: 1).tested() == 1
}

fn main() {
    const c = Card(n: 3)
    const p: Purse? = Purse(n: 2)
    print(paid(c), checked(c), [c].sum(.total()), p?.held() ?? 0)
    print([4].map(Purse.half), Purse.made().chained().added())
    print(Pile(items: [1]).top())
}
";

#[test]
fn a_method_is_used_by_the_calls_that_reach_it() {
    let found = unused(&[("main", TYPES)]);
    assert_eq!(
        found,
        [
            "Card.held",
            "Card.spare",
            "Purse.pay",
            "Purse.total",
            "total_added",
            "total",
            "Pile.total"
        ]
    );
}

#[test]
fn a_method_another_file_calls_is_used() {
    let shop = "pub type Order {\n    pub n: Int\n\n    pub fn total(self) -> Int { self.n }\n    fn tax(self) -> Int { self.n }\n}\n\npub type Bill {\n    pub n: Int\n\n    pub fn total(self) -> Int { self.n }\n}\n";
    let main = "use shop\n\nfn main() {\n    const o = shop.Order(n: 1)\n    print(o.total(), o.tax(), shop.Bill(n: 2).n)\n}\n";
    assert_eq!(unused(&[("main", main), ("shop", shop)]), ["Bill.total"]);
}

#[test]
fn counting_from_the_end_calls_len() {
    let row = "type Row: Index<Int, Int> {\n    n: Int\n\n    fn index(self, key: Int) -> Int { key }\n    fn len(self) -> Int { self.n }\n}\n\nfn main() {\n    print(Row(n: 3)[KEY])\n}\n";
    assert_eq!(unused(&[("main", &row.replace("KEY", "#1"))]), [""; 0]);
    assert_eq!(unused(&[("main", &row.replace("KEY", "1"))]), ["Row.len"]);
}

#[test]
fn wrong_code_may_be_the_call() {
    let types = "type A {\n    n: Int\n\n    fn f(self) -> Int { self.n }\n    fn g(self) -> Int { self.n }\n}\n\n";
    let main = format!("{types}fn main() {{\n    const a: String = 1\n    print(a.f())\n}}\n");
    assert_eq!(unused(&[("main", &main)]), ["A.g"]);
}
