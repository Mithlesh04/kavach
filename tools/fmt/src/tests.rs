// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::{format, layout};

/// (input, formatted) pairs.
const CASES: &[(&str, &str)] = &[
    // Indentation from braces, trailing spaces, final newline.
    (
        "fn main() {\nprint(1)   \n        print(2)\n}",
        "fn main() {\n    print(1)\n    print(2)\n}\n",
    ),
    // Blank lines: at most one, none just inside braces.
    (
        "fn a() {\n\n    x()\n\n\n\n    y()\n\n}\n\n\n\nfn b() {\n}\n",
        "fn a() {\n    x()\n\n    y()\n}\n\nfn b() {\n}\n",
    ),
    // Continued lines get one more level; closers line up with openers.
    (
        "const total = 1 +\n2 +\n3\nconst n = items\n.filter(.paid)\n.len()\nconst xs = [\n1,\n2,\n]\n",
        "const total = 1 +\n    2 +\n    3\nconst n = items\n    .filter(.paid)\n    .len()\nconst xs = [\n    1,\n    2,\n]\n",
    ),
    // A chain of `catch`es over lines (spec 5.3): as any line in brackets.
    (
        "const n = (\na()\ncatch b()\n  catch 0\n)\nconst m = a() catch b() catch _ => {\n0\n}\n",
        "const n = (\n    a()\n    catch b()\n    catch 0\n)\nconst m = a() catch b() catch _ => {\n    0\n}\n",
    ),
    // Comments stay where they are, indented like code.
    (
        "fn a() {\n// note\n  x() // why\n}\n",
        "fn a() {\n    // note\n    x() // why\n}\n",
    ),
    // Tags indent as brackets do; their text's lines are only indented
    // (spec 1.16).
    (
        "fn card() -> Node {\n<div class=\"card\">\n<h1>Cart</h1>\n<p>\nItems: {count}\n  and more\n</p>\n<hr />\n</div>\n}\n",
        "fn card() -> Node {\n    <div class=\"card\">\n        <h1>Cart</h1>\n        <p>\n            Items: {count}\n            and more\n        </p>\n        <hr />\n    </div>\n}\n",
    ),
    // `\r\n` becomes `\n`.
    ("fn a() {\r\nx()\r\n}\r\n", "fn a() {\n    x()\n}\n"),
    // A line that starts or ends with `|>` goes on (spec 1.1).
    (
        "const n = load(p)\n|> try parse()\n  |> print()\nconst m = 1 |>\nf()\nx|>f( )\n",
        "const n = load(p)\n    |> try parse()\n    |> print()\nconst m = 1 |>\n    f()\nx|>f( )\n",
    ),
    // Tabs in indentation become 4 spaces a level (spec 1.1).
    (
        "fn a() {\n\tif b {\n\t\tx()\n\t}\n}\n",
        "fn a() {\n    if b {\n        x()\n    }\n}\n",
    ),
    // A field's JSON names (spec 2.12) over lines: one more level.
    (
        "type User {\nid: Int as \"userId\" |\n\"user_id\" = 0\nage: Int\n}\n",
        "type User {\n    id: Int as \"userId\" |\n        \"user_id\" = 0\n    age: Int\n}\n",
    ),
    // A `provide` block (spec 3.12) indents as any block.
    (
        "fn a() {\nprovide Theme = dark {\nrender()\n}\n}\n",
        "fn a() {\n    provide Theme = dark {\n        render()\n    }\n}\n",
    ),
    // A permission's rules in its `can` (spec 8.3), in a block or on one
    // line.
    (
        "agent Bot {\ncan Ai { count <= 10 per day }\ncan Payments.refund {\n\namount <= 10 // each call\n      approve when amount > 5 by \"finance\"\n}\n}\n",
        "agent Bot {\n    can Ai { count <= 10 per day }\n    can Payments.refund {\n        amount <= 10 // each call\n        approve when amount > 5 by \"finance\"\n    }\n}\n",
    ),
    // A union over lines (spec 2.6), with `|` at the start or the end of
    // its lines: its comments stay with their variants.
    (
        "type E =\n  | A // one\n// two\n| B(n: Int)\n/// three\n| C\n/// next\ntype F = A\n| B\n\nconst x = 1\n",
        "type E =\n    | A // one\n    // two\n    | B(n: Int)\n    /// three\n    | C\n/// next\ntype F = A\n    | B\n\nconst x = 1\n",
    ),
    (
        "type E = A |\n/// two\nB | // three\nC\nconst x = 1\n",
        "type E = A |\n    /// two\n    B | // three\n    C\nconst x = 1\n",
    ),
    // A block comment over lines between variants: the code after its end
    // ends the union, so the next declaration doesn't continue it.
    (
        "type E = A | /* the next\n       one */ B\n\nfn main() {\nx()\n}\n",
        "type E = A | /* the next\n       one */ B\n\nfn main() {\n    x()\n}\n",
    ),
    // A line starting with closers lines up with the line that opened
    // them, also when it opens again (`} else {` in a lambda in a call),
    // and `], arg)` with its call.
    (
        "const n = apply(x => if x > 0 {\nx + 1\n} else {\nx - 1\n})\nconst r = f([\n1,\n], g(2))\n",
        "const n = apply(x => if x > 0 {\n    x + 1\n} else {\n    x - 1\n})\nconst r = f([\n    1,\n], g(2))\n",
    ),
    // A line ending in a type's `>` doesn't continue; one ending in `a >` does.
    (
        "type Load {
live: Shared<Int>
stop: Int
}
const big = a >
b
",
        "type Load {
    live: Shared<Int>
    stop: Int
}
const big = a >
    b
