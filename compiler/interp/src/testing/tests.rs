// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The report of `kavach test` on whole programs (spec 11.7, 11.10).

/// An overflow is reported with the smallest failing input, the message
/// of that input, and advice for the operator and type that overflowed;
/// one function is "1 function".
#[test]
fn an_overflow_is_reported_from_its_smallest_input() {
    let src = "fn double(n: Int) -> Int {\n    n * 2\n}\n";
    let compiled = kavach_driver::compile(src, "double.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default()).stdout;
    let panicked = out
        .lines()
        .find(|l| l.starts_with("✗ double: panicked"))
        .unwrap_or("");
    let overflowed = panicked
        .split("integer overflow: ")
        .nth(1)
        .and_then(|m| m.split(" * 2").next())
        .unwrap_or("?");
    let input = out
        .lines()
        .find_map(|l| l.trim().strip_prefix("smallest failing input: n = "))
        .unwrap_or("??");
    assert_eq!(overflowed, input, "{out}");
    assert!(panicked.ends_with("doesn't fit in Int)"), "{out}");
    assert!(
        out.contains("Use `a.checked_mul(b)` instead of `a * b`"),
        "{out}"
    );
    assert!(!out.contains("wider type"), "{out}");
    assert!(
        out.contains("\n1 function   0 ✓   1 ✗   0 weakly tested\n"),
        "{out}"
    );
}

/// A function whose `example` fails counts as failed in the summary, even
/// when its generated cases pass, and the run fails (spec 11.7).
#[test]
fn a_failing_example_fails_its_function() {
    let src = "fn half(n: Int) -> Int\n    example half(4) == 3\n{\n    n / 2\n}\n";
    let compiled = kavach_driver::compile(src, "half.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default());
    assert_eq!(out.exit_code, 1, "{}", out.stdout);
    assert!(
        out.stdout.contains("✗ half: example half(4) == 3\n"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("✗ half: an example failed\n"),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout
            .contains("\n1 function   0 ✓   1 ✗   0 weakly tested\n"),
        "{}",
        out.stdout
    );
}

/// Generic code is tested with the first two built-in types that meet
/// each type parameter's bounds, named with them; with none, it is
/// listed as not generated (spec 11.2).
#[test]
fn generic_code_is_filled_with_built_in_types() {
    let describe = "interface Describe {\n    fn describe(self) -> String\n}\n\n\
        fn show<T: Describe>(x: T) -> String {\n    x.describe()\n}\n";
    let extended = format!(
        "{describe}\nextend Int: Describe {{\n    fn describe(self) -> String {{ \"n\" }}\n}}\n"
    );
    let cases: [(&str, &[&str], &[&str]); 7] = [
        (
            "fn same<T>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Int>  ", "✓ same<String>  "],
            &[],
        ),
        // Floats first for arithmetic: an `Int`'s overflow comes with the
        // type put in, not with the code.
        (
            "fn same<T: Number>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Float>  ", "✓ same<Float32>  "],
            &["same<Int>", "String"],
        ),
        (
            "fn same<T: Number + BitAnd>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Int>  "],
            &["same<Float", "same<Bool"],
        ),
        (
            "fn same<T: Floating>(x: T) -> T {\n    x\n}\n",
            &["✓ same<Float>  ", "✓ same<Float32>  "],
            &["Int"],
        ),
        (
            describe,
            &["not generated: show: generic, and no built-in type meets the bounds of its `T`"],
            &["✓ show"],
        ),
        (&extended, &["✓ show<Int>  "], &["String>"]),
        // A method's `where` bound narrows the type's own.
        (
            "type Pair<T: Number> {\n    a: T\n\n    \
             fn half(self) -> T where T: Floating {\n        self.a / 2.0\n    }\n}\n",
            &["✓ Pair<Float>.half  ", "✓ Pair<Float32>.half  "],
            &["Pair<Int>"],
        ),
    ];
    for (src, want, never) in cases {
        let compiled = kavach_driver::compile(src, "generic.kav", Default::default());
        assert!(!compiled.has_errors(), "{}", compiled.render());
        let out = crate::test(&compiled, &Default::default()).stdout;
        for w in want {
            assert!(out.contains(w), "{src}\n{out}");
        }
        for n in never {
            assert!(!out.contains(n), "{src}\n{out}");
        }
    }
}

