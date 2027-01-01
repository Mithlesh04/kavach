// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The AI tools give exact, compact answers (spec chapter 13).

use kavach_ai::{Index, messages_json, outline, query};
use kavach_driver::{Compiled, Options, compile};

const SHOP: &str = r#"type Status = Pending | Paid

type Order {
    id: Int
    amount: Decimal
    status: Status = Status.Pending
}

type ShopError = Missing | Declined | Denied(reason: String)

capability Payments {
    fn charge(order_id: Int, amount: Decimal) ! ShopError
}

/// Total of all paid orders.
pub fn total_paid(orders: [Order]) -> Decimal
    example total_paid([]) == 0
{
    let total: Decimal = 0
    for order in orders {
        if order.status == Status.Paid {
            total += order.amount
        }
    }
    total
}

fn pay(order: Order) -> Order ! ShopError uses Payments {
    try Payments.charge(order.id, order.amount)
    order with { status: Status.Paid }
}

fn report(orders: [Order]) -> String {
    `paid: {total_paid(orders)}`
}
"#;

fn shop() -> Compiled {
    let c = compile(SHOP, "shop.kav", Options::default());
    assert!(!c.has_errors(), "{}", c.render());
    c
}

#[test]
fn outline_keeps_signatures_and_drops_bodies() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("outline");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("shop.kav").to_string_lossy().replace('\\', "/");
    std::fs::write(&path, SHOP).unwrap();
    let files = kavach_ai::files(Some(&path)).unwrap();
    let text = outline(&files, &[&path], false).unwrap();
    assert!(text.contains("/// Total of all paid orders.\npub fn total_paid(orders: [Order]) -> Decimal\n    example total_paid([]) == 0\n{ … }"));
    assert!(text.contains("fn pay(order: Order) -> Order ! ShopError uses Payments { … }"));
    assert!(text.contains("    fn charge(order_id: Int, amount: Decimal) ! ShopError"));
    assert!(
        !text.contains("total += order.amount"),
        "bodies must be left out"
    );
    assert!(
        text.len() * 100 / SHOP.len() < 70,
        "outline is {} of {} bytes",
        text.len(),
        SHOP.len()
    );
}

#[test]
fn fails_follows_try_into_any_error() {
    // `checkout` says `! Error`, but passes a `ShopError` on with `try`:
    // it can fail with one (spec 13.2). `tidy` handles its own.
    let src = format!(
        "{SHOP}
fn checkout(order: Order) -> Order ! Error uses Payments {{
    try pay(order)
}}

fn tidy(order: Order) -> Order uses Payments {{
    pay(order) catch _ => order
}}
"
    );
    let c = compile(&src, "shop.kav", Options::default());
    assert!(!c.has_errors(), "{}", c.render());
    let answer = query(
        &Index::build(&c, "shop.kav"),
        "fails",
        "ShopError",
        None,
        false,
    )
    .unwrap();
    assert!(
        answer.contains("fn checkout(order: Order) -> Order ! Error"),
        "{answer}"
    );
    assert!(!answer.contains("fn tidy"), "{answer}");
}

#[test]
fn queries_answer_exactly() {
    let c = Index::build(&shop(), "shop.kav");
    let ask = |kind: &str, name: &str| query(&c, kind, name, None, false).unwrap();
    assert_eq!(
        ask("uses", "Payments"),
        "shop.kav:28  fn pay(order: Order) -> Order ! ShopError uses Payments\n"
    );
    assert_eq!(
        ask("fails", "ShopError"),
        "shop.kav:12  fn charge(order_id: Int, amount: Decimal) ! ShopError\nshop.kav:28  fn pay(order: Order) -> Order ! ShopError uses Payments\n"
    );
    assert!(ask("type", "Order").starts_with("shop.kav:3\ntype Order {\n    id: Int"));
    assert_eq!(ask("uses", "Net"), "no results for `uses Net`\n");
    assert!(
        query(&c, "everything", "x", None, false)
            .unwrap_err()
            .contains("unknown query")
    );
}

#[test]
fn messages_are_one_json_line_each() {
    let c = compile(
        "fn main() {\n  const total = 1\n  print(`{totl}`)\n}",
        "a.kav",
        Options::default(),
    );
    assert_eq!(
        messages_json(&c, false),
        "{\"file\":\"a.kav\",\"line\":3,\"col\":11,\"severity\":\"error\",\"code\":\"unknown-name\",\"message\":\"`totl` is not defined; did you mean `total`?\",\"fix\":{\"replace\":\"totl\",\"with\":\"total\",\"safe\":false}}\n"
    );
    // `--context` adds the line of code.
    let with_line = messages_json(&c, true);
    assert!(
        with_line.ends_with("\"safe\":false},\"source\":\"  print(`{totl}`)\"}\n"),
        "{with_line}"
    );
}

