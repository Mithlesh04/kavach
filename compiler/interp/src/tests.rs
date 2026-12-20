// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tests of whole programs run by the interpreter: speed traps, and
//! what `kavach test` finds.

use std::time::{Duration, Instant};

/// Lists are shared until changed: `push` changes a variable's list in
/// place, and reading a list (`items.len()`, `items[i]`, passing it
/// to a function) doesn't copy it. Both used to copy the whole list,
/// so this program took minutes.
#[test]
fn lists_are_not_copied() {
    let src = "fn total(items: [Int]) -> Int {
    let sum = 0
    let i = 0
    while i < items.len() {
        sum += items[i]
        i += 1
    }
    sum
}

let items = []
for i in 0..100000 {
    items.push(i)
}
print(total(items))
";
    let compiled = kavach_driver::compile(src, "push.kav", Default::default());
    let start = Instant::now();
    let output = super::run(&compiled);
    assert_eq!(output.stdout, "4999950000\n");
    assert!(start.elapsed() < Duration::from_secs(10));
}

/// Finding a key in a map doesn't scan the map. It used to, so this
/// program took minutes.
#[test]
fn map_keys_are_indexed() {
    let src = "let m: {Int: Int} = {:}\nfor i in 0..50000 {\n    m[i] = i\n}\nlet total = 0\nfor i in 0..50000 {\n    total += m[i] ?? 0\n}\nprint(total)\n";
    let compiled = kavach_driver::compile(src, "map.kav", Default::default());
    let start = Instant::now();
    let output = super::run(&compiled);
    assert_eq!(output.stdout, "1249975000\n");
    assert!(start.elapsed() < Duration::from_secs(10));
}

/// A method of a generic type is tested with built-in types put in for
/// the type's parameter (spec 11.2): `Boxed<Int>` and `Boxed<String>`.
#[test]
fn methods_of_generic_types_are_tested_with_built_in_types() {
    let method = |t: &str| {
        format!(
            "    fn sized(self, n: Int) -> {t}
    require n > 0
    {{
        self with {{ size: n }}
    }}
"
        )
    };
    let src = format!(
        "type Boxed<S> {{
    state: S
    size: Int

{}}}

type Plain {{
    size: Int

{}}}
",
        method("Boxed<S>"),
        method("Plain")
    );
    let compiled = kavach_driver::compile(&src, "gen.kav", Default::default());
    let output = super::test(&compiled, &Default::default());
    for name in ["Boxed<Int>.sized", "Boxed<String>.sized", "Plain.sized"] {
        assert!(
            output.stdout.contains(&format!("✓ {name}  ")),
            "{}",
            output.stdout
        );
    }
    assert!(
        !output.stdout.contains("no generated input"),
        "{}",
        output.stdout
    );
}

/// A value holding a `Shared` can't be generated, so a function taking
/// one is listed as not generated, not shown as passing with 0 cases;
/// one whose `require` no input met but whose examples pass says so.
#[test]
fn functions_that_get_no_generated_input_say_why() {
    let src = "type Keys {
    current: Shared<String>

    fn now(self) -> String {
        self.current.get()
    }
}

fn key(text: String) -> Int
    require text.starts_with(\"kv1:\") and text.len() == 6
    example key(\"kv1:ab\") == 6
{
    text.len()
}
";
    let compiled = kavach_driver::compile(src, "keys.kav", Default::default());
    let out = super::test(&compiled, &Default::default()).stdout;
    let skipped = "not generated: Keys.now: takes values that can't be generated yet";
    assert!(out.contains(skipped), "{out}");
    let examples = "✓ key  checked by its examples only: no generated input met its `require`";
    assert!(out.contains(examples), "{out}");
    assert!(!out.contains("0 cases"), "{out}");
}

/// A function taking a type that holds something open (it has a `drop`)
/// says so, naming the type (11.2).
#[test]
fn a_type_with_a_drop_is_named_as_not_generated() {
    let src = "type Guard: Drop {
    name: String

    fn drop(self) {}
}

fn name_of(g: Guard) -> String {
    g.name
}
";
    let compiled = kavach_driver::compile(src, "guard.kav", Default::default());
    let out = super::test(&compiled, &Default::default()).stdout;
    let skipped =
        "not generated: name_of: takes a `Guard`, which holds something open (it has a `drop`)";
    assert!(out.contains(skipped), "{out}");
}

