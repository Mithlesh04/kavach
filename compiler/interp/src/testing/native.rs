// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tests that reach C (spec 11.2): an `example` or `test` block that
//! stops at a C call in the interpreter is set aside, and the caller
//! that can build native code (the `kavach` command) runs them all as
//! one native program. Their results go back into the report where the
//! tests would have stood.

use kavach_ast::Span;
use kavach_driver::Compiled;
use std::sync::Arc;

/// One `example` or `test` block that reached C or raw memory.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeTest {
    /// As the report names it: `f: example f(1) == 2` or `test "name"`.
    pub label: String,
    pub kind: NativeKind,
    /// The seed of its random numbers (spec 11.5), made from the run's
    /// seed and its label: native code draws the same numbers from it.
    pub seed: u64,
    /// What a `test` block scripts for its fake window and tray (11.8),
    /// as `kavach_runtime_core::fake_window::Script` writes it.
    pub script: String,
    /// The variables it sets, `with Env = fake(vars: {...})` (11.8).
    pub vars: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NativeKind {
    /// `example expr`, or `example expr fails want`.
    Example { expr: Span, fails: Option<Span> },
    /// A `test` block's body, the capabilities its `with` fakes, the
    /// implementations it gives (`with Payments = FakePayments()`), each
    /// a capability and its value, and its answers to approval requests,
    /// `approvals: [yes, no]` (11.8).
    Block {
        body: Span,
        with: Vec<String>,
        /// `with Ai = real`, under `--real-ai` (11.8).
        real_ai: bool,
        /// Each value as native code writes it: its text, or for a fake
        /// of methods (`with Payments.refund = …`) the call that makes
        /// the implementation written for it (decision 0317).
        gives: Vec<(String, String)>,
        approvals: Option<Vec<bool>>,
    },
}

/// What one native test gave.
#[derive(Clone, Debug, PartialEq)]
pub enum NativeOutcome {
    /// It passed; `output` is what it printed.
    Passed { output: String },
    /// It failed: `why` is the panic or error, `None` for an example
    /// that was false.
    Failed { output: String, why: Option<String> },
    /// It wasn't run, and why.
    NotRun(String),
}

/// Runs `tests` of a program as native code: one outcome per test, in order.
pub type RunNative = dyn Fn(&Compiled, &[NativeTest]) -> Vec<NativeOutcome> + Send + Sync;

/// The native runner, given by the `kavach` command, which can build
/// native code.
#[derive(Clone)]
pub struct NativeRunner(pub Arc<RunNative>);

impl std::fmt::Debug for NativeRunner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("NativeRunner")
    }
}

/// The counts of a run of examples and `test` blocks.
#[derive(Default)]
pub(crate) struct Counts {
    pub(crate) passed: usize,
    pub(crate) failed: usize,
    pub(crate) not_run: usize,
    /// `with Ai = real` without `--real-ai` (spec 11.8).
    pub(crate) skipped: usize,
    /// The labels of the tests that failed.
    pub(crate) failed_labels: Vec<String>,
}

/// Runs `tests` with `runner`, or lists them as not run without one,
/// and puts each one's lines into `out` at its place (the byte offset
/// beside it, in order), counting them in `counts`.
pub(crate) fn run_and_place(
    c: &Compiled,
    runner: Option<&NativeRunner>,
    tests: Vec<(usize, NativeTest)>,
    out: &mut String,
    counts: &mut Counts,
) {
    if tests.is_empty() {
        return;
    }
    let (places, tests): (Vec<usize>, Vec<NativeTest>) = tests.into_iter().unzip();
    let mut outcomes = match runner {
        Some(r) => (r.0)(c, &tests),
        None => Vec::new(),
    };
    let why = super::NATIVE_ONLY.to_string();
    outcomes.resize(tests.len(), NativeOutcome::NotRun(why));
    // From the last place back, so the earlier places stay where they are.
    for ((at, t), outcome) in places.iter().zip(&tests).zip(outcomes).rev() {
        let label = &t.label;
        let lines = match outcome {
            NativeOutcome::Passed { output } => {
                counts.passed += 1;
                format!("{output}✓ {label}\n")
            }
            NativeOutcome::Failed { output, why } => {
                counts.failed += 1;
                counts.failed_labels.push(label.clone());
                let why = why.map(|w| format!("    {w}\n")).unwrap_or_default();
                format!("{output}✗ {label}\n{why}")
            }
            NativeOutcome::NotRun(why) => {
                counts.not_run += 1;
                format!("  not run: {label}: {why}\n")
            }
        };
        out.insert_str(*at, &lines);
    }
}