/// A case past the time budget that doesn't panic is listed as too slow,
/// not shrunk and not a failure (spec 11.9).
#[test]
fn a_case_past_the_budget_is_too_slow_not_a_failure() {
    let src = "fn count_to(n: Int) -> Int {\n    let i = 0\n    while i != n {\n        i += 1\n    }\n    i\n}\n";
    let compiled = kavach_driver::compile(src, "slow.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default());
    assert_eq!(out.exit_code, 0, "{}", out.stdout);
    assert!(
        out.stdout
            .contains("! count_to: too slow for the budget (11.9): count_to("),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout
            .contains("1 function   0 ✓   0 ✗   1 too slow   0 weakly tested"),
        "{}",
        out.stdout
    );
}

/// A case that asks for more than Kavach makes in one go is listed as too
/// big, not shrunk and not a failure (spec 11.9, 5.6).
#[test]
fn a_case_too_big_for_one_go_is_not_a_failure() {
    let src = "fn numbers(n: Int) -> Int {\n    (0..n).to_list().len()\n}\n";
    let compiled = kavach_driver::compile(src, "big.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default());
    assert_eq!(out.exit_code, 0, "{}", out.stdout);
    assert!(
        out.stdout
            .contains("! numbers: too big for one go (5.6): numbers("),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout
            .contains("1 function   0 ✓   0 ✗   1 too big   0 weakly tested"),
        "{}",
        out.stdout
    );
}

/// A generated case the watchdog stops by the clock, as on a slow
/// machine, is too slow for the budget, not a failure (spec 11.9).
#[test]
fn a_case_stopped_by_the_clock_is_too_slow() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    let src = "fn spin_forever(n: Int) -> Int {\n    let i = n.max(0)\n    while i >= 0 {\n        i = i * 1\n    }\n    i\n}\n";
    let compiled = kavach_driver::compile(src, "spin.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    // The watchdog's part: only this test's case is asked to stop.
    let done = Arc::new(AtomicBool::new(false));
    let seen = done.clone();
    let watchdog = std::thread::spawn(move || {
        while !seen.load(Ordering::Relaxed) {
            crate::run::stop_if(|n| n.contains("spin_forever"));
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });
    // No step budget: only the clock stops it.
    let opts = crate::TestOptions {
        step_budget: u64::MAX,
        ..Default::default()
    };
    let out = crate::test(&compiled, &opts);
    done.store(true, Ordering::Relaxed);
    watchdog.join().unwrap();
    assert_eq!(out.exit_code, 0, "{}", out.stdout);
    assert!(
        out.stdout
            .contains("! spin_forever: too slow for the budget (11.9): spin_forever("),
        "{}",
        out.stdout
    );
    assert!(out.stdout.contains("   1 too slow   "), "{}", out.stdout);
}

/// `--fn name` (spec 10.9) keeps each filling of a generic function's or
/// type's parameters: a test's name without them is the name `--fn` takes.
#[test]
fn a_name_without_its_filled_types() {
    for (name, plain) in [
        ("count", "count"),
        ("first<Int>", "first"),
        ("Box<Map<String, Int>>.get", "Box.get"),
        ("Box<Int>.map<String>", "Box.map"),
    ] {
        assert_eq!(super::targets::plain_name(name), plain);
    }
}

/// `--fn` runs one function's examples and generated tests, and no other
/// function's, nor any `test` block (spec 10.9).
#[test]
fn only_the_named_functions_tests_run() {
    let src = "fn first<T>(xs: List<T>) -> Int\n    example first([1]) == 1\n{\n    xs.len()\n}\n\n\
               fn other(n: Int) -> Int\n    example other(1) == 9\n{\n    n\n}\n\n\
               test \"never\" {\n    assert other(1) == 2\n}\n";
    let compiled = kavach_driver::compile(src, "only.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let opts = crate::TestOptions {
        only: Some("first".into()),
        ..Default::default()
    };
    let out = crate::test(&compiled, &opts);
    assert_eq!(out.exit_code, 0, "{}", out.stdout);
    assert!(
        out.stdout
            .contains("✓ first: example first([1]) == 1\n1 passed, 0 failed\n"),
        "{}",
        out.stdout
    );
    let generated = |l: &str| l.starts_with("✓ first") && l.ends_with(" cases");
    assert!(out.stdout.lines().any(generated), "{}", out.stdout);
    assert!(
        !out.stdout.contains("other") && !out.stdout.contains("never"),
        "{}",
        out.stdout
    );
}

/// Random whole numbers come in every size up to a million, not mostly
/// near a million: a bug only between 1,000 and 10,000 is found, with
/// any seed (spec 11.3).
#[test]
fn whole_numbers_of_every_size_are_tried() {
    let src = "fn middle(n: Int) {\n    if n > 1000 and n < 10_000 {\n        panic(\"middle\")\n    }\n}\n";
    let compiled = kavach_driver::compile(src, "middle.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    for seed in 1..=5 {
        let opts = crate::TestOptions {
            seed,
            ..Default::default()
        };
        let out = crate::test(&compiled, &opts).stdout;
        assert!(out.contains("✗ middle: panicked"), "seed {seed}: {out}");
    }
}

/// The report of `kavach test` on `src`, with `unsafe` code allowed.
fn tested(src: &str) -> String {
    let options = kavach_driver::Options {
        allow_unsafe: true,
        ..Default::default()
    };
    let compiled = kavach_driver::compile(src, "tasks.kav", options);
    assert!(!compiled.has_errors(), "{}", compiled.render());
    crate::test(&compiled, &Default::default()).stdout
}

/// An agent whose handler starts two tasks, each printing `TEXT` first.
const SPAWNS: &str = "type EmailError = NotSent | Denied(reason: String)
type Note {
    to: String
    secret code: String
}

capability Email {
    fn send(to: String) ! EmailError
}

fn send(note: Note) uses Email, Console {
    print(`TEXT`)
    Email.send(note.to) catch _ => {}
}

agent Bot {
    can Email, Console

    on greet(note: Note) ! Error {
        print(\"handler\")
        const one = spawn send(note)
        const two = spawn send(note)
        try one.wait()
        try two.wait()
    }
}
";

/// A handler that starts tasks is explored as any other (spec 11.6): what
/// it and its tasks print stays out of the report.
#[test]
fn an_agent_that_starts_tasks_is_explored() {
    let out = tested(SPAWNS);
    assert!(out.contains("Bot   200 scenarios   ✓"), "{out}");
    assert!(!out.contains("handler") && !out.contains("TEXT"), "{out}");
}

/// A secret that a task prints is found in the scenario's output.
#[test]
fn a_secret_a_task_prints_is_found() {
    let out = tested(&SPAWNS.replace("TEXT", "{reveal(note.code)}"));
    assert!(out.contains("a secret reached the output"), "{out}");
}

/// What a generated case prints is hidden, also when it starts tasks; a
/// `test` block's output comes right before its line, and a test for
/// native code is listed in its place, before one that starts a task.
#[test]
fn each_tests_output_stays_in_its_place() {
    let src = "extern c \"c\" {
    fn llabs(n: Int) -> Int
}

fn say(n: Int) -> Int {
    print(`says {n}`)
    n
}

fn twice(n: Int) -> Int {
    const j = spawn say(n)
    print(\"twice\")
    j.wait() catch _ => 0
}

test \"first\" {
    print(\"one\")
}

test \"native\" {
    print(\"dropped\")
    const _j = spawn say(7)
    assert unsafe { llabs(-3) } == 3
}

test \"tasks\" {
    print(\"three\")
    assert twice(8) == 8
}
";
    let out = tested(src);
    let end = out.find("1 not run").unwrap_or(out.len());
    let lines: Vec<&str> = out[..end].lines().collect();
    assert_eq!((lines[0], lines[1]), ("one", "✓ test \"first\""), "{out}");
    assert!(lines[2].starts_with("  not run: test \"native\""), "{out}");
    assert_eq!(lines[3], "three", "{out}");
    assert_eq!(lines[6], "✓ test \"tasks\"", "{out}");
    assert!(!out.contains("dropped") && !out.contains("says 7"), "{out}");
    let twice = out.lines().filter(|l| *l == "twice");
    assert_eq!(twice.count(), 1, "{out}");
}

/// A plain field with the text the generator also gives a secret is no
/// secret that got out (spec 11.6); a secret that does is still found.
#[test]
fn a_plain_text_is_not_taken_for_a_secret() {
    let src = "type PayError = Declined | Denied(reason: String)
type Order {
    note: String
    secret card: String
}

capability Payments {
    fn refund(note: String) ! PayError
}

agent Desk {
    can Payments

    on refund(order: Order, name: String) ! Error {
        try Payments.refund(order.note)
        try Payments.refund(name)
    }
}
";
    for seed in 1..=10 {
        let run = |src: &str| {
            let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
            assert!(!compiled.has_errors(), "{}", compiled.render());
            let opts = crate::TestOptions {
                seed,
                ..Default::default()
            };
            crate::test(&compiled, &opts).stdout
        };
        let out = run(src);
        assert!(
            out.contains("Desk   200 scenarios   ✓"),
            "seed {seed}: {out}"
        );
        let out = run(&src.replace("(name)", "(reveal(order.card))"));
        let found = "a secret reached the audit log";
        assert!(out.contains(found), "seed {seed}: {out}");
    }
}

/// The numbers in an agent's rules are tried in what `ask` answers too
/// (spec 11.6), so `approve` is reached when the model gives the amount,
/// also as a `Decimal`.
#[test]
fn an_answer_reaches_the_rules() {
    let src = "type PayError = Declined | Denied(reason: String)
type Plan {
    refund: Decimal
    why: String
}

capability Payments {
    fn refund(amount: Decimal) ! PayError
}

agent Desk {
    can Ai, Payments.refund

    limit Payments.refund {
        amount <= 200
    }
    approve Payments.refund when amount > 50 by \"finance\"

    on ask_back(note: String) -> String ! Error {
        const plan = try ask<Plan>(`Refund? {note}`)
        try Payments.refund(plan.refund)
        plan.why
    }
}
";
    let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    for seed in [1, 2, 7] {
        let opts = crate::TestOptions {
            seed,
            ..Default::default()
        };
        let out = crate::test(&compiled, &opts).stdout;
        assert!(
            out.contains("✓ approve Payments.refund"),
            "seed {seed}: {out}"
        );
        assert!(!out.contains("never asked"), "seed {seed}: {out}");
    }
}

/// A limited number in what `ask` answers (spec 2.1) is generated as any
/// other, and always fits its type.
#[test]
fn limited_numbers_are_answered() {
    let src = "type Plan {
    refund: Decimal<digits: 8, places: 2>
    tiny: Decimal<digits: 2, places: 2>
    share: Int<range: 1..=100>
    code: UInt<bits: 12>
    fee: Fee
}
type Fee = distinct Decimal<digits: 4, places: 1>

fn kept(x: Decimal<digits: 5, places: 2>) -> Decimal
    ensure result <= 999.99 and result >= -999.99 and result.round(2) == result
{
    Decimal(x)
}

agent Desk {
    can Ai

    on ask_back(note: String) -> Decimal ! Error {
        const plan = try ask<Plan>(`Refund? {note}`)
        const refund = Decimal(plan.refund)
        assert refund <= 999_999.99 and refund >= -999_999.99 and refund.round(2) == refund
        assert Decimal(plan.tiny) < 1 and Decimal(plan.tiny) > -1
        assert plan.share >= 1 and plan.share <= 100 and plan.code <= 4095
        refund
    }
}
";
    let compiled = kavach_driver::compile(src, "desk.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default()).stdout;
    assert!(out.contains("Desk   200 scenarios   ✓"), "{out}");
    assert!(out.contains("✓ kept  200 cases"), "{out}");
}
