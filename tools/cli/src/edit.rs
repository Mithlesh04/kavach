// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach rename` and `kavach edit` (spec 13.5): a change named by the
//! declaration it changes, saved only when the program still compiles.

use kavach_lsp::{Changed, Refused};
use std::io::{IsTerminal, Read};
use std::process::ExitCode;

/// `kavach rename <name> <new name> [file.kav]`.
pub(crate) fn rename(args: &[&str]) -> ExitCode {
    let (name, new, file) = match args {
        [name, new] => (name, new, None),
        [name, new, file] => (name, new, Some(*file)),
        _ => return crate::help::wrong(&["rename".to_string()]),
    };
    if options(args) || file.is_some_and(|f| !f.ends_with(".kav")) {
        return crate::help::wrong(&["rename".to_string()]);
    }
    said(kavach_lsp::rename(file, name, new))
}

/// `kavach edit replace <name> [file.kav]`, with the new code on standard
/// input, and `kavach edit add-field <Type> "<field>" [file.kav]`.
pub(crate) fn edit(args: &[&str]) -> ExitCode {
    let wrong = || crate::help::wrong(&["edit".to_string()]);
    let (rest, file) = match args {
        [rest @ .., file] if file.ends_with(".kav") => (rest, Some(*file)),
        _ => (args, None),
    };
    match rest {
        ["replace", name] if !options(&[name]) => {
            let mut input = std::io::stdin();
            if input.is_terminal() {
                eprintln!("type the new code, then end the input (or give a file: `< new_fn.kav`)");
            }
            let mut code = String::new();
            if let Err(e) = input.read_to_string(&mut code) {
                return crate::problem(&format!("can't read the new code: {e}"));
            }
            said(kavach_lsp::replace(file, name, &code))
        }
        ["add-field", name, field] if !options(&[name]) => {
            said(kavach_lsp::add_field(file, name, field))
        }
        _ => wrong(),
    }
}

/// Whether one of `args` is an option: these commands take none.
fn options(args: &[&str]) -> bool {
    args.iter().any(|a| a.starts_with('-'))
}

pub(crate) fn said(done: Result<Changed, Refused>) -> ExitCode {
    match done {
        Ok(changed) => {
            print!("{}", changed.shown());
            ExitCode::SUCCESS
        }
        Err(refused) => {
            eprint!("{}", refused.shown());
            ExitCode::from(1)
        }
    }
}
