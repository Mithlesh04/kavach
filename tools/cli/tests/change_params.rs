// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach edit add-param` and `kavach delete` of a parameter (spec 13.5):
//! every call follows, and adding one then deleting it gives the files back.

use std::path::{Path, PathBuf};
use std::process::Command;

const ORDERS: &str = "pub interface Priced {
    fn price(self, count: Int) -> Int
}

pub type Order: Priced {
    pub amount: Int

    pub fn price(self, count: Int) -> Int {
        self.amount * count
    }
}

pub type Gift: Priced {
    pub fn price(self, count: Int) -> Int { 0 }
}

/// The sum.
pub fn total(
    a: Int, // the first
    b: Int = 2
) -> Int
    require a >= 0
    example total(1) == 3
    example total(1, b: 4) == 5
{
    if a > 100 { return total(a - 100, b) }
    a + b
}

pub fn none_yet() -> Int { 7 }
";

const MAIN: &str = "use orders
use orders.{Gift, Order, Priced, total}

fn all(items: [Priced]) -> Int {
    items.sum(i => i.price(2))
}

fn main() {
    print(`{total(1)} {total(1, 2)} {total(b: 3, a: total(4, b: 5))}`)
    print(orders.total(
        1, // one
        2, // two
    ))
    print(5 |> total(6) |> total())
    print(`{orders.none_yet()} {all([Order(amount: 3), Gift()])}`)
}

test \"sums\" {
    assert total(total(1), 1) == 4
}
";

struct Shop(PathBuf);

impl Shop {
    fn new(name: &str) -> Shop {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let toml = "[package]\nname = \"shop\"\nversion = \"0.1.0\"\n";
        std::fs::write(dir.join("kavach.toml"), toml).unwrap();
        let shop = Shop(dir);
        shop.write(ORDERS, MAIN);
        shop
    }

    fn write(&self, orders: &str, main: &str) {
        std::fs::write(self.0.join("src/orders.kav"), orders).unwrap();
        std::fs::write(self.0.join("src/main.kav"), main).unwrap();
    }

    fn texts(&self) -> (String, String) {
        let text = |f: &str| std::fs::read_to_string(self.0.join(f)).unwrap();
        (text("src/orders.kav"), text("src/main.kav"))
    }

    fn kavach(&self, args: &[&str]) -> String {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap();
        let all = [out.stdout, out.stderr].concat();
        String::from_utf8_lossy(&all).replace("\r\n", "\n")
    }
}

fn has(text: &str, parts: &[&str]) {
    for part in parts {
        assert!(text.contains(part), "no {part:?} in\n{text}");
    }
}

#[test]
fn every_call_gets_the_new_parameters_value() {
    let shop = Shop::new("add-param");
    let before = shop.kavach(&["run", "src/main.kav"]);
    assert_eq!(before, "3 3 12\n3\n13\n7 6\n");
    let said = shop.kavach(&["edit", "add-param", "total", "rate: Int", "9"]);
    assert_eq!(said, "src/main.kav: 9 changes\nsrc/orders.kav: 4 changes\n");
    let (orders, main) = shop.texts();
    has(
        &orders,
        &[
            "    a: Int, // the first\n    b: Int = 2,\n    rate: Int,\n) -> Int",
            "example total(1, rate: 9) == 3",
            "example total(1, b: 4, rate: 9) == 5",
            "return total(a - 100, b, rate: 9)",
        ],
    );
    has(
        &main,
        &[
            "{total(1, rate: 9)} {total(1, 2, rate: 9)}",
            "{total(b: 3, a: total(4, b: 5, rate: 9), rate: 9)}",
            "        1, // one\n        2, // two\n        rate: 9,\n    ))",
            "5 |> total(6, rate: 9) |> total(rate: 9)",
            "total(total(1, rate: 9), 1, rate: 9) == 4",
        ],
    );
    // A warning that nothing uses `rate` yet comes after it.
    assert!(shop.kavach(&["run", "src/main.kav"]).starts_with(&before));

    // And back: only the comma after the last of several lines stays.
    let said = shop.kavach(&["delete", "total.rate"]);
    assert_eq!(said, "src/main.kav: 9 changes\nsrc/orders.kav: 4 changes\n");
    let (orders, main) = shop.texts();
    assert_eq!(orders, ORDERS.replace("b: Int = 2\n", "b: Int = 2,\n"));
    assert_eq!(main, MAIN);
}

#[test]
fn methods_of_one_interface_change_together() {
    let shop = Shop::new("add-param-methods");
    let before = shop.kavach(&["run", "src/main.kav"]);
    shop.kavach(&["edit", "add-param", "Priced.price", "off: Int", "1"]);
    let (orders, main) = shop.texts();
    assert_eq!(orders.matches("(self, count: Int, off: Int)").count(), 3);
    has(&main, &["i.price(2, off: 1)"]);
    assert!(shop.kavach(&["run", "src/main.kav"]).starts_with(&before));
    shop.kavach(&["delete", "Order.price.off"]);
    assert_eq!(shop.texts(), (ORDERS.into(), MAIN.into()));

    // The first parameter of a function with none.
    shop.kavach(&["edit", "add-param", "none_yet", "by: Int", "1"]);
    let (orders, main) = shop.texts();
    has(&orders, &["none_yet(by: Int) -> Int"]);
    has(&main, &["orders.none_yet(by: 1)"]);
    shop.kavach(&["delete", "none_yet.by"]);
    assert_eq!(shop.texts(), (ORDERS.into(), MAIN.into()));

    // With a default, no call changes.
    let said = shop.kavach(&["edit", "add-param", "none_yet", "by: Int = 3"]);
    assert_eq!(said, "src/orders.kav: 1 change\n");
}

