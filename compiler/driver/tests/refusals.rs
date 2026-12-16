// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The refusal a capability's error has without writing it (spec 8.2,
//! decision 0310): in every order of files and declarations, for every
//! way a union and a capability are written, and only where it belongs.

use kavach_driver::{Options, Severity, Source, compile_sources};

type File<'a> = (&'a str, &'a str, &'a str);

/// The errors of a program of `(package, module, text)` files.
fn errors(files: &[File]) -> Vec<String> {
    let source = |(package, module, text): &File| Source {
        path: format!("{package}/src/{}.kav", module.replace('.', "/")),
        module: module.to_string(),
        text: text.to_string(),
        package: package.to_string(),
    };
    let sources = files.iter().map(source).collect();
    (compile_sources(sources, Options::default())
        .messages
        .into_iter())
    .filter(|m| m.severity == Severity::Error)
    .map(|m| m.text)
    .collect()
}

/// Every order of `items`.
fn orders<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    if items.is_empty() {
        return vec![Vec::new()];
    }
    let mut all = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut order in orders(&rest) {
            order.insert(0, first.clone());
            all.push(order);
        }
    }
    all
}

#[test]
fn the_order_of_files_never_matters() {
    let main = "use trouble.{PaymentError}\nuse bank.{Bank}\nuse shop.{Payments}\n
fn say(e: PaymentError) -> String {
    match e {
        PaymentError.Declined => \"declined\"
        PaymentError.Denied(reason) => reason
    }
}

fn main() {
    Payments.refund(1) catch e => print(say(e))
    Bank.payout(1) catch e => print(say(e))
}
";
    let others: [File; 3] = [
        (
            "",
            "trouble",
            "pub type PaymentError = Declined | Later(days: Int)\n",
        ),
        (
            "",
            "bank",
            "use trouble\npub capability Bank {\n    fn payout(n: Int) ! trouble.PaymentError\n}\n",
        ),
        (
            "",
            "shop",
            "use trouble.{PaymentError}\npub capability Payments {\n    fn refund(n: Int) ! PaymentError\n}\n",
        ),
    ];
    let whole = main.replace(
        "        PaymentError.Denied",
        "        PaymentError.Later(days) => `{days}`\n        PaymentError.Denied",
    );
    for order in orders(&others) {
        let with = |main| {
            let mut files: Vec<File> = vec![("", "main", main)];
            files.extend(&order);
            errors(&files)
        };
        assert_eq!(with(&whole), Vec::<String>::new());
        // Only `Later` is missed, so the refusal is not explained.
        let missed = with(main);
        assert_eq!(missed, ["this `match` does not cover `PaymentError.Later`"]);
    }
}

#[test]
fn the_order_of_declarations_never_matters() {
    let parts = [
        "type E = A | B\n",
        "capability C {\n    fn f() ! E\n}\n",
        "capability D {\n    fn f(n: Int) -> Int ! E\n    fn g()\n}\n",
        "fn say(e: E) -> String {\n    match e {\n        E.A => \"a\"\n        E.B => \"b\"\n        E.Denied(reason) => reason\n    }\n}\n",
        "fn main() {\n    C.f() catch e => print(say(e))\n    print(D.f(1) catch _ => 0)\n    D.g() catch e => match e {\n        CapabilityError.Denied(reason) => print(reason)\n    }\n}\n",
    ];
    for order in orders(&parts) {
        let src = order.join("\n");
        let found = errors(&[("", "main", &src)]);
        assert!(found.is_empty(), "{found:?}\n{src}");
    }
}

/// Each way to write the union and the capability, and the arms of a
/// `match` that covers the union.
const FORMS: [(&str, &str, &str); 8] = [
    ("type E=A|B", "fn f()!E", "E.A => 1\n        E.B => 2"),
    (
        "/// Why.\npub type E = A(n: Int) | B",
        "fn f() ! E",
        "E.A(n) => n\n        E.B => 2",
    ),
    (
        "type E<T> = A(value: T) | B",
        "fn f() ! E<Int>",
        "E.A(n) => n\n        E.B => 2",
    ),
    (
        "type E = A(reason: String) | B(reason: String)",
        "fn f() -> String ! E",
        "E.A(reason) => reason.len()\n        E.B(reason) => reason.len()",
    ),
    (
        "type E = A |\n    B",
        "fn f(a: Int, b: String) -> [Int] ! E",
        "E.A => 1\n        E.B => 2",
    ),
    (
        "type E = A | B | Denied(reason: String)",
        "fn f() ! E",
        "E.A => 1\n        E.B => 2",
    ),
    (
        "type Denied { code: Int }\ntype E = A | B",
        "fn f() ! E",
        "E.A => Denied(code: 1).code\n        E.B => 2",
    ),
    (
        "type Other = Denied(code: Int) | Z\ntype E = A | B",
        "fn f() ! E",
        "E.A => match Other.Z {\n            Other.Denied(code) => code\n            Other.Z => 1\n        }\n        E.B => 2",
    ),
];

