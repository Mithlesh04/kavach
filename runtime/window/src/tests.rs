// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Events translated, waits woken, and a window opened or refused, on
//! any machine. Inboxes of made-up windows, numbered below 0, stand for
//! windows: no test needs a screen but the last.

use super::events::{plain, translate};
use super::inbox::{Inbox, hub, shown, wait_for_frame};
use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use winit::dpi::PhysicalSize;
use winit::event::{DeviceId, TouchPhase, WindowEvent};

#[test]
fn input_events_come_only_after_listening() {
    let mut inbox = Inbox::default();
    let moved = || WindowEvent::CursorMoved {
        device_id: DeviceId::dummy(),
        position: winit::dpi::PhysicalPosition::new(3.0, 4.0),
    };
    assert!(translate(moved(), &mut inbox).is_empty());
    assert_eq!(inbox.pointer, (3.0, 4.0), "kept for counting clicks");
    inbox.input = true;
    assert_eq!(
        translate(moved(), &mut inbox),
        vec![plain(MOUSE_MOVED, 3.0, 4.0)]
    );
    let resized = WindowEvent::Resized(PhysicalSize::new(640, 480));
    assert_eq!(
        translate(resized, &mut inbox),
        vec![plain(RESIZED, 640.0, 480.0)]
    );
    assert_eq!(inbox.size, (640, 480));
    let touched = WindowEvent::Touch(winit::event::Touch {
        device_id: DeviceId::dummy(),
        phase: TouchPhase::Started,
        location: winit::dpi::PhysicalPosition::new(10.0, 20.0),
        force: Some(winit::event::Force::Normalized(0.5)),
        id: 3,
    });
    let mut began = plain(TOUCH, 10.0, 20.0);
    began.text = "Began 3 0.5".into();
    assert_eq!(translate(touched, &mut inbox), vec![began]);
}

#[test]
fn pinches_and_turns_give_a_factor_and_degrees() {
    let pinch = |delta: f64| WindowEvent::PinchGesture {
        device_id: DeviceId::dummy(),
        delta,
        phase: TouchPhase::Moved,
    };
    let turn = |delta: f32| WindowEvent::RotationGesture {
        device_id: DeviceId::dummy(),
        delta,
        phase: TouchPhase::Ended,
    };
    let mut inbox = Inbox::default();
    assert!(translate(pinch(0.25), &mut inbox).is_empty(), "input only");
    inbox.input = true;
    let apart = translate(pinch(0.25), &mut inbox);
    assert_eq!(apart[0].numbers(), [PINCH as f64, 1.25, 0.0, 0.0, 0.0]);
    assert_eq!(apart[0].text, "Moved");
    assert_eq!(translate(pinch(f64::NAN), &mut inbox)[0].a, 1.0);
    let turned = translate(turn(-15.0), &mut inbox);
    assert_eq!(turned[0].numbers(), [ROTATE as f64, -15.0, 0.0, 0.0, 0.0]);
    assert_eq!(turned[0].text, "Ended");
    assert_eq!(translate(turn(f32::NAN), &mut inbox)[0].a, 0.0);
}

/// A made-up window numbered `n`, with nothing in its inbox.
fn fake(n: i64) {
    hub().add(n, Inbox::default());
}

#[test]
fn redraws_and_wakes_come_once_until_taken() {
    fake(-1);
    let redraw = translate(WindowEvent::RedrawRequested, &mut Inbox::default());
    assert_eq!(redraw, vec![plain(REDRAW, 0.0, 0.0)]);
    wake(-1);
    wake(-1);
    hub().change(-1, |inbox| {
        inbox.push(plain(REDRAW, 0.0, 0.0));
        inbox.push(plain(RESIZED, 8.0, 6.0));
        inbox.push(plain(REDRAW, 0.0, 0.0));
        true
    });
    let kinds: Vec<i64> = take(-1, false).iter().map(|e| e.kind).collect();
    assert_eq!(kinds, [WOKEN, REDRAW, RESIZED]);
    wake(-1);
    assert_eq!(take(-1, true), vec![plain(WOKEN, 0.0, 0.0)]);
    hub().remove(-1);
    wake(-1);
    assert!(take(-1, true).is_empty(), "a closed window has no events");
}

