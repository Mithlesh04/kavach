// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach test` (spec 11.9) and its options: `--keep`, `--seed`,
//! `--deep`, `--real-ai` (11.8), `--fn` and `--test` (10.9).

use crate::help::HELP;
use crate::{command, config, keep, load_tests, native_tests, project, watchdog};
use std::process::ExitCode;

/// `kavach test`: examples, `test` blocks and generated tests (spec 11.9).
/// Found cases go to the project's `tests/found/`; a file in no project
/// prints them instead.
pub(crate) fn test(path: &str, flags: &[&str]) -> ExitCode {
    let settings = match config(path) {
        Ok(c) => c.test,
        Err(code) => return code,
    };
    // Read already, with the rest of `kavach.toml` (spec 10.11).
    let budget_ms = settings.budget_ms().unwrap_or(1_000);
    let mut opts = kavach_interp::TestOptions {
        // Every run prints its seed, so any run can be repeated.
        seed: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64 % 1_000_000),
        cases: settings.cases,
        // About a million loop rounds or calls per second of budget.
        step_budget: budget_ms * 1_000,
        project: project::of_file(path),
        module: None,
        // Tests that reach C run in native code, each stopped as the
        // watchdog stops the others (spec 11.2, 11.9).
        native: Some(native_tests::runner(std::time::Duration::from_millis(
            budget_ms.saturating_mul(60),
        ))),
        only: None,
        block: None,
        real_ai: false,
    };
    let mut keep = false;
    let mut flags = flags.iter();
    while let Some(flag) = flags.next() {
        match (*flag, flags.clone().next()) {
            ("--keep", _) => keep = true,
            ("--seed", Some(n)) if n.parse::<u64>().is_ok() => {
                opts.seed = n.parse().unwrap_or(1);
                flags.next();
            }
            ("--real-ai", _) => opts.real_ai = true,
            ("--deep", _) => opts.cases = settings.deep_cases,
            ("--fn", Some(name)) => {
                opts.only = Some(name.to_string());
                flags.next();
            }
            ("--test", Some(name)) => {
                opts.block = Some(name.to_string());
                flags.next();
            }
            // A folder, or another name: not an option misspelled.
            _ if !flag.starts_with('-') => {
                return crate::fail(&format!(
                    "`kavach test` takes a `.kav` file, or nothing for the whole project, not `{flag}` (spec 11.9)"
                ));
            }
            _ => {
                eprintln!(
                    "error: unknown option `{flag}` for `kavach test`
{HELP}"
                );
                return ExitCode::from(2);
            }
        }
    }
    // This process only runs tests: nothing may change the machine.
    kavach_interp::forbid_changes();
    if keep {
        return keep::keep(path, opts);
    }
    watchdog(budget_ms);
    command(load_tests(path), |c| {
        opts.module = c.asked_module(path);
        // Pipelines draw into canvases in tests too (spec 11.5, 14.24.1).
        kavach_pipeline::give_shaders(c, true);
        kavach_interp::test(c, &opts)
    })
}