#[test]
fn every_form_of_union_has_the_refusal() {
    for (union, method, arms) in FORMS {
        let arg = match union.contains("<T>") {
            true => "E<Int>",
            false => "E",
        };
        let program = |last: &str| {
            format!(
                "{union}\n\ncapability C {{\n    {method}\n}}\n\nfn size(e: {arg}) -> Int {{\n    match e {{\n        {arms}\n{last}    }}\n}}\n"
            )
        };
        let src = program("        E.Denied(reason) => reason.len()\n");
        let found = errors(&[("", "main", &src)]);
        assert!(found.is_empty(), "{found:?}\n{src}");
        let src = program("");
        let found = errors(&[("", "main", &src)]);
        assert_eq!(found.len(), 1, "{found:?}\n{src}");
        assert!(found[0].contains("does not cover `E.Denied`"), "{found:?}");
        // One written out needs no explaining.
        let told = found[0].contains("`E` is the error of the capability `C`");
        assert_eq!(told, !union.contains("Denied(reason"), "{found:?}");
    }
}

#[test]
fn a_wrong_variant_names_the_refusal() {
    let src = "type E = A | B\n\ncapability C {\n    fn f() ! E\n}\n\nfn f(e: E) -> Int {\n    match e {\n        E.Refused(reason) => 1\n        _ => 2\n    }\n}\n\nfn g() ! E {\n    fail E.Refused(reason: \"x\")\n}\n";
    let found = errors(&[("", "main", src)]);
    assert_eq!(found.len(), 2, "{found:?}");
    for text in &found {
        assert!(text.contains("has no variant `Refused`"), "{found:?}");
        assert!(
            text.contains("also has the variant `Denied(reason: String)`"),
            "{found:?}"
        );
    }
}

#[test]
fn a_union_no_capability_fails_with_stays_as_it_is() {
    let src = "type E = A | B\ntype F = A | B\n\ncapability C {\n    fn f() ! E\n}\n\nfn f(e: F) -> Int {\n    match e {\n        F.A => 1\n        F.B => 2\n    }\n}\n\nfn main() {\n    print(F.all().len())\n}\n";
    assert_eq!(errors(&[("", "main", src)]), Vec::<String>::new());
}

#[test]
fn another_packages_union_is_refused() {
    let main = "use pay\n\ncapability C {\n    fn f() ! pay.E\n}\n\nfn main() {\n}\n";
    let pay = "pub(out) type E = A | B\n\npub(out) fn size(e: E) -> Int {\n    match e {\n        E.A => 1\n        E.B => 2\n    }\n}\n";
    let found = errors(&[("", "main", main), ("pay", "pay", pay)]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`E` belongs to another package"),
        "{found:?}"
    );
    // A package's own capability gives it to the package's own union.
    let own = "pub(out) type E = A | B\n\npub(out) capability C {\n    fn f() ! E\n}\n";
    let main = "use pay\n\nfn main() {\n    pay.C.f() catch e => match e {\n        pay.E.A => print(1)\n        pay.E.B => print(2)\n        pay.E.Denied(reason) => print(reason)\n    }\n}\n";
    let found = errors(&[("", "main", main), ("pay", "pay", own)]);
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_call_that_declares_no_error_must_be_handled() {
    let program = |call: &str| {
        format!("capability C {{\n    fn f() -> Int\n}}\n\nfn main() {{\n    {call}\n}}\n")
    };
    for handled in [
        "print(C.f() catch _ => 0)",
        "match C.f() {\n        ok(n) => print(n)\n        err(CapabilityError.Denied(reason)) => print(reason)\n    }",
    ] {
        let found = errors(&[("", "main", &program(handled))]);
        assert!(found.is_empty(), "{found:?} for {handled}");
    }
    for forgotten in [
        "C.f()",
        "print(C.f())",
        "const n = C.f()\n    print(n)",
        "print(C.f() + 1)",
    ] {
        let found = errors(&[("", "main", &program(forgotten))]);
        assert_eq!(found.len(), 1, "{found:?} for {forgotten}");
    }
}