#[test]
fn a_waiting_task_is_woken_by_an_event_or_the_close() {
    let calls = std::sync::Arc::new(AtomicUsize::new(0));
    let counter = || {
        let c = std::sync::Arc::clone(&calls);
        Box::new(move || {
            c.fetch_add(1, Ordering::SeqCst);
        }) as Waker
    };
    fake(-2);
    assert!(on_event(-2, counter()), "nothing came yet: wait");
    assert!(on_event(-2, counter()));
    wake(-2);
    assert_eq!(calls.load(Ordering::SeqCst), 2, "both waiters woken");
    assert!(!on_event(-2, counter()), "an event is there: no wait");
    take(-2, false);
    assert!(on_event(-2, counter()));
    hub().remove(-2);
    assert_eq!(calls.load(Ordering::SeqCst), 3, "closing wakes the waiter");
    assert!(!on_event(-2, counter()), "a closed window: look again now");
    // From another thread, as a task spawned on another core calls it.
    fake(-3);
    let waiter = std::thread::spawn(|| take(-3, true));
    std::thread::sleep(Duration::from_millis(20));
    std::thread::spawn(|| wake(-3)).join().unwrap();
    assert_eq!(waiter.join().unwrap(), vec![plain(WOKEN, 0.0, 0.0)]);
    hub().remove(-3);
}

#[test]
fn the_event_loop_waits_a_little_for_a_frame() {
    fake(-4);
    assert_eq!(shown(-4), Some(0));
    let quick = Duration::from_millis(5);
    assert!(!wait_for_frame(-4, 0, quick), "no frame came");
    let drawer = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(10));
        frame_shown(-4);
    });
    assert!(wait_for_frame(-4, 0, Duration::from_secs(10)));
    drawer.join().unwrap();
    assert_eq!(shown(-4), Some(1));
    hub().remove(-4);
    assert!(!wait_for_frame(-4, 1, Duration::from_secs(10)), "closed");
    assert_eq!(shown(-4), None);
}

#[test]
fn a_window_opens_or_says_why_not() {
    // A machine with no screen (a server, CI) has no windows: that is
    // an answer too, never a hang or a crash.
    match open(
        "kavach test",
        &[64, 48, settings::RESIZABLE | settings::DECORATED],
    ) {
        Ok(n) => {
            assert!(size(n).0 > 0);
            let handle = info(n, settings::HANDLE);
            assert!(handle[0] > 0 && handle[1] != 0, "a known system and window");
            close(n);
            assert_eq!(info(n, settings::HANDLE), [0, 0, 0], "closed");
        }
        Err(why) => assert!(!why.is_empty()),
    }
}

