// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a JavaScript or Python developer writes first (spec 13.6): the
//! message alone must get them to a program that works. Each case is the
//! program as they write it, the one message it gets, what that message
//! says to write, and the program with exactly that in it, which runs.

use std::process::Command;

struct Case {
    wrong: &'static str,
    /// Words of the message before the Kavach to write.
    says: &'static str,
    /// The Kavach the message shows: it is in `right` too.
    write: &'static str,
    right: &'static str,
    prints: &'static str,
}

const fn case(
    wrong: &'static str,
    says: &'static str,
    write: &'static str,
    right: &'static str,
    prints: &'static str,
) -> Case {
    Case {
        wrong,
        says,
        write,
        right,
        prints,
    }
}

const CASES: &[Case] = &[
    case(
        "let counts = {}\ncounts[\"a\"] = 1\nprint(counts)\n",
        "an empty dict is written",
        "{:}",
        "let counts: {String: Int} = {:}\ncounts[\"a\"] = 1\nprint(counts)\n",
        "{\"a\": 1}\n",
    ),
    case(
        "fn size(d: {String: Int}) -> Int { d.len() }\nprint(size({}))\n",
        "an empty dict is written",
        "{:}",
        "fn size(d: {String: Int}) -> Int { d.len() }\nprint(size({:}))\n",
        "0\n",
    ),
    case(
        "const d = {\"a\": 1}\nfor k, v in d {\n    print(k, v)\n}\n",
        "a loop's names go in brackets",
        "for (k, v) in d",
        "const d = {\"a\": 1}\nfor (k, v) in d {\n    print(k, v)\n}\n",
        "a 1\n",
    ),
    case(
        "const d = {\"a\": 1}\nfor k, v in d.items() {\n    print(k, v)\n}\n",
        "a loop's names go in brackets",
        "for (k, v) in d`",
        "const d = {\"a\": 1}\nfor (k, v) in d {\n    print(k, v)\n}\n",
        "a 1\n",
    ),
    case(
        "const xs = [7]\nfor i, x in enumerate(xs) {\n    print(i, x)\n}\n",
        "a loop's names go in brackets",
        "for (i, x) in xs.enumerate()",
        "const xs = [7]\nfor (i, x) in xs.enumerate() {\n    print(i, x)\n}\n",
        "0 7\n",
    ),
    case(
        "const d = {\"a\": 1}\nfor i, (k, v) in enumerate(d.items()) {\n    print(i, k, v)\n}\n",
        "a loop's names go in brackets",
        "for (i, (k, v)) in d.to_list().enumerate()",
        "const d = {\"a\": 1}\nfor (i, (k, v)) in d.to_list().enumerate() {\n    print(i, k, v)\n}\n",
        "0 a 1\n",
    ),
    case(
        "const a = [1]\nconst b = [2]\nfor x, y in zip(a, b) {\n    print(x, y)\n}\n",
        "`, after `use std.collections`",
        "for (x, y) in collections.zip(a, b)",
        "use std.collections\n\nconst a = [1]\nconst b = [2]\nfor (x, y) in collections.zip(a, b) {\n    print(x, y)\n}\n",
        "1 2\n",
    ),
    case(
        "const xs = [7]\nfor x of xs {\n    print(x)\n}\n",
        "Kavach's loop has `in`, not `of`",
        "for x in xs",
        "const xs = [7]\nfor x in xs {\n    print(x)\n}\n",
        "7\n",
    ),
    case(
        "const xs = [7]\nfor (const x of xs) {\n    print(x)\n}\n",
        "Kavach has no `for (… of …)`",
        "for x in xs",
        "const xs = [7]\nfor x in xs {\n    print(x)\n}\n",
        "7\n",
    ),
    case(
        "const d = {\"a\": 1}\nfor (const [k, v] of Object.entries(d)) {\n    print(k, v)\n}\n",
        "Kavach has no `for (… of …)`",
        "for (k, v) in d",
        "const d = {\"a\": 1}\nfor (k, v) in d {\n    print(k, v)\n}\n",
        "a 1\n",
    ),
    case(
        "const d = {\"a\": 1}\nfor (const k in d) {\n    print(k)\n}\n",
        "Kavach has no `for (… in …)`",
        "for (k, _) in d",
        "const d = {\"a\": 1}\nfor (k, _) in d {\n    print(k)\n}\n",
        "a\n",
    ),
    case(
        "const name: string = \"Anna\"\nprint(name)\n",
        "`string` is not a Kavach type",
        "String",
        "const name: String = \"Anna\"\nprint(name)\n",
        "Anna\n",
    ),
    case(
        "fn half(n: number) -> Float { n / 2.0 }\nprint(half(3.0))\n",
        "or `Int` for whole numbers",
        "Float",
        "fn half(n: Float) -> Float { n / 2.0 }\nprint(half(3.0))\n",
        "1.5\n",
    ),
    case(
        "fn show(x: any) { print(x) }\nshow(3)\n",
        "name the types it can be",
        "String | Int",
        "fn show(x: String | Int) { print(x) }\nshow(3)\n",
        "3\n",
    ),
    case(
        "const tags: string[] = [\"a\"]\nprint(tags)\n",
        "`string[]` isn't how Kavach writes this type",
        "[String]",
        "const tags: [String] = [\"a\"]\nprint(tags)\n",
        "[\"a\"]\n",
    ),
    case(
        "fn total(ages: Map<string, number>) -> Int { ages.len() }\nprint(total({\"Anna\": 31.5}))\n",
        "`Map<string, number>` is not a Kavach type",
        "{String: Float}",
        "fn total(ages: {String: Float}) -> Int { ages.len() }\nprint(total({\"Anna\": 31.5}))\n",
        "1\n",
    ),
    case(
        "fn first(names: list[str]) -> Int { names.len() }\nprint(first([\"Liam\"]))\n",
        "`list[str]` isn't how Kavach writes this type",
        "[String]",
        "fn first(names: [String]) -> Int { names.len() }\nprint(first([\"Liam\"]))\n",
        "1\n",
    ),
    case(
        "fn size(d: Dict[str, int]) -> Int { d.len() }\nprint(size({\"a\": 1}))\n",
        "isn't how Kavach writes this type",
        "{String: Int}",
        "fn size(d: {String: Int}) -> Int { d.len() }\nprint(size({\"a\": 1}))\n",
        "1\n",
    ),
    case(
        "fn show(name: string | null) { print(name ?? \"-\") }\nshow(none)\n",
        "a type that may have no value ends in `?`",
        "String?",
        "fn show(name: String?) { print(name ?? \"-\") }\nshow(none)\n",
        "-\n",
    ),
    // With `std.time` in, whose own names change nothing here.
    case(
        "use std.time\n\nfn rows(grid: number[][]) -> Int { grid.len() }\nprint(rows([[1.5]]), time.today().year > 2000)\n",
        "`number[][]` isn't how Kavach writes this type",
        "[[Float]]",
        "use std.time\n\nfn rows(grid: [[Float]]) -> Int { grid.len() }\nprint(rows([[1.5]]), time.today().year > 2000)\n",
        "1 true\n",
    ),
    case(
        "fn size(rows: List[Dict[str, int]]) -> Int { rows.len() }\nprint(size([{\"a\": 1}]))\n",
        "isn't how Kavach writes this type",
        "[{String: Int}]",
        "fn size(rows: [{String: Int}]) -> Int { rows.len() }\nprint(size([{\"a\": 1}]))\n",
        "1\n",
    ),
    case(
        "fn show(x: String | Int) -> Bool {\n    if (x instanceof String) { return true }\n    false\n}\nprint(show(\"a\"))\n",
        "Kavach has no `instanceof`",
        "x is String",
        "fn show(x: String | Int) -> Bool {\n    if (x is String) { return true }\n    false\n}\nprint(show(\"a\"))\n",
        "true\n",
    ),
    case(
        "for i in 0..2:\n    print(i)\n",
        "a block goes in braces",
        "{",
        "for i in 0..2 {\n    print(i)\n}\n",
        "0\n1\n",
    ),
    case(
        "let note = ''\nprint(note.len())\n",
        "empty text is",
        "\"\"",
        "let note = \"\"\nprint(note.len())\n",
        "0\n",
    ),
    case(
        "fn hello() -> void {\n    print(\"hi\")\n}\nhello()\n",
        "a function that gives nothing back has no `->`",
        "",
        "fn hello() {\n    print(\"hi\")\n}\nhello()\n",
        "hi\n",
    ),
    case(
        "function add(a, b) {\n    return a + b\n}\n",
        "Kavach has no `function`",
        "fn add(a: …, b: …) -> …`",
        "fn add(a: Int, b: Int) -> Int {\n    return a + b\n}\nprint(add(1, 2))\n",
        "3\n",
    ),
    case(
        "fn main() {\n    function twice(n) { return n * 2 }\n}\n",
        "a function inside another is a lambda",
        "`const twice = (n: …) => …`",
        "fn main() {\n    const twice = (n: Int) => n * 2\n    print(twice(4))\n}\n",
        "8\n",
    ),
    case(
        "type User { name: String }\nconst u = new User(\"Anna\")\n",
        "Kavach has no `new`",
        "User(",
        "type User { name: String }\nconst u = User(name: \"Anna\")\nprint(u.name)\n",
        "Anna\n",
    ),
    case(
        "enum Color { Red, Green }\n",
        "Kavach has no `enum`",
        "type Color = Red | Green",
        "type Color = Red | Green\nprint(Color.Red)\n",
        "Red\n",
    ),
    case(
        "export function add(a, b) { }\n",
        "Kavach has no `export`",
        "pub fn",
        "pub fn add(a: Int, b: Int) -> Int { a + b }\nprint(add(1, 2))\n",
        "3\n",
    ),
    case(
        "from math import sqrt\n",
        "Kavach has no `from … import`",
        "use std.math",
        "use std.math\nprint(math.sqrt(4.0))\n",
        "2.0\n",
    ),
    case(
        "let d = {\"a\": 1, \"b\": 2}\ndelete d[\"a\"]\nprint(d)\n",
        "Kavach has no `delete`",
        "d.remove(\"a\")",
        "let d = {\"a\": 1, \"b\": 2}\nd.remove(\"a\")\nprint(d)\n",
        "{\"b\": 2}\n",
    ),
    case(
        "let xs = [1, 2]\ndel xs[0]\nprint(xs)\n",
        "Kavach has no `del`",
        "xs.remove(0)",
        "let xs = [1, 2]\nxs.remove(0)\nprint(xs)\n",
        "[2]\n",
    ),
    case(
        "fn check(n: Int) -> Int ! Error {\n    if n > 9 {\n        throw new Error(\"too big\")\n    }\n    n\n}\n",
        "Kavach has no `throw`",
        "fail \"too big\"",
        "fn check(n: Int) -> Int ! Error {\n    if n > 9 {\n        fail \"too big\"\n    }\n    n\n}\nprint(check(10) catch 0)\n",
        "0\n",
    ),
    case(
        "fn main() {\n    with open(\"missing.txt\") as f {\n    }\n}\n",
        "Kavach has no `with` block",
        "try fs.read_text(\"missing.txt\")",
        "use std.fs\n\nfn load() -> String ! Error {\n    try fs.read_text(\"missing.txt\")\n}\n\nfn main() {\n    print(load() catch \"-\")\n}\n",
        "-\n",
    ),
    case(
        "const xs = [1, 2]\nprint(xs.map(lambda x: x * 2))\n",
        "Kavach has no `lambda`",
        "x =>",
        "const xs = [1, 2]\nprint(xs.map(x => x * 2))\n",
        "[2, 4]\n",
    ),
    case(
        "const xs = [1, 2]\nprint(xs.map(function(x) { return x * 2 }))\n",
        "Kavach has no `function`",
        "x =>",
        "const xs = [1, 2]\nprint(xs.map(x => x * 2))\n",
        "[2, 4]\n",
    ),
    case(
        "const s = \"{\\\"a\\\": 1}\"\nprint(s)\n",
        "text in quotes can't hold a quote",
        "`\\{\"a\": 1}`",
        "const s = `\\{\"a\": 1}`\nprint(s)\n",
        "{\"a\": 1}\n",
    ),
    case(
        "print('{\"a\": 1}')\n",
        "a Char holds exactly one character",
        "`\\{\"a\": 1}`",
        "print(`\\{\"a\": 1}`)\n",
        "{\"a\": 1}\n",
    ),
    case(
        "print('hello')\n",
        "a Char holds exactly one character",
        "\"hello\"",
        "print(\"hello\")\n",
        "hello\n",
    ),
    case(
        "print(\"a\", end=\"\")\n",
        "an argument's name is followed by `:`, not `=`",
        "end: \"\"",
        "print(\"a\", end: \"\")\n",
        "a",
    ),
    case(
        "fn names() -> [String] ! {\n    [\"Anna\"]\n}\n",
        "`!` needs the type of the errors after it",
        "-> [String] ! Error",
        "fn names() -> [String] ! Error {\n    [\"Anna\"]\n}\nprint(names() catch [])\n",
        "[\"Anna\"]\n",
    ),
    case(
        "x = 5\nprint(x)\nx = 6\n",
        "`x` is not defined: to make a variable",
        "let x = 5",
        "let x = 5\nprint(x)\nx = 6\nprint(x)\n",
        "5\n6\n",
    ),
    case(
        "# the total\nprint(1)\n",
        "a comment in Kavach starts with `//`, not `#`",
        "// the total",
        "// the total\nprint(1)\n",
        "1\n",
    ),
    case(
        "print(1) # it's one\n",
        "a comment in Kavach starts with `//`, not `#`",
        "// it's one",
        "print(1) // it's one\n",
        "1\n",
    ),
];

