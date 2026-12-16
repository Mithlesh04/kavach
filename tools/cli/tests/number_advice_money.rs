// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Money code as it is first written, and what each error says to write
//! instead (spec 2.1, decision 0268). Each step puts the words of the
//! message in the program, in place of what it is about, until the
//! program compiles. It must then print the right amount: following a
//! message must never round a rate, a price or a share.

#[allow(dead_code)]
#[path = "common/number_tables.rs"]
mod number_tables;

use number_tables::{errors, interpret};

/// The program, what each error's advice takes the place of with the
/// advice word for word, and the right amount.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);

/// Follows the advice of one case.
fn follow((program, steps, right): &Case) -> Result<(), String> {
    let mut now = program.to_string();
    for (old, new) in *steps {
        let found = errors(&now);
        if !found.iter().any(|(.., m)| m.contains(&format!("`{new}`"))) {
            return Err(format!("{now}\nno message says `{new}`: {found:#?}"));
        }
        assert_eq!(now.matches(old).count(), 1, "`{old}` in\n{now}");
        now = now.replace(old, new);
    }
    let left = errors(&now);
    if !left.is_empty() {
        return Err(format!("{now}\n{left:#?}"));
    }
    let got = interpret(&now);
    match got == format!("{right}\n") {
        true => Ok(()),
        false => Err(format!("{now}\ngave {got}, not {right}")),
    }
}

