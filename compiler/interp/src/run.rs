// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The two ways to run a file: `main` (or the top-level statements) and
//! its tests (`example` clauses and `test` blocks).

use crate::interp::Interp;
use crate::testing::native::{Counts, run_and_place};
use crate::testing::{NativeKind, NativeTest};
use crate::value::{Flow, Value};
use kavach_ast::ItemKind;
use kavach_runtime_core::agents::ScriptedApprovals;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// The tests, examples and generated cases running now: their numbers,
/// names and when they began, for `kavach test`'s watchdog (spec 11.9),
/// which runs on another thread. A run has one at a time; tests of the
/// interpreter run several.
static RUNNING: std::sync::Mutex<Vec<(u64, String, std::time::Instant)>> =
    std::sync::Mutex::new(Vec::new());

/// The number the next one to run gets; 0 is none.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// The generated case the watchdog asked to stop: it stops at its next
/// round or call, as too slow for the budget (11.9).
static STOP: AtomicU64 = AtomicU64::new(0);

/// How a generated case is named while it runs.
pub(crate) const GENERATED: &str = "the generated test of";

/// Notes that `name` starts now; gives its number for `finished`.
pub(crate) fn running(name: String) -> u64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut r) = RUNNING.lock() {
        r.push((id, name, std::time::Instant::now()));
    }
    id
}

/// Notes that the one numbered `id` has finished.
pub(crate) fn finished(id: u64) {
    if let Ok(mut r) = RUNNING.lock() {
        r.retain(|(n, ..)| *n != id);
    }
}

/// What has run the longest now, and for how long.
pub fn longest_running() -> Option<(String, std::time::Duration)> {
    let r = RUNNING.lock().ok()?;
    let longest = r.iter().min_by_key(|(_, _, at)| *at)?;
    Some((longest.1.clone(), longest.2.elapsed()))
}

/// Asks the generated case that has run the longest to stop as too slow
/// for the budget (spec 11.9). False when that is no generated case: a
/// `test` block or an `example` that runs too long fails instead.
pub fn stop_generated_case() -> bool {
    let Ok(r) = RUNNING.lock() else {
        return false;
    };
    match r.iter().min_by_key(|(_, _, at)| *at) {
        Some((id, n, _)) if n.starts_with(GENERATED) => {
            STOP.store(*id, Ordering::Relaxed);
            true
        }
        _ => false,
    }
}

/// Stops a case running now whose name passes `pick`, as the watchdog
/// does: for tests of the interpreter, which run several at once.
#[cfg(test)]
pub(crate) fn stop_if(pick: impl Fn(&str) -> bool) {
    if let Ok(r) = RUNNING.lock()
        && let Some((id, ..)) = r.iter().find(|(_, n, _)| pick(n))
    {
        STOP.store(*id, Ordering::Relaxed);
    }
}

/// Whether the watchdog asked case `id` to stop.
pub(crate) fn stopped(id: u64) -> bool {
    id != 0 && STOP.load(Ordering::Relaxed) == id
}

/// One `example` or `test`: true when it passes.
type TestCase<'a> = Box<dyn Fn(&mut Interp<'a>) -> Result<bool, Flow<'a>> + 'a>;

