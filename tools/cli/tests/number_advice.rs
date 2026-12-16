// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Whoever follows a message about two number types word for word gets
//! the right number (spec 2.1, decision 0268). Each formula is written
//! with `Int` variables, and each error's advice is put in its place until
//! the program compiles. What it prints must be what the same formula
//! gives when every variable is a `Float` (or a `Decimal`) from the start.
//! And with a `Decimal` in the expression, no message says to write a
//! `Float`.

#[allow(dead_code)]
#[path = "common/number_tables.rs"]
mod number_tables;

use number_tables::{errors, interpret};

const OPS: [&str; 12] = [
    "+", "-", "*", "/", "%", "**", "==", "!=", "<=", ">=", "<", ">",
];

/// The program: `lines` with `a` 7, `b` 2 and `c` 3 of type `whole`, and
/// `x` 1.5 of type `other`.
fn program(lines: &str, whole: &str, other: &str) -> String {
    let body: String = lines.split('\n').map(|l| format!("    {l}\n")).collect();
    format!(
        "fn f(a: {whole}, b: {whole}, c: {whole}, x: {other}) {{\n{body}}}\n\nfn main() {{\n    f(7, 2, 3, 1.5)\n}}\n"
    )
}

/// The text between the first two backticks of `s`, and what follows.
fn quoted(s: &str) -> Option<(&str, &str)> {
    let (_, rest) = s.split_once('`')?;
    rest.split_once('`')
}

/// `lines` with the advice of `message` put where it belongs.
fn followed(lines: &str, message: &str) -> String {
    let new = message.rsplit('`').nth(1).expect("what to write");
    // `const share = …`: the line that declares it.
    if let Some((declared, _)) = new.split_once(" = ")
        && declared.starts_with("const ")
    {
        let name = declared.split(':').next().expect("a name");
        let line = |l: &str| match l.starts_with(&format!("{name} ")) {
            true => new.to_string(),
            false => l.to_string(),
        };
        return lines.split('\n').map(line).collect::<Vec<_>>().join("\n");
    }
    // "expected a `Float`, and `a / b` is an `Int`": the value itself.
    let (first, rest) = quoted(message).expect("a side");
    let (ty, rest) = quoted(rest).expect("its type");
    if message.starts_with("expected") {
        for before in ["= [", "= "] {
            let old = format!("{before}{ty}");
            if lines.contains(&old) {
                return lines.replacen(&old, &format!("{before}{new}"), 1);
            }
        }
        panic!("nowhere to put `{new}` in {lines}: {message}");
    }
    let (second, _) = quoted(rest).expect("the other side");
    for op in OPS {
        for (l, r) in [
            (first.to_string(), second.to_string()),
            (first.to_string(), format!("({second})")),
            (format!("({first})"), second.to_string()),
            (format!("({first})"), format!("({second})")),
        ] {
            let old = format!("{l} {op} {r}");
            if lines.contains(&old) {
                return lines.replacen(&old, new, 1);
            }
        }
    }
    panic!("nowhere to put `{new}` in {lines}: {message}");
}

/// `lines` after the advice of every error, and each message.
fn mended(lines: &str, other: &str) -> (String, Vec<String>) {
    let (mut now, mut said) = (lines.to_string(), Vec::new());
    for _ in 0..8 {
        let found = errors(&program(&now, "Int", other));
        let Some((_, code, message)) = found.first() else {
            return (now, said);
        };
        assert_eq!(*code, "type-mismatch", "{now}: {message}");
        said.push(message.clone());
        now = followed(&now, message);
    }
    panic!("{lines}: never compiles: {said:#?}");
}

fn right(lines: &str, other: &str) -> Vec<String> {
    let (now, said) = mended(lines, other);
    assert!(!said.is_empty(), "{lines}: no error");
    // Written numbers alone divide as whole ones in both programs.
    let same = lines.replace("7 / 2", "7.0 / 2.0");
    let want = interpret(&program(&same, other, other));
    let got = interpret(&program(&now, "Int", other));
    assert_eq!(got, want, "{lines}\nbecame\n{now}\n{said:#?}");
    said
}

