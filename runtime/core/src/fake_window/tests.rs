// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The fake windows of `kavach test` (spec 11.5, 11.8).

use super::*;

/// A window of `width` × `height`, resizable, with no limits.
fn open(w: &mut Windows, width: i64, height: i64) -> i64 {
    w.open(&[width, height, 1, 0, 0, 0, 0, 0, 0, 0])
}

/// `events`, one a frame, as `fake(events: [...])` scripts them.
fn each(events: Vec<Raw>) -> Vec<Vec<Raw>> {
    events.into_iter().map(|e| vec![e]).collect()
}

fn kinds(events: &[Raw]) -> Vec<u8> {
    events.iter().map(Raw::kind).collect()
}

/// Every event until `Closed`, taking them as `events()` does.
fn all_events(w: &mut Windows, n: i64) -> Vec<Raw> {
    let mut out = Vec::new();
    for _ in 0..100 {
        let got = w.events(n, true);
        if got.is_empty() {
            return out;
        }
        out.extend(got);
    }
    panic!("the events never ended")
}

#[test]
fn getters_read_back_what_setters_set() {
    let mut w = Windows::scripted(Vec::new());
    let n = open(&mut w, 640, 480);
    assert_eq!(w.size(n), (640, 480));
    w.set(n, 1, &[800, 600]);
    assert_eq!(w.size(n), (800, 600));
    w.set(n, 0, &[-1920, 40]);
    assert_eq!(w.info(n, 0), vec![-1920, 40]);
    // A system keeps the size within the smallest and largest.
    w.set(n, 2, &[1000, 700]);
    assert_eq!(w.size(n), (1000, 700));
    w.set(n, 3, &[1200, 0]);
    w.set(n, 1, &[5000, 5000]);
    assert_eq!(w.size(n), (1200, 5000));
    // Each change gives the event that follows it on a system.
    assert_eq!(
        kinds(&w.events(n, true)),
        vec![RESIZED, MOVED, RESIZED, RESIZED]
    );
    assert_eq!(w.info(n, 1), vec![0, 0, 0], "no native handle");
}

#[test]
fn fullscreen_fills_the_fake_monitor_and_gives_the_size_back() {
    let mut w = Windows::scripted(Vec::new());
    let n = open(&mut w, 640, 480);
    w.set_fullscreen(n, true);
    assert_eq!(w.size(n), (1920, 1080));
    w.set_fullscreen(n, false);
    assert_eq!(w.size(n), (640, 480));
}

#[test]
fn generated_events_end_with_closed_then_none() {
    for seed in 0..200 {
        let mut w = Windows::generated(seed);
        let n = open(&mut w, 640, 480);
        w.listen(n);
        let got = all_events(&mut w, n);
        assert!(got.len() <= MOST_EVENTS as usize + 1, "seed {seed}");
        assert_eq!(got.last().map(Raw::kind), Some(CLOSED), "seed {seed}");
        assert_eq!(kinds(&got).iter().filter(|k| **k == CLOSED).count(), 1);
        assert!(w.events(n, true).is_empty() && w.events(n, false).is_empty());
    }
}

#[test]
fn the_same_case_gets_the_same_events() {
    let run = |seed| {
        let mut w = Windows::generated(seed);
        let n = open(&mut w, 640, 480);
        w.listen(n);
        all_events(&mut w, n)
    };
    assert_eq!(run(7), run(7));
    assert!((0..20).any(|s| run(s) != run(7)), "cases differ");
}

#[test]
fn input_comes_only_after_listen_input() {
    let mut seen_input = false;
    for seed in 0..100 {
        let mut w = Windows::generated(seed);
        let n = open(&mut w, 640, 480);
        assert!(
            !all_events(&mut w, n).iter().any(Raw::is_input),
            "seed {seed}"
        );
        let mut w = Windows::generated(seed);
        let n = open(&mut w, 640, 480);
        w.listen(n);
        seen_input |= all_events(&mut w, n).iter().any(Raw::is_input);
    }
    assert!(
        seen_input,
        "keys and the mouse are generated once listening"
    );
}

#[test]
fn generated_events_keep_to_the_window() {
    for seed in 0..100 {
        let mut w = Windows::generated(seed);
        // Not resizable, and the mouse inside it.
        let n = w.open(&[300, 200, 0, 0, 0, 0, 0, 0, 0, 0]);
        w.listen(n);
        for e in all_events(&mut w, n) {
            assert_ne!(e.kind(), RESIZED, "seed {seed}");
            if e.kind() == MOUSE_MOVED {
                assert!(e.numbers[1] < 300.0 && e.numbers[2] < 200.0);
            }
        }
        assert_eq!(w.size(n), (300, 200));
    }
}

#[test]
fn scripted_events_come_one_a_call_and_input_needs_listening() {
    let key = Raw::new(KEY, 1.0, 0.0, [0.0, 0.0], "KeyA\ta");
    let script = vec![key.clone(), Raw::of(REDRAW), key.clone(), Raw::of(CLOSED)];
    let mut w = Windows::scripted(each(script));
    let n = open(&mut w, 640, 480);
    let other = open(&mut w, 100, 100);
    // The key before `listen_input()` is lost.
    assert_eq!(kinds(&w.events(n, true)), vec![REDRAW]);
    w.listen(n);
    assert_eq!(w.events(n, true), vec![key]);
    assert_eq!(w.texts(n), vec!["KeyA\ta".to_string()]);
    assert!(
        w.events(other, true).is_empty(),
        "the first window gets them"
    );
    assert_eq!(kinds(&w.events(n, false)), vec![CLOSED]);
    assert!(w.events(n, true).is_empty());
}