/// Runs `program`: whether it ended well, what it printed, and its errors.
fn run(dir: &std::path::Path, program: &str) -> (bool, String, String) {
    let file = dir.join("main.kav");
    std::fs::write(&file, program).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(["run", "main.kav"])
        .output()
        .unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).replace("\r\n", "\n");
    (out.status.success(), text(&out.stdout), text(&out.stderr))
}

#[test]
fn each_message_alone_leads_to_a_working_program() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-habit-fixes-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut problems = Vec::new();
    for c in CASES {
        let (ok, _, errors) = run(&dir, c.wrong);
        // The `export` case is two habits: `export`, then `function`.
        let most = 1 + c.wrong.matches("export function").count();
        let count = (errors.lines().filter(|l| l.starts_with("error"))).count();
        if ok || count > most || !errors.contains(c.says) || !errors.contains(c.write) {
            problems.push(format!("WRONG {:?}\n{errors}", c.wrong));
        }
        let (ok, printed, errors) = run(&dir, c.right);
        // Up to the first `…`, which stands for what only the reader knows.
        let shown = c.write.trim_matches('`').split('…').next().unwrap_or("");
        if !ok || printed != c.prints || !errors.is_empty() || !c.right.contains(shown) {
            problems.push(format!("RIGHT {:?}\n{printed}{errors}", c.right));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// Words, names and comments that only look like a habit: each of these
/// programs is right, and gets no message at all.
#[test]
fn right_programs_get_no_hint() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-no-hints-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cases = [
        // The program's own names win (spec 1.15).
        (
            "fn enumerate(n: Int) -> Int { n + 1 }\nfn new(n: Int) -> Int { n }\nfn function(n: Int) -> Bool { n > 1 }\nprint(enumerate(1), new(2))\nif function(3) {\n    print(\"own\")\n}\n",
            "2 2\nown\n",
        ),
        (
            "type Map<T> { item: T }\ntype Promise { id: Int }\nconst m: Map<Int> = Map(item: 1)\nconst p: Promise = Promise(id: 2)\nprint(m.item, p.id)\n",
            "1 2\n",
        ),
        (
            "let delete = 1\ndelete = 2\nconst from = 3\nconst enum = 4\nconst of = [5]\nfor x in of {\n    print(delete, from, enum, x)\n}\n",
            "2 3 4 5\n",
        ),
        // A quote's backslash is a backslash (spec 1.7).
        (
            "const path = \"C:\\\"\nprint(path, \"C:\\\")\nprint(\"a\\\", \"b\")\n",
            "C:\\ C:\\\na\\ b\n",
        ),
        // Notes after a value.
        (
            "const total = 10\nconst a = 7    // 2\nconst b = 7 // two\nconst c = total // total\nconst d = 7 // 2 cups\nconst e = \"ab\".len() // 2\nprint(a, b, c, d, e) // 5\n",
            "7 7 10 7 2\n",
        ),
        // A block with nothing in it, where one goes.
        (
            "fn nothing() {}\nconst f = (n: Int) => {}\nnothing()\nf(1)\nif true {} else {}\nprint(\"done\")\n",
            "done\n",
        ),
        // A dict's type as an error's type, and `#` in brackets.
        (
            "fn f(n: Int) -> Int ! {String: Int} {\n    if n > 1 {\n        fail {\"n\": n}\n    }\n    n\n}\nprint(f(1) catch 0)\nconst xs = [1, 2]\nprint(xs[# 1], xs[#2])\n",
            "1\n2 1\n",
        ),
    ];
    let mut problems = Vec::new();
    for (program, prints) in cases {
        let (ok, printed, errors) = run(&dir, program);
        if !ok || printed != prints || !errors.is_empty() {
            problems.push(format!("{program}\n{printed}{errors}"));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}

/// `7 // 2` runs, as `7`, with a warning that shows how to divide.
#[test]
fn dividing_with_two_slashes_warns() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-floor-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let program = "fn middle(lo: Int, hi: Int) -> Int {\n    const total = lo + hi\n    const a = total // 2\n    const b = (lo + hi) // 2\n    const c = 70 // lo\n    a + b + c\n}\nprint(middle(2, 4))\n";
    let (ok, printed, errors) = run(&dir, program);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok && printed == "82\n", "{printed}{errors}");
    for want in ["`total / 2`", "`(lo + hi) / 2`", "`70 / lo`"] {
        assert!(errors.contains(want), "no {want} in:\n{errors}");
    }
    assert_eq!(errors.matches("warning:").count(), 3, "{errors}");
}