/// A server's loop: each round spawns a task whose arguments and result
/// share text and lists with the spawner, waits for it or leaves its
/// error unread, and lets the task go when the function returns. The
/// task's thread must let go of its handle, and of every value, before
/// it hands the turn on: a value let go of after that changes `Rc`
/// counts while another task runs (`Baton` in `tasks.rs`), which the
/// handle's `Drop` checks in debug builds.
#[test]
fn tasks_let_their_values_go_before_the_turn_passes() {
    let src = "fn handle(name: String, items: [String], n: Int) -> [String] ! Error {
    if n % 3 == 0 {
        fail Error(name)
    }
    let out = items
    out.push(name)
    out
}

fn serve(name: String, items: [String], n: Int) -> Int {
    if n % 5 == 0 {
        const _ignored = spawn handle(name, items, n)
        return 0
    }
    const t = spawn handle(name, items, n)
    const got = t.wait() catch _ => [name]
    got.len()
}

fn main() {
    const name = \"request\"
    const items = [\"a\", \"b\", \"c\"]
    let total = 0
    for i in 0..3000 {
        total += serve(name, items, i)
    }
    print(total)
}
";
    let compiled = kavach_driver::compile(src, "serve.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    for _ in 0..5 {
        let output = super::run(&compiled);
        assert_eq!(output.stdout, "7200\n", "{}", output.stderr);
        assert_eq!(output.exit_code, 0, "{}", output.stderr);
        let unread = output.stderr.lines();
        assert_eq!(unread.filter(|l| l.contains("request")).count(), 200);
    }
}

/// An `example` or `test` block that reaches C goes to native code; with
/// no runner for it, the report lists it as not run, with why, and it
/// fails nothing (spec 11.2).
#[test]
fn tests_that_reach_c_are_not_run_without_native_code() {
    let out = c_report(None);
    let why = "reaches C or raw memory, which run only in native code (10.7, 6.4)";
    let line = format!("  not run: error_function: example error_function(0.0) == 0.0: {why}");
    assert!(out.lines().any(|l| l == line), "{out}");
    assert!(
        out.contains(&format!("  not run: test \"odd\": {why}")),
        "{out}"
    );
    // What the test printed before it reached C is dropped.
    assert!(!out.contains("before"), "{out}");
    assert!(out.contains("1 passed, 0 failed, 2 not run"), "{out}");
}

/// The native runner's outcomes join the report where the tests stand,
/// and its counts (spec 11.2).
#[test]
fn native_outcomes_join_the_report_in_place() {
    use crate::{NativeOutcome, NativeRunner, NativeTest};
    let runner = |_: &kavach_driver::Compiled, tests: &[NativeTest]| {
        assert_eq!(tests.len(), 2);
        vec![
            NativeOutcome::Passed {
                output: "said\n".into(),
            },
            NativeOutcome::Failed {
                output: String::new(),
                why: Some("panic: boom".into()),
            },
        ]
    };
    let out = c_report(Some(NativeRunner(std::sync::Arc::new(runner))));
    let want = [
        "said",
        "✓ error_function: example error_function(0.0) == 0.0",
        "✓ twice: example twice(2) == 4",
        "✗ test \"odd\"",
        "    panic: boom",
        "2 passed, 1 failed",
    ];
    let got: Vec<&str> = out.lines().take(want.len()).collect();
    assert_eq!(got, want, "{out}");
}

/// The report of a file with an example and a `test` block that reach C,
/// and an example between them that doesn't.
fn c_report(native: Option<crate::NativeRunner>) -> String {
    let src = "extern c \"m\" {
    fn erf(x: Float) -> Float
}

fn error_function(x: Float) -> Float
    example error_function(0.0) == 0.0
{
    unsafe { erf(x) }
}

fn twice(n: Int) -> Int
    require n > -1000 and n < 1000
    example twice(2) == 4
{
    n * 2
}

test \"odd\" {
    print(\"before\")
    assert error_function(-1.0) == -error_function(1.0)
}
";
    let options = kavach_driver::Options {
        allow_unsafe: true,
        ..Default::default()
    };
    let compiled = kavach_driver::compile(src, "erf.kav", options);
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let failing = native.is_some();
    let opts = crate::TestOptions {
        native,
        ..Default::default()
    };
    let output = super::test(&compiled, &opts);
    assert_eq!(output.exit_code, i32::from(failing), "{}", output.stdout);
    output.stdout
}

