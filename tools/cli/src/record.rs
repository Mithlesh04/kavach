// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --record <journal>` and `kavach run --replay <journal>`
//! (spec 10.18, decision 0173): the run's answers from outside written
//! down, or given back.

use kavach_runtime_core::journal::run as run_journal;
use std::path::Path;

/// `args` without `--record <path>` or `--replay <path>` among Kavach's
/// own flags of `kavach run`, before the file or `--`; the journal is
/// opened, so the run that follows records or replays.
pub(crate) fn take_flags(mut args: Vec<String>) -> Result<Vec<String>, String> {
    let mine = args
        .iter()
        .position(|a| a.ends_with(".kav") || a == "--")
        .unwrap_or(args.len());
    let found: Vec<usize> = (0..mine)
        .filter(|&i| matches!(args[i].as_str(), "--record" | "--replay"))
        .collect();
    let [at] = found[..] else {
        return match found.len() {
            0 => Ok(args),
            _ => Err("give one of `--record` and `--replay`, once".into()),
        };
    };
    let flag = args[at].clone();
    if args.first().map(String::as_str) != Some("run") {
        return Err(format!("`{flag}` goes with `kavach run` (spec 10.18)"));
    }
    let other = ["--native", "--hot", "--watch", "--dry-run"];
    if let Some(o) = args[..mine].iter().find(|a| other.contains(&a.as_str())) {
        return Err(format!(
            "`{flag}` works in the interpreter, for one run: not with `{o}` (spec 10.18)"
        ));
    }
    let path = match args.get(at + 1) {
        Some(p) if at + 1 < mine && !p.starts_with("--") => p.clone(),
        _ => {
            return Err(format!(
                "`{flag}` needs a file: `kavach run {flag} run.journal app.kav`"
            ));
        }
    };
    args.drain(at..at + 2);
    match flag.as_str() {
        "--record" => run_journal::record(Path::new(&path))?,
        _ => run_journal::replay(Path::new(&path))?,
    }
    Ok(args)
}