#[test]
fn text_field_events_carry_what_a_text_box_needs() {
    use super::events::{Press, key_name, modifier_bits};
    use winit::event::{Ime, Modifiers, MouseScrollDelta};
    use winit::keyboard::{Key, ModifiersState, NamedKey};
    let mut inbox = Inbox {
        input: true,
        ..Inbox::default()
    };
    // Names as the W3C's `KeyboardEvent.key` gives them.
    assert_eq!(key_name(&Key::Character("z".into())), "z");
    assert_eq!(key_name(&Key::Named(NamedKey::ArrowLeft)), "ArrowLeft");
    assert_eq!(key_name(&Key::Named(NamedKey::Space)), " ");
    let held = Modifiers::from(ModifiersState::CONTROL | ModifiersState::SUPER);
    assert_eq!(modifier_bits(&held), CTRL | META);
    assert!(translate(WindowEvent::ModifiersChanged(held), &mut inbox).is_empty());
    assert_eq!(inbox.modifiers, CTRL | META);
    // Composing text: its selected part in characters, not bytes.
    let preedit = WindowEvent::Ime(Ime::Preedit("日本語".into(), Some((3, 6))));
    let composing = translate(preedit, &mut inbox);
    assert_eq!(
        composing[0].numbers(),
        [COMPOSING as f64, 1.0, 2.0, 0.0, 0.0]
    );
    assert_eq!(composing[0].text, "日本語");
    let hidden = WindowEvent::Ime(Ime::Preedit(String::new(), None));
    assert_eq!(translate(hidden, &mut inbox)[0].a, -1.0);
    // A touchpad scrolls in pixels, with its phase and the modifiers.
    let wheel = WindowEvent::MouseWheel {
        device_id: DeviceId::dummy(),
        delta: MouseScrollDelta::PixelDelta(winit::dpi::PhysicalPosition::new(0.0, -12.5)),
        phase: TouchPhase::Started,
    };
    let scrolled = translate(wheel, &mut inbox);
    assert_eq!(scrolled[0].numbers(), [WHEEL as f64, 0.0, -12.5, 1.0, 10.0]);
    assert_eq!(scrolled[0].text, "Began");
    let entered = WindowEvent::CursorEntered {
        device_id: DeviceId::dummy(),
    };
    assert_eq!(translate(entered, &mut inbox)[0].kind, MOUSE_ENTERED);
    // Clicks: quick presses in one place count up; another button, a
    // move or a pause starts again.
    let mut p = Press::default();
    let t = std::time::Instant::now();
    let ms = |n| t + Duration::from_millis(n);
    let usual = (Duration::from_millis(500), 4.0);
    assert_eq!(p.count(0.0, (10.0, 10.0), t, usual), 1);
    assert_eq!(p.count(0.0, (12.0, 9.0), ms(300), usual), 2);
    assert_eq!(p.count(0.0, (12.0, 9.0), ms(600), usual), 3);
    assert_eq!(p.clicks(), 3, "the release gives the press's count");
    assert_eq!(
        p.count(1.0, (12.0, 9.0), ms(700), usual),
        1,
        "another button"
    );
    assert_eq!(
        p.count(1.0, (30.0, 9.0), ms(800), usual),
        1,
        "another place"
    );
    assert_eq!(p.count(1.0, (30.0, 9.0), ms(1400), usual), 1, "too slow");
}

#[test]
fn clicks_are_counted_within_the_system_s_limits() {
    use super::events::Press;
    let t = std::time::Instant::now();
    let ms = |n| t + Duration::from_millis(n);
    // A slow double click and a wide one: 900 ms and 10 pixels.
    let wide = (Duration::from_millis(900), 10.0);
    let mut p = Press::default();
    assert_eq!(p.count(0.0, (0.0, 0.0), t, wide), 1);
    assert_eq!(p.count(0.0, (10.0, -10.0), ms(800), wide), 2);
    assert_eq!(
        p.count(0.0, (21.0, -10.0), ms(900), wide),
        1,
        "11 pixels across"
    );
    // A quick, narrow one: 200 ms and 1 pixel.
    let narrow = (Duration::from_millis(200), 1.0);
    let mut p = Press::default();
    assert_eq!(p.count(0.0, (5.0, 5.0), t, narrow), 1);
    assert_eq!(p.count(0.0, (5.0, 6.0), ms(200), narrow), 2);
    assert_eq!(p.count(0.0, (5.0, 6.0), ms(401), narrow), 1, "201 ms later");
    assert_eq!(
        p.count(0.0, (5.0, 8.0), ms(450), narrow),
        1,
        "2 pixels down"
    );
}

