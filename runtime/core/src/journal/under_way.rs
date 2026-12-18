// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The events of this program's durable agents that started and haven't
//! ended. A program that ends with some says so (spec 8.5): an approved
//! call may still be waiting in one.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// An event under way: its agent, its journal's file and its number.
type Event = (String, PathBuf, i64);

static UNDER_WAY: Mutex<Vec<Event>> = Mutex::new(Vec::new());

fn all() -> std::sync::MutexGuard<'static, Vec<Event>> {
    UNDER_WAY.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn started(agent: &str, journal: &Path, event: i64) {
    // One that a panic stopped may start again in this program.
    let started = (agent.to_string(), journal.to_path_buf(), event);
    let mut all = all();
    if !all.contains(&started) {
        all.push(started);
    }
}

pub(super) fn ended(journal: &Path, event: i64) {
    all().retain(|(_, j, e)| *e != event || j != journal);
}

/// When the program ends: a line for each agent with events unfinished,
/// for standard error, or nothing. They are forgotten here, as another
/// program may run in this process.
pub fn left() -> String {
    let events = std::mem::take(&mut *all());
    let mut agents: Vec<(String, usize)> = Vec::new();
    for (agent, ..) in events {
        match agents.iter_mut().find(|(a, _)| *a == agent) {
            Some((_, n)) => *n += 1,
            None => agents.push((agent, 1)),
        }
    }
    let line = |(agent, n): &(String, usize)| {
        let (events, go) = match n {
            1 => ("event", "it goes"),
            _ => ("events", "they go"),
        };
        format!(
            "{agent} stopped with {n} {events} unfinished: {go} on when the agent starts again (spec 8.5)\n"
        )
    };
    agents.iter().map(line).collect()
}
