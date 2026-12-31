// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fix` changes what its message names, and nothing else (spec
//! 12.7). Each kind of fix is applied to code with other things on the
//! same line: exactly the expected words change, and a program that ran
//! before prints the same after.

use std::path::Path;
use std::process::Command;

/// A program, each change expected, and what it prints once fixed.
type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str);

fn kavach(dir: &Path, how: &str) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args([how, "case.kav"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace('\r', "");
    (out.status.success(), text)
}

/// Checks `cases`; with `ran`, programs that compiled before the fix.
fn check(name: &str, ran: bool, cases: &[Case]) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-keeps-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.kav");
    let mut failed = Vec::new();
    for (src, changes, prints) in cases {
        std::fs::write(&file, src).unwrap();
        if ran {
            let (ok, before) = kavach(&dir, "run");
            assert!(ok && before == *prints, "{src}\nprinted {before}");
        }
        let (_, said) = kavach(&dir, "fix");
        let fixed = std::fs::read_to_string(&file).unwrap();
        let mut want = src.to_string();
        for (old, new) in *changes {
            assert!(want.contains(old), "`{old}` in\n{want}");
            want = want.replace(old, new);
        }
        let (ok, after) = kavach(&dir, "run");
        if fixed != want || !ok || after != *prints {
            failed.push(format!(
                "{src}\nbecame\n{fixed}\nand printed {after}\n{said}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// A dead arm is taken out with its comma, and what is beside it stays.
#[test]
fn a_dead_arm_goes_alone() {
    let fee = |body: &str, calls: &str| {
        format!("fn fee(kind: Int) -> Int {{\n{body}}}\n\nfn main() {{\n    print({calls})\n}}\n")
    };
    check(
        "arm",
        true,
        &[
            (
                &fee(
                    "    let cents = 0\n    cents += match kind { 1..=5 => 300, 2 => 900, _ => 0 }\n    cents += 50\n    cents\n",
                    "fee(2)",
                ),
                &[(" 2 => 900,", "")],
                "350\n",
            ),
            (
                &fee(
                    "    match kind {\n        1 => 10, 1 => 20, 2 => 60, // the usual\n        3 => 5, // three\n        _ => 0,\n    }\n",
                    "fee(1), fee(2), fee(3)",
                ),
                &[(" 1 => 20,", "")],
                "10 60 5\n",
            ),
            (
                &fee(
                    "    match kind {\n        1 => 10\n        1 => {\n            20\n        }, 2 => 60\n        _ => 0\n    } + 1\n",
                    "fee(1), fee(2)",
                ),
                &[("1 => {\n            20\n        }, ", "")],
                "11 61\n",
            ),
            (
                &fee(
                    "    match kind {\n        1 => 10\n        // once more\n        1 => 20 // twice\n        _ => 0\n    }\n",
                    "fee(1)",
                ),
                &[("        1 => 20 // twice\n", "")],
                "10\n",
            ),
            // The arm makes the 5 a `Decimal`, so without it 2.5 is 2.
            (
                "fn half(kind: Int, price: Decimal) {\n    print((match kind { _ => 5, 2 => price }) / 2)\n}\n\nfn main() {\n    half(1, 3)\n}\n",
                &[],
                "2.5\n",
            ),
        ],
    );
}

/// `9..10` of a `Decimal` holds 9.5, which `0..=9` doesn't: the arm and
/// the branch are live, and stay.
#[test]
fn an_arm_that_a_fraction_reaches_is_not_dead() {
    let src = "fn band(x: Decimal) -> Int {\n    match x { 0..=9 => 1, 9..10 => 2, _ => 3 }\n}\n\nfn over<T: Number>(x: T) -> Int {\n    if x >= 10 { 1 } else if x > 9 { 2 } else { 3 }\n}\n\nfn main() {\n    const d: Decimal = 9.5\n    print(band(d), over(d), over(5))\n}\n";
    check("live", true, &[(src, &[], "2 2 3\n")]);
}

#[test]
fn a_dead_branch_goes_alone() {
    let fee = |body: &str| {
        format!(
            "fn fee(n: Int) -> Int {{\n{body}}}\n\nfn main() {{\n    print(fee(25), fee(1))\n}}\n"
        )
    };
    check(
        "branch",
        true,
        &[
            (
                &fee(
                    "    const extra = if n > 10 { 300 } else if n > 20 { 900 } else { 5 } + 50\n    extra\n",
                ),
                &[(" else if n > 20 { 900 }", "")],
                "350 55\n",
            ),
            (
                &fee(
                    "    if n > 10 {\n        300\n    } else if n > 20 { // never\n        900\n    } // the rest\n    else {\n        5\n    }\n",
                ),
                &[(" else if n > 20 { // never\n        900\n    }", "")],
                "300 5\n",
            ),
            (
                "fn half(n: Int, price: Decimal) {\n    print((if n > 10 { 5 } else if n > 20 { price } else { 7 }) / 2)\n}\n\nfn main() {\n    half(11, 3)\n}\n",
                &[],
                "2.5\n",
            ),
        ],
    );
}

const BEFORE: &str =
    "deprecated \"use n - 1\" fix n - 1\nfn before(n: Int) -> Int {\n    n - 1\n}\n\n";
const HALF: &str =
    "deprecated \"divide\" fix n / 2\nfn half(n: Decimal) -> Decimal {\n    n / 2\n}\n\n";
const TWICE: &str = "deprecated \"multiply\" fix n * 2\nfn twice(n: Int) -> Int {\n    n * 2\n}\n\nfn show(p: Int<range: 0..=100>) {\n    print(twice(p) + 1)\n}\n\n";

/// A call to a deprecated function: the new code means what the call did,
/// or the call stays.
#[test]
fn a_rewritten_call_gives_what_it_gave() {
    let main = |start: &str, body: &str| format!("{start}fn main() {{\n{body}}}\n");
    let effects = "deprecated \"add\" fix n + n\nfn double(n: Int) -> Int {\n    n + n\n}\n\ndeprecated \"not needed\" fix a\nfn first(a: Int, _b: Int) -> Int {\n    a\n}\n\ndeprecated \"turned round\" fix minus(b, a)\nfn less(a: Int, b: Int) -> Int {\n    minus(b, a)\n}\n\nfn minus(b: Int, a: Int) -> Int {\n    a - b\n}\n\nfn say(n: Int) -> Int {\n    print(n)\n    n\n}\n\n";
    check(
        "call",
        true,
        &[
            (
                &main(
                    BEFORE,
                    "    print(10 - before(5), (before(6)) * 2, -before(7), before(8)) // four\n",
                ),
                &[
                    ("10 - before(5)", "10 - (5 - 1)"),
                    ("(before(6)) * 2", "(6 - 1) * 2"),
                    ("-before(7)", "-(7 - 1)"),
                    ("before(8)", "8 - 1"),
                ],
                "6 10 -6 7\n",
            ),
            // The 1 is a `Decimal` in the call, and an `Int` in `1 / 2`.
            (
                &main(
                    HALF,
                    "    const x: Decimal = 3\n    print(half(1), half(x) + 1)\n",
                ),
                &[("half(1)", "Decimal(1) / 2"), ("half(x)", "(x / 2)")],
                "0.5 2.5\n",
            ),
            (&main(HALF, "    print(half(18 / 100.0))\n"), &[], "0.09\n"),
            // 160 is no `Int<range: 0..=100>`.
            (
                &main(TWICE, "    show(80)\n"),
                &[("twice(p)", "(Int(p) * 2)")],
                "161\n",
            ),
            // Once, always and in order: what an argument does.
            (
                &main(
                    effects,
                    "    print(double(say(3)), double(4))\n    print(first(1, say(2)), first(5, 2))\n    print(less(say(7), say(5)), less(9, say(6)))\n",
                ),
                &[
                    ("double(4)", "4 + 4"),
                    ("first(5, 2)", "5"),
                    ("less(9, say(6))", "minus(say(6), 9)"),
                ],
                "3\n6 8\n2\n1 5\n7\n5\n6\n2 3\n",
            ),
            // A comment in the call would be lost.
            (
                &main(
                    BEFORE,
                    "    print(before(\n        5, // five\n    ))\n    print(before(6)) // six\n",
                ),
                &[("before(6)", "6 - 1")],
                "4\n5\n",
            ),
            // `step` is another number in `show`.
            (
                "const step = 3\n\ndeprecated \"times step\" fix n * step\nfn scaled(n: Int) -> Int {\n    n * step\n}\n\nfn show(step: Int) {\n    print(scaled(2) + step)\n}\n\nfn main() {\n    print(scaled(4))\n    show(5)\n}\n",
                &[("scaled(4)", "4 * step")],
                "12\n11\n",
            ),
        ],
    );
}

#[test]
fn an_odd_test_keeps_its_brackets_and_its_side() {
    check(
        "odd",
        true,
        &[(
            "fn odd(x: Int, flag: Bool) -> Bool {\n    (x % 2 == 1) == flag\n}\n\nfn count(x: Int) -> Int {\n    if 1 == x % 2 and x > 2 { 10 } else { 20 }\n}\n\nfn main() {\n    print(odd(3, true), count(3), count(4), count(5))\n}\n",
            &[
                ("(x % 2 == 1)", "(x % 2 != 0)"),
                ("1 == x % 2 and", "x % 2 != 0 and"),
            ],
            "true 10 20 10\n",
        )],
    );
}

/// Fixes of errors: the program didn't compile before.
#[test]
fn a_fix_of_an_error_changes_only_that() {
    check(
        "error",
        false,
        &[
            (
                "fn main() {\n    const a = 1\n    const b = 2\n    if a===1&&b===2||a!==5 { print(\"yes\") }\n    if !(a==1)||!(b==1) { print(!(a === 2), 3) }\n}\n",
                &[
                    ("a===1&&b===2||a!==5", "a==1 and b==2 or a!=5"),
                    ("!(a==1)||!(b==1)", "not (a==1)or not (b==1)"),
                    ("!(a === 2)", "not (a == 2)"),
                ],
                "yes\ntrue 3\n",
            ),
            (
                "fn main() {\n    const a = 1\n    const b = if a = 1 { 5 } else { 6 } + 1\n    print(b)\n}\n",
                &[("a = 1 {", "a == 1 {")],
                "6\n",
            ),
            (
                "fn main() {\n    const (const_a, b) = (1, 2)\n    b += 1\n    print(const_a, b)\n}\n",
                &[("const (const_a", "let (const_a")],
                "1 3\n",
            ),
            (
                "fn main() {\n    const xs = [1, 2, 3, 4]\n    print(xs.skip(1).take(2).len() + 1, (xs.take(2)).len(), xs.slice(1, 3).reverse())\n}\n",
                &[
                    ("xs.skip(1).take(2)", "xs[1:][:2]"),
                    ("(xs.take(2))", "(xs[:2])"),
                    ("xs.slice(1, 3).reverse()", "xs[1:3][::-1]"),
                ],
                "3 2 [3, 2]\n",
            ),
            (
                "fn main() {\n    print(\"\"\"a {b} // c\"\"\", 5, Int.parse(\"12\") * 2) // six\n}\n",
                &[
                    ("\"\"\"a {b} // c\"\"\"", "`a \\{b} // c`"),
                    ("Int.parse(", "Int("),
                ],
                "a {b} // c 5 24\n",
            ),
            (
                "use std.collections // for `unique`\n\nfn main() {\n    const xs = [1, 1, 2]\n    print(collections.unique(xs).len() + 1, 5)\n}\n",
                &[
                    ("use std.collections // for `unique`\n\n", ""),
                    ("collections.unique(xs)", "xs.unique()"),
                ],
                "3 5\n",
            ),
            (
                "use std.time\n\npub fn one(n: Int) require n > 0 { time.sleep(1.ms) }\n\npub fn two() // says two\n{\n    time.sleep(1.ms)\n}\n\nfn three() uses Fs { time.sleep(1.ms) }\n\nfn main() {\n    one(1)\n    two()\n    three()\n    print(3)\n}\n",
                &[
                    ("(n: Int) require", "(n: Int) uses Clock require"),
                    ("two() // says", "two() uses Clock // says"),
                    ("uses Fs {", "uses Fs, Clock {"),
                ],
                "3\n",
            ),
            (
                "fn main() {\n    const a: Int8 = 100\n    const b: Int8 = 100\n    print(2 * (a + b) - 1, a - b)\n}\n",
                &[("(a + b)", "(Int(a) + Int(b))")],
                "399 0\n",
            ),
            (
                "fn show(xs: [Int]) -> Int {\n    let t = 0\n    for i in 0..=2 { for j in 0..=xs.len() { t += xs[j] + i } }\n    t\n}\n\nfn main() {\n    print(show([1, 2]))\n}\n",
                &[("0..=xs.len()", "0..xs.len()")],
                "15\n",
            ),
            (
                "fn main() {\n    const myTotal = 2\n    const f = (n: Int) => n + myTotal * myTotal\n    print(f(myTotal), \"myTotal\") // myTotal\n}\n",
                &[
                    ("const myTotal", "const my_total"),
                    ("n + myTotal * myTotal", "n + my_total * my_total"),
                    ("f(myTotal)", "f(my_total)"),
                ],
                "6 myTotal\n",
            ),
        ],
    );
}

/// A comment between a list and the method that is gone: the slice would
/// end up in the comment, and give the whole list. It is left to a person.
#[test]
fn a_slice_never_goes_into_a_comment() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-fix-keeps-comment-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = "fn main() {\n    const xs = [1, 2, 3]\n    const ys = xs // all of them\n        .take(2)\n    print(ys)\n}\n";
    std::fs::write(dir.join("case.kav"), src).unwrap();
    kavach(&dir, "fix");
    let fixed = std::fs::read_to_string(dir.join("case.kav")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(fixed, src);
}

/// `x |> f()` is `f(x)`, with its argument before the name (spec 1.8): a
/// fix of the call leaves it, and one that moves it puts it in brackets.
#[test]
fn a_piped_call_keeps_its_meaning() {
    let program = |line: &str| {
        format!(
            "{BEFORE}fn inc(n: Int) -> Int {{ n + 1 }}\n\nfn main() {{\n    print({line})\n}}\n"
        )
    };
    check(
        "pipe",
        true,
        &[
            (&program("7 |> before()"), &[], "6\n"),
            (
                &program("before(7 |> inc())"),
                &[("before(7 |> inc())", "(7 |> inc()) - 1")],
                "7\n",
            ),
            (
                &program("before(7) |> inc()"),
                &[("before(7)", "7 - 1")],
                "7\n",
            ),
            (
                &program("before((7 |> inc()))"),
                &[("before((7 |> inc()))", "(7 |> inc()) - 1")],
                "7\n",
            ),
        ],
    );
}
