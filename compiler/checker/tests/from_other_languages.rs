// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code written the way other languages write it gets one clear error
//! that says what Kavach does instead, on the right line.

/// The first error compiling `src`, as "line: message".
fn first_error(src: &str) -> String {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let line = |start: u32| src[..start as usize].matches('\n').count() + 1;
    c.messages
        .iter()
        .find(|m| m.severity == kavach_driver::Severity::Error)
        .map(|m| format!("{}: {}", line(m.span.start), m.text))
        .unwrap_or_default()
}

#[test]
fn habits_from_other_languages_get_clear_errors() {
    let main = |body: &str| format!("fn main() {{\n{body}\n}}\n");
    let cases: &[(String, &str)] = &[
        (main("const a = 1\nprint(a === 1)"), "3: Kavach has no `===`: write `==`"),
        (main("const a = 1\nprint(a !== 2)"), "3: Kavach has no `!==`: write `!=`"),
        (
            "type Animal {\n    name: String\n}\n\ntype Dog: Animal {\n    bark: Bool\n}\n\nfn main() {}\n".into(),
            "5: `Dog` can't extend `Animal`: `Animal` is a type, not an interface, and Kavach has no inheritance",
        ),
        (main("const match = 3"), "2: `match` is a keyword, so it can't name a variable: choose another name"),
        (main("const 2nd_place = \"Ravi\""), "2: a name can't start with a digit (spec 1.5): start it with a letter, as `place_2nd`"),
        (main("const f = (inout n: Int) => n + 1"), "2: a lambda can't have `inout` parameters (spec 3.9)"),
        (main("let x: String? = null\nprint(x ?? \"a\")"), "2: Kavach has no `null`: a value that may be missing has an optional type"),
        (main("const prices = [1, 2]\nprint(prices.sum())"), "3: `sum` takes a function that gives each item's number"),
        (main("print(\"abcd\".slice(-4))"), "2: `slice` is gone: write the slice"),
        (main("const xs = [1, 2]\nprint(xs[-1])"),"3: Kavach counts from the end with `#`: write `xs[#1]`"),
        (main("const ready = false\nprint(!ready)"), "3: Kavach has no `!` for \"not\": write `not`, as in `not ready` (spec 1.8)"),
        (
            "fn total(prices: [Int]) -> Int {\n    prices.sum(x => x)\n}\nfn main() {\n    print(total(4, 8, 15))\n}\n".into(),
            "5: `total` takes one list, `prices`, not separate values: put them in a list, as in `total([…])` (spec 3.1)",
        ),
        (main("print(true && false)"), "2: Kavach has no `&&`: write `and` (spec 1.8)"),
        (main("print(true || false)"), "2: Kavach has no `||`: write `or` (spec 1.8)"),
        (main("print([2, 3, [4, 5], 5])"), "2: expected `Int`, found `[Int]`: a list holds one type; to mix numbers and lists, use a union (2.6) or `Json` (2.12)"),
        // Found by the AI-writability benchmark (benchmarks/ai-writes).
        (main("const xs = [1]\nprint(len(xs))"), "3: Kavach has no `len` function: it is a method, so write `xs.len()`"),
        (main("const xs = [1]\nprint(sorted(xs))"), "3: Kavach has no `sorted` function: it is a method, so write `xs.sort()`"),
        (main("print(str(5))"), "2: Kavach has no `str` function: write `String(x)`"),
        (main("print(Int.max)"), "2: `Int.max` isn't Kavach: a number type has no constants"),
        (main("const xs = [1]\nprint(xs.count())"), "3: `count` takes a test and counts the items it holds for"),
        (main("print(\"ab\".length)"), "2: `String` has no field `length`: Kavach's is the method `len()`"),
        (main("let xs = [1]\nxs.append(2)"), "3: `[Int]` has no method `append`: Kavach's is `push(x)`"),
        // JavaScript's, Dart's and Python's ways to take items out (2.2).
        (main("let xs = [1, 2, 3, 4]\nxs.splice(1, 3)"), "3: `[Int]` has no method `splice`: Kavach's is `remove_many(1..4)` for 3 items from 1, `remove(at)` for one, or `insert(at, item)`"),
        (main("let xs = [1]\nxs.removeAt(0)"), "3: `[Int]` has no method `removeAt`: Kavach's is `remove(at)`"),
        (main("let xs = [1, 2]\nxs.insertAt(0, 3)"), "3: `[Int]` has no method `insertAt`: Kavach's is `insert(at, item)`"),
        (main("let xs = [\"a\"]\nxs.remove(\"a\")"), "3: `remove` takes a position, not the item to take out: find its position first with `index_of(x)`"),
        (main("let xs = [1, 2, 3, 4]\nxs.remove(1, 3)"), "3: `remove` takes one position: `xs.remove_many([1, 3])` takes out the items at 1 and 3, and `xs.remove_many(1..4)` the 3 items from 1"),
        (main("let xs = [1, 2]\ndel xs[0]"), "3: Kavach has no `del`: write `xs.remove(0)` (spec 2.2)"),
        (main("print(\"Ab\".to_lowercase())"), "2: `String` has no method `to_lowercase`: Kavach's is `lower()`"),
        (main("const xs = [1]\nfor i in 0..xs.max() ?? 0 {\n}"), "3: `??` binds looser than `..`"),
        (
            "fn area(r: Float) -> Float {\n    return r\n}\nfn area(w: Float, h: Float) -> Float {\n    return w * h\n}\nfn main() {\n    print(area(2.0))\n}\n".into(),
            "4: Kavach has no overloading: a second function can't be named `area`",
        ),
        (
            "fn one() -> Int {\n    return 1\n}\nfn main() {\n    const t = spawn one()\n    print(t.join())\n}\n".into(),
            "6: `Task<Int>` has no method `join`: Kavach's is `wait()`",
        ),
        // A stream's and a ring's reading methods (2.22, 14.2).
        (
            "fn run(s: Stream<Int>) {\n    print(s.every(n => n > 0))\n}\nfn main() {\n    run([1, 2])\n}\n".into(),
            "2: `Stream<Int>` has no method `every`: Kavach's is `all(test)`",
        ),
        (
            "fn run(s: Stream<Int>) {\n    print(s.indexOf(2))\n}\nfn main() {\n    run([1, 2])\n}\n".into(),
            "2: `Stream<Int>` has no method `indexOf`: Kavach's is `index_of(x)`",
        ),
        (
            "fn run(s: Stream<Int>) {\n    s.forEach(n => print(n))\n}\nfn main() {\n    run([1, 2])\n}\n".into(),
            "2: `Stream<Int>` has no method `forEach`: Kavach's is `for_each(f)`",
        ),
        (
            main("const recent = Ring<Int, max: 2>([1, 2])\nprint(recent.includes(2))"),
            "3: `Ring<Int>` has no method `includes`: Kavach's is `contains(x)`",
        ),
        // A dict's key check (14.2).
        (
            main("const ages = {\"anna\": 31}\nprint(ages.has_key(\"anna\"))"),
            "3: `{String: Int}` has no method `has_key`: Kavach's is `contains_key(key)`",
        ),
        // NumPy's and PyTorch's function names (14.33).
        (
            "use std.tensor\n\nfn main() {\n    const a = tensor.of([1, 2])\n    print(tensor.concat([a, a]))\n}\n".into(),
            "5: `tensor.concat` is another library's name: Kavach's is `tensor.concatenate`",
        ),
        (
            "use std.tensor\n\nfn main() {\n    print(tensor.identity<Float>(2))\n}\n".into(),
            "4: `tensor.identity` is another library's name: Kavach's is `tensor.eye`",
        ),
        (
            "use std.log\n\nfn main() {\n    log.info(\"order placed\")\n}\n".into(),
            "4: `String` does not implement `LogEvent`: log events are records",
        ),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(src, want)| {
            let got = first_error(src);
            (!got.starts_with(want))
                .then(|| format!("source: {src:?}\n  want: {want}\n   got: {got}"))
        })
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}