",
    ),
    // `>>` closes two `<`: the next field isn't a continuation; `a >>` is.
    (
        "type P<C> {
a: Shared<Slot<C>>

b: Int
}
const big = a >>
b
",
        "type P<C> {
    a: Shared<Slot<C>>

    b: Int
}
const big = a >>
    b
",
    ),
    // A list literal's `if` and `for` items (spec 2.2) indent as any
    // block, with `} else {` lined up with its `if`.
    (
        "const xs = [\nheader,\nif signed_in {\navatar\n} else {\nguest\n},\nfor item in items {\nrow(item)\n},\n]\nconst ys = [for r in rows {\nfor n in r { n }\n}]\n",
        "const xs = [\n    header,\n    if signed_in {\n        avatar\n    } else {\n        guest\n    },\n    for item in items {\n        row(item)\n    },\n]\nconst ys = [for r in rows {\n    for n in r { n }\n}]\n",
    ),
    // What a continued line opens indents from that line: a variant's
    // fields over lines, a lambda's block in a `.map(` chain, a call after
    // an operator, and a block in a body.
    (
        "type Shape =\n| Dot\n| Box(\nwidth: Float,\nheight: Float,\n)\n\nconst ys = xs\n.map(x => {\nconst y = x * 2\ny + 1\n})\n.filter(x => x > 2)\nconst total = 1 +\nsum([\n2,\n])\nfn a() {\nconst t = b and\nc(x => {\nx\n})\n}\n",
        "type Shape =\n    | Dot\n    | Box(\n        width: Float,\n        height: Float,\n    )\n\nconst ys = xs\n    .map(x => {\n        const y = x * 2\n        y + 1\n    })\n    .filter(x => x > 2)\nconst total = 1 +\n    sum([\n        2,\n    ])\nfn a() {\n    const t = b and\n        c(x => {\n            x\n        })\n}\n",
    ),
    // A line that closes what an earlier line opened belongs to that line:
    // its block indents from there.
    (
        "fn a() {\nconst x = f([\n1,\n2]) catch e => {\nprint(e)\n}\nfor p in [1,\n2] {\nprint(p)\n}\n}\n",
        "fn a() {\n    const x = f([\n        1,\n        2]) catch e => {\n        print(e)\n    }\n    for p in [1,\n        2] {\n        print(p)\n    }\n}\n",
    ),
    // Text over lines is left exactly as it is.
    (
        "fn a() {\nconst s = `\n   keep   \n  this\n   `\n}\n",
        "fn a() {\n    const s = `\n   keep   \n  this\n   `\n}\n",
    ),
    // So is text over lines indented with tabs.
    (
        "fn a() {\nconst s = `\n\t\tkeep\n\t\t\tthis\n\t\t`\n}\n",
        "fn a() {\n    const s = `\n\t\tkeep\n\t\t\tthis\n\t\t`\n}\n",
    ),
];