/// The line counting examples and `test` blocks is left out when there
/// are none: "0 passed, 0 failed" would say nothing (spec 11.7).
#[test]
fn no_hand_written_tests_no_count_of_them() {
    let plain = "fn twice(n: Int) -> Int {\n    n * 2\n}\n";
    let with_example = "fn twice(n: Int) -> Int\n    example twice(2) == 4\n{\n    n * 2\n}\n";
    let report = |src: &str| {
        let compiled = kavach_driver::compile(src, "twice.kav", Default::default());
        assert!(!compiled.has_errors(), "{}", compiled.render());
        super::test(&compiled, &Default::default()).stdout
    };
    let out = report(plain);
    assert!(!out.contains(" passed, "), "{out}");
    let out = report(with_example);
    assert!(out.contains("1 passed, 0 failed\n"), "{out}");
}

/// An `on threads` round that reads the list it writes a slot of is
/// still given it (spec 4.9); one that only writes its slot isn't, which
/// `04-control-flow/on-threads-leaves-unwritten-slots-alone.kav` checks.
#[test]
fn on_threads_rounds_reading_their_list_get_it() {
    let src = "fn main() {
    let twice = [1, 2, 3]
    on threads(2) for i in 0..3 {
        twice[i] = twice[i] * 2
    }
    print(twice)
}
";
    let compiled = kavach_driver::compile(src, "rounds.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let output = super::run(&compiled);
    assert_eq!(output.stdout, "[2, 4, 6]\n");
}

