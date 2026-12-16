// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The arguments a program `kavach run` starts gets: what follows its
//! file (spec 10.5). One that no program code reads is refused, so a
//! misspelt `--native` behind the file is never ignored without a word.

use crate::help::distance;
use kavach_ast::ItemKind;
use kavach_driver::Compiled;
use std::path::Path;
use std::process::ExitCode;

/// `kavach run`'s own options, which come before the file.
const OPTIONS: [&str; 11] = [
    "--native",
    "--dry-run",
    "--watch",
    "--hot",
    "--record",
    "--replay",
    "--tracy",
    "--watch-nan",
    "--env-file",
    "--env",
    "--no-env-file",
];

/// `rest`, what follows the file `path` on the command line, as the
/// arguments of the program `c`, without a `--` before them; a wrong
/// command line (2) when the program reads none. After a `--` they are
/// the program's whatever it does with them.
pub(crate) fn of(c: &Compiled, path: &str, rest: &[&str]) -> Result<Vec<String>, ExitCode> {
    let owned = |args: &[&str]| args.iter().map(|a| a.to_string()).collect();
    match rest {
        [] => Ok(Vec::new()),
        ["--", given @ ..] => Ok(owned(given)),
        given if reads_arguments(c) => Ok(owned(given)),
        [first, ..] => {
            let shown = kavach_driver::relative_path(Path::new(path));
            eprintln!("{}", unread(&shown, first));
            Err(ExitCode::from(2))
        }
    }
}

/// Whether the program or a package it uses has `std.cli`, the one way to
/// read arguments (spec 14.6). The standard library's own code reads none.
fn reads_arguments(c: &Compiled) -> bool {
    c.file.items.iter().any(|item| match &item.kind {
        ItemKind::Use(u) if !c.in_std(item.span.start) => {
            (u.path.segments.iter().take(2))
                .map(|s| s.name.as_str())
                .eq(["std", "cli"])
                || u.path.segments.len() == 1
                    && u.path.segments[0].name == "std"
                    && u.names.iter().any(|n| n.name == "cli")
        }
        _ => false,
    })
}

/// The error for `arg`, which follows `path` and which nobody reads.
fn unread(path: &str, arg: &str) -> String {
    let closest = OPTIONS
        .iter()
        .map(|o| (distance(arg, o), *o))
        .filter(|(d, _)| *d <= 2)
        .min();
    let help = match closest {
        Some((_, o)) => format!("Kavach's own options come before the file: `kavach run {o} …`"),
        None => "a program reads its arguments with `std.cli` (spec 14.6)".to_string(),
    };
    format!("error: nothing in {path} reads the argument `{arg}`: {help} (spec 10.5)")
}

#[cfg(test)]
mod tests {
    use super::unread;

    #[test]
    fn a_misspelt_option_names_the_one_meant() {
        assert_eq!(
            unread("a.kav", "--natvie"),
            "error: nothing in a.kav reads the argument `--natvie`: Kavach's own options come before the file: `kavach run --native …` (spec 10.5)"
        );
        assert!(unread("a.kav", "--dry-run").contains("`kavach run --dry-run …`"));
        assert!(unread("a.kav", "notes.txt").contains("with `std.cli`"));
    }
}
