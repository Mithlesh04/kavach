// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach rename` and `kavach edit` (spec 13.5): each finds every use, in
//! every file of the workspace, leaves the program doing what it did, and
//! writes nothing when the program would not compile.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const ORDERS: &str = r#"pub type Shape = Rect(width: Int, height: Int) | Circle(size: Int) | Square(size: Int)

pub interface Named {
    fn label(self) -> String
}

/// An order.
pub type Order: Named {
    pub id: Int
    pub amount: Int = 3 // euros

    invariant amount >= 0

    /// The label.
    fn label(self) -> String {
        `order {self.id}: {self.amount}`
    }

    pub fn doubled(self, times: Int = 2) -> Int {
        self.amount * times
    }
}

pub capability Pay {
    fn send(amount: Int) -> Int
}

pub type FakePay: Pay {
    fn send(self, amount: Int) -> Int { amount }
}

extend Order {
    pub fn tripled(self) -> Int { self.amount * 3 }
}

pub fn area(s: Shape) -> Int {
    match s {
        Shape.Rect(width, height) => width * height,
        Shape.Circle(size) => size,
        Shape.Square(size: n) => n,
    }
}

pub fn total_paid(orders: [Order]) -> Int {
    let sum = 0
    for { amount } in orders {
        sum += amount
    }
    const { amount, id: other } = orders[0]
    sum + amount + other + orders.sum(o => o.amount) + orders.map(o => o.amount).sum(n => n)
}
"#;

const MAIN: &str = r#"use orders
use orders.{Order, Shape}

agent Buyer {
    can orders.Pay.send { amount <= 5 }
    on buy(amount: Int) -> Int ! Error { try orders.Pay.send(amount) }
}

fn main() ! Error {
    const a = Order(id: 1, amount: 4)
    const b = a with { amount: 9 }
    print(orders.total_paid(orders: [a, b]))
    print(`{b.amount} {b.doubled(times: 3)} {b.label()} {b.tripled()}`)
    print(orders.area(Shape.Rect(width: 2, height: 3)))
    print(orders.area(Shape.Circle(size: 2)))
    const n: orders.Named = b
    print(n.label())
    const bot = Buyer.start(Pay: orders.FakePay())
    print(try bot.buy(3))
}

test "amounts" {
    assert Order(id: 1, amount: 4).amount == 4
}
"#;

/// A folder with these files, gone when it is dropped.
struct Project(PathBuf);

