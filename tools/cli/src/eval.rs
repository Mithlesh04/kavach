// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach eval "<expression>"`: works out one expression and prints its
//! value (spec 10.9), in the interpreter, which starts at once (decision
//! 0014).

use std::path::Path;
use std::process::ExitCode;

/// `expression` as the program `fn main() { print(<expression>) }`, with
/// no project and the default settings, checked and run.
pub(crate) fn eval(expression: &str) -> ExitCode {
    let src = format!("fn main() {{\n    print({expression})\n}}\n");
    let options = match kavach_driver::Config::parse("") {
        Ok(config) => config.options_for(Path::new("eval.kav")),
        Err(e) => return crate::fail(&e),
    };
    let sources = vec![kavach_driver::Source::single("eval.kav", &src)];
    match crate::shown(kavach_pipeline::check_sources(sources, options)) {
        Ok(c) => crate::finish(kavach_interp::run_live_with_args(&c, &[])),
        Err(code) => code,
    }
}