#[test]
fn what_would_change_the_program_is_refused() {
    let shop = Shop::new("param-refused");
    for (args, why) in [
        (
            vec!["edit", "add-param", "none_yet", "by: Int"],
            "1 call of `none_yet` needs a value for `by`",
        ),
        (
            vec!["edit", "add-param", "none_yet", "by"],
            "`by` isn't a parameter",
        ),
        (
            vec!["edit", "add-param", "Order", "by: Int", "1"],
            "is no function",
        ),
        (
            vec!["edit", "add-param", "none_yet", "by: Int", "\"x\""],
            "nothing was changed",
        ),
        (
            vec!["edit", "add-param", "total", "a: Int", "1"],
            "nothing was changed",
        ),
        (
            vec!["delete", "total.a"],
            "`a` is used on lines 22, 26, 27 of",
        ),
    ] {
        let said = shop.kavach(&args);
        assert!(said.contains(why), "{args:?}: {said}");
        assert_eq!(shop.texts(), (ORDERS.into(), MAIN.into()), "{args:?}");
    }
    // A parameter that hides a constant the body reads.
    let orders = "const by = 7\n\npub fn none_yet() -> Int { by }\n";
    let main = "use orders\n\nfn main() {\n    print(orders.none_yet())\n}\n";
    shop.write(orders, main);
    let said = shop.kavach(&["edit", "add-param", "none_yet", "by: Int", "1"]);
    assert!(said.contains("by"), "{said}");
    assert_eq!(shop.texts(), (orders.into(), main.into()));
}

#[test]
fn what_an_argument_did_is_said_when_it_goes() {
    let shop = Shop::new("param-notes");
    let orders = "pub fn next() -> Int { 1 }\n\npub fn shown(a: Int, b: Int) -> Int { a }\n";
    let main = "use orders.{next, shown}\n\nfn main() {\n    print(shown(1, next()))\n    print(2 |> shown(3))\n}\n";
    shop.write(orders, main);
    let said = shop.kavach(&["delete", "shown.b"]);
    assert_eq!(
        said,
        "src/main.kav: 2 changes\nsrc/orders.kav: 1 change\n\
         note: src/main.kav:4 no longer runs `next()`\n"
    );
    let (_, main) = shop.texts();
    has(&main, &["print(shown(1))\n    print(2 |> shown())"]);

    let orders = "pub fn shown(a: Int, b: Int) -> Int { b }\n";
    let main = "use orders.{shown}\n\nfn main() {\n    print(2 |> shown(3))\n}\n";
    shop.write(orders, main);
    let said = shop.kavach(&["delete", "shown.a"]);
    assert!(
        said.contains("src/main.kav:4 gives `a` with `|>`"),
        "{said}"
    );
}

/// A package another member uses: its programs write one file's path in
/// two ways, and every file is changed once. The function is generic, and
/// its test file has a function of its own.
#[test]
fn every_member_of_the_workspace_follows() {
    let shop = Shop::new("params-members");
    let root = shop.0.join("members");
    let member = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n{more}")
    };
    let lib = "/// The first one, or `other`.
pub(out) fn first<T>(items: [T], other: T) -> T
    example first([1], 2) == 1
{
    items.first() ?? other
}
";
    let tests = "fn expect(n: Int) -> Int {
    first([n], 0)
}

test \"first\" {
    assert expect(3) == 3
    assert first<Int>([], 5) == 5
}
";
    let main = "use bags\n\nfn main() {\n    print(bags.first([7], 8))\n}\n";
    let uses = member("app", "\n[dependencies]\nbags = { path = \"../bags\" }\n");
    for (file, text) in [
        (
            "kavach.toml",
            "[workspace]\nmembers = [\"bags\", \"app\"]\n",
        ),
        ("bags/kavach.toml", &member("bags", "")),
        ("bags/src/lib.kav", lib),
        ("bags/src/lib.test.kav", tests),
        ("app/kavach.toml", &uses),
        ("app/src/main.kav", main),
    ] {
        let file = root.join(file);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let root = Shop(root);
    let read = |f: &str| std::fs::read_to_string(root.0.join(f)).unwrap();
    let files = [
        "bags/src/lib.kav",
        "bags/src/lib.test.kav",
        "app/src/main.kav",
    ];
    let before = files.map(read);

    let out = root.kavach(&["edit", "add-param", "bags.first", "extra: Int", "9"]);
    for file in files {
        assert_eq!(out.matches(file).count(), 1, "{file}: {out}");
    }
    has(
        &read(files[0]),
        &["other: T, extra: Int)", "first([1], 2, extra: 9) == 1"],
    );
    has(
        &read(files[1]),
        &["first([n], 0, extra: 9)", "first<Int>([], 5, extra: 9)"],
    );
    has(&read(files[2]), &["bags.first([7], 8, extra: 9)"]);
    root.kavach(&["delete", "bags.first.extra"]);
    assert_eq!(files.map(read), before);

    // As `find` writes a name of a test file.
    let out = root.kavach(&["edit", "add-param", "bags.test.expect", "more: Int", "1"]);
    has(&out, &["lib.test.kav: 2 changes"]);
    has(
        &read(files[1]),
        &["expect(n: Int, more: Int)", "expect(3, more: 1) == 3"],
    );
}
