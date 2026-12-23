// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's changes of state given once each (spec 14.22.6), and a
//! covered window told (14.22.10), with no window.

use super::events::{covered_by_state, plain, state_seen, translate};
use super::inbox::Inbox;
use super::*;
use winit::event::WindowEvent;

#[test]
fn each_change_of_state_gives_one_state_changed_in_order() {
    let mut inbox = Inbox::default();
    let changed = |s: i64| plain(STATE_CHANGED, s as f64, 0.0);
    // Windows tells a minimized window covered (spec 14.22.10).
    let covered = |on: f64| cfg!(windows).then(|| plain(COVERED, on, 0.0));
    assert!(!state_seen(&mut inbox, NORMAL), "no change");
    for s in [MAXIMIZED, MAXIMIZED, MINIMIZED, NORMAL, NORMAL] {
        state_seen(&mut inbox, s);
    }
    let got: Vec<Event> = inbox.events.drain(..).collect();
    let want = [Some(changed(MAXIMIZED)), Some(changed(MINIMIZED))]
        .into_iter()
        .chain([covered(1.0), Some(changed(NORMAL)), covered(0.0)])
        .flatten();
    assert_eq!(got, want.collect::<Vec<_>>());
    assert_eq!(inbox.state, NORMAL);
}

#[test]
fn only_minimizing_and_leaving_it_cover_and_show_a_window() {
    let states = [NORMAL, MINIMIZED, MAXIMIZED, FULLSCREEN];
    for was in states {
        for now in states {
            let want = match (was == MINIMIZED, now == MINIMIZED) {
                (false, true) => Some(true),
                (true, false) => Some(false),
                _ => None,
            };
            assert_eq!(covered_by_state(was, now), want, "{was} to {now}");
        }
    }
}

#[test]
fn occluded_comes_as_covered_without_listening() {
    let mut inbox = Inbox::default();
    for (on, a) in [(true, 1.0), (false, 0.0)] {
        let got = translate(WindowEvent::Occluded(on), &mut inbox);
        assert_eq!(got, vec![plain(COVERED, a, 0.0)]);
    }
    assert_eq!(COVERED, 30, "after `MenuChosen`, as `Event` lists it");
}
