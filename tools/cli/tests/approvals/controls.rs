// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's controls from the command line (spec 8.11, decision 0321):
//! `kavach agents list`, `pause` and `resume` while a program runs the
//! agent, and `cancel` of an event left waiting; each in the audit log;
//! and `on agent.restarted(…)` when a start finds unfinished events.

use crate::setup::*;

/// The program, with a lifecycle event and a send that needs no person.
fn program() -> String {
    PROGRAM
        .replace("WAIT", "1.hours")
        .replace(
            "    can Payments.pay\n",
            "    can Payments.pay, Console\n\n    on agent.restarted(unfinished: [AgentEvent]) {\n        print(`restarted with {unfinished.len()}`)\n    }\n",
        )
        .replace(
            "    print(\"done\")",
            "    if cli.args().contains(\"small\") {\n        print(`paid {try bot.request(5)}`)\n    }\n    print(\"done\")",
        )
}

fn printed(dir: &std::path::Path, way: Way, args: &[&str]) -> String {
    let out = start(dir, way, args).wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr)
}

fn audit(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join("agents/Bot/audit.log")).unwrap_or_default()
}

fn cancel_and_restart(way: Way) {
    let dir = project_of(&format!("controls-{way:?}"), &program());
    printed(&dir, way, &["exit"]);
    let listed = answer(&dir, &["agents", "list"]);
    assert!(
        listed.contains("Bot: not paused\n  Bot-1  request  waits for Bot-1-1  started 1 time\n"),
        "{way:?}: {listed}"
    );
    // The next start finds the event and says so first.
    let said = printed(&dir, way, &["again"]);
    assert!(said.contains("restarted with 1\n"), "{way:?}: {said}");
    answer(
        &dir,
        &[
            "agents",
            "cancel",
            "Bot-1",
            "--as",
            "anna",
            "--reason",
            "duplicate",
        ],
    );
    assert!(
        answer(&dir, &["approvals"]).starts_with("no requests"),
        "{way:?}"
    );
    // Cancelled, it ends without running: nothing is paid or restarted.
    let said = printed(&dir, way, &["again"]);
    assert!(
        !said.contains("[pay]") && !said.contains("restarted"),
        "{way:?}: {said}"
    );
    let log = audit(&dir);
    assert!(
        log.contains("control: event #1 of request cancelled by anna (duplicate)"),
        "{way:?}: {log}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_event_is_cancelled_from_the_command_line() {
    cancel_and_restart(Way::Interpreted);
    cancel_and_restart(Way::Native);
}

fn pause_and_resume(way: Way) {
    let dir = project_of(&format!("paused-{way:?}"), &program());
    answer(&dir, &["agents", "list"]);
    std::fs::create_dir_all(dir.join("agents/Bot")).unwrap();
    answer(
        &dir,
        &[
            "agents", "pause", "Bot", "--as", "anna", "--reason", "audit",
        ],
    );
    let child = start(&dir, way, &["small"]);
    std::thread::sleep(std::time::Duration::from_secs(3));
    assert!(
        answer(&dir, &["agents", "list"]).contains("Bot: paused by anna (audit)"),
        "{way:?}"
    );
    answer(&dir, &["agents", "resume", "Bot", "--as", "liam"]);
    let (out, code) = output(child);
    assert_eq!(
        (out.as_str(), code),
        ("[pay] 5\npaid 5\ndone\n", Some(0)),
        "{way:?}"
    );
    let log = audit(&dir);
    assert!(
        log.contains("control: paused by anna (audit)"),
        "{way:?}: {log}"
    );
    assert!(log.contains("control: resumed by liam"), "{way:?}: {log}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_paused_agent_waits_until_it_is_resumed() {
    pause_and_resume(Way::Interpreted);
    pause_and_resume(Way::Native);
}