#[test]
fn a_scripted_resize_is_what_size_reads() {
    let mut w = Windows::scripted(vec![vec![Raw::new(RESIZED, 320.0, 200.0, [0.0, 0.0], "")]]);
    let n = open(&mut w, 640, 480);
    w.events(n, true);
    assert_eq!(w.size(n), (320, 200));
}

#[test]
fn several_wakes_give_one_woken() {
    let mut w = Windows::scripted(Vec::new());
    let n = open(&mut w, 640, 480);
    w.wake(n);
    w.wake(n);
    assert_eq!(kinds(&w.events(n, false)), vec![WOKEN]);
}

#[test]
fn closing_an_owner_closes_what_it_owns() {
    let mut w = Windows::scripted(Vec::new());
    let editor = open(&mut w, 640, 480);
    let menu = w.open(&[200, 300, 33, 0, 24, 0, 0, 0, 0, editor]);
    w.close(editor);
    assert!(!w.is_open(menu));
    assert_eq!(w.size(menu), (0, 0));
    assert!(w.events(menu, true).is_empty());
}

#[test]
fn a_closed_window_gives_no_texts_of_events_taken_before() {
    let mut w = Windows::scripted(Vec::new());
    let n = open(&mut w, 640, 480);
    w.set(n, 1, &[800, 600]);
    assert_eq!(w.events(n, false).len(), 1);
    w.close(n);
    assert!(w.events(n, false).is_empty());
    assert!(w.texts(n).is_empty(), "as many texts as events");
}

#[test]
fn pads_are_the_same_at_every_look() {
    let mut some = false;
    for seed in 0..20 {
        let mut w = Windows::generated(seed);
        let first = w.pads();
        assert_eq!(first, w.pads());
        assert_eq!(first.0.len(), first.1.len() * 12);
        some |= !first.1.is_empty();
    }
    assert!(some, "some cases have a pad");
    assert!(Windows::scripted(Vec::new()).pads().1.is_empty());
}

#[test]
fn fake_screens_are_apart_from_real_ones() {
    let mut w = Windows::generated(1);
    assert!(w.made() > FAKE_BASE);
    assert_ne!(w.made(), w.made());
}

#[test]
fn preferences_are_the_case_s_until_they_change() {
    assert_eq!(Windows::scripted(Vec::new()).preferences(), PREFERENCES);
    let (mut dark, mut changes) = (false, 0);
    for seed in 0..40 {
        let mut w = Windows::generated(seed);
        let first = w.preferences();
        assert_eq!(first, w.preferences(), "the same at every look");
        dark |= first[0] == 1.0;
        let n = open(&mut w, 640, 480);
        let events = all_events(&mut w, n);
        changes += events
            .iter()
            .filter(|e| e.kind() == PREFERENCES_CHANGED)
            .count();
        // A change may choose new ones; they stay until the next.
        let now = w.preferences();
        assert_eq!(now, w.preferences());
        for p in [first, now] {
            assert!(p[..6].iter().all(|v| (0.0..=1.0).contains(v)));
            assert!([1.0, 1.25, 1.5, 2.0].contains(&p[6]));
            assert!([0.0, 530.0, 600.0].contains(&p[7]), "the caret");
            assert!([0.0, 1.0, 3.0, 5.0].contains(&p[8]), "the wheel");
            assert!(p[9] > 0.0 && p[10] > 0.0, "a double click");
        }
    }
    assert!(dark, "some cases are dark");
    assert!(changes > 0, "some cases change them");
}

#[test]
fn each_state_call_gives_its_state_and_one_state_changed() {
    let mut w = Windows::scripted(Vec::new());
    let n = open(&mut w, 640, 480);
    let state = |w: &Windows| w.info(n, 2);
    assert_eq!(state(&w), vec![0], "Normal at first");
    // Maximize, minimize, restore, restore again: the last changes
    // nothing; hiding (13) and attention (14) aren't states.
    for (what, now) in [(11, 2), (10, 1), (12, 0), (12, 0), (13, 0), (14, 0)] {
        w.set(n, what, &[0]);
        assert_eq!(state(&w), vec![now], "after {what}");
    }
    let changed = |s: f64| Raw::new(STATE_CHANGED, s, 0.0, [0.0, 0.0], "");
    assert_eq!(
        w.events(n, false),
        vec![changed(2.0), changed(1.0), changed(0.0)]
    );
    // Full screen, then maximized: out of full screen, at the size before.
    w.set_fullscreen(n, true);
    assert_eq!(state(&w), vec![3]);
    w.set(n, 11, &[]);
    assert_eq!((state(&w), w.size(n)), (vec![2], (640, 480)));
    let got = kinds(&w.events(n, false));
    assert_eq!(got, vec![RESIZED, STATE_CHANGED, RESIZED, STATE_CHANGED]);
    w.close(n);
    w.set(n, 10, &[]);
    assert_eq!(state(&w), vec![0], "a closed window is Normal");
    assert!(w.events(n, false).is_empty());
}

#[test]
fn a_scripted_state_changed_is_what_state_reads() {
    let script = vec![
        Raw::new(STATE_CHANGED, 3.0, 0.0, [0.0, 0.0], ""),
        Raw::new(STATE_CHANGED, 1.0, 0.0, [0.0, 0.0], ""),
    ];
    let mut w = Windows::scripted(each(script));
    let n = open(&mut w, 640, 480);
    w.events(n, true);
    assert_eq!(w.info(n, 2), vec![3]);
    w.events(n, true);
    assert_eq!(w.info(n, 2), vec![1]);
    w.set(n, 12, &[]);
    assert_eq!(w.info(n, 2), vec![0], "restored");
}