/// The layout alone: `a >` at a line's end doesn't parse, but its line
/// still continues.
#[test]
fn formats_layout_only() {
    for (input, want) in CASES {
        assert_eq!(layout(input).as_deref(), Ok(*want), "input: {input:?}");
    }
}

/// `"""` is gone (spec 1.7): a file using it is left as it is, and the
/// lexer's error says why.
#[test]
fn triple_quotes_are_not_formatted() {
    let got = format("fn a() {\nconst s = \"\"\"\n  x\n  \"\"\"\n}\n");
    assert!(
        got.as_ref()
            .is_err_and(|e| e.contains("write the text in backticks")),
        "{got:?}"
    );
}

/// A list literal's `if` and `for` items parse (spec 2.2), so `format`
/// itself, not only the layout, keeps a tidy file as it is.
#[test]
fn list_items_round_trip() {
    let tidy = "fn main() {\n    const xs = [\n        1,\n        if true { 2 } else { 0 },\n        for n in [3, 4] {\n            n * 2\n        },\n    ]\n    print(xs)\n}\n";
    assert_eq!(format(tidy).as_deref(), Ok(tidy));
    let messy = tidy.replace("    ", "");
    assert_eq!(format(&messy).as_deref(), Ok(tidy));
}

/// A capability's bodies (spec 8.2) are kept, laid out as any function's,
/// and not changed by a second run.
#[test]
fn a_capabilitys_bodies_are_laid_out() {
    let tidy = "capability Email {\n    // To one person.\n    fn send(to: String, body: String) ! EmailError uses Console {\n        if to == \"\" {\n            fail EmailError.NotSent\n        }\n        print(`[email to {to}] {body}`)\n    }\n\n    fn check(to: String) ! EmailError {}\n}\n";
    assert_eq!(format(tidy).as_deref(), Ok(tidy));
    let messy = tidy.replace("    ", "").replace("\n\n", "\n\n\n");
    assert_eq!(format(&messy).as_deref(), Ok(tidy));
}

#[test]
fn formatting_twice_changes_nothing() {
    for (input, _) in CASES {
        let once = layout(input).unwrap();
        assert_eq!(layout(&once).unwrap(), once, "input: {input:?}");
    }
}

/// A file with a syntax error is left as it is, and the error names its
/// line; an empty file stays empty (spec 12.7).
#[test]
fn syntax_errors_and_empty_files() {
    let got = format("pub fn discount(amount: Int -> Int {\namount / 10\n}\n");
    assert!(
        got.as_ref().is_err_and(|e| e.starts_with("line 1: ")),
        "{got:?}"
    );
    assert_eq!(format("").as_deref(), Ok(""));
    assert_eq!(format("\n\n").as_deref(), Ok(""));
}

#[test]
fn every_kavach_file_in_the_repository_is_formatted() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["examples", "tests/conformance"] {
        collect(&root.join(dir), &mut files);
    }
    assert!(files.len() > 100);
    // A test that code may be indented with tabs keeps its tabs (spec 1.1).
    files.retain(|f| !f.ends_with("code-may-be-indented-with-tabs.kav"));
    for f in files {
        let src = std::fs::read_to_string(&f).unwrap();
        // A file with syntax errors is left as it is (spec 12.7).
        if kavach_parser::parse(&src).errors.is_empty() {
            // The repository follows its own formatter.
            let formatted = format(&src).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
            assert_eq!(
                formatted,
                src,
                "{} is not formatted: run `kavach fmt` on it",
                f.display()
            );
        }
    }
}

fn collect(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            collect(&p, out);
        } else if p.extension().is_some_and(|x| x == "kav") {
            out.push(p);
        }
    }
}