#[test]
fn advice_about_a_float_followed_word_for_word_is_right() {
    let given = [
        "a / b",
        "a / b + 1",
        "1 + a / b",
        "(a + 1) / b",
        "a / b / c",
        "a / b * c",
        "a * (c / b)",
        "a / (c / b)",
        "a - (b - c / b)",
        "-(a / b)",
        "(a / b) ** 2",
        "a + b",
        "a",
        "7 / 2",
        "7 / 2 + a / b",
    ];
    for e in given {
        right(&format!("const y: Float = {e}\nprint(y)"), "Float");
        right(&format!("const ys: [Float] = [{e}]\nprint(ys)"), "Float");
    }
    let beside = [
        "x * a",
        "a * x",
        "x * (a + b)",
        "x * (a / b)",
        "a / b * x",
        "x / (a / b)",
        "x / (a / b + 1)",
        "x - (a / b - c)",
        "x - a / b",
        "x ** (a / b)",
        "(a / b) ** x",
        "x % (a / b)",
        "a * b / c * x",
        "x + a / b * c",
        "x + 7 / 2",
        "7 / 2 * x",
        "a * 0.25",
        "a / b * 0.25 + x",
        "a / b < x",
        "x >= a / b + 1",
        "x == a / b",
    ];
    for e in beside {
        right(&format!("print({e})"), "Float");
    }
}

/// `const share = a / b`, then `share * x`: converting `share` would come
/// too late, so the message is about the line that lost the fraction.
#[test]
fn a_fraction_lost_on_an_earlier_line_is_found_there() {
    for (value, uses) in [
        ("a / b", "share * x"),
        ("a / b", "x / share"),
        ("a / b + 1", "x - share"),
        ("a / b", "(share + 1) * x"),
        ("c * (a / b)", "-share + x"),
    ] {
        for (line, other) in [
            (format!("const share = {value}\nprint({uses})"), "Float"),
            (format!("const share = {value}\nprint({uses})"), "Decimal"),
        ] {
            let said = right(&line, other);
            assert!(said[0].contains("its fraction was lost there"), "{said:#?}");
        }
    }
}

/// Further back than one line, and inside a function.
#[test]
fn a_fraction_lost_two_lines_before_or_in_a_function_is_found() {
    for other in ["Float", "Decimal"] {
        let said = right(
            "const share = a / b\nconst pct = share * 2\nprint(x * pct)",
            other,
        );
        assert!(said[0].contains("`pct` comes from `share`"), "{said:#?}");
        let src = |ret: &str, value: &str| {
            format!(
                "fn share(total: Int, people: Int) -> {ret} {{\n    {value}\n}}\n\nfn f(x: {other}) {{\n    print(share(7, 2) * x)\n}}\n\nfn main() {{\n    f(1.5)\n}}\n"
            )
        };
        let found = errors(&src("Int", "total / people"));
        let message = &found[0].2;
        assert!(message.contains("lost inside `share`"), "{message}");
        let new = message.rsplit('`').nth(1).expect("what to write");
        let got = interpret(&src(other, new));
        assert_eq!(got, "5.25\n", "{message}");
    }
}

/// A float or a `Decimal` where a whole number goes: what is advised
/// rounds, as cutting the fraction off loses a cent.
#[test]
fn advice_about_a_whole_number_never_loses_a_cent() {
    let program = |line: &str, ty: &str, x: &str| {
        format!(
            "use std.math\n\nfn f(x: {ty}) -> Int {{\n    {line}\n}}\n\nfn main() {{\n    print(f({x}))\n}}\n"
        )
    };
    for (x, cents) in [
        ("19.99", "1999"),
        ("1.15", "115"),
        ("0.29", "29"),
        ("-1.15", "-115"),
    ] {
        for ty in ["Float", "Decimal"] {
            let found = errors(&program("x * 100", ty, x));
            let new = found[0]
                .2
                .rsplit('`')
                .nth(1)
                .expect("what to write")
                .to_string();
            let src = program(&new, ty, x).replace(
                "use std.math\n\n",
                match ty {
                    "Float" => "use std.math\n\n",
                    _ => "",
                },
            );
            assert_eq!(
                interpret(&src),
                format!("{cents}\n"),
                "{ty} {x}: {found:#?}"
            );
        }
    }
}

