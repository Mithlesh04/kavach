// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fix <file>:<line>[:<column>] [--option N]` (spec 11.10): the
//! ways to fix the crash generated calls find on that line, and one of
//! them written into the file.

use kavach_driver::Compiled;
use kavach_interp::{Known, PanicPlace, fix_lines};
use std::path::Path;
use std::process::ExitCode;

/// The place `stats.kav:14` or `stats.kav:14:5` names; `None` when `arg`
/// is a file or a folder.
pub(crate) fn place(arg: &str) -> Option<(&str, usize, Option<usize>)> {
    let (rest, last) = arg.rsplit_once(':')?;
    let last = last.parse().ok()?;
    let column = rest
        .rsplit_once(':')
        .and_then(|(file, line)| Some((file, line.parse().ok()?)));
    let (file, line, column) = match column {
        Some((file, line)) => (file, line, Some(last)),
        None => (rest, last, None),
    };
    file.ends_with(".kav").then_some((file, line, column))
}

/// Runs the command for `at`, with the arguments after it.
pub(crate) fn fix(at: (&str, usize, Option<usize>), rest: &[&str]) -> ExitCode {
    let option = match rest {
        [] => None,
        ["--option", n] => match n.parse::<usize>() {
            Ok(n) => Some(n),
            Err(_) => return crate::help::wrong(&["fix".to_string()]),
        },
        _ => return crate::help::wrong(&["fix".to_string()]),
    };
    let (file, line, column) = at;
    // A file of a project is a part of its program.
    let entry = match crate::project::of_file(file) {
        Some(layout) if layout.holds(&full(file)) => layout.entry().display().to_string(),
        _ => file.to_string(),
    };
    // Its warnings are `kavach check`'s to say.
    let c = match crate::read(&entry) {
        Ok(c) if c.has_errors() => {
            eprint!("{}", c.render());
            return ExitCode::from(1);
        }
        Ok(c) => c,
        Err(code) => return code,
    };
    let (places, _) = crate::audit_panics::places(&entry, &c);
    let here = |p: &&PanicPlace| {
        let (path, at) = c.location(p.at.start);
        at == line
            && full(path) == full(file)
            && matches!(p.known, Known::Crashes(_))
            && column.is_none_or(|n| n == column_of(&c, p))
    };
    let found: Vec<&PanicPlace> = places.iter().filter(here).collect();
    let place = match found.as_slice() {
        [] => {
            eprintln!(
                "error: generated calls find no crash at {file}:{line}: `kavach audit --panics` lists the places that crash (spec 11.10)"
            );
            return ExitCode::from(1);
        }
        [one] => *one,
        several => {
            eprintln!("error: several places on this line crash: write the column of one");
            for p in several {
                eprintln!("  {file}:{line}:{}   {}", column_of(&c, p), p.code);
            }
            return ExitCode::from(1);
        }
    };
    let Some(n) = option else {
        let Known::Crashes(how) = &place.known else {
            return ExitCode::from(1);
        };
        let column = column.map_or(String::new(), |n| format!(":{n}"));
        println!("{file}:{line}   {}   ✗ crashes {how}", place.code);
        print!(
            "{}",
            fix_lines(&place.fixes, &format!("{file}:{line}{column}"))
        );
        return ExitCode::SUCCESS;
    };
    let Some(fix) = n.checked_sub(1).and_then(|n| place.fixes.get(n)) else {
        let most = place.fixes.len();
        eprintln!("error: there is no option {n}: they are 1 to {most}");
        return ExitCode::from(1);
    };
    let Some((span, text)) = &fix.edit else {
        eprintln!(
            "error: option {n} is yours to write, as it needs a decision:\n  {}",
            fix.text
        );
        return ExitCode::from(1);
    };
    let base = (c.files.iter())
        .map(|f| f.start)
        .filter(|start| *start <= span.start)
        .max()
        .unwrap_or(0);
    let (from, to) = (span.start - base, span.end - base);
    crate::edit::said(kavach_lsp::change(file, from as usize, to as usize, text))
}

fn full(path: &str) -> std::path::PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| Path::new(path).to_path_buf())
}

/// The column, from 1, the place starts at, counted in characters as the
/// compiler's messages count.
fn column_of(c: &Compiled, p: &PanicPlace) -> usize {
    let before = &c.src[..p.at.start as usize];
    let line = before.rfind('\n').map_or(0, |i| i + 1);
    before[line..].chars().count() + 1
}