impl Project {
    fn new(name: &str, files: &[(&str, &str)]) -> Project {
        let dir = std::env::temp_dir().join(format!("kavach-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (path, text) in files {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        Project(dir)
    }

    fn shop(name: &str) -> Project {
        let toml = "[package]\nname = \"shop\"\nversion = \"0.1.0\"\n";
        Project::new(
            name,
            &[
                ("kavach.toml", toml),
                ("src/orders.kav", ORDERS),
                ("src/main.kav", MAIN),
            ],
        )
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }

    fn unchanged(&self) -> bool {
        self.read("src/orders.kav") == ORDERS && self.read("src/main.kav") == MAIN
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn kavach(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that reads no input may have ended.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// Each kind of name: what is renamed, and lines the files then have. The
/// program prints what it printed before.
#[test]
fn every_use_is_renamed_and_the_program_does_the_same() {
    let cases: &[(&str, &str, &[&str])] = &[
        // A field: made, read, changed, taken apart, in an `invariant`.
        (
            "Order.amount",
            "total",
            &[
                "Order(id: 1, total: 4)",
                "a with { total: 9 }",
                "invariant total >= 0",
                "for { total: amount } in orders {",
                "const { total: amount, id: other } = orders[0]",
                "orders.sum(o => o.total)",
                // An agent's rule is about the parameter of that name.
                "{ amount <= 5 }",
            ],
        ),
        // A variant's field, not the other variant's of the same name.
        (
            "Shape.Circle.size",
            "radius",
            &[
                "Circle(radius: Int) | Square(size: Int)",
                "Shape.Circle(radius: size) => size",
                "Shape.Circle(radius: 2)",
            ],
        ),
        (
            "Shape.Circle",
            "Round",
            &["Shape.Round(size) =>", "Shape.Round(size: 2)"],
        ),
        (
            "Shape",
            "Form",
            &["use orders.{Order, Form}", "Form.Rect(width: 2"],
        ),
        // An interface's method, with those that answer it.
        (
            "Named.label",
            "title",
            &["fn title(self) -> String {", "{b.title()}", "n.title()"],
        ),
        // A capability, its method and its parameter, in an agent's rules.
        (
            "Pay.send",
            "pay",
            &[
                "can orders.Pay.pay {",
                "try orders.Pay.pay(amount)",
                "fn pay(self,",
            ],
        ),
        (
            "Pay",
            "Payments",
            &["Buyer.start(Payments: ", "type FakePay: Payments {"],
        ),
        (
            "Pay.send.amount",
            "euros",
            &["fn send(euros: Int)", "{ euros <= 5 }"],
        ),
        // A parameter, with the arguments that name it.
        (
            "doubled.times",
            "by",
            &["self.amount * by", "b.doubled(by: 3)"],
        ),
        (
            "total_paid",
            "sum_paid",
            &["orders.sum_paid(orders: [a, b])"],
        ),
        ("tripled", "thrice", &["{b.thrice()}"]),
        (
            "Buyer",
            "Shopper",
            &["agent Shopper {", "Shopper.start(Pay: "],
        ),
    ];
    let p = Project::shop("rename-all");
    let before = text(&kavach(&p.0, &["run"], ""));
    assert!(before.contains("order 1: 9"), "{before}");
    for (name, new, lines) in cases {
        fs::write(p.0.join("src/orders.kav"), ORDERS).unwrap();
        fs::write(p.0.join("src/main.kav"), MAIN).unwrap();
        let out = kavach(&p.0, &["rename", name, new], "");
        assert!(out.status.success(), "{name}: {}", text(&out));
        let now = p.read("src/orders.kav") + &p.read("src/main.kav");
        for line in *lines {
            assert!(now.contains(line), "{name}: no `{line}` in\n{now}");
        }
        assert_eq!(text(&kavach(&p.0, &["run"], "")), before, "{name}");
    }
}

/// A method called through its type, piped into, and as a value.
#[test]
fn a_function_named_through_its_type_is_renamed() {
    let p = Project::shop("rename-through-type");
    let source = "type Box {
    v: Int

    fn of(v: Int) -> Box { Box(v: v) }
}

fn main() {
    print(Box.of(3))
    print(3 |> Box.of())
    print([1].map(Box.of))
}
";
    fs::write(p.0.join("box.kav"), source).unwrap();
    let out = kavach(&p.0, &["rename", "Box.of", "make", "box.kav"], "");
    assert!(out.status.success(), "{}", text(&out));
    let now = source
        .replace("Box.of", "Box.make")
        .replace("fn of", "fn make");
    assert_eq!(p.read("box.kav"), now);
}

/// Nothing is written when the change can't be made, and the message says
/// why.
#[test]
fn a_change_that_breaks_the_program_is_not_saved() {
    let p = Project::shop("rename-refused");
    let area = "pub fn area(s: Shape) -> Int {\n    \"no\"\n}\n";
    let cases: &[(&[&str], &str, &str)] = &[
        (
            &["rename", "Order.id", "amount"],
            "",
            "`orders.Order.amount` is declared already",
        ),
        (
            &["rename", "total_paid", "area"],
            "",
            "`orders.area` is declared already",
        ),
        (
            &["rename", "Order.label", "title"],
            "",
            "it needs the method `label`",
        ),
        (
            &["rename", "send", "pay"],
            "",
            "could be `orders.Pay.send` or `orders.FakePay.send`",
        ),
        (
            &["rename", "nope", "x"],
            "",
            "nothing named `nope` is declared here",
        ),
        (&["rename", "Order.amount", "Total"], "", "write `total`"),
        (&["rename", "Order.amount", "for"], "", "it is a keyword"),
        // `amount` would then mean the loop's variable.
        (&["rename", "total_paid.orders", "sum"], "", "error: "),
        (
            &["edit", "replace", "area"],
            area,
            "expected `Int`, found `String`",
        ),
        (
            &["edit", "replace", "area"],
            "fn other() {}",
            "doesn't declare `area`",
        ),
        (&["edit", "replace", "area"], "", "no code to put there"),
        (
            &["edit", "replace", "Order.id"],
            "pub number: Int",
            "doesn't declare `id`",
        ),
        (
            &["edit", "add-field", "Order", "pub note: String"],
            "",
            "missing field `note`",
        ),
        (
            &["edit", "add-field", "Order", "note String"],
            "",
            "is not a field",
        ),
        (
            &["edit", "add-field", "Shape", "x: Int = 0"],
            "",
            "not a type with fields",
        ),
    ];
    for (args, input, why) in cases {
        let out = kavach(&p.0, args, input);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", text(&out));
        assert!(text(&out).contains(why), "{args:?}: {}", text(&out));
        assert!(p.unchanged(), "{args:?} wrote something");
    }
    for args in [
        &["rename", "one"][..],
        &["edit", "nonsense", "x"],
        &["edit"],
    ] {
        assert_eq!(kavach(&p.0, args, "").status.code(), Some(2), "{args:?}");
    }
}

/// `edit replace` keeps the doc comment and the indent; one given with the
/// new code takes its place. `add-field` puts the field last.
#[test]
fn an_edit_changes_one_declaration() {
    let p = Project::shop("edit");
    let label = "fn label(self) -> String {\n    `#{self.id}`\n}\n";
    let out = kavach(&p.0, &["edit", "replace", "Order.label"], label);
    assert!(text(&out).starts_with("saved orders:"), "{}", text(&out));
    let want = ORDERS.replace("`order {self.id}: {self.amount}`", "`#{self.id}`");
    assert_eq!(p.read("src/orders.kav"), want);

    let docs = format!("/// Its number.\n{label}");
    kavach(&p.0, &["edit", "replace", "Order.label"], &docs);
    let want = want.replace("/// The label.", "/// Its number.");
    assert_eq!(p.read("src/orders.kav"), want);

    let field = "pub note: String = \"-\"";
    let out = kavach(&p.0, &["edit", "add-field", "Order", field], "");
    assert!(out.status.success(), "{}", text(&out));
    let want = want.replace("// euros\n", &format!("// euros\n    {field}\n"));
    assert_eq!(p.read("src/orders.kav"), want);
}

/// An error the program already has doesn't stop the edit that mends it,
/// but a rename could miss a use.
#[test]
fn an_edit_may_mend_a_broken_program() {
    let src =
        "fn half(n: Int) -> Int {\n    \"no\"\n}\n\nfn main() {\n    print(half(4) + 1.5)\n}\n";
    let p = Project::new("edit-mend", &[("one.kav", src)]);
    let out = kavach(&p.0, &["rename", "half", "halved", "one.kav"], "");
    assert!(text(&out).contains("fix them first"), "{}", text(&out));
    let good = "fn half(n: Int) -> Int {\n    n / 2\n}\n";
    let out = kavach(&p.0, &["edit", "replace", "half", "one.kav"], good);
    assert!(out.status.success(), "{}", text(&out));
    assert!(p.read("one.kav").contains("n / 2"));
}

/// A file in no project; a type on one line; Windows line ends.
#[test]
fn a_lone_file_is_changed_by_its_name() {
    let src =
        "type Receipt { amount: Int }\r\n\r\nfn main() {\r\n    print(Receipt(amount: 1))\r\n}\r\n";
    let p = Project::new("edit-lone", &[("one.kav", src)]);
    let out = kavach(
        &p.0,
        &[
            "edit",
            "add-field",
            "Receipt",
            "paid: Bool = true",
            "one.kav",
        ],
        "",
    );
    assert!(out.status.success(), "{}", text(&out));
    let out = kavach(&p.0, &["rename", "Receipt.amount", "euros", "one.kav"], "");
    assert_eq!(text(&out), "one.kav: 2 changes\n");
    let want = "type Receipt {\r\n    euros: Int\r\n    paid: Bool = true\r\n}\r\n\r\nfn main() {\r\n    print(Receipt(euros: 1))\r\n}\r\n";
    assert_eq!(p.read("one.kav"), want);
}

/// Another member of the workspace that uses the package is changed too.
#[test]
fn a_rename_reaches_every_member_of_the_workspace() {
    let member = |name: &str, more: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n{more}")
    };
    let p = Project::new(
        "rename-members",
        &[
            (
                "kavach.toml",
                "[workspace]\nmembers = [\"shapes\", \"app\"]\n",
            ),
            ("shapes/kavach.toml", &member("shapes", "")),
            (
                "shapes/src/lib.kav",
                "pub(out) fn area(w: Int, h: Int) -> Int {\n    w * h\n}\n",
            ),
            (
                "app/kavach.toml",
                &member(
                    "app",
                    "\n[dependencies]\nshapes = { path = \"../shapes\" }\n",
                ),
            ),
            (
                "app/src/main.kav",
                "use shapes\n\nfn main() {\n    print(shapes.area(2, h: 3))\n}\n",
            ),
        ],
    );
    let out = kavach(&p.0.join("shapes"), &["rename", "area", "surface"], "");
    assert!(out.status.success(), "{}", text(&out));
    assert!(p.read("shapes/src/lib.kav").contains("fn surface("));
    assert!(
        p.read("app/src/main.kav")
            .contains("shapes.surface(2, h: 3)")
    );
}

/// A renamed field changes the JSON the program writes, which no compile
/// can see: the command says so.
#[test]
fn a_renamed_field_of_a_program_with_json_gets_a_note() {
    let src = "use std.json\n\ntype Receipt {\n    amount: Int\n}\n\nfn main() {\n    print(json.stringify(Receipt(amount: 1)))\n}\n";
    let p = Project::new("rename-json", &[("one.kav", src)]);
    let out = text(&kavach(
        &p.0,
        &["rename", "Receipt.amount", "euros", "one.kav"],
        "",
    ));
    assert!(
        out.contains("write `as \"amount\"` after its type"),
        "{out}"
    );
}
