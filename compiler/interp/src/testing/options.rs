// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What `kavach test` is told: which tests run, and how many cases.

use super::NativeRunner;

/// How `kavach test` generates cases (spec 11.9).
#[derive(Clone, Debug)]
pub struct TestOptions {
    pub seed: u64,
    /// Generated cases per function.
    pub cases: usize,
    /// The time budget of one call, counted in loop rounds and calls, so
    /// a run repeats exactly.
    pub step_budget: u64,
    /// The project whose `tests/found/` the found cases are read from and
    /// saved in. `None`, for a file in no project, saves none: each found
    /// case is shown in the report instead (spec 11.4).
    pub project: Option<kavach_driver::Layout>,
    /// The module of the file given, whose tests alone run (spec 11.9);
    /// `None` runs the whole program's.
    pub module: Option<usize>,
    /// Runs the examples and `test` blocks that reach C as native code
    /// (spec 11.2); `None` lists them as not run.
    pub native: Option<NativeRunner>,
    /// `kavach test --fn name` (spec 10.9): only that function's (or
    /// `Type.method`'s) examples, found cases and generated tests.
    pub only: Option<String>,
    /// `kavach test --test "name"` (spec 10.9): only that `test` block.
    pub block: Option<String>,
    /// `kavach test --real-ai` (spec 11.8): run the `test` blocks with
    /// `with Ai = real` too; without it they are skipped.
    pub real_ai: bool,
}

impl Default for TestOptions {
    fn default() -> Self {
        TestOptions {
            seed: 1,
            cases: 200,
            step_budget: 1_000_000,
            project: None,
            module: None,
            native: None,
            only: None,
            block: None,
            real_ai: false,
        }
    }
}