/// A range made into a list too big to make in one go is a panic with a
/// message, not a crash of the interpreter (spec 5.6).
#[test]
fn a_huge_range_list_is_a_panic() {
    let src =
        "fn main() {\n    const n = 9223372036854775807\n    print((0..n).to_list().len())\n}\n";
    let compiled = kavach_driver::compile(src, "huge.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let out = super::run(&compiled);
    assert_eq!(out.exit_code, 101, "{}", out.stderr);
    assert!(
        out.stderr
            .contains("panic: out of memory: a list of the 9223372036854775807 numbers of a range"),
        "{}",
        out.stderr
    );
}

/// A dry run (spec 8.5) has the fake of every capability that could
/// change something outside the program, and of the private ones. The
/// clipboard, the secret store and `app.open` are used only once they
/// are known to be the fakes, so this test never reaches the real ones.
#[test]
fn a_dry_run_fakes_what_is_outside_the_program() {
    let compiled = kavach_driver::compile("fn main() {\n}\n", "blank.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let mut i = crate::interp::Interp::new(&compiled);
    i.start_dry_run();
    let devices = crate::fakes::DEVICES.iter().copied();
    for outside in ["Fs", "Net"].into_iter().chain(devices) {
        assert!(i.faking(outside), "{outside} is not faked");
    }
    // They change nothing outside the program: as in a real run.
    for real in ["Console", "Clock", "Random", "Gpu", "Env", "System"] {
        assert!(!i.faking(real), "{real} is faked");
    }
    assert!(i.dry_run && !i.under_test());
    let at = kavach_ast::Span::new(0, 0);
    let texts = ["only the fake holds this", "name", "value"].map(|t| i.str_value(t));
    assert!(i.clipboard_call("write_text", &texts[..1]).is_ok());
    assert!(matches!(i.clipboard_call("read_text", &[]), Ok(v) if v == texts[0]));
    assert!(i.app_call("secret_set_id", &texts, at).is_ok());
    let found = i.app_call("secret_get_id", &texts[..2], at);
    assert!(matches!(found, Ok(crate::value::Value::List(l)) if l.len() == 1));
    let ports = i.devices_call(kavach_kir::RtOp::SerialPorts, &[]);
    assert!(matches!(ports, Ok(crate::value::Value::List(l)) if l.is_empty()));
    assert!(i.audio_call("play_id", &[]).is_err());
    assert!(i.audio_call("record_id", &[]).is_err());
    // No action on the machine is taken (14.25), and nothing opens: the
    // program goes on as if it had.
    // The runtime's own guard is on too, should the interpreter's fail.
    super::forbid_changes();
    let int = |n| crate::value::Value::Int(n, kavach_checker::Prim::Int);
    for which in 0..5 {
        let args = [int(which), i.str_value("nobody"), int(0)];
        let done = i.system_call("act_id", &args, at);
        let Ok(crate::value::Value::Str(said)) = done else {
            panic!("action {which} gave no text");
        };
        assert_eq!(*said, if which == 1 { "ended:" } else { "" });
    }
    let link = i.str_value("https://kavachlang.com");
    assert!(i.app_call("open_id", &[link], at).is_ok());
    let printed = [
        "[dry run] clipboard.write_text(…)\n",
        "[dry run] app.secret_set(\"only the fake holds this\", \"name\")\n",
        "[dry run] system.terminate(0)\n",
        "[dry run] system.remove_user(\"nobody\")\n",
        "[dry run] system.lock()\n",
        "[dry run] app.open(\"https://kavachlang.com\")\n",
    ];
    for line in printed {
        assert!(i.err.contains(line), "{line} is missing from {}", i.err);
    }
}

/// A `test` block with no `with` still gets the fakes of the machine's
/// devices, and only those: `Fs`, `Net`, `Env`, `Clock` and `System`
/// stay real (spec 11.8). The clipboard is written only once it is known
/// to be the fake, so this test never reaches the real one.
#[test]
fn a_test_block_with_no_with_fakes_the_devices() {
    let compiled = kavach_driver::compile("fn main() {\n}\n", "blank.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let mut i = crate::interp::Interp::new(&compiled);
    let world = crate::fakes::World::for_block(&[]);
    i.fake = Some(std::rc::Rc::new(std::cell::RefCell::new(world)));
    for device in crate::fakes::DEVICES {
        assert!(i.faking(device), "{device} is not faked");
    }
    for real in ["Fs", "Net", "Env", "Clock", "System"] {
        assert!(!i.faking(real), "{real} is faked");
    }
    let text = i.str_value("only the fake holds this");
    assert!(
        i.clipboard_call("write_text", std::slice::from_ref(&text))
            .is_ok()
    );
    assert!(matches!(i.clipboard_call("read_text", &[]), Ok(v) if v == text));
    // No port is connected, and no sound device is there.
    let ports = i.devices_call(kavach_kir::RtOp::SerialPorts, &[]);
    assert!(matches!(ports, Ok(crate::value::Value::List(l)) if l.is_empty()));
    assert!(i.audio_call("play_id", &[]).is_err());
    assert!(i.audio_call("record_id", &[]).is_err());
    // The sound clock stands at 0, with no device opened.
    let now = i.audio_call("now_id", &[]);
    assert!(matches!(now, Ok(crate::value::Value::Int(0, _))));
}

/// A list in a value given as an `inout` argument changes in place,
/// though the value has a callback and an interface value beside it and
/// the program has a `Drop` type, which neither of them holds (spec 6.1).
/// It used to be copied at each call.
#[test]
fn an_inout_list_beside_a_callback_is_not_copied() {
    let src = "type Guard: Drop {
    name: String

    fn drop(self) {
    }
}

interface Shown {
    fn text(self) -> String
}

type Note: Shown {
    words: String

    fn text(self) -> String {
        self.words
    }
}

type Page {
    rows: [Int]
    on_click: fn() -> Int
    title: Shown
}

fn add(inout page: Page, n: Int) {
    page.rows.push(n)
}

fn append<T>(inout xs: [T], x: T) {
    xs.push(x)
}

fn main() {
    const one = 1
    let page = Page(rows: [], on_click: () => one, title: Note(words: \"a\"))
    let names = [\"a\"]
    for i in 0..100 {
        add(page, i)
        append(names, \"b\")
    }
    const guard = Guard(name: \"c\")
    print(page.rows.len(), names.len(), guard.name)
}
";
    let compiled = kavach_driver::compile(src, "page.kav", Default::default());
    assert!(!compiled.has_errors(), "{}", compiled.render());
    let mut i = crate::interp::Interp::new(&compiled);
    crate::items::COPIED.set(0);
    assert!(i.run_main().is_ok());
    assert_eq!(i.out.as_str(), "100 101 c\n");
    // Not once, where each call copied every row: 4,950 in all.
    assert_eq!(crate::items::COPIED.get(), 0);
}
