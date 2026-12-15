// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The warnings for tasks cancelled before they do their work (spec 9.2):
//! what each says to write, and that the program written so checks with
//! no message at all.

use kavach_driver::{Options, Severity, compile};

const FNS: &str = "use std.http\nuse std.time\n\nfn load(id: Int) -> Int ! Error {\n    if id < 0 {\n        fail Error(\"no such id\")\n    }\n    id * 2\n}\n\nfn double(n: Int) -> Int {\n    n * 2\n}\n\nfn work() {\n    time.sleep(1.ms)\n    print(\"worked\")\n}\n\nfn count(to: Int) -> Int {\n    time.sleep(1.ms)\n    to\n}\n\nfn all(ids: [Int]) ! Error {\n    print([try load(1), double(1), count(1)])\n    print(ids)\n    work()\n";

/// The messages for the body `body` of a function given `ids: [Int]`.
fn messages(body: &str) -> Vec<String> {
    let src = format!("{FNS}{body}}}\n\nfn main() ! Error {{\n    try all([1, 2])\n}}\n");
    let c = compile(&src, "main.kav", Options::default());
    for m in &c.messages {
        assert!(m.severity == Severity::Warning, "{body}: {}", m.text);
    }
    c.messages.iter().map(|m| m.text.clone()).collect()
}

#[test]
fn each_warning_says_what_to_write() {
    // The program, what the warning says to write, and the program so.
    let cases = [
        (
            "    const tasks = ids.map(id => spawn load(id))\n    print(tasks.len())\n",
            "write `try ids.parallel_map(id => try load(id))`",
            "    const tasks = try ids.parallel_map(id => try load(id))\n    print(tasks.len())\n",
        ),
        (
            "    const tasks = ids.map(id => spawn cores double(id))\n    print(tasks.len())\n",
            "write `ids.parallel_map(id => double(id))`",
            "    const tasks = ids.parallel_map(id => double(id))\n    print(tasks.len())\n",
        ),
        (
            "    const tasks = (0..4).map(id => spawn { double(id) + 1 })\n    print(tasks.len())\n",
            "write `xs.parallel_map(id => { … })`, with no `spawn` in it",
            "    const tasks = (0..4).parallel_map(id => { double(id) + 1 })\n    print(tasks.len())\n",
        ),
        (
            "    const _ = spawn work()\n    print(ids)\n",
            "write `const task = spawn work()`, and `task.wait() catch e => print(e)` before `all` ends",
            "    const task = spawn work()\n    print(ids)\n    task.wait() catch e => print(e)\n",
        ),
        (
            "    const _ = spawn count(3)\n    print(ids)\n",
            "write `const task = spawn count(3)`, and `const result = try task.wait()` before `all` ends",
            "    const task = spawn count(3)\n    print(ids)\n    const result = try task.wait()\n    print(result)\n",
        ),
        (
            "    const _ = spawn http.get(\"http://127.0.0.1:1/\")\n",
            "stopped at its first wait, `http.get(…)`: write `const task = spawn …`, and `const result = try task.wait()`",
            "    const task = spawn http.get(\"http://127.0.0.1:1/\")\n    const result = try task.wait()\n    print(result.status)\n",
        ),
        (
            "    const _ = time.after(5.ms, () => print(\"later\"))\n",
            "write `const task = time.after(…)`, and `task.wait() catch e => print(e)` before `all` ends",
            "    const task = time.after(5.ms, () => print(\"later\"))\n    task.wait() catch e => print(e)\n",
        ),
    ];
    for (wrong, says, right) in cases {
        let got = messages(wrong);
        assert!(got.len() == 1 && got[0].contains(says), "{wrong}: {got:?}");
        assert_eq!(messages(right), Vec::<String>::new(), "{right}");
    }
}

/// Code that is right, or that may be: no warning.
#[test]
fn tasks_that_may_do_their_work_get_none() {
    for body in [
        // A lambda that waits for its own task.
        "    print(ids.map(id => {\n        const t = spawn double(id)\n        t.wait() catch 0\n    }))\n",
        // Something after the `spawn` may wait.
        "    const _ = spawn work()\n    time.sleep(10.ms)\n",
        "    const _ = spawn work()\n    work()\n",
        "    const _ = spawn work()\n    for id in ids {\n        print(id)\n    }\n",
        // The task is waited for, under any name.
        "    const _t = spawn work()\n    try _t.wait()\n",
        // It never waits, or may end before it does.
        "    const _ = spawn double(1)\n",
        "    const _ = spawn {\n        if ids.is_empty() {\n            return\n        }\n        time.sleep(1.ms)\n        print(\"later\")\n    }\n",
    ] {
        assert_eq!(messages(body), Vec::<String>::new(), "{body}");
    }
}
