// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! More programs `boards.rs` runs on the test board (spec 10.19), each
//! with what it prints and its exit code: text inside values, text given
//! back, text's methods, `try_put` and `try_take`, lists of records, and
//! items put into and taken out of a list, and what a `for`'s range sets or
//! returns. What each prints is what the
//! interpreter and native code print for it.

/// Each case: its name, the program, what it prints, and its exit code.
pub const MORE: &[(&str, &str, &str, i32)] = &[
    ("text-held", TEXT_HELD, TEXT_HELD_PRINT, 0),
    ("text-methods", TEXT_METHODS, TEXT_METHODS_PRINT, 0),
    ("try-channel", TRY_CHANNEL, TRY_CHANNEL_PRINT, 0),
    ("list-records", LIST_RECORDS, LIST_RECORDS_PRINT, 101),
    ("range-gives", RANGE_GIVES, RANGE_GIVES_PRINT, 0),
    ("list-edits", LIST_EDITS, LIST_EDITS_PRINT, 101),
    (
        "insert-past-the-limit",
        "fn add(n: Int) {\n    let xs: [Int]<max: 3> = []\n    for i in 0..n {\n        xs.insert(0, i)\n        print(xs)\n    }\n}\n\nfn main() {\n    add(4)\n}\n",
        "[0]\n[1, 0]\n[2, 1, 0]\npanic: the list is full (max 3)\n  at main.kav:4\n",
        101,
    ),
    (
        "insert-out-of-range",
        "fn add(at: Int) {\n    let xs: [Int]<max: 3> = [5]\n    xs.insert(at, 6)\n    print(xs)\n}\n\nfn main() {\n    add(1)\n    add(2)\n}\n",
        "[5, 6]\npanic: index 2 is out of range: the list has 1 item\n  at main.kav:3\n",
        101,
    ),
    // Spec 10.19's own program.
    (
        "spec-text-held",
        "type Pump {\n    name: String<max: 16>\n    flow: Int32\n}\n\nfn label(n: Int32) -> String<max: 12> {\n    if n == 0 {\n        return \"none\"\n    }\n    `n{n}`\n}\n\nfn main() {\n    let p = Pump(name: \"main\", flow: 3)\n    p.name = `pump {label(p.flow)}`\n    print(p)\n    print(p.name.starts_with(\"pump\"), p.name[5:])\n}\n",
        "Pump(name: \"pump n3\", flow: 3)\ntrue n3\n",
        0,
    ),
    (
        "text-given-back-too-long",
        "fn label(n: Int32) -> String<max: 4> {\n    `n{n}`\n}\n\nfn main() {\n    print(label(7))\n    print(label(12345))\n}\n",
        "n7\npanic: text of 6 bytes doesn't fit String<max: 4>\n  at main.kav:2\n",
        101,
    ),
];

/// Text in records, unions, tuples and optionals; text given back.
const TEXT_HELD: &str = r#"type Pump {
    name: String<max: 16>
    flow: Int32
}

type Event = Started(by: String) | Stopped

fn label(n: Int32) -> String<max: 12> {
    if n == 0 {
        return "none"
    }
    `n{n}`
}

fn greet(p: Pump) -> String {
    if p.flow > 100 {
        return "fast"
    }
    "hi"
}

fn rename(p: Pump, to: String<max: 16>) -> Pump {
    Pump(name: to, flow: p.flow)
}

fn main() {
    let p = Pump(name: "main", flow: 3)
    print(p)
    print(p.name)
    const tag: String<max: 16> = `pump {p.flow}`
    p = rename(p, tag)
    print(p, p.name.len())
    const e = Event.Started(by: "ann")
    print(e)
    match e {
        Event.Started(by) => print(by),
        Event.Stopped => print("stopped"),
    }
    print(label(0), label(42))
    const l = label(7)
    print(l == "n7", l != "n7")
    const pair = ("ok", 200)
    print(pair)
    const maybe: String? = `x\ty`
    print(maybe)
    print(p == Pump(name: "pump 3", flow: 3))
    print(greet(p))
    let names: String<max: 32> = ""
    for i in 0..3 {
        names += label(Int32(i))
    }
    print(names)
}
"#;

const TEXT_HELD_PRINT: &str = "Pump(name: \"main\", flow: 3)\nmain\nPump(name: \"pump 3\", flow: 3) 6\nStarted(by: \"ann\")\nann\nnone n42\ntrue false\n(\"ok\", 200)\nx\ty\ntrue\nhi\nnonen1n2\n";

/// `len`, `is_empty`, `starts_with`, `ends_with`, `contains`, `==`,
/// slices, `s = "x" + s` and `for` over `chars()`.
const TEXT_METHODS: &str = r#"fn main() {
    const word = "naïve"
    print(word.len(), word.is_empty())
    print(word.starts_with("na"), word.ends_with('e'), word.contains("ïv"), word.contains('z'))
    const part: String<max: 8> = word[1:4]
    print(part)
    print(word[3:])
    let s: String<max: 16> = "b"
    s = "a" + s
    s = s + "c" + s
    print(s)
    let n = 0
    for c in word.chars() {
        if c == 'ï' {
            print(`ï at {n}`)
        }
        n += 1
    }
    print(n)
    for (i, c) in "ab".chars().enumerate() {
        print(i, c)
    }
    print(word[0:2] == "na", part.starts_with(word[1:2]))
}
"#;

