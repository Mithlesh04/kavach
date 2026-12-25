// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's controls on its folder (spec 8.11): a cancelled event ends
//! at the next start; one set aside is retried with its starts at 0, or
//! dropped; a pause is kept; each control's line waits for the audit log.

use super::super::controls::{self, ControlError, State};
use super::*;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kavach-controls-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_cancelled_event_ends_at_the_next_start() {
    let dir = folder("cancel");
    let path = dir.join("journal");
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    j.begin("refund", vec![Tree::Int(7)]).unwrap();
    j.begin("refund", vec![Tree::Int(8)]).unwrap();
    let ids: Vec<String> = controls::events("Bot", &path)
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert_eq!(ids, ["Bot-1", "Bot-2"]);
    controls::cancel("Bot", &path, "Bot-1", "anna", "duplicate").unwrap();
    assert_eq!(
        controls::cancel("Bot", &path, "Bot-1", "anna", ""),
        Err(ControlError::NotFound)
    );
    assert_eq!(
        controls::cancel("Bot", &path, "Bot-9", "anna", ""),
        Err(ControlError::NotFound)
    );
    assert_eq!(
        controls::cancelled(&dir, 1).as_deref(),
        Some("cancelled by anna: duplicate")
    );
    let (_, unfinished) = Journal::open("Bot", path.clone(), &Program::default());
    assert_eq!(
        unfinished.iter().map(|u| u.number()).collect::<Vec<_>>(),
        [2]
    );
    assert_eq!(controls::cancelled(&dir, 1), None);
    assert_eq!(
        controls::take_orders(&dir),
        ["control: event #1 of refund cancelled by anna (duplicate)"]
    );
    assert!(controls::take_orders(&dir).is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_set_aside_event_is_retried_or_dropped() {
    let dir = folder("retry");
    let path = dir.join("journal");
    let (mut j, _) = Journal::open("Bot", path.clone(), &Default::default());
    j.begin("stuck", Vec::new()).unwrap();
    j.begin("lost", Vec::new()).unwrap();
    for _ in 0..3 {
        let (mut j, unfinished) = Journal::open("Bot", path.clone(), &Default::default());
        for u in unfinished {
            j.again(u).unwrap();
        }
    }
    let events = controls::events("Bot", &path);
    assert!(
        events.iter().all(|e| matches!(e.state, State::SetAside(_))),
        "{events:?}"
    );
    controls::retry_or_drop("Bot", &path, "Bot-1", "anna", true).unwrap();
    controls::retry_or_drop("Bot", &path, "Bot-2", "anna", false).unwrap();
    assert_eq!(
        controls::retry_or_drop("Bot", &path, "Bot-2", "anna", false),
        Err(ControlError::NotFound)
    );
    // Back at the next start, started once.
    let (_, unfinished) = Journal::open("Bot", path.clone(), &Program::default());
    assert_eq!(
        unfinished
            .iter()
            .map(|u| u.handler.as_str())
            .collect::<Vec<_>>(),
        ["stuck"]
    );
    let left = controls::events("Bot", &path);
    assert_eq!(left.len(), 1);
    assert_eq!((left[0].starts, &left[0].state), (1, &State::Unfinished));
    assert_eq!(
        controls::fields(&left),
        ["Bot-1", "stuck", "unfinished", "", "1"]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_pause_is_kept_in_the_folder() {
    let dir = folder("pause");
    let path = dir.join("journal");
    assert_eq!(controls::paused(&path), None);
    controls::pause(&path, true, "anna", "audit").unwrap();
    assert_eq!(
        controls::paused(&path),
        Some(("anna".into(), "audit".into()))
    );
    controls::pause(&path, false, "liam", "").unwrap();
    assert_eq!(controls::paused(&path), None);
    assert_eq!(
        controls::take_orders(&dir),
        [
            "control: paused by anna (audit)",
            "control: resumed by liam"
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A resume that can't be told to the audit log lifts no pause: else the
/// agent could go on with no word of who resumed it.
#[test]
fn a_resume_is_an_order_before_the_pause_is_lifted() {
    let dir = folder("resume-order");
    let path = dir.join("journal");
    controls::pause(&path, true, "anna", "audit").unwrap();
    std::fs::remove_file(dir.join("orders")).unwrap();
    // The orders can't be written: a folder has their name.
    std::fs::create_dir(dir.join("orders")).unwrap();
    assert!(controls::pause(&path, false, "liam", "").is_err());
    assert_eq!(
        controls::paused(&path),
        Some(("anna".into(), "audit".into()))
    );
    std::fs::remove_dir(dir.join("orders")).unwrap();
    controls::pause(&path, false, "liam", "").unwrap();
    assert_eq!(controls::paused(&path), None);
    assert_eq!(controls::take_orders(&dir), ["control: resumed by liam"]);
    let _ = std::fs::remove_dir_all(&dir);
}
