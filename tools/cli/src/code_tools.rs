// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The commands that find, read and change code by place (spec 13.13), by
//! their names and their short forms.

use crate::{context, edit};
use std::process::ExitCode;

pub(crate) const SHORT: &[(&str, &str)] = &[
    ("f", "find"),
    ("u", "callers"),
    ("o", "outline"),
    ("r", "read"),
    ("n", "count"),
    ("q", "query"),
    ("e", "edit"),
    ("mv", "move"),
    ("rm", "delete"),
    ("p", "output"),
    ("do", "do"),
];

/// Whether `name` is one of these commands.
pub(crate) fn is(name: &str) -> bool {
    SHORT.iter().any(|(s, l)| [*s, *l].contains(&name))
}

pub(crate) fn run(name: &str, args: &[&str]) -> ExitCode {
    let full = SHORT.iter().find(|(s, _)| *s == name);
    let name = full.map_or(name, |(_, l)| l);
    match (name, args) {
        ("outline", _) => context::outline(args),
        ("find" | "callers", _) => context::query(&[&[name], args].concat()),
        ("query", ["tokens", rest @ ..]) => context::query_tokens(rest),
        ("query", _) => context::query(args),
        ("edit", _) => edit::edit(args),
        ("move", _) => edit::move_to(args),
        ("delete", _) => edit::delete(args),
        ("output", _) => context::answer(crate::short::output(args)),
        ("do", [line]) => several(line),
        ("count", []) => places(&["."], kavach_ai::count),
        ("do", _) | (_, []) => crate::help::wrong(&[name.to_string()]),
        ("read", [asked @ .., "--find", text]) | ("read", ["--find", text, asked @ ..])
            if !asked.is_empty() =>
        {
            places(asked, |files, asked| {
                kavach_ai::read_lines(files, asked, text)
            })
        }
        ("read", _) => places(args, kavach_ai::read),
        _ => {
            let (kinds, asked): (Vec<&str>, Vec<&str>) =
                args.iter().partition(|a| **a == "--kinds");
            match (kinds.is_empty(), asked.is_empty()) {
                (_, true) => places(&["."], kavach_ai::kinds),
                (true, _) => places(&asked, kavach_ai::count),
                (false, _) => places(&asked, kavach_ai::kinds),
            }
        }
    }
}

/// `kavach do "f total | r"` (spec 13.15).
fn several(line: &str) -> ExitCode {
    let code = match kavach_ai::needs_code(line).then(edit::input) {
        Some(Err(why)) => return crate::problem(&why),
        Some(Ok(code)) => code,
        None => String::new(),
    };
    let program = match std::env::current_exe() {
        Ok(program) => program,
        Err(e) => return crate::problem(&e.to_string()),
    };
    let runs = kavach_ai::Runs {
        program: &program,
        code: &code,
        dir: "",
    };
    match kavach_ai::run_line(line, &runs) {
        Ok((said, worked)) => {
            print!("{said}");
            ExitCode::from(u8::from(!worked))
        }
        Err(why) => crate::problem(&why),
    }
}

/// What `answer` says of the places `asked` names.
fn places(
    asked: &[&str],
    answer: impl FnOnce(&[kavach_ai::SourceFile], &[&str]) -> Result<String, String>,
) -> ExitCode {
    context::answer(kavach_ai::files(None).and_then(|files| answer(&files, asked)))
}
