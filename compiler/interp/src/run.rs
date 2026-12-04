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

/// The test, example or generated case running now, and when it began,
/// for `kavach test`'s watchdog (spec 11.9), which runs on another thread.
static RUNNING: std::sync::Mutex<Option<(String, std::time::Instant)>> =
    std::sync::Mutex::new(None);

/// Notes that `name` starts now, or (`None`) that nothing runs.
pub(crate) fn running(name: Option<String>) {
    if let Ok(mut r) = RUNNING.lock() {
        *r = name.map(|n| (n, std::time::Instant::now()));
    }
}

/// What has run the longest now, and for how long.
pub fn longest_running() -> Option<(String, std::time::Duration)> {
    let r = RUNNING.lock().ok()?;
    r.as_ref().map(|(n, at)| (n.clone(), at.elapsed()))
}

/// One `example` or `test`: true when it passes.
type TestCase<'a> = Box<dyn Fn(&mut Interp<'a>) -> Result<bool, Flow<'a>> + 'a>;

impl<'a> Interp<'a> {
    /// Runs `main`, or the top-level statements (spec 1.3).
    pub(crate) fn run_main(&mut self) -> Result<(), Flow<'a>> {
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
    /// number of failures.
    pub(crate) fn run_tests(&mut self, opts: &crate::TestOptions) -> usize {
        let seed = opts.seed;
        let mut counts = Counts::default();
        // The tests that reached C, each with its place in the report.
        let mut native: Vec<(usize, NativeTest)> = Vec::new();
        for item in self.c.own_items() {
            // A function's examples, and its methods' (spec 7.6): in a
            // type's body and in `extend` blocks.
            let fns: Vec<(String, &'a kavach_ast::FnDecl)> = match &item.kind {
                ItemKind::Fn(f) => vec![(f.name.name.clone(), f)],
                ItemKind::Type(t) => match &t.body {
                    kavach_ast::TypeBody::Record(r) => methods_of(&t.name.name, &r.methods),
                    _ => Vec::new(),
                },
                ItemKind::Extend(x) => methods_of(self.text(x.target.span), &x.methods),
                _ => Vec::new(),
            };
            let cases: Vec<(String, TestCase<'a>, NativeKind)> = match &item.kind {
                ItemKind::Fn(_) | ItemKind::Type(_) | ItemKind::Extend(_) => fns
                    .into_iter()
                    .flat_map(|(name, f)| f.examples.iter().map(move |x| (name.clone(), x)))
                    .map(|(name, x)| {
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
                        (label, run, kind)
                    })
                    .collect(),
                ItemKind::Test(t) => {
                    let label = format!("test {}", self.text(t.name.span));
                    // `with Fs = fake`: those capabilities faked (11.8),
                    // and `fake(events: [...])`, a window's events.
                    let (fakes, events) = crate::fake_script::test_fakes(&t.with);
                    let run: TestCase<'a> = Box::new(move |i: &mut Self| {
                        if fakes.is_empty() {
                            return i.test_body(&t.body).map(|_| true);
                        }
                        let script = match events {
                            Some(e) => {
                                let events = i.eval(e)?;
                                i.script_of(&events)
                            }
                            None => Vec::new(),
                        };
                        let mut world = crate::fakes::World::new(1);
                        world.only = Some(fakes.clone());
                        world.windows = crate::fake_window::Windows::scripted(script);
                        let world = std::rc::Rc::new(std::cell::RefCell::new(world));
                        let outer = i.fake.replace(world);
                        let ran = i.test_body(&t.body).map(|_| true);
                        i.fake = outer;
                        ran
                    });
                    let kind = NativeKind::Block {
                        body: t.body.span,
                        with: t.with.iter().map(|(c, _)| c.name.clone()).collect(),
                    };
                    vec![(label, run, kind)]
                }
                _ => Vec::new(),
            };
            for (label, run, kind) in cases {
                // Each test's own numbers, whatever runs before it.
                let salt = crate::testing::values::Rng::hash(seed, &label);
                self.random = Some(crate::testing::values::Rng::new(salt));
                // An example sees the clock a generated case does, frozen
                // at its start, so it gives the same result on any day
                // (spec 7.6); a test block chooses its own (`time.freeze`).
                self.frozen = (!label.starts_with("test "))
                    .then(|| std::rc::Rc::new(std::cell::Cell::new((crate::fakes::START_MS, 0))));
                running(Some(label.clone()));
                self.reached_c = false;
                let printed = self.out.len();
                let outcome = run(self);
                running(None);
                // A test that reaches C or raw memory runs in native code,
                // from its start: what it printed here is dropped (11.2).
                if self.reached_native(&outcome) {
                    self.out.truncate(printed);
                    native.push((printed, NativeTest { label, kind }));
                    continue;
                }
                match outcome {
                    // `return` ends a test early, passed (spec 11.8).
                    Ok(true) | Err(Flow::Return(_)) => {
                        counts.passed += 1;
                        self.out.push_str(&format!("✓ {label}\n"));
                    }
                    Ok(false) => {
                        counts.failed += 1;
                        self.out.push_str(&format!("✗ {label}\n"));
                    }
                    Err(flow) => {
                        counts.failed += 1;
                        let why = match flow {
                            Flow::Panic(m, _) => format!("panic: {m}"),
                            Flow::Fail(e) => format!("failed with error {}", e.display()),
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
        } = counts;
        // Nothing written by hand: no line counting it (spec 11.7).
        if passed + failed + not_run == 0 {
            return 0;
        }
        let not_run = match not_run {
            0 => String::new(),
            n => format!(", {n} not run"),
        };
        self.out
            .push_str(&format!("{passed} passed, {failed} failed{not_run}\n"));
        failed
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
