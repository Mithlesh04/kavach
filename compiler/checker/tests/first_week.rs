// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What people who know JavaScript or Python write in their first week,
//! and the message that gets them to a working program (spec 13.6): each
//! names what to write, and what it names compiles.

use kavach_driver::{Compiled, Severity, compile};

/// `body` inside `main`, after a few declarations to use.
fn program(body: &str) -> String {
    let uses: String = [
        "cli",
        "collections",
        "fs",
        "http",
        "io",
        "json",
        "math",
        "random",
        "time",
    ]
    .iter()
    .filter(|m| body.contains(&format!("{m}.")))
    .map(|m| format!("use std.{m}\n"))
    .collect();
    let header = match body.contains("Header(") {
        true => "use std.http.{Header}\n",
        false => "",
    };
    format!(
        "{uses}{header}type P {{
    name: String
    age: Int
}}
fn find(id: Int) -> String? {{
    if id > 0 {{ \"a\" }} else {{ none }}
}}
fn run() ! Error {{
    const s = \"hello\"
    const p = P(name: \"Ana\", age: 3)
    const ps = [p]
    const xs = [3, 1]
    const n = find(1)
{body}
    print(s, p, ps, xs, n)
}}
fn main() {{
    run() catch e => print(e)
}}
"
    )
}

fn errors(c: &Compiled) -> Vec<&str> {
    (c.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| m.text.as_str())
        .collect()
}

/// Each line written the old way, what its message must hold, and the
/// line that follows it, which must compile.
const CASES: &[(&str, &str, &str)] = &[
    // One character is a `Char` (2.1).
    ("print(s[0] == \"h\")", "write `'h'`", "print(s[0] == 'h')"),
    (
        "print(s[0] == \"'\")",
        "write `'\\''`",
        "print(s[0] == '\\'')",
    ),
    (
        "print(s.pad_left(9, \"0\"))",
        "write `'0'`",
        "print(s.pad_left(9, '0'))",
    ),
    (
        "print(s[0].upper())",
        "write `String(s[0]).upper()`",
        "print(String(s[0]).upper())",
    ),
    (
        "const t: String = s[0]\nprint(t)",
        "write `String(s[0])`",
        "const t: String = String(s[0])\nprint(t)",
    ),
    // A value that may be `none` (2.7).
    (
        "if n != none { print(n.upper()) }",
        "Write `n?.upper()`, or `if let value = n { value.upper() }`",
        "print(n?.upper())\nif let value = n { print(value.upper()) }",
    ),
    (
        "print(find(2).starts_with(\"a\"))",
        "Write `find(2)?.starts_with(\"a\")`",
        "print(find(2)?.starts_with(\"a\"))",
    ),
    (
        "const t: String = n\nprint(t)",
        "as `n ?? \"\"`",
        "const t: String = n ?? \"\"\nprint(t)",
    ),
    // An object is a record, not a dict (2.14).
    (
        "const u = {name: \"Ana\", age: 3}\nprint(u)",
        "write a record, `(name: \"Ana\", age: 3)`",
        "const u = (name: \"Ana\", age: 3)\nprint(u.name)",
    ),
    (
        "const u = {name: \"Ana\"}\nprint(u.name)",
        "read by its key, `u[\"name\"]`",
        "const u = {name: \"Ana\"}\nprint(u[\"name\"])",
    ),
    // Sorting (14.2).
    (
        "print(ps.sort((a, b) => a.age - b.age))",
        "write `ps.sort_by(a => a.age)`",
        "print(ps.sort_by(a => a.age))",
    ),
    (
        "print(ps.sort_by((a, b) => b.age - a.age))",
        "write `ps.sort_by(a => a.age)[::-1]`",
        "print(ps.sort_by(a => a.age)[::-1])",
    ),
    (
        "print(ps.sort((a, b) => a.name.localeCompare(b.name)))",
        "write `ps.sort_by(a => a.name)`",
        "print(ps.sort_by(a => a.name))",
    ),
    (
        "print(xs.sort((a, b) => a - b))",
        "write `xs.sort()`",
        "print(xs.sort())",
    ),
    (
        "print(xs.sort(reverse: true))",
        "write `xs.sort()[::-1]`",
        "print(xs.sort()[::-1])",
    ),
    // Operators a library's type lacks (2.12, 14.4).
    (
        "const a = time.today()\nconst b = time.today()\nprint(b - a)",
        "write `a.days_until(b)` for the days",
        "const a = time.today()\nconst b = time.today()\nprint(a.days_until(b))",
    ),
    (
        "const a = time.today()\nconst b = time.today()\nprint(a < b)",
        "write `b.days_until(a) < 0`",
        "const a = time.today()\nconst b = time.today()\nprint(b.days_until(a) < 0)",
    ),
    (
        "const a = time.now()\nprint(a - a)",
        "write `a.utc_ms() - a.utc_ms()`",
        "const a = time.now()\nprint(a.utc_ms() - a.utc_ms())",
    ),
    (
        "const j = json.of(1)\nprint(j + 1)",
        "as `(j.int() ?? 0) + 1`",
        "const j = json.of(1)\nprint((j.int() ?? 0) + 1)",
    ),
    // Text that is no number, to see `catch` work (2.1).
    (
        "print(Int(\"abc\") catch 0)",
        "`let text = \"abc\"`, then `Int(text) catch …`",
        "let text = \"abc\"\nprint(Int(text) catch 0)",
    ),
    // HTTP (14.11).
    (
        "print(http.json_response(200, p))",
        "write `json.of(p)`",
        "print(http.json_response(200, json.of(p)))",
    ),
    (
        "print(try http.post(s, {\"a\": 1}))",
        "`json.stringify({\"a\": 1}).bytes()`",
        "print(try http.post(s, json.stringify({\"a\": 1}).bytes()))",
    ),
    (
        "print(try http.request(\"GET\", s, headers: {\"Accept\": \"a\"}))",
        "write `[Header(name: \"Accept\", value: \"a\")]`",
        "print(try http.request(\"GET\", s, headers: [Header(name: \"Accept\", value: \"a\")]))",
    ),
    (
        "print(try http.get(s, headers: {\"Accept\": \"a\"}))",
        "write `http.request(\"GET\", url, headers: [Header(",
        "print(try http.request(\"GET\", s, headers: []))",
    ),
    // A task nobody waits for (9.2).
    (
        "time.after(1.ms, () => print(1))",
        "Wait for it: `try time.after(…).wait()`",
        "try time.after(1.ms, () => print(1)).wait()",
    ),
    // Another language's method names (14.2).
    (
        "print(s.substring(0, 2))",
        "Kavach's is a slice, `xs[a:b]` ",
        "print(s[0:2])",
    ),
    (
        "print(p.toString())",
        "Kavach's is `String(x)`",
        "print(String(p))",
    ),
    (
        "print(s.padStart(9, \"0\"))",
        "Kavach's is `pad_left(width, '0')`",
        "print(s.pad_left(9, '0'))",
    ),
    // Names everyone knows.
    (
        "print(input(\"Name? \"))",
        "write `io.read_line()`",
        "print(io.read_line())",
    ),
    (
        "print(parseInt(s))",
        "write `Int(s) catch 0`",
        "print(Int(s) catch 0)",
    ),
    (
        "print(Number(s))",
        "`Float(s) catch 0.0`",
        "print(Float(s) catch 0.0)",
    ),
    (
        "for i in range(3) { print(i) }",
        "as in `for i in 0..3`",
        "for i in 0..3 { print(i) }",
    ),
    (
        "print(sum(xs))",
        "write `xs.sum(x => x)`",
        "print(xs.sum(x => x))",
    ),
    (
        "print(map(x => x, xs))",
        "write `xs.map(x => …)`",
        "print(xs.map(x => x))",
    ),
    (
        "print(zip(xs, ps))",
        "write `collections.zip(xs, ps)`",
        "print(collections.zip(xs, ps))",
    ),
    (
        "print(round(2.5))",
        "write `math.round(2.5)`",
        "print(math.round(2.5))",
    ),
    (
        "print(Math.floor(2.5))",
        "write `math.floor(2.5)`",
        "print(math.floor(2.5))",
    ),
    ("print(Math.PI)", "write `math.pi`", "print(math.pi)"),
    (
        "print(Math.random())",
        "write `random.float()`",
        "print(random.float())",
    ),
    (
        "print(Math.max(p.age, 2))",
        "write `p.age.max(2)`",
        "print(p.age.max(2))",
    ),
    (
        "print(JSON.parse(s))",
        "write `try json.parse(s)`",
        "print(try json.parse(s))",
    ),
    (
        "print(JSON.stringify(p))",
        "write `json.stringify(p)`",
        "print(json.stringify(p))",
    ),
    (
        "print(Date.now())",
        "write `time.now_ms()`",
        "print(time.now_ms())",
    ),
    (
        "sleep(1)",
        "write `time.sleep(1.seconds)`",
        "time.sleep(1.seconds)",
    ),
    (
        "setTimeout(() => print(1), 50)",
        "write `time.sleep(50.ms)`",
        "time.sleep(50.ms)",
    ),
    (
        "print(process.env.PORT)",
        "`reveal(env(\"PORT\") catch \"3000\")`",
        "print(reveal(env(\"PORT\") catch \"3000\"))",
    ),
    (
        "print(process.argv)",
        "write `cli.args()`",
        "print(cli.args())",
    ),
    (
        "print(fetch(s))",
        "write `try http.get(s)`",
        "print(try http.get(s))",
    ),
    (
        "print(open(s))",
        "write `try fs.read_text(s)`",
        "print(try fs.read_text(s))",
    ),
];

#[test]
fn a_first_weeks_mistakes_say_what_to_write_and_it_compiles() {
    let mut failures = Vec::new();
    for (wrong, says, right) in CASES {
        let c = compile(&program(wrong), "main.kav", Default::default());
        let found = errors(&c);
        if !found
            .first()
            .is_some_and(|m| format!("{m} ").contains(says))
        {
            failures.push(format!("{wrong}\n  want: {says}\n   got: {found:#?}"));
        }
        let c = compile(&program(right), "main.kav", Default::default());
        if !errors(&c).is_empty() {
            failures.push(format!("{right}\n  must compile: {:#?}", errors(&c)));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// `return` with a value in a function with no `->` (3.1).
#[test]
fn a_return_in_a_function_with_no_arrow_names_the_type() {
    let src = "fn add(a: Int, b: Int) {\n    return a + b\n}\nfn main() {\n    add(1, 2)\n}\n";
    let c = compile(src, "main.kav", Default::default());
    assert_eq!(
        errors(&c)[0],
        "expected `nothing`, found `Int`: `add` has no `->`, so it returns nothing: write `-> Int` (spec 3.1)"
    );
}

/// A program's own function or variable of a well-known name is its own.
#[test]
fn a_programs_own_names_are_its_own() {
    let src = "fn round(x: Float) -> Float {\n    x\n}\nfn sum(n: Int) -> Int {\n    n\n}\nfn main() {\n    const input = () => 3\n    const process = (env: 1, argv: 2)\n    print(round(2.0), sum(1), input(), process.env, process.argv)\n}\n";
    let c = compile(src, "main.kav", Default::default());
    assert!(c.messages.is_empty(), "{:?}", c.messages);
}

/// A dict of functions of different types has its own advice, once.
#[test]
fn a_dict_of_mixed_functions_names_a_record_once() {
    let src = "fn add(a: Int, b: Int) -> Int {\n    a + b\n}\nfn greet(s: String) -> String {\n    s\n}\nfn main() {\n    const ops = {add: add, greet: greet}\n    print(ops.len())\n}\n";
    let c = compile(src, "main.kav", Default::default());
    assert_eq!(
        errors(&c)[0].matches("record").count(),
        1,
        "{:?}",
        c.messages
    );
}

/// "never used" says nothing new on a line that has an error.
#[test]
fn an_unused_name_on_a_line_with_an_error_has_no_warning() {
    let src = "fn main() {\n    const a = [1].foo()\n    const b = 2\n}\n";
    let c = compile(src, "main.kav", Default::default());
    let texts: Vec<&str> = c.messages.iter().map(|m| m.text.as_str()).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts[0].contains("no method `foo`"), "{texts:?}");
    assert!(texts[1].starts_with("`b` is never used"), "{texts:?}");
}