impl<'a> Interp<'a> {
    /// Runs `main`, or the top-level statements (spec 1.3).
    pub(crate) fn run_main(&mut self) -> Result<(), Flow<'a>> {
        if let Some(name) = self.entry.take() {
            return self.run_fn(&name);
        }
        // Module constants first (spec 1.13): a panic in one stops the
        // program before `main`.
        self.module_consts_first()?;
        let main = self
            .fns
            .iter()
            .find(|(_, f)| f.name.name == "main")
            .map(|(_, f)| *f);
        if let Some(main) = main {
            return self
                .call_fn(main, None, Vec::new(), main.name.span)
                .map(|_| ());
        }
        let mut last = None;
        for item in &self.c.file.items {
            if let ItemKind::Stmt(s) = &item.kind {
                let constant = kavach_resolver::module_const(s).and_then(|id| {
                    let d = self
                        .c
                        .resolution
                        .defs
                        .iter()
                        .position(|d| d.span == Some(id.span))?;
                    self.c.resolution.module_consts.contains(&d).then_some(d)
                });
                if constant.is_none() {
                    self.stmt(s)?;
                }
                last = Some(s.span);
            }
        }
        // Tasks spawned by top-level code are waited for at its end.
        match last {
            Some(span) => self.join_spawned(Ok(Value::Unit), span).map(|_| ()),
            None => Ok(()),
        }
    }

    /// Runs every `example` (spec 7.6) and `test` block (11.8). Returns the
    /// number of failures, and the functions (by where their names start)
    /// with an `example` that failed: each counts as failed (11.7).
    pub(crate) fn run_tests(
        &mut self,
        opts: &crate::TestOptions,
    ) -> (usize, std::collections::HashSet<u32>) {
        let seed = opts.seed;
        let mut counts = Counts::default();
        // Each example's function, by the example's label.
        let mut owners: std::collections::HashMap<String, u32> = Default::default();
        // The tests that reached C, each with its place in the report.
        let mut native: Vec<(usize, NativeTest)> = Vec::new();
        for item in self.c.own_items() {
            // A function's examples, and its methods' (spec 7.6): in a
            // type's body and in `extend` blocks.
            let mut fns = self.fns_of(item);
            // `--fn name`: that function's examples only (spec 10.9).
            let (only, block) = (opts.only.as_deref(), opts.block.as_deref());
            fns.retain(|(name, _)| block.is_none() && only.is_none_or(|o| o == name));
            let cases: Vec<(String, TestCase<'a>, NativeKind, Option<u32>)> = match &item.kind {
                ItemKind::Fn(_) | ItemKind::Type(_) | ItemKind::Extend(_) => fns
                    .into_iter()
                    .flat_map(|(name, f)| f.examples.iter().map(move |x| (name.clone(), f, x)))
                    .map(|(name, f, x)| {
                        let fails = x
                            .fails
                            .as_ref()
                            .map(|e| format!(" fails {}", self.text(e.span)))
                            .unwrap_or_default();
                        let label = format!("{name}: example {}{fails}", self.text(x.expr.span));
                        let run: TestCase<'a> = Box::new(move |i: &mut Self| match &x.fails {
                            None => Ok(i.eval(&x.expr)? == Value::Bool(true)),
                            Some(want) => match i.eval(&x.expr) {
                                Err(Flow::Fail(got)) => Ok(got == i.eval(want)?),
                                Err(other) => Err(other),
                                Ok(_) => Ok(false),
                            },
                        });
                        let kind = NativeKind::Example {
                            expr: x.expr.span,
                            fails: x.fails.as_ref().map(|e| e.span),
                        };
                        (label, run, kind, Some(f.name.span.start))
                    })
                    .collect(),
                ItemKind::Test(t)
                    if only.is_none()
                        && block.is_none_or(|b| b == block_name(self.text(t.name.span))) =>
                {
                    let label = format!("test {}", self.text(t.name.span));
                    // `with Fs = fake`: those capabilities faked (11.8),
                    // and `fake(events: [...])`, a window's events or the
                    // machine's changes (14.25).
                    let (fakes, events) = crate::fake_script::test_fakes(&t.with);
                    let real_ai = crate::fake_script::real_ai(&t.with);
                    // A real model costs money: only with `--real-ai`.
                    if real_ai && !opts.real_ai {
                        counts.skipped += 1;
                        self.out.push_str(&format!(
                            "  skipped: {label}: it asks a real model; run it with kavach test --real-ai\n"
                        ));
                        continue;
                    }
                    // `with Payments = FakePayments()` (spec 11.8).
                    let impls = crate::fake_script::implementations(&t.with);
                    let gives: Vec<_> = (impls.iter())
                        .map(|(name, value)| (name.to_string(), value.span))
                        .collect();
                    let run: TestCase<'a> = Box::new(move |i: &mut Self| {
                        // Each `ask` gives a generated answer, unless the
                        // test says `with Ai = real` (spec 11.8).
                        i.fake_ai = !real_ai;
                        // The devices are always faked (spec 11.8).
                        let mut world = crate::fakes::World::for_block(&fakes);
                        let mut script = crate::fake_window::Script::default();
                        for (capability, e) in &events {
                            // `with Ai = fake(answers: [...])` (spec 11.8).
                            if capability == "Ai" {
                                let answers = i.answers_of(e)?;
                                let given = answers.len();
                                i.ai_script = Some(Rc::new(RefCell::new((answers.into(), given))));
                                continue;
                            }
                            let events = i.eval(e)?;
                            match capability.as_str() {
                                "Env" => world.vars = i.vars_of(&events, e.span)?,
                                "System" => world.system_events = i.system_script_of(&events),
                                "Tray" => {
                                    script.tray = crate::fake_script::tray_script_of(&events);
                                }
                                // `frames:`, the events of each frame.
                                "Frames" => script.frames = i.frames_of(&events),
                                _ => script.frames = i.script_of(&events),
                            }
                        }
                        world.windows =
                            crate::fake_window::Windows::scripted(script.frames.clone());
                        world.tray_clicks = script.tray.iter().copied().collect();
                        // A native test is handed the same (spec 11.2).
                        i.native_script.window = script.to_text();
                        i.native_script.vars = world.vars.clone();
                        let world = std::rc::Rc::new(std::cell::RefCell::new(world));
                        let outer = i.fake.replace(world);
                        // `approvals: [yes, no]` (spec 11.8).
                        i.approval_script = (t.approvals.as_deref())
                            .map(|a| Rc::new(RefCell::new(ScriptedApprovals::new(a))));
                        let mut ran = i.given_body(&impls, &t.body).map(|_| true);
                        i.test_impls.clear();
                        let script = i.approval_script.take();
                        if let Some(why) = script.and_then(|s| s.borrow().unfinished())
                            && !matches!(ran, Err(Flow::Panic(..)))
                        {
                            ran = Err(i.panic(why, t.body.span));
                        }
                        i.ai_script = None;
                        i.fake = outer;
                        ran
                    });
                    let kind = NativeKind::Block {
                        body: t.body.span,
                        with: crate::fake_script::native_fakes(&t.with),
                        real_ai,
                        gives: gives.clone(),
                        approvals: t.approvals.clone(),
                    };
                    vec![(label, run, kind, None)]
                }
                _ => Vec::new(),
            };
            for (label, run, kind, owner) in cases {
                if let Some(start) = owner {
                    owners.insert(label.clone(), start);
                }
                // Each test's own numbers, whatever runs before it.
                let salt = crate::testing::values::Rng::hash(seed, &label);
                self.random = Some(crate::testing::values::Rng::new(salt));
                // And its own generated answers (spec 11.8).
                self.dry_calls = salt;
                // An example sees the clock a generated case does, frozen
                // at its start, so it gives the same result on any day
                // (spec 7.6); a test block chooses its own (`time.freeze`).
                self.frozen = (!label.starts_with("test ")).then(std::rc::Rc::default);
                let id = running(label.clone());
                self.reached_c = false;
                self.native_script = Default::default();
                let (outcome, out, err) = self.apart(|i| run(i));
                self.err.push_str(&err);
                self.fake_ai = false;
                finished(id);
                // A test that reaches C or raw memory runs in native code,
                // from its start: what it printed here, `out`, is dropped (11.2).
                if self.reached_native(&outcome) {
                    let seed = salt;
                    let script = std::mem::take(&mut self.native_script);
                    let test = NativeTest {
                        label,
                        kind,
                        seed,
                        script: script.window,
                        vars: script.vars,
                    };
                    native.push((self.out.len(), test));
                    continue;
                }
                self.out.push_str(&out);
                match outcome {
                    // `return` ends a test early, passed (spec 11.8).
                    Ok(true) | Err(Flow::Return(_)) => {
                        counts.passed += 1;
                        self.out.push_str(&format!("✓ {label}\n"));
                    }
                    Ok(false) => {
                        counts.failed += 1;
                        self.out.push_str(&format!("✗ {label}\n"));
                        counts.failed_labels.push(label);
                    }
                    Err(flow) => {
                        counts.failed += 1;
                        counts.failed_labels.push(label.clone());
                        let why = match flow {
                            Flow::Panic(m, _) => format!("panic: {m}"),
                            Flow::Fail(e) => {
                                format!("failed with error {}", self.shown_in_line(&e, true))
                            }
                            _ => "stopped early".to_string(),
                        };
                        self.out.push_str(&format!("✗ {label}\n    {why}\n"));
                    }
                }
            }
        }
        let runner = opts.native.as_ref();
        run_and_place(self.c, runner, native, &mut self.out, &mut counts);
        let Counts {
            passed,
            failed,
            not_run,
            skipped,
            failed_labels,
        } = counts;
        let failed_fns = failed_labels.iter().filter_map(|l| owners.get(l));
        let failed_fns = failed_fns.copied().collect();
        // Nothing written by hand: no line counting it (spec 11.7).
        if passed + failed + not_run + skipped == 0 {
            return (0, failed_fns);
        }
        let mut line = format!("{passed} passed, {failed} failed");
        for (n, what) in [(not_run, "not run"), (skipped, "skipped")] {
            if n > 0 {
                line.push_str(&format!(", {n} {what}"));
            }
        }
        self.out.push_str(&format!("{line}\n"));
        (failed, failed_fns)
    }

    /// The functions `item` declares, each with its name in reports:
    /// itself, or the methods of a type or an `extend` block, each
    /// `Type.method` (spec 7.6).
    fn fns_of(&self, item: &'a kavach_ast::Item) -> Vec<(String, &'a kavach_ast::FnDecl)> {
        match &item.kind {
            ItemKind::Fn(f) => vec![(f.name.name.clone(), f)],
            ItemKind::Type(t) => match &t.body {
                kavach_ast::TypeBody::Record(r) => methods_of(&t.name.name, &r.methods),
                _ => Vec::new(),
            },
            ItemKind::Extend(x) => methods_of(self.text(x.target.span), &x.methods),
            _ => Vec::new(),
        }
    }

    /// The program's own function or method named `name` (`Type.method`),
    /// for `--fn` (spec 10.9).
    pub(crate) fn own_fn(&self, name: &str) -> Option<&'a kavach_ast::FnDecl> {
        (self.c.own_items().iter())
            .flat_map(|item| self.fns_of(item))
            .find(|(n, _)| n == name)
            .map(|(_, f)| f)
    }

    /// `kavach test`: examples and `test` blocks, then generated tests,
    /// then each agent explored (spec 11); `--fn` and `--test` narrow it
    /// (10.9). Its exit code.
    pub(crate) fn all_tests(&mut self, opts: &crate::TestOptions) -> i32 {
        if let Some(why) = self.missing(opts) {
            self.err.push_str(&format!("error: {why}\n"));
            return 1;
        }
        let (mut failed, examples_failed) = self.run_tests(opts);
        if opts.block.is_none() {
            failed += self.generated_tests(opts, &examples_failed);
        }
        if opts.block.is_none() && opts.only.is_none() {
            failed += self.explore_agents(opts);
        }
        i32::from(failed != 0)
    }

    /// `--fn` or `--test` naming nothing the program declares (spec 10.9).
    fn missing(&self, opts: &crate::TestOptions) -> Option<String> {
        if let Some(name) = opts.only.as_deref() {
            let why = format!("kavach test --fn: the program declares no function `{name}`");
            return self.own_fn(name).is_none().then_some(why);
        }
        let name = opts.block.as_deref()?;
        let named = |item: &kavach_ast::Item| match &item.kind {
            ItemKind::Test(t) => block_name(self.text(t.name.span)) == name,
            _ => false,
        };
        let why = format!("kavach test --test: the program has no `test` block \"{name}\"");
        (!self.c.own_items().iter().any(named)).then_some(why)
    }

    /// `kavach run file --fn name` (spec 10.9): runs the function `name`,
    /// which takes no arguments, instead of `main`, and prints what it
    /// gave unless it gave `()`.
    pub(crate) fn run_fn(&mut self, name: &str) -> Result<(), Flow<'a>> {
        let refuse = |i: &mut Self, why: String| {
            i.err.push_str(&format!("error: kavach run --fn: {why}\n"));
            Err(Flow::Exit(1))
        };
        let Some(f) = self.own_fn(name).filter(|_| !name.contains('.')) else {
            return refuse(self, format!("the program declares no function `{name}`"));
        };
        if !f.params.is_empty() {
            let why = format!("{name} takes arguments; it runs a function that takes none");
            return refuse(self, why);
        }
        self.module_consts_first()?;
        match self.call_fn(f, None, Vec::new(), f.name.span)? {
            Value::Unit => {}
            v => {
                let shown = self.shown_value(f, &v);
                self.out.push_str(&format!("{shown}\n"));
            }
        }
        Ok(())
    }

    /// A `test` block's body, with the implementations it gives worked
    /// out first (spec 11.8).
    fn given_body(
        &mut self,
        impls: &[(&'a str, &'a kavach_ast::Expr)],
        body: &'a kavach_ast::Block,
    ) -> crate::value::Eval<'a> {
        for (name, value) in impls {
            let value = self.eval(value)?;
            self.test_impls.push((name.to_string(), value));
        }
        self.test_body(body)
    }

    /// A `test` block's body, in a frame of its own: the tasks it spawned
    /// and left running are cancelled when it ends, as a function's are
    /// (spec 9.2), so a server it started doesn't keep the run going.
    fn test_body(&mut self, body: &'a kavach_ast::Block) -> crate::value::Eval<'a> {
        self.frames.push(crate::interp::Frame {
            vars: std::collections::HashMap::new(),
            self_value: None,
            its: Vec::new(),
            spawned: Vec::new(),
            returned: None,
            generics: std::collections::HashMap::new(),
            site: None,
        });
        let result = self.block(body);
        let result = self.join_spawned(result, body.span);
        self.frames.pop();
        result
    }
}

/// The methods among `items`, each named `Type.method`.
fn methods_of<'a>(
    ty: &str,
    items: &'a [kavach_ast::Item],
) -> Vec<(String, &'a kavach_ast::FnDecl)> {
    let ty = ty.split('<').next().unwrap_or(ty).trim();
    items
        .iter()
        .filter_map(|m| match &m.kind {
            ItemKind::Fn(f) => Some((format!("{ty}.{}", f.name.name), f)),
            _ => None,
        })
        .collect()
}

/// `kavach run file --fn name` (spec 10.9): runs the function `name`
/// instead of `main`, as [`crate::run_live_with_args`] runs `main`.
pub fn run_fn_live(program: &kavach_driver::Compiled, name: &str) -> crate::Output {
    crate::on_big_stack(program, true, Default::default(), |i| {
        i.entry = Some(name.to_string());
        crate::main_of(i, &[], false)
    })
}

/// A `test` block's name as `--test` gives it: its text without quotes.
pub(crate) fn block_name(written: &str) -> &str {
    written.trim_matches('"')
}