/// Every message that has its own words.
#[test]
fn other_advice_is_right_too() {
    // For money the exact type comes first, and it compiles as written.
    let found = errors(&program(
        "const cents = 110\nprint(cents * 1.1)",
        "Int",
        "Float",
    ));
    let message = &found[0].2;
    let exact = message
        .find("const cents: Decimal = 110")
        .expect("a `Decimal`");
    assert!(
        exact < message.find("const cents: Float").expect("a `Float`"),
        "{message}"
    );
    let src = program(
        "const cents: Decimal = 110\nprint(cents * 1.1)",
        "Int",
        "Float",
    );
    assert_eq!(interpret(&src), "121.0\n");
    let cases = [
        // The number is what is missing its point, not `x`.
        ("print(2.max(x))", "Float", "`2.0.max(x)`"),
        ("print(2.max(x))", "Decimal", "`Decimal(2).max(x)`"),
        // `**` takes no `Decimal`: a point on the 3 is no help.
        ("print(x * 1.05 ** 3)", "Decimal", "multiply instead"),
        (
            "const y: Float = -(1 + 1)\nprint(y)",
            "Float",
            "`Float(-(1 + 1))`",
        ),
    ];
    for (line, other, want) in cases {
        let found = errors(&program(line, "Int", other));
        assert_eq!(found.len(), 1, "{line}: {found:#?}");
        assert!(found[0].2.contains(want), "{line}: {}", found[0].2);
    }
    // One mistake, one message: what is around it isn't blamed too.
    let found = errors(&program(
        "let t = a\nt *= 1 + b / 100.0\nprint(t)",
        "Int",
        "Float",
    ));
    assert_eq!(found.len(), 1, "{found:#?}");
    assert!(found[0].2.contains("`Float(b) / 100.0`"), "{found:#?}");
    // In generic code, the type to write is the `T`.
    let generic = |rate: &str| {
        format!(
            "fn fee<T: Number>(amount: T, n: Int) -> T {{\n    {rate}\n    amount * rate\n}}\n\nfn main() {{\n    print(fee(1.5, 2))\n}}\n"
        )
    };
    let found = errors(&generic("const rate = 2"));
    assert!(found[0].2.contains("`const rate: T = 2`"), "{found:#?}");
    assert_eq!(interpret(&generic("const rate: T = 2")).trim(), "3.0");
    let found = errors(&generic("const rate = n"));
    assert!(found[0].2.contains("`amount * T(rate)`"), "{found:#?}");
}

#[test]
fn advice_with_a_decimal_in_the_expression_keeps_to_decimals() {
    let money = [
        "x * a",
        "a * x",
        "x * (a / b)",
        "a / b * x",
        "x / (a / b)",
        "x + a / 100",
        "x > a / b",
        // A written float beside the `Int`, with the `Decimal` further off.
        "x * (a * 0.25)",
        "a * 0.25 * x",
        "x + a / b * 0.5",
        "x < a * 0.25",
    ];
    let lines = (money.iter().map(|e| format!("print({e})"))).chain(
        ["a * 0.25", "a / b", "a / b * 0.5"].map(|e| format!("const y: Decimal = {e}\nprint(y)")),
    );
    for line in lines {
        for message in right(&line, "Decimal") {
            let float = ["Float(", ": Float", "as `Float`s"];
            assert!(
                !float.iter().any(|f| message.contains(f)),
                "{line}: {message}"
            );
        }
    }
    let (now, _) = mended("const n = 2\nprint(x * (n * 0.25))", "Decimal");
    assert_eq!(now, "const n: Decimal = 2\nprint(x * (n * 0.25))");
    // A `Float` variable beside them: no message makes the money a float.
    let src = "fn f(price: Decimal, count: Int, rate: Float) {\n    print(price * (count * rate))\n    print(count * rate * price)\n    const y: Decimal = count * rate\n    const z: Float = price\n    print(y, z)\n}\n\nfn main() {}\n";
    let found = errors(src);
    assert_eq!(found.len(), 4, "{found:#?}");
    for (_, code, message) in found {
        assert_eq!(code, "type-mismatch");
        assert!(message.contains("Decimal"), "{message}");
        assert!(!message.contains("Float("), "{message}");
    }
}
