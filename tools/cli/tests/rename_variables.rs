// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A variable by its function's name, for `kavach rename` and `callers`
//! (spec 13.5).

use std::path::{Path, PathBuf};
use std::process::Command;

const SHOP: &str = "type Order {
    amount: Int

    fn doubled(self) -> Int {
        let sum = self.amount
        sum += self.amount
        sum
    }
}

fn total(orders: [Order]) -> Int {
    let sum = 0
    const amount = 1
    for order in orders {
        const { amount } = order
        sum += amount
    }
    sum + orders.map(o => o.amount + amount).sum(n => n)
}

fn main() {
    const order = Order(amount: 4)
    print(`{total([order])} {order.doubled()}`)
}
";

fn kavach(file: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(file.parent().unwrap())
        .output()
        .unwrap();
    let all = [out.stdout, out.stderr].concat();
    String::from_utf8_lossy(&all).replace("\r\n", "\n")
}

fn file(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("shop.kav");
    std::fs::write(&file, SHOP).unwrap();
    file
}

#[test]
fn a_variable_is_renamed_by_its_functions_name() {
    let f = file("rename-variables");
    let text = || std::fs::read_to_string(&f).unwrap();
    let rename = |name: &str, new: &str| kavach(&f, &["rename", name, new, "shop.kav"]);
    let before = kavach(&f, &["run", "shop.kav"]);
    assert_eq!(before, "9 8\n");

    // The other function's `sum`, and the method `sum`, stay.
    assert_eq!(rename("total.sum", "paid"), "shop.kav: 3 changes\n");
    let now = text();
    assert!(
        now.contains("paid + orders.map(o => o.amount + amount).sum(n => n)"),
        "{now}"
    );
    assert!(now.contains("let sum = self.amount"), "{now}");
    assert_eq!(
        rename("Order.doubled.sum", "twice"),
        "shop.kav: 3 changes\n"
    );

    // Two of one name: by the line.
    let several = rename("total.amount", "fee");
    let wanted = "`total.amount` is several variables: write `shop.total.amount:13` or `shop.total.amount:15`";
    assert!(several.contains(wanted), "{several}");
    assert_eq!(rename("total.amount:13", "fee"), "shop.kav: 2 changes\n");
    // The one the pattern takes keeps the field's name before it.
    assert_eq!(rename("total.amount", "price"), "shop.kav: 2 changes\n");
    let now = text();
    assert!(
        now.contains("const { amount: price } = order\n        paid += price"),
        "{now}"
    );
    assert!(now.contains("o.amount + fee"), "{now}");
    // A function's that has no name, and a loop's.
    assert_eq!(rename("total.o", "one"), "shop.kav: 2 changes\n");
    assert_eq!(rename("total.order", "next"), "shop.kav: 2 changes\n");
    assert_eq!(kavach(&f, &["run", "shop.kav"]), before);

    // Taken, and none.
    let was = text();
    for (name, new, why) in [
        ("total.paid", "fee", "nothing was changed"),
        ("total.paid", "Paid", "snake_case"),
        ("total.gone", "fee", "nothing named `total.gone`"),
        ("total.paid:3", "sum", "nothing named `total.paid:3`"),
    ] {
        let said = rename(name, new);
        assert!(said.contains(why), "{name}: {said}");
    }
    assert_eq!(text(), was);
}

/// `{ port }` and `Rect(width, height)` say which field or key they take.
#[test]
fn a_name_that_takes_a_field_keeps_it() {
    const TEXT: &str = "type Shape = Rect(width: Int, height: Int) | Square(width: Int)

fn area(s: Shape) -> Int {
    match s {
        Shape.Rect(height, width) => width * 10 + height,
        Shape.Square(side) => side,
    }
}

fn narrow(s: Shape) -> Int {
    match s {
        Shape.Rect(width, _) | Shape.Square(width) => width,
    }
}

fn main() {
    const ports = {\"web\": 1, \"db\": 2}
    const { web, \"db\": other } = ports
    const { db } = ports
    const [first, last] = [5, 6]
    print(`{web} {other} {db} {first} {last}`)
    print(`{area(Shape.Rect(width: 2, height: 3))} {area(Shape.Square(width: 4))} {narrow(Shape.Rect(width: 7, height: 8))}`)
}
";
    let f = file("rename-by-name");
    std::fs::write(&f, TEXT).unwrap();
    let before = kavach(&f, &["run", "shop.kav"]);
    assert!(before.ends_with("23 4 7\n"), "{before}");
    for (name, wanted) in [
        (
            "area.width",
            "Shape.Rect(height, width: new) => new * 10 + height,",
        ),
        ("area.side", "Shape.Square(new) => new,"),
        (
            "narrow.width",
            "Shape.Rect(width: new, _) | Shape.Square(width: new) => new,",
        ),
        ("main.web", "const { web: new, \"db\": other } = ports"),
        ("main.db", "const { db: new } = ports"),
        ("main.last", "const [first, new] = [5, 6]"),
    ] {
        std::fs::write(&f, TEXT).unwrap();
        let said = kavach(&f, &["rename", name, "new", "shop.kav"]);
        let now = std::fs::read_to_string(&f).unwrap();
        assert!(now.contains(wanted), "{name}: {said}{now}");
        assert_eq!(kavach(&f, &["run", "shop.kav"]), before);
    }
}

#[test]
fn callers_finds_a_variables_uses() {
    let f = file("uses-of-variables");
    assert_eq!(
        kavach(&f, &["callers", "total.sum", "shop.kav"]),
        "shop:16 in total: sum += amount\n\
         shop:18 in total: sum + orders.map(o => o.amount + amount).sum(n => n)\n"
    );
    assert_eq!(
        kavach(&f, &["callers", "total.amount:13", "shop.kav"]),
        "shop:18 in total: sum + orders.map(o => o.amount + amount).sum(n => n)\n"
    );
}

/// Two of one name on one line: by the column too.
#[test]
fn two_variables_on_one_line_are_told_apart_by_their_columns() {
    let f = file("rename-one-line");
    let src = "fn sums(n: [Int]) -> Int {\n    n.sum(i => i + 1) + n.sum(i => i * 2)\n}\n\nfn main() {\n    print(sums([1, 2]))\n}\n";
    std::fs::write(&f, src).unwrap();
    let rename = |name: &str| kavach(&f, &["rename", name, "item", "shop.kav"]);
    let several = rename("sums.i");
    let wanted = "write `shop.sums.i:2:11` or `shop.sums.i:2:31`";
    assert!(several.contains(wanted), "{several}");
    assert_eq!(rename("sums.i:2:31"), "shop.kav: 2 changes\n");
    assert_eq!(
        std::fs::read_to_string(&f).unwrap(),
        src.replace("i => i * 2", "item => item * 2")
    );
}