#[test]
fn settings_come_from_numbers_brought_into_range() {
    use settings::{ON_TOP, PLACED, RESIZABLE, limit};
    let numbers = [
        0,
        99_999,
        RESIZABLE | PLACED,
        -5,
        2_000_000_000,
        0,
        0,
        800,
        0,
    ];
    let s = Settings::from_numbers(&numbers);
    assert_eq!(s.size, (1, 16_384));
    assert_eq!(s.position, Some((-5, 1_000_000)));
    assert_eq!(s.min, None, "0 × 0 is no limit");
    assert_eq!(
        s.max,
        Some(PhysicalSize::new(800, 16_384)),
        "0 is no limit on a side"
    );
    assert!(s.has(RESIZABLE) && !s.has(ON_TOP));
    let unplaced = Settings::from_numbers(&[10, 10, 0, 7, 7]);
    assert_eq!(unplaced.position, None, "a position only with its flag");
    let limits = [
        ((0, 0), None),
        ((-3, 0), None),
        ((200, 0), Some((200, 0))),
        ((0, 100), Some((0, 100))),
    ];
    for ((w, h), want) in limits {
        let want = want.map(|(a, b)| PhysicalSize::new(a, b));
        assert_eq!(limit(w, h, 0), want, "{w} × {h}");
    }
}

#[test]
fn edges_are_numbered_as_std_window_numbers_them() {
    use winit::window::ResizeDirection as D;
    let edges = [
        D::North,
        D::South,
        D::East,
        D::West,
        D::NorthEast,
        D::NorthWest,
        D::SouthEast,
        D::SouthWest,
    ];
    for (n, want) in edges.into_iter().enumerate() {
        assert_eq!(settings::edge(n as i64), want, "edge {n}");
    }
    assert_eq!(settings::edge(-1), D::SouthEast, "out of range");
}

#[test]
fn cursors_are_numbered_as_std_window_numbers_them() {
    use winit::window::CursorIcon as C;
    let table = [
        (0, Some(C::Default)),
        (1, Some(C::Pointer)),
        (2, Some(C::Text)),
        (11, Some(C::EwResize)),
        (14, Some(C::NwseResize)),
        (19, Some(C::Copy)),
        (20, None),
        (21, Some(C::Default)),
        (-1, Some(C::Default)),
    ];
    for (n, want) in table {
        assert_eq!(settings::cursor(n), want, "cursor {n}");
    }
}

#[test]
fn the_main_monitor_comes_first() {
    let screen = |name: &str, main: f64| Monitor {
        name: name.into(),
        numbers: [
            0.0, 0.0, 1920.0, 1080.0, 1.0, main, 0.0, 0.0, 1920.0, 1040.0, 60.0,
        ],
    };
    let mut all = vec![
        screen("left", 0.0),
        screen("main", 1.0),
        screen("right", 0.0),
    ];
    monitors::main_first(&mut all);
    let names: Vec<&str> = all.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["main", "left", "right"]);
    // Read from the system, or none where it shows no windows: names
    // and numbers always agree.
    let numbers = monitor_numbers();
    assert_eq!(numbers.len(), monitor_names().len() * monitors::NUMBERS);
}

#[test]
fn a_monitor_is_matched_to_its_work_area_by_its_corner() {
    use kavach_runtime_process::monitors::Screen;
    let screen = |x: i32, height: i32| Screen {
        bounds: [x, 0, 1920, 1080],
        work: [x, 0, 1920, height],
    };
    let areas = [screen(0, 1040), screen(1920, 1080), screen(-1920, 1032)];
    let table = [
        ((0, 0), Some([0, 0, 1920, 1040])),
        ((1920, 0), Some([1920, 0, 1920, 1080])),
        ((-1920, 0), Some([-1920, 0, 1920, 1032])),
        // No monitor of the list there, or no list: the whole monitor.
        ((0, 1080), None),
    ];
    for (at, want) in table {
        assert_eq!(monitors::work_area(at, &areas), want, "at {at:?}");
    }
    assert_eq!(monitors::work_area((0, 0), &[]), None);
}