const TEXT_METHODS_PRINT: &str =
    "5 false\ntrue true true false\naïv\nve\nabcab\nï at 2\n5\n0 a\n1 b\ntrue true\n";

/// `try_put` and `try_take`, which never wait.
const TRY_CHANNEL: &str = r#"fn main() {
    const (send, receive) = Channel<Int32>(capacity: 2)
    print(send.try_put(1), send.try_put(2), send.try_put(3))
    print(receive.try_take())
    if let v = receive.try_take() {
        print(`got {v}`)
    }
    print(receive.try_take())
    send.close()
    print(send.try_put(4))
}
"#;

const TRY_CHANNEL_PRINT: &str = "true true false\n1\ngot 2\nnone\nfalse\n";

/// Lists of records, unions and tuples, kept by value.
const LIST_RECORDS: &str = r#"type Reading {
    pin: Int32
    level: Float
}

type Mode = Off | Level(n: Int32)

fn total(rs: [Reading]<max: 4>) -> Float {
    let t = 0.0
    for r in rs {
        t += r.level
    }
    t
}

fn main() {
    let rs: [Reading]<max: 4> = []
    rs.push(Reading(pin: 2, level: 1.5))
    rs.push(Reading(pin: 3, level: 2.0))
    print(rs)
    print(rs[1].pin, rs.len())
    rs[0] = Reading(pin: 7, level: 0.5)
    print(rs[0])
    print(total(rs))
    const copy = rs
    print(copy == rs)
    rs.push(Reading(pin: 9, level: 1.0))
    print(copy == rs, copy.len())
    if let last = rs.last() {
        print(last.pin)
    }
    const modes: [Mode]<len: 2> = [Mode.Off, Mode.Level(n: 4)]
    print(modes)
    for m in modes {
        match m {
            Mode.Off => print("off"),
            Mode.Level(n) => print(n),
        }
    }
    const pairs = [(1, true), (2, false)]
    print(pairs[1])
    print(rs[5])
}
"#;

const LIST_RECORDS_PRINT: &str = "[Reading(pin: 2, level: 1.5), Reading(pin: 3, level: 2.0)]\n3 2\nReading(pin: 7, level: 0.5)\n2.5\ntrue\nfalse 2\n9\n[Off, Level(n: 4)]\noff\n4\n(2, false)\npanic: index 5 is out of range: the list has 3 items\n  at main.kav:42\n";

/// A `for`'s range that sets a longer list, and one that returns text
/// made in its function.
const RANGE_GIVES: &str = r#"fn early(n: Int32) -> String<max: 24> {
    for i in (if n > 3 { return `early on {n}` } else { 0 })..2 {
        if i > Int(n) {
            return "in"
        }
    }
    "end"
}

fn deep(n: Int32) -> Int32 {
    if n == 0 {
        return 1
    }
    deep(n - 1) * 3 % 1000 + n
}

fn main() {
    let xs: [Int32] = [1]
    let next: [Int32] = [77, 78]
    const few = xs.len()
    print(xs, next)
    for i in (if few == 1 {
        xs = [5, 6, 7, 8, 9, 10]
        0
    } else { 1 })..2 {
        print(i, xs.len())
    }
    print(xs, next)
    const a = early(9)
    const b = early(7)
    print(deep(20))
    print(a, b, early(1), early(0))
}
"#;

const RANGE_GIVES_PRINT: &str =
    "[1] [77, 78]\n0 6\n1 6\n[5, 6, 7, 8, 9, 10] [77, 78]\n691\nearly on 9 early on 7 end in\n";

/// `insert`, `remove`, `remove_many` and `swap` on limited lists, of
/// numbers and of records.
const LIST_EDITS: &str = r#"type Reading {
    pin: Int32
    level: Float
}

fn take(places: [Int]<max: 4>) {
    let xs: [Int16]<max: 6> = [10, 11, 12, 13]
    const taken = xs.remove_many(places)
    print(taken, xs)
}

fn main() {
    let xs: [Int32]<max: 6> = []
    xs.insert(0, 1)
    xs.insert(0, 2)
    xs.insert(1, 3)
    xs.insert(3, 4)
    print(xs)
    print(xs.remove(1), xs)
    xs.remove(0)
    xs.swap(0, 1)
    print(xs, xs.len())
    const copy = xs
    xs.insert(1, 9)
    print(copy, xs)
    let rs: [Reading]<max: 4> = [Reading(pin: 1, level: 0.5)]
    rs.insert(0, Reading(pin: 2, level: 1.5))
    rs.insert(1, Reading(pin: 3, level: 2.5))
    print(rs.remove(0).pin, rs)
    rs.swap(0, 1)
    print(rs[0])
    let ys: [Int]<max: 8> = [0, 1, 2, 3, 4, 5, 6]
    const odd = ys.remove_many([5, 1, 3])
    print(odd, ys)
    print(ys.remove_many([]), ys.len())
    take([3, 0])
    take([0, 1, 2, 3])
    take([2, 1, 2])
}
"#;

const LIST_EDITS_PRINT: &str = "[2, 3, 1, 4]\n3 [2, 1, 4]\n[4, 1] 2\n[4, 1] [4, 9, 1]\n2 [Reading(pin: 3, level: 2.5), Reading(pin: 1, level: 0.5)]\nReading(pin: 1, level: 0.5)\n[5, 1, 3] [0, 2, 4, 6]\n[] 4\n[13, 10] [11, 12]\n[10, 11, 12, 13] []\npanic: `remove_many` was given position 2 twice\n  at main.kav:8\n";
