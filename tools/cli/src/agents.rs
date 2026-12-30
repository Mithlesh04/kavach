// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach agents list|pause|resume|cancel|retry|drop` (spec 8.11, 10.5,
//! decision 0321): a project's agents, each in its folder under the
//! agents folder, controlled through the files there, whether a program
//! runs the agent or not.

use kavach_runtime_core::journal::controls::{self, ControlError, State};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// `kavach agents <command> …`.
pub(crate) fn agents(words: &[&str]) -> ExitCode {
    let folder = match crate::approvals::agents_folder() {
        Ok(f) => f,
        Err(e) => return fail(&e),
    };
    match words {
        ["list"] => list(&folder),
        [
            command @ ("pause" | "resume" | "cancel" | "retry" | "drop"),
            target,
            rest @ ..,
        ] => control(&folder, command, target, rest),
        _ => crate::fail(
            "write `kavach agents list`, or `pause`, `resume`, `cancel`, `retry` or `drop` and what (spec 8.11)",
        ),
    }
}

/// Each agent folder's agent, with its journal.
fn all(folder: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> =
        (std::fs::read_dir(folder).into_iter().flatten().flatten())
            .filter(|e| e.path().is_dir())
            .filter_map(|e| {
                Some((
                    e.file_name().to_str()?.to_string(),
                    e.path().join("journal"),
                ))
            })
            .collect();
    out.sort();
    out
}

fn list(folder: &Path) -> ExitCode {
    let agents = all(folder);
    if agents.is_empty() {
        println!("no agents keep anything in {}", folder.display());
    }
    for (agent, journal) in agents {
        let paused = match controls::paused(&journal) {
            Some((by, why)) if why.is_empty() => format!("paused by {by}"),
            Some((by, why)) => format!("paused by {by} ({why})"),
            None => "not paused".into(),
        };
        println!("{agent}: {paused}");
        for e in controls::events(&agent, &journal) {
            let state = match &e.state {
                State::Unfinished => "unfinished".to_string(),
                State::Waiting(r) => format!("waits for {}", r.join(", ")),
                State::SetAside(why) => format!("set aside: {why}"),
            };
            println!(
                "  {}  {}  {state}  started {} time{}",
                e.id,
                e.handler,
                e.starts,
                if e.starts == 1 { "" } else { "s" }
            );
        }
    }
    ExitCode::SUCCESS
}

fn control(folder: &Path, command: &str, target: &str, rest: &[&str]) -> ExitCode {
    let (mut by, mut reason) = (None, String::new());
    let mut words = rest.iter();
    while let Some(w) = words.next() {
        match *w {
            "--as" => by = words.next().map(|s| s.to_string()),
            "--reason" if matches!(command, "pause" | "cancel") => match words.next() {
                Some(why) => reason = why.to_string(),
                None => return crate::fail("write the reason after `--reason`"),
            },
            other => return crate::fail(&format!("unknown option `{other}`")),
        }
    }
    let Some(by) = by else {
        return crate::fail("say who gives it: `--as <name>`, written to the audit log");
    };
    // `pause` and `resume` name an agent; the others an event, `RefundBot-17`.
    let agent = match command {
        "pause" | "resume" => target,
        _ => target.split('-').next().unwrap_or(target),
    };
    let journal = folder.join(agent).join("journal");
    if !journal.parent().is_some_and(|d| d.is_dir()) {
        return fail(&format!(
            "no agent {agent} keeps anything in {}",
            folder.display()
        ));
    }
    let done = match command {
        "pause" | "resume" => controls::pause(&journal, command == "pause", &by, &reason),
        "cancel" => controls::cancel(agent, &journal, target, &by, &reason),
        _ => controls::retry_or_drop(agent, &journal, target, &by, command == "retry"),
    };
    match done {
        Ok(()) => {
            let word = match command {
                "pause" => "paused",
                "resume" => "resumed",
                "cancel" => "cancelled",
                "retry" => "retried",
                _ => "dropped",
            };
            println!("{target}: {word}");
            ExitCode::SUCCESS
        }
        Err(ControlError::NotFound) => {
            let what = if matches!(command, "retry" | "drop") {
                "set aside"
            } else {
                "unfinished"
            };
            fail(&format!(
                "no event {target} is {what} (see `kavach agents list`)"
            ))
        }
        Err(ControlError::Failed(e)) => fail(&e),
    }
}

fn fail(why: &str) -> ExitCode {
    eprintln!("error: {why}");
    ExitCode::from(1)
}
