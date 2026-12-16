// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program that ends while an event of its agent waits for a person
//! says so (spec 8.5); one whose events all ended says nothing.

use crate::setup::*;

const LEFT: &str =
    "Bot stopped with 1 event unfinished: it goes on when the agent starts again (spec 8.5)\n";

fn leaving(way: Way) {
    let dir = project(&format!("leaving-{way:?}"), "1.hours");
    let errors = |args: &[&str]| {
        let out = start(&dir, way, args).wait_with_output().unwrap();
        String::from_utf8_lossy(&out.stderr).into_owned()
    };
    let said = errors(&["exit"]);
    assert!(said.ends_with(LEFT), "{way:?}: {said}");
    assert_eq!(said.matches("unfinished").count(), 1, "{way:?}: {said}");

    // Refused, so the event ends at the next start: nothing is left.
    let waiting = answer(&dir, &["approvals"]);
    let id = waiting.split(' ').next().unwrap();
    answer(&dir, &["deny", id, "--as", "anna"]);
    let said = errors(&["again"]);
    assert!(!said.contains("unfinished"), "{way:?}: {said}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_program_says_which_events_it_leaves() {
    leaving(Way::Interpreted);
    leaving(Way::Native);
}
