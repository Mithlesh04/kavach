// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The report of `kavach test` on whole programs (spec 11.7, 11.10).

mod agents;

/// The first values of one parameter meet many values of the others
/// (spec 11.3): a 0 that only matters beside a total of 5 or more is
/// found, whatever the seed.
#[test]
fn an_edge_of_one_argument_meets_many_of_the_others() {
    let src = "fn share(total: Int, people: Int) -> Int\n    require total >= 5\n{\n    total / people\n}\n";
    let compiled = kavach_driver::compile(src, "share.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    for seed in 1..=5 {
        let opts = crate::TestOptions {
            seed,
            ..Default::default()
        };
        let out = crate::test(&compiled, &opts).stdout;
        assert!(out.contains("panicked (division by zero)"), "{seed}: {out}");
    }
}

/// A variant of an error type that nothing makes is listed (spec 11.7);
/// one only a `match` names isn't made, and a union no function fails
/// with, or that a capability's methods declare, isn't looked at.
#[test]
fn an_error_never_returned_is_listed() {
    let src = r#"type BankError =
    | Missing(amount: Int)
    | Frozen

type Shape = Dot | Line

type MailError = Refused | Lost

capability Mail {
    fn send(text: String) ! MailError
}

fn withdraw(balance: Int) -> Int ! BankError
    ensure result > 0
{
    if balance < 1 {
        fail BankError.Missing(amount: 1)
    }
    balance
}

fn shown(balance: Int) -> Int
    ensure result == result
{
    withdraw(balance) catch e => match e {
        BankError.Missing(amount) => amount,
        BankError.Frozen => 0,
    }
}

fn post(text: String) ! MailError uses Mail
    require text != ""
{
    try Mail.send(text)
}
"#;
    let compiled = kavach_driver::compile(src, "bank.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default()).stdout;
    let listed: Vec<&str> = (out.lines())
        .skip_while(|l| *l != "never reached:")
        .take_while(|l| !l.starts_with("nothing"))
        .collect();
    let frozen = "  bank.kav:3   BankError.Frozen is declared but never returned";
    assert_eq!(listed, ["never reached:", frozen], "{out}");
}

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

/// A hook, and a function that calls one, get no generated calls: they
/// may need what their caller provides, as a UI component its app (spec
/// 11.2, 3.11).
#[test]
fn a_hook_is_not_generated() {
    let src = "hook fn use_label(text: String) -> String {\n    panic(\"no app around it\")\n}\n\n\
        fn header(title: String) -> String {\n    use_label(title)\n}\n";
    let compiled = kavach_driver::compile(src, "hooks.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default());
    for name in ["use_label", "header"] {
        let line =
            format!("not generated: {name}: a hook, whose meaning depends on where it is called");
        assert!(out.stdout.contains(&line), "{}", out.stdout);
    }
    assert_eq!(out.exit_code, 0, "{}", out.stdout);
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

/// A failed `assert` in a `test` block shows where it failed, and the
/// call that led there (spec 11.8).
#[test]
fn a_failed_test_shows_where() {
    let src = "fn check(n: Int) {\n    assert n > 2\n}\n\ntest \"small\" {\n    assert 1 + 1 == 3\n}\n\ntest \"deep\" {\n    check(1)\n}\n";
    let out = tested(src);
    let want = "✗ test \"small\"
    panic: assertion failed: 1 + 1 == 3 (left: 2, right: 3)
      at tasks.kav:6
✗ test \"deep\"
    panic: assertion failed: n > 2 (left: 1, right: 2)
      at tasks.kav:2
      at tasks.kav:10
";
    assert!(out.starts_with(want), "{out}");
}

/// A test's fake of a method (spec 11.8) is a type the compiler writes:
/// it gets no generated test and no line in the report.
#[test]
fn a_fake_of_a_method_is_not_tested_itself() {
    let src = "type Failed = Late | Denied(reason: String)\n\n\
        capability Mail {\n    fn send(to: Int) -> Int ! Failed\n}\n\n\
        fn tell(to: Int) -> Int ! Error uses Mail {\n    try Mail.send(to)\n}\n\n\
        test \"told\" with Mail.send = to => 5 {\n    assert (try tell(1)) == 5\n}\n";
    let compiled = kavach_driver::compile(src, "mail.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = crate::test(&compiled, &Default::default()).stdout;
    assert!(!out.contains("KavachFake"), "{out}");
    assert!(
        out.contains("\n1 function   1 ✓   0 ✗   1 weakly tested\n"),
        "{out}"
    );
}
