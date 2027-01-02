// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A record made again with a collection of it grown, which runs as the
//! change it is (spec 6.1, `kavach_checker::grow_in_place`). Each set of
//! changes is written twice in one program: as it would be, and with each
//! new value worked out into a name first, which is never rewritten. Both
//! must give the same, in every place such an update stands, and leave
//! the copies made before as they were, interpreted and built.

use std::process::Command;

/// The fields given in `c with { … }`, each with its new value.
const CHANGES: &[&[(&str, &str)]] = &[
    &[("items", "c.items + [i]")],
    &[("items", "c.items + [c.n]")],
    &[("items", "c.items + [c.n + i]")],
    &[("items", "c.items + c.items")],
    &[("items", "[i] + c.items")],
    &[("items", "c.more + [i]")],
    &[("items", "c.items + [i] + [c.n]")],
    &[("items", "c.items + [c.items.len()]")],
    &[("items", "c.items + [twice(i)]")],
    &[("items", "c.items + [i, c.n]")],
    &[("items", "c.items + []")],
    &[("items", "c.items + [i]"), ("n", "c.n + 1")],
    &[("n", "c.n + 1"), ("items", "c.items + [i]")],
    &[("n", "c.n + 1"), ("items", "c.items + [c.n]")],
    &[("items", "c.items + [c.n]"), ("n", "c.n + 1")],
    &[("n", "c.n + 1"), ("items", "c.items + [c.n + 1]")],
    &[("n", "c.items.len()"), ("items", "c.items + [c.n]")],
    &[("n", "twice(c.items.len())"), ("items", "c.items + [i]")],
    &[("more", "c.items"), ("items", "c.items + [i]")],
    &[("more", "c.items"), ("items", "c.items + [c.n]")],
    &[("items", "c.items + c.more"), ("more", "c.more + c.items")],
    &[("items", "c.items + [i]"), ("more", "c.more + [c.n]")],
    &[
        ("items", "c.items + [i]"),
        ("more", "c.more + [i]"),
        ("n", "i"),
    ],
    &[("items", "c.more + [1]"), ("more", "c.items + [2]")],
    &[("text", "c.text + `{i}`")],
    &[("text", "c.text + c.text")],
    &[("text", "c.text + `{c.n}`"), ("n", "c.n + 2")],
    &[("text", "c.text + c.short"), ("short", "`{i}`")],
    &[("text", "`{c.text}{i}`"), ("items", "c.items + [i]")],
    &[("raw", "c.raw + c.raw"), ("n", "c.raw.len()")],
    &[("maybe", "c.items + [i]")],
    &[("maybe", "[i]"), ("items", "c.items + [i]")],
    &[("inner", "c.inner with { items: c.inner.items + [i] }")],
    &[
        ("inner", "c.inner with { items: c.inner.items + [c.n] }"),
        ("items", "c.items + [i]"),
    ],
    &[
        ("items", "c.items + c.inner.items"),
        ("inner", "Inner(items: c.items)"),
    ],
    &[("rows", "c.rows + [c.items]"), ("items", "c.items + [i]")],
    &[("rows", "c.rows + [c.items]")],
    &[("rows", "c.rows + [[i]]"), ("n", "c.rows.len()")],
    &[
        ("ticks", "c.ticks + [c.inner]"),
        ("inner", "Inner(items: [i])"),
    ],
];

const TYPES: &str = "type Inner {
    items: [Int]
}

type Log {
    items: [Int]
    more: [Int]
    rows: [[Int]]
    ticks: [Inner]
    text: String
    short: String
    raw: Bytes
    maybe: [Int]?
    inner: Inner
    n: Int
}

fn twice(n: Int) -> Int {
    n * 2
}