fn all(cases: &[Case]) {
    let failed: Vec<String> = cases.iter().filter_map(|c| follow(c).err()).collect();
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// A rate that lost its fraction in a branch or a tuple.
#[test]
fn a_rate_is_divided_where_it_is_made() {
    let total = |rate: &str| {
        format!(
            "fn total(price: Decimal, vip: Bool, off: Int) -> Decimal {{\n    {rate}\n    price - price * rate\n}}\n\nfn main() {{\n    print(total(200, true, 15))\n}}\n"
        )
    };
    let made = [("off / 100", "Decimal(off) / 100")];
    for rate in [
        "const rate = if vip { off / 100 } else { 0 }",
        "const rate = if not vip { 0 } else { off / 100 }",
        "const rate = match vip { true => off / 100, _ => 0 }",
        "const (rate, _n) = (off / 100, vip)",
    ] {
        all(&[(&total(rate), &made, "170.00")]);
    }
}

/// Where no rewrite is known to be right, the message shows none.
#[test]
fn a_rate_divided_later_gets_words_and_no_code() {
    for rate in ["rate /= 100", "rate = rate / 100"] {
        let src = format!(
            "fn total(price: Decimal, off: Int) -> Decimal {{\n    let rate = off\n    {rate}\n    price - price * rate\n}}\n\nfn main() {{\n    print(total(200, 15))\n}}\n"
        );
        let found = errors(&src);
        let message = &found[0].2;
        assert!(message.contains("its fraction was lost there"), "{message}");
        assert!(
            message.contains("Make `rate` a `Decimal` where it is first made"),
            "{message}"
        );
        assert!(!message.contains("Decimal(rate)"), "{message}");
    }
    let found = errors(
        "fn f(cents: Int, off: Int<range: 0..=100>) -> Int {\n    const rate = off / 100\n    cents - cents * rate\n}\n\nfn main() {\n    print(f(2000, 15))\n}\n",
    );
    let message = &found[0].2;
    assert!(message.contains("multiply first, then divide"), "{message}");
    assert!(!message.contains("Int("), "{message}");
    // A price given where an `Int` goes: rounding it is not the way to
    // keep it.
    let found = errors(
        "fn count(n: Int) -> Int { n }\n\nfn f(price: Decimal) { print(count(price)) }\n\nfn main() {}\n",
    );
    let keep = "Take a `Decimal` there instead to keep it";
    assert!(found[0].2.contains(keep), "{found:#?}");
    // A number from elsewhere may have lost its fraction there.
    let found = errors(
        "fn f(price: Decimal, rate: Int) -> Decimal { price * rate }\n\nfn main() {\n    print(f(2, 3))\n}\n",
    );
    assert!(
        found[0].2.contains("lost before doesn't come back"),
        "{found:#?}"
    );
}

#[test]
fn a_range_is_multiplied_before_it_is_divided() {
    let of = |e: &str| {
        format!(
            "fn f(cents: Int, off: Int<range: 0..=100>) -> Int {{\n    {e}\n}}\n\nfn main() {{\n    print(f(2000, 15))\n}}\n"
        )
    };
    all(&[
        (
            &of("cents - cents * (off / 100)"),
            &[("cents * (off / 100)", "cents * Int(off) / 100")],
            "1700",
        ),
        (
            &of("cents - (off / 100) * cents"),
            &[("(off / 100) * cents", "Int(off) * cents / 100")],
            "1700",
        ),
        (
            &of("cents - off / 100 * cents"),
            &[("off / 100 * cents", "Int(off) * cents / 100")],
            "1700",
        ),
        (
            &of("cents + off"),
            &[("cents + off", "cents + Int(off)")],
            "2015",
        ),
    ]);
}

/// A list, a dict or an optional that a whole number was put in first.
#[test]
fn what_holds_prices_is_typed_where_it_is_declared() {
    let main = |lines: &str| format!("fn main() {{\n    const price: Decimal = 2.49\n{lines}}}\n");
    let typed = |old: &'static str, new: &'static str| [(old, new)];
    all(&[
        (
            &main(
                "    let cart = []\n    cart.push(5)\n    cart.push(price)\n    print(cart.sum(p => p))\n",
            ),
            &typed("let cart = []", "let cart: [Decimal] = []"),
            "7.49",
        ),
        (
            &main("    let cart = [5]\n    cart.push(price)\n    print(cart.sum(p => p))\n"),
            &typed("let cart = [5]", "let cart: [Decimal] = [5]"),
            "7.49",
        ),
        (
            &main("    let cart = [5]\n    cart.push(2.49)\n    print(cart.sum(p => p), price)\n"),
            &typed("let cart = [5]", "let cart: [Decimal] = [5]"),
            "7.49 2.49",
        ),
        (
            &main(
                "    let cart = [0]\n    cart[0] = price\n    cart[0] += price\n    print(cart)\n",
            ),
            &typed("let cart = [0]", "let cart: [Decimal] = [0]"),
            "[4.98]",
        ),
        (
            &main(
                "    let totals = {:}\n    totals[\"food\"] = 0\n    totals[\"food\"] += price\n    print(totals)\n",
            ),
            &typed("let totals = {:}", "let totals: {String: Decimal} = {:}"),
            "{\"food\": 2.49}",
        ),
        (
            &main(
                "    let totals = {\"food\": 0}\n    totals[\"food\"] += price\n    print(totals)\n",
            ),
            &typed(
                "let totals = {\"food\": 0}",
                "let totals: {String: Decimal} = {\"food\": 0}",
            ),
            "{\"food\": 2.49}",
        ),
        (
            &main("    let best = none\n    best = 5\n    best = price\n    print(best)\n"),
            &typed("let best = none", "let best: Decimal? = none"),
            "2.49",
        ),
        (
            &main("    let total = 0\n    total += price\n    print(total)\n"),
            &typed("let total = 0", "let total: Decimal = 0"),
            "2.49",
        ),
    ]);
}

const MONEY: &str = "Decimal<digits: 10, places: 2>";

/// A rate with more places than the price: the amount is rounded, once.
#[test]
fn a_rate_keeps_its_places() {
    let main = |lines: &str| format!("fn main() {{\n{}}}\n", lines.replace("MONEY", MONEY));
    let fill = |s: &str| s.replace("MONEY", MONEY);
    let cases = [
        (
            "    const euros: MONEY = 250\n    const rate: Decimal = 1.0845\n    print(euros * rate)\n",
            vec![("euros * rate", "MONEY(Decimal(euros) * rate)")],
            "271.13",
        ),
        (
            "    const euros: MONEY = 250\n    const rate = 1.0845\n    print(euros + rate * euros)\n",
            vec![
                ("const rate = 1.0845", "const rate: Decimal = 1.0845"),
                ("rate * euros", "MONEY(rate * Decimal(euros))"),
            ],
            "521.13",
        ),
        (
            "    let euros: MONEY = 250\n    const rate: Decimal = 1.0845\n    euros *= rate\n    print(euros)\n",
            vec![("euros *= rate", "euros = MONEY(Decimal(euros) * rate)")],
            "271.13",
        ),
        (
            "    const euros: MONEY = 1.08\n    const rate: Decimal = 1.0845\n    print(euros < rate, rate == euros)\n",
            vec![
                ("euros < rate", "Decimal(euros) < rate"),
                ("rate == euros", "rate == Decimal(euros)"),
            ],
            "true false",
        ),
        (
            "    const euros: MONEY = 250\n    const rate: Decimal<digits: 10, places: 4> = 1.0845\n    const due: MONEY = euros * rate\n    print(due)\n",
            vec![
                ("euros * rate", "Decimal(euros) * Decimal(rate)"),
                (
                    "Decimal(euros) * Decimal(rate)",
                    "MONEY(Decimal(euros) * Decimal(rate))",
                ),
            ],
            "271.13",
        ),
        (
            "    const gross: MONEY = 2500\n    print(gross * 0.062)\n",
            vec![("gross * 0.062", "MONEY(Decimal(gross) * 0.062)")],
            "155.00",
        ),
        (
            "    const gross: MONEY = 2500\n    print(gross - -0.062 * gross)\n",
            vec![("-0.062 * gross", "MONEY(-0.062 * Decimal(gross))")],
            "2655.00",
        ),
        (
            "    const gross: MONEY = 10\n    print(gross / 0.125)\n",
            vec![("gross / 0.125", "MONEY(Decimal(gross) / 0.125)")],
            "80",
        ),
    ];
    for (lines, steps, right) in cases {
        let steps: Vec<_> = steps.iter().map(|(a, b)| (fill(a), fill(b))).collect();
        let steps: Vec<_> = steps
            .iter()
            .map(|(a, b)| (a.as_str(), b.as_str()))
            .collect();
        all(&[(&main(lines), &steps, right)]);
    }
    // One with nothing beside it can only have its type changed.
    let src = main("    const rate: MONEY = 1.005\n    print(rate)\n");
    let found = errors(&src);
    assert!(
        found[0]
            .2
            .contains("use a type with 3 places, or a plain `Decimal`"),
        "{found:#?}"
    );
}

/// Cents held in an `Int`, times a rate written with a point.
#[test]
fn cents_times_a_written_rate_stay_exact() {
    all(&[
        (
            "fn fee(cents: Int) -> Int {\n    cents * 0.29\n}\n\nfn main() {\n    print(fee(50))\n}\n",
            &[
                ("cents * 0.29", "Decimal(cents) * 0.29"),
                (
                    "Decimal(cents) * 0.29",
                    "Int((Decimal(cents) * 0.29).round(0))",
                ),
            ],
            "15",
        ),
        (
            "fn fee(cents: Int, people: Int) -> Decimal {\n    cents / people * 0.5\n}\n\nfn main() {\n    print(fee(25, 2))\n}\n",
            &[(
                "cents / people * 0.5",
                "Decimal(cents) / Decimal(people) * 0.5",
            )],
            "6.25",
        ),
    ]);
}
