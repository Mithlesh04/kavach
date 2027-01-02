// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach rename` and `kavach edit` (spec 13.5): a change named by the
//! declaration it changes, saved only when the program still compiles.

use kavach_lsp::{Changed, Refused};
use std::io::{IsTerminal, Read};
use std::process::ExitCode;

/// `kavach rename <name> <new name> [file.kav] [--dry-run]`.
pub(crate) fn rename(args: &[&str]) -> ExitCode {
    let (save, args) = dry_run(args);
    let (name, new, file) = match args[..] {
        [name, new] => (name, new, None),
        [name, new, file] => (name, new, Some(file)),
        _ => return crate::help::wrong(&["rename".to_string()]),
    };
    if options(&args) || file.is_some_and(|f| !f.ends_with(".kav")) {
        return crate::help::wrong(&["rename".to_string()]);
    }
    said(kavach_lsp::rename(file, name, new, save))
}

/// `kavach edit replace|before|after|delete <place> [file.kav]`, with the
/// new code on standard input, `kavach edit -` with several changes there,
/// `kavach edit add-field <Type> "<field>" [file.kav]`, and `kavach edit
/// add-param <function> "<parameter>" [value] [file.kav]`.
pub(crate) fn edit(args: &[&str]) -> ExitCode {
    let (save, args) = dry_run(args);
    let op = args.first().and_then(|a| kavach_ai::Op::named(a));
    match (op, &args[..]) {
        (None, ["-"]) => match input() {
            Ok(text) => {
                let changes = kavach_ai::changes(&text).map_err(|e| format!("error: {e}\n"));
                changed(changes.and_then(|c| made(None, &c, save)))
            }
            Err(why) => crate::problem(&why),
        },
        (Some(op), [_, place, file @ ..]) if file.len() < 2 && !options(&args) => {
            let code = match op {
                kavach_ai::Op::Delete => String::new(),
                _ => match input() {
                    Ok(code) => code,
                    Err(why) => return crate::problem(&why),
                },
            };
            let change = kavach_ai::Change {
                op,
                place: place.to_string(),
                code,
            };
            changed(made(file.first().copied(), &[change], save))
        }
        (None, ["text", place, old, new, file @ ..]) if file.len() < 2 && !options(&[place]) => {
            let file = file.first().copied();
            let files = kavach_ai::files(file).map_err(|e| format!("error: {e}\n"));
            changed(files.and_then(|files| {
                let change = kavach_ai::swap(&files, place, old, new);
                let change = change.map_err(|e| format!("error: {e}\n"))?;
                kavach_ai::edit(&files, file, &[change], save)
            }))
        }
        (None, ["add-field", name, field, file @ ..]) if file.len() < 2 && !options(&[name]) => {
            let file = file.first().copied();
            said(kavach_lsp::add_field(file, name, field, save))
        }
        (None, ["add-param", name, param, rest @ ..]) if rest.len() < 3 && !options(&[name]) => {
            let (file, value) = match rest {
                [value @ .., file] if file.ends_with(".kav") => (Some(*file), value.first()),
                [_, _] => return crate::help::wrong(&["edit".to_string()]),
                value => (None, value.first()),
            };
            said(kavach_lsp::add_param(
                file,
                name,
                param,
                value.copied(),
                save,
            ))
        }
        _ => crate::help::wrong(&["edit".to_string()]),
    }
}

/// The new code, from standard input.
pub(crate) fn input() -> Result<String, String> {
    let mut input = std::io::stdin();
    if input.is_terminal() {
        eprintln!("type the new code, then end the input (or give a file: `< new_fn.kav`)");
    }
    let mut code = String::new();
    match input.read_to_string(&mut code) {
        Ok(_) => Ok(code),
        Err(e) => Err(format!("can't read the new code: {e}")),
    }
}

fn made(file: Option<&str>, changes: &[kavach_ai::Change], save: bool) -> Result<String, String> {
    let files = kavach_ai::files(file).map_err(|e| format!("error: {e}\n"))?;
    kavach_ai::edit(&files, file, changes, save)
}

fn changed(done: Result<String, String>) -> ExitCode {
    match done {
        Ok(saved) => {
            print!("{saved}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprint!("{why}");
            ExitCode::from(1)
        }
    }
}

/// `kavach move <from> <to> [--dry-run]` (spec 13.13).
pub(crate) fn move_to(args: &[&str]) -> ExitCode {
    let (save, args) = dry_run(args);
    match args[..] {
        [from, to] if !options(&args) => {
            let files = kavach_ai::files(Some(from).filter(|f| std::path::Path::new(f).exists()));
            crate::context::answer(files.and_then(|f| kavach_ai::move_to(&f, from, to, save)))
        }
        _ => crate::help::wrong(&["move".to_string()]),
    }
}

/// `kavach delete <file or folder> [--dry-run]` (spec 13.13).
pub(crate) fn delete(args: &[&str]) -> ExitCode {
    let (save, args) = dry_run(args);
    match args[..] {
        [name] if !options(&args) => {
            let files = kavach_ai::files(Some(name).filter(|f| std::path::Path::new(f).exists()));
            crate::context::answer(files.and_then(|f| kavach_ai::delete(&f, name, save)))
        }
        _ => crate::help::wrong(&["delete".to_string()]),
    }
}

/// Puts back a change of this project that was cut off while it was saved
/// (spec 13.13), before any command reads its files.
pub(crate) fn undo_interrupted() {
    let here = std::env::current_dir().unwrap_or_default();
    for said in here.ancestors().filter_map(kavach_lsp::undo_interrupted) {
        eprintln!("note: {said}");
    }
}

/// Whether to save, and `args` without `--dry-run`.
fn dry_run<'a>(args: &[&'a str]) -> (bool, Vec<&'a str>) {
    let rest: Vec<&str> = args.iter().copied().filter(|a| *a != "--dry-run").collect();
    (rest.len() == args.len(), rest)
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