fn fresh() -> Log {
    Log(items: [9], more: [], rows: [], ticks: [], text: \"a\", short: \"b\", raw: \"é\".bytes(), maybe: none, inner: Inner(items: []), n: 3)
}
";

/// `c with { … }`, and the same with each value named first: the names'
/// lines and the expression.
fn written(change: &[(&str, &str)]) -> [(String, String); 2] {
    let fields = |f: &dyn Fn(usize, &str, &str) -> String| {
        let all: Vec<String> = (change.iter().enumerate())
            .map(|(k, (name, new))| f(k, name, new))
            .collect();
        all.join(", ")
    };
    let typed = |name: &str| match name {
        "maybe" => ": [Int]?",
        _ => "",
    };
    let names: String = (change.iter().enumerate())
        .map(|(k, (name, new))| format!("const v{k}{} = {new}\n", typed(name)))
        .collect();
    [
        (
            String::new(),
            format!(
                "c with {{ {} }}",
                fields(&|_, n, new| format!("{n}: {new}"))
            ),
        ),
        (
            names,
            format!("c with {{ {} }}", fields(&|k, n, _| format!("{n}: v{k}"))),
        ),
    ]
}

/// Each place such an update stands: its function, when it has one, then
/// `---`, and lines that give the record after four rounds with the copies
/// made before. `NAMES` and `NEW` are an update's two parts.
const PLACES: &[(&str, &str)] = &[
    (
        "loop",
        "    let c = fresh()\n    let before = [c]\n    for i in 0..4 {\n        NAMES\n        c = NEW\n        before.push(c)\n    }\n    (c, before)",
    ),
    (
        "alone",
        "    let c = fresh()\n    for i in 0..4 {\n        NAMES\n        c = NEW\n    }\n    (c, [])",
    ),
    (
        "fold",
        "    const all = (0..4).fold(fresh(), (c, i) => {\n        NAMES\n        NEW\n    })\n    (all, [])",
    ),
    (
        "kept fold",
        "    const first = fresh()\n    const all = (0..4).fold(first, (c, i) => {\n        NAMES\n        NEW\n    })\n    (all, [first])",
    ),
    (
        "map",
        "    const logs = [fresh(), fresh()]\n    const i = 5\n    const new = logs.map(c => {\n        NAMES\n        NEW\n    })\n    (new[1], logs)",
    ),
    (
        "shared",
        "    const s = Shared(fresh())\n    const first = s.get()\n    for i in 0..4 {\n        s.update(c => {\n            NAMES\n            NEW\n        })\n    }\n    (s.get(), [first])",
    ),
    (
        "function",
        "fn step(c: Log, i: Int) -> Log {\n    NAMES\n    NEW\n}\n---\n    let c = fresh()\n    const first = c\n    for i in 0..4 {\n        c = step(c, i)\n    }\n    (c, [first, step(c, 7), c])",
    ),
    (
        "method",
        "extend Log {\n    fn step(self, i: Int) -> Log {\n        NAMES\n        NEW\n    }\n}\n---\n    let c = fresh()\n    const first = c\n    for i in 0..4 {\n        c = c.step(i)\n    }\n    (c, [first, c.step(7), c])",
    ),
    (
        "inout",
        "fn step(inout c: Log, i: Int) {\n    NAMES\n    c = NEW\n}\n---\n    let c = fresh()\n    const first = c\n    for i in 0..4 {\n        step(c, i)\n    }\n    (c, [first])",
    ),
    (
        "fails",
        "fn step(start: Log, i: Int) -> Log ! String {\n    let c = start\n    NAMES\n    c = NEW\n    if i == 2 {\n        fail \"two\"\n    }\n    c\n}\n---\n    let all = fresh()\n    for i in 0..4 {\n        all = step(all, i) catch _ => all\n    }\n    (all, [])",
    ),
];

fn indented(place: &str, names: &str, new: &str) -> String {
    let mut out = String::new();
    for line in place.lines() {
        match line.trim() {
            "NAMES" => {
                let pad = &line[..line.len() - 5];
                names.lines().for_each(|n| out += &format!("{pad}{n}\n"));
            }
            _ => out += &format!("{}\n", line.replace("NEW", new)),
        }
    }
    out
}

/// `src` run each way; every line must end with `same`.
fn all_same(name: &str, src: &str, lines: usize) {
    let dir = std::env::temp_dir().join(format!("kavach-grow-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let file = dir.join(format!("{name}.kav"));
    std::fs::write(&file, src).expect("written");
    for how in [&["run"][..], &["run", "--native"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(how)
            .arg(&file)
            .output()
            .expect("it runs");
        let shown = String::from_utf8_lossy(&out.stdout);
        let wrong: Vec<&str> = shown.lines().filter(|l| !l.ends_with(" same")).collect();
        assert!(
            out.status.success() && wrong.is_empty() && shown.lines().count() == lines,
            "{name} {how:?}: {wrong:#?}\n{}",
            // The generated program has warnings of its own.
            (String::from_utf8_lossy(&out.stderr).split("\n\n"))
                .filter(|m| !m.starts_with("warning"))
                .collect::<Vec<_>>()
                .join("\n\n")
        );
    }
    std::fs::remove_file(&file).ok();
}

#[test]
fn a_record_made_again_is_the_same_record() {
    for (p, (place, body)) in PLACES.iter().enumerate() {
        let mut src = String::from(TYPES);
        let mut main = String::from("\nfn main() {\n");
        for (k, change) in CHANGES.iter().enumerate() {
            for (way, (names, new)) in written(change).iter().enumerate() {
                // A method's `c` is `self`.
                let own = |text: &str| match *place {
                    "method" => text.replace("c.", "self.").replace("c with", "self with"),
                    _ => text.to_string(),
                };
                let body = indented(body, &own(names), &own(new));
                let (step, body) = body.split_once("---\n").unwrap_or(("", &body));
                src += &format!("\n{step}\nfn f{k}_{way}() -> (Log, [Log]) {{\n{body}}}\n")
                    .replace("step(", &format!("step{k}_{way}("));
            }
            main += &format!(
                "    const a{k} = f{k}_0()\n    const b{k} = f{k}_1()\n    print(if a{k} == b{k} {{ \"{place} {k} same\" }} else {{ `{place} {k}: {{a{k}}} isn't {{b{k}}}` }})\n"
            );
        }
        all_same(&format!("place{p}"), &(src + &main + "}\n"), CHANGES.len());
    }
}

/// Functions that end with a change to a parameter, called as
/// `v = f(v, …)`: the caller and the function let go of the value, and
/// every other holder keeps what it had. Each call's second way keeps the
/// value in a name of its own, so nothing is changed in place.
#[test]
fn a_value_passed_through_a_function_is_the_same_value() {
    let fns = "fn add(xs: [Int], x: Int) -> [Int] {
    xs + [x]
}

fn both(xs: [Int], ys: [Int]) -> [Int] {
    xs + ys
}

fn early(xs: [Int], x: Int) -> [Int] {
    if x == 2 {
        return xs
    }
    let m = xs
    m.push(x)
    m
}

fn checked(xs: [Int], x: Int) -> [Int]
    ensure result.len() == xs.len() + 1
{
    xs + [x]
}

fn said(text: String, x: Int) -> String {
    text + `{x}`
}

fn set(d: {String: Int}, k: String, v: Int) -> {String: Int} {
    let m = d
    m[k] = v
    m
}

fn count(xs: [Int], n: Int = 4) -> [Int] {
    xs + [n]
}

fn outer(xs: [Int], x: Int) -> [Int] {
    let ys = xs
    ys = add(ys, x)
    ys = add(ys, xs.len())
    ys
}

type Bag {
    xs: [Int]

    fn add(self, x: Int) -> Bag {
        self with { xs: self.xs + [x] }
    }

    fn checked(self, x: Int) -> Bag
        ensure result.xs.len() == self.xs.len() + 1
    {
        self with { xs: self.xs + [x] }
    }

    fn twice(self, x: Int) -> Bag {
        let b = self.add(x)
        b = b.add(self.xs.len())
        b
    }

    fn with_all(self, other: Bag) -> Bag {
        self with { xs: self.xs + other.xs }
    }
}

fn few(xs: [Int], x: Int) -> [Int] ! String {
    if x == 2 {
        fail \"two\"
    }
    xs + [x]
}

fn through(start: [Int], x: Int) -> [Int] ! String {
    let ys = start
    ys = try few(ys, 7)
    ys = try few(ys, x)
    ys
}

fn grow(inout xs: [Int], x: Int) ! String {
    xs = try few(xs, x)
}

fn given(xs: [Int], x: Int) -> [Int] {
    let ys = xs
    grow(ys, x) catch _ => {
        ys.push(99)
    }
    ys
}

fn size(xs: [Int]) -> Int {
    xs.len()
}
";
    // The variable's start, and each change to it.
    let cases = [
        ("[1]", "add(v, i)"),
        ("[1]", "add(xs: v, x: i)"),
        ("[1]", "add(x: i, xs: v)"),
        ("[1]", "add(v, size(v))"),
        ("[1]", "add(v, v.len())"),
        ("[1]", "both(v, v)"),
        ("[1]", "both([i], v)"),
        ("[1]", "early(v, i)"),
        ("[1]", "checked(v, i)"),
        ("[1]", "count(v)"),
        ("[1]", "outer(v, i)"),
        ("[1]", "few(v, i) catch _ => [i, i]"),
        ("[1]", "through(v, i) catch _ => [i]"),
        ("[1]", "given(v, i)"),
        ("[1]", "add(add(v, i), 7)"),
        ("\"a\"", "said(v, i)"),
        ("{\"a\": 1}", "set(v, `{i}`, i)"),
        ("Bag(xs: [1])", "v.add(i)"),
        ("Bag(xs: [1])", "v.add(i).add(i)"),
        ("Bag(xs: [1])", "v.checked(i)"),
        ("Bag(xs: [1])", "v.twice(i)"),
        ("Bag(xs: [1])", "v.with_all(v)"),
        ("Bag(xs: [1])", "v.add(v.xs.len())"),
        ("[3, 1]", "v.map(x => x + i + 1)"),
        ("\"Anna\"", "v.replace(\"n\", `{i}n`)"),
    ];
    let (mut src, mut main) = (String::from(fns), String::from("\nfn main() {\n"));
    for (k, (start, call)) in cases.iter().enumerate() {
        let held = call
            .replace("v.", "old.")
            .replace("(v", "(old")
            .replace(", v", ", old")
            .replace(": v", ": old");
        src += &format!(
            "\nfn c{k}() {{
    let v = {start}
    let w = {start}
    const first = v
    let kept = [v]
    for i in 0..4 {{
        v = {call}
        kept.push(v)
        const old = w
        w = {held}
        assert kept[i + 1] == w
        assert old == kept[i]
    }}
    print(if v == w and first == {start} and kept[1] != v {{ \"{k} same\" }} else {{ `{k}: {{v}} isn't {{w}}` }})
}}
"
        );
        main += &format!("    c{k}()\n");
    }
    all_same("passed", &(src + &main + "}\n"), cases.len());
}
