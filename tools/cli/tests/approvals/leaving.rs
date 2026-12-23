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

/// A program that resumes its agent and calls `bot.wait()` ends only
/// after the event it went on with has made its approved call (spec 8.5,
/// decision 0318).
fn waiting(way: Way) {
    let program = PROGRAM.replace("WAIT", "1.hours").replace(
        "    print(\"done\")",
        "    if cli.args().contains(\"wait\") {\n        bot.wait()\n        print(\"waited\")\n    }\n    print(\"done\")",
    );
    let dir = project_of(&format!("waiting-{way:?}"), &program);
    let out = start(&dir, way, &["exit"]).wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(said.ends_with(LEFT), "{way:?}: {said}");
    let waiting = answer(&dir, &["approvals"]);
    let id = waiting.split(' ').next().unwrap().to_string();

    // The answer comes while the second run waits for it.
    let child = start(&dir, way, &["wait"]);
    std::thread::sleep(std::time::Duration::from_secs(3));
    answer(&dir, &["approve", &id, "--as", "anna"]);
    let out = child.wait_with_output().unwrap();
    let (printed, said) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert!(printed.contains("[pay] 50\n"), "{way:?}: {printed}{said}");
    assert!(
        printed.ends_with("waited\ndone\n"),
        "{way:?}: {printed}{said}"
    );
    assert!(!said.contains("unfinished"), "{way:?}: {said}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_program_waits_for_the_events_it_went_on_with() {
    waiting(Way::Interpreted);
    waiting(Way::Native);
}