#[test]
fn dropped_files_come_without_listening() {
    let mut inbox = Inbox::default();
    let path = std::path::PathBuf::from("notes.txt");
    let mut dropped = plain(FILE_DROPPED, 0.0, 0.0);
    dropped.text = "notes.txt".into();
    let got = translate(WindowEvent::DroppedFile(path.clone()), &mut inbox);
    assert_eq!(got, vec![dropped]);
    let hovered = translate(WindowEvent::HoveredFile(path), &mut inbox);
    assert_eq!(hovered[0].kind, FILE_HOVERED);
    let ended = translate(WindowEvent::HoveredFileCancelled, &mut inbox);
    assert_eq!(ended, vec![plain(FILE_HOVER_ENDED, 0.0, 0.0)]);
}

#[test]
fn a_dragged_file_is_where_the_pointer_is() {
    let mut inbox = Inbox {
        pointer: (120.0, 48.0),
        ..Inbox::default()
    };
    for e in [
        WindowEvent::HoveredFile("a.png".into()),
        WindowEvent::DroppedFile("a.png".into()),
    ] {
        let got = translate(e, &mut inbox);
        assert_eq!(
            (got[0].a, got[0].b, got[0].text.as_str()),
            (120.0, 48.0, "a.png")
        );
    }
}

#[test]
fn an_owner_closes_the_windows_it_owns() {
    let owned_by = |owner: i64| Inbox {
        owner,
        ..Inbox::default()
    };
    hub().add(-20, Inbox::default());
    hub().add(-21, owned_by(-20));
    hub().add(-22, owned_by(-21));
    hub().add(-23, Inbox::default());
    let mut gone = hub().remove_with_owned(-20);
    assert_eq!(gone.last(), Some(&-20), "the owner last");
    gone.sort();
    assert_eq!(gone, [-22, -21, -20]);
    assert_eq!(size(-22), (0, 0));
    assert!(hub().remove(-23), "a window it doesn't own stays");
    let s = Settings::from_numbers(&[
        10,
        10,
        settings::POPUP | settings::MODAL,
        0,
        0,
        0,
        0,
        0,
        0,
        7,
    ]);
    assert_eq!(s.owner, 7);
    assert!(s.has(settings::POPUP) && s.has(settings::MODAL));
    assert_eq!(Settings::plain(10, 10).owner, 0);
}

#[test]
fn a_window_s_state_is_numbered_as_std_window_numbers_it() {
    use super::events::state_number;
    // Minimized, full screen, maximized: what the system says.
    for (said, state) in [
        ((false, false, false), NORMAL),
        ((true, false, false), MINIMIZED),
        ((true, true, true), MINIMIZED),
        ((false, false, true), MAXIMIZED),
        ((false, true, false), FULLSCREEN),
        ((false, true, true), FULLSCREEN),
    ] {
        assert_eq!(state_number(said.0, said.1, said.2), state, "{said:?}");
    }
    assert_eq!([NORMAL, MINIMIZED, MAXIMIZED, FULLSCREEN], [0, 1, 2, 3]);
    assert_eq!(unknown(settings::STATE), vec![NORMAL], "a closed window");
}

#[test]
fn each_change_of_state_gives_one_state_changed_in_order() {
    use super::events::state_seen;
    let mut inbox = Inbox::default();
    let changed = |s: i64| plain(STATE_CHANGED, s as f64, 0.0);
    assert!(!state_seen(&mut inbox, NORMAL), "no change");
    for s in [MAXIMIZED, MAXIMIZED, MINIMIZED, NORMAL, NORMAL] {
        state_seen(&mut inbox, s);
    }
    let got: Vec<Event> = inbox.events.drain(..).collect();
    assert_eq!(
        got,
        vec![changed(MAXIMIZED), changed(MINIMIZED), changed(NORMAL)]
    );
    assert_eq!(inbox.state, NORMAL);
}
