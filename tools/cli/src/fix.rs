// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach fix [files or folders]` (spec 10.5, 12.7): the fixes that have
//! one right answer, applied, with a line for each and how many each file
//! got. With no path, every `.kav` file in the source and tests folders of the
//! project, and of each member of its workspace (spec 10.14).

use std::path::Path;
use std::process::ExitCode;

pub(crate) fn fix(args: &[&str]) -> ExitCode {
    if let [first, rest @ ..] = args
        && let Some(at) = crate::crash_fix::place(first)
    {
        return crate::crash_fix::fix(at, rest);
    }
    let mut files = Vec::new();
    if args.is_empty() {
        match crate::project::files() {
            // Named with `/`, as given paths are.
            Some(Ok(all)) => {
                files.extend((all.iter()).map(|f| f.display().to_string().replace('\\', "/")))
            }
            Some(Err(e)) => return crate::problem(&e),
            None => {
                eprintln!(
                    "error: give files or folders (`kavach fix src`) or run it inside a project"
                );
                return ExitCode::from(2);
            }
        }
    } else {
        // `kavach fix` takes no options: one is a wrong command line (10.5).
        if let Some(flag) = args.iter().find(|a| a.starts_with("--")) {
            eprintln!("error: `kavach fix` has no option `{flag}`: it takes files or folders");
            return ExitCode::from(2);
        }
        for p in args {
            crate::kav_files(Path::new(p), &mut files);
        }
    }
    let mut any = false;
    for f in files {
        match kavach_lsp::fix_file(&f) {
            Ok((done, left)) => {
                for title in &done {
                    println!("{f}: {title}");
                }
                match done.len() {
                    0 => {}
                    1 => println!("{f}: 1 fix"),
                    n => println!("{f}: {n} fixes"),
                }
                for note in &left {
                    eprintln!("note: {f}: {note}");
                }
                any |= !done.is_empty();
            }
            Err(e) => {
                eprintln!("error: {f}: {e}");
                return ExitCode::from(1);
            }
        }
    }
    if !any {
        println!("nothing to fix");
    }
    ExitCode::SUCCESS
}