/// A setting that stops the check is a JSON line with code `settings`
/// (spec 13.6); a file that can't be read is another kind.
#[test]
fn a_setting_that_stops_the_check_is_a_settings_message() {
    let setting =
        "unknown key `foo` in [package]: expected one of `name`\n  --> app/kavach.toml:4:1";
    assert_eq!(
        kavach_ai::unchecked_json(setting),
        "{\"file\":\"app/kavach.toml\",\"line\":4,\"col\":1,\"severity\":\"error\",\"code\":\"settings\",\"message\":\"unknown key `foo` in [package]: expected one of `name`\"}\n"
    );
    let no_column =
        kavach_ai::unchecked_json("Kavach has no edition `9`\n  --> C:\\app\\kavach.toml:3");
    assert!(no_column.contains("\"line\":3,\"col\":1,"), "{no_column}");
    assert!(no_column.contains("\"code\":\"settings\""), "{no_column}");
    let unread = kavach_ai::unchecked_json("can't read a.kav: not found");
    assert!(unread.contains("\"code\":\"check\""), "{unread}");
}

#[test]
fn context_gives_the_code_and_what_it_uses() {
    let c = Index::build(&shop(), "shop.kav");
    let text = kavach_ai::context(&c, "pay", 2000).unwrap();
    assert!(text.starts_with("// context for `pay` in shop.kav (~"));
    assert!(
        text.contains("    try Payments.charge(order.id, order.amount)"),
        "the target's full code"
    );
    let order = text.find("type Order {").expect("Order");
    let error = text.find("type ShopError").expect("ShopError");
    let payments = text.find("capability Payments").expect("Payments");
    let status = text
        .find("type Status")
        .expect("Status, for the `Paid` variant");
    assert!(
        order < error && error < payments && payments < status,
        "in order of first use"
    );
    assert!(!text.contains("fn total_paid"), "only what `pay` uses");

    let small = kavach_ai::context(&c, "pay", 60).unwrap();
    assert!(small.contains("// left out to fit 60 tokens: "), "{small}");
    assert!(kavach_ai::context(&c, "nope", 100).is_err());
}

#[test]
fn uses_counts_capabilities_inferred_and_main() {
    // `main` may use anything, but `query uses` still lists what it does:
    // here `Console`, through `greet` (spec 13.2).
    let src = "fn greet(name: String) {\n    print(`hi {name}`)\n}\n\nfn main() {\n    greet(\"Asha\")\n}\n";
    let c = compile(src, "main.kav", Options::default());
    assert!(!c.has_errors(), "{}", c.render());
    let answer = query(
        &Index::build(&c, "main.kav"),
        "uses",
        "Console",
        None,
        false,
    )
    .unwrap();
    assert_eq!(
        answer,
        "main.kav:1  fn greet(name: String)\nmain.kav:5  fn main()\n"
    );
}

/// `--short` gives a line for each declaration, and a file with errors or a
/// part of one is answered too (spec 13.3, 13.13).
#[test]
fn a_short_outline_is_one_line_a_declaration() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("short");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("main.kav").to_string_lossy().replace('\\', "/");
    let text = "\
use std.fs
use std.json as j

// The most.
const most = 10

/// An order.
pub type Order {
    /// In cents.
    pub amount: Int
    secret card: String = \"{\" // why
    invariant amount > 0

    /// Shown.
    pub fn shown(
        self, // it
        wide: Bool = false,
    ) -> String
        require wide
    {
        `x`
    }
}

type State =
    /// Free.
    Open |
    Closed(at: Int)

capability Pay {
    fn send(amount: Int) ! Error
}

agent Seller {
    can Pay.send { amount <= 5 }
    on order(amount: Int) -> Int { amount }
}

fn main() {
    print(1)
}

test \"one\" {
    assert true
}
";
    std::fs::write(&path, text).unwrap();
    let files = kavach_ai::files(Some(&path)).unwrap();
    let want = "\
use std.fs, std.json as j
5 const most = 10
7-23 pub type Order { pub amount: Int, secret card: String = \"{\" }
  14-22 pub fn shown(self, wide: Bool = false) -> String
25-28 type State = Open | Closed(at: Int)
30-32 capability Pay
  31 fn send(amount: Int) ! Error
34-37 agent Seller
  36 on order(amount: Int) -> Int
39-41 fn main()
43-45 test \"one\"
";
    // `main` is the module here, not its function.
    assert_eq!(outline(&files, &["main"], true).unwrap(), want);
    assert_eq!(
        outline(&files, &[&dir.to_string_lossy()], false).unwrap(),
        want
    );
    assert_eq!(
        outline(&files, &["main.main", "Order.shown"], false).unwrap(),
        "# main\nfn main() { … }\n# main\n    /// Shown.\n    pub fn shown(\n        self, // it\n        wide: Bool = false,\n    ) -> String\n        require wide\n    { … }\n"
    );
    std::fs::write(&path, "fn a() {}\n\nfn b( {\n").unwrap();
    let broken = outline(&files, &["main"], true).unwrap();
    assert!(
        broken.starts_with("1 fn a()\n") && broken.contains("has errors"),
        "{broken}"
    );
    assert_eq!(
        outline(&files, &["nope.kav"], true).unwrap_err(),
        "there is no file `nope.kav`"
    );
}
