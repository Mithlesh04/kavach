// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Window` and `Input` fakes in a native test (spec 11.2, 11.5):
//! the interpreter's windows in memory, from
//! `kavach_runtime_core::fake_window`, with the events and tray clicks
//! the test scripted (11.8), which `kavach test` hands over in the file
//! `KAVACH_TEST_SCRIPT` names. No window, dialog, tray icon or pad of the
//! machine is reached; screens on fake windows draw nothing.

use crate::heap::{alloc_slots, new_str, release, slots};
use crate::rt::type_of;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_core::fake_window::{FAKE_BASE, MONITOR_NAMES, MONITORS, Script, Windows};
use kavach_runtime_window as win;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Mutex, MutexGuard, OnceLock};

/// A native test's fake windows, their accessibility trees (spec
/// 14.22.8), its tray's scripted clicks and the trays it showed.
struct Fake {
    windows: Windows,
    access: BTreeMap<i64, win::AccessTree>,
    tray: VecDeque<i64>,
    trays: i64,
}

/// The fake, when `kavach test` gives this native test `Window` or
/// `Input`.
fn fake() -> Option<MutexGuard<'static, Fake>> {
    static FAKE: OnceLock<Option<Mutex<Fake>>> = OnceLock::new();
    let fake = FAKE.get_or_init(|| {
        let on = crate::rt_std::faking("Window") || crate::rt_std::faking("Input");
        on.then(|| {
            let text = std::env::var_os("KAVACH_TEST_SCRIPT")
                .and_then(|p| std::fs::read_to_string(p).ok())
                .unwrap_or_default();
            let script = Script::from_text(&text);
            Mutex::new(Fake {
                windows: Windows::scripted(script.frames),
                access: BTreeMap::new(),
                tray: script.tray.into(),
                trays: 0,
            })
        })
    });
    Some(fake.as_ref()?.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Whether this native test's windows are the fake ones.
pub(crate) fn faking_windows() -> bool {
    crate::rt_std::faking("Window")
}

/// The whole numbers in list `p`, which it lets go.
fn ints(p: i64) -> Vec<i64> {
    let all = slots(p).iter().map(|s| *s as i64).collect();
    release(p);
    all
}

/// The numbers in list `p`, which it lets go.
fn floats(p: i64) -> Vec<f64> {
    let all = slots(p).iter().map(|s| f64::from_bits(*s)).collect();
    release(p);
    all
}

/// A list of type `code` of `numbers`.
fn float_list(code: i64, numbers: impl IntoIterator<Item = f64>) -> i64 {
    alloc_slots(
        type_of(code),
        0,
        numbers.into_iter().map(f64::to_bits).collect(),
    )
}

/// A list of type `code` of `texts`.
fn text_list(code: i64, texts: impl IntoIterator<Item = String>) -> i64 {
    let item = match crate::heap::shape(type_of(code)) {
        Shape::List(t) => *t,
        _ => Type::I64,
    };
    let texts = texts.into_iter().map(|s| new_str(s, item) as u64).collect();
    alloc_slots(type_of(code), 0, texts)
}

/// A `std.window` op (operands as `rt_window.rs` takes them) on the fake
/// windows, as the interpreter's (`compiler/interp/src/std_window.rs`).
pub(crate) fn window_op(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> i64 {
    let mut guard = fake().expect("a fake `Window`");
    let f = &mut *guard;
    let w = &mut f.windows;
    match op {
        RtOp::WindowOpen => {
            release(a);
            w.open(&ints(b))
        }
        RtOp::WindowSet => {
            w.set(a, b, &ints(c));
            0
        }
        RtOp::WindowMonitors => float_list(code, MONITORS.iter().flatten().copied()),
        RtOp::WindowMonitorNames => text_list(code, MONITOR_NAMES.map(String::from)),
        RtOp::WindowPreferences => float_list(code, w.preferences()),
        RtOp::WindowInfo => {
            let got = w.info(a, b).into_iter().map(|v| v as u64).collect();
            alloc_slots(type_of(code), 0, got)
        }
        RtOp::WindowEvents => float_list(
            code,
            w.events(a, b != 0).into_iter().flat_map(|e| e.numbers),
        ),
        RtOp::WindowTexts => text_list(code, w.texts(a)),
        RtOp::WindowSize => {
            let (x, y) = w.size(a);
            alloc_slots(type_of(code), 0, vec![x as u64, y as u64])
        }
        RtOp::WindowScale => 1.0f64.to_bits() as i64,
        RtOp::WindowListen => {
            w.listen(a);
            0
        }
        RtOp::WindowFullscreen => {
            w.set_fullscreen(a, b != 0);
            0
        }
        RtOp::WindowWake => {
            w.wake(a);
            0
        }
        // Pixels are dropped, but a window with a GPU screen can't take
        // them (spec 14.22.5).
        RtOp::WindowPresent => {
            release(b);
            release(c);
            if !w.draw_by(a, true) {
                drop(guard);
                crate::rt::panic_with(win::PRESENT_AFTER_SCREEN, line);
            }
            0
        }
        // No one drops: a test never drags to other programs (14.22.7).
        RtOp::WindowDragOut => {
            release(b);
            release(c);
            win::DRAG_CANCELLED
        }
        RtOp::WindowAccess => {
            let (numbers, texts) = (floats(b), crate::rt_net::texts_of(c));
            release(c);
            let open = w.is_open(a);
            let done = match open {
                true => f
                    .access
                    .entry(a)
                    .or_default()
                    .apply(&numbers, &texts)
                    .map(|_| ()),
                false => Ok(()),
            };
            if let Err(why) = done {
                drop(guard);
                crate::rt::panic_with(&format!("a broken accessibility tree: {why}"), line);
            }
            0
        }
        RtOp::WindowAccessNumbers => {
            let tree = f.access.get(&a).filter(|_| f.windows.is_open(a));
            float_list(code, tree.map(|t| t.numbers()).unwrap_or_default())
        }
        RtOp::WindowAccessTexts => {
            let tree = f.access.get(&a).filter(|_| f.windows.is_open(a));
            text_list(code, tree.map(|t| t.texts()).unwrap_or_default())
        }
        // The title, the caret and menus show nothing; no one picks.
        RtOp::WindowTitle | RtOp::WindowCaret => {
            release(b);
            0
        }
        RtOp::WindowMenu => {
            release(b);
            release(c);
            0
        }
        RtOp::WindowLockCursor | RtOp::WindowTextInput => 0,
        _ => {
            w.close(a);
            0
        }
    }
}

/// A `std.input` op with no real pad (spec 11.5): the pads the scripted
/// pad events moved, which rumble at nothing.
pub(crate) fn input_op(op: RtOp, b: i64, code: i64) -> i64 {
    let mut f = fake().expect("a fake `Input`");
    match op {
        RtOp::InputPads => float_list(code, f.windows.pads().0),
        RtOp::InputNames => text_list(code, f.windows.pads().1),
        RtOp::InputStart => 0,
        _ => {
            release(b);
            0
        }
    }
}

/// A `std.gpu` drawing op (operands as `rt_draw.rs` takes them) on a fake
/// window's screen or frame, accepted and dropped, though a draw's
/// indices are still checked; `None`, with nothing taken, for what is
/// real, as canvases are.
pub(crate) fn draw_op(op: RtOp, a: i64, b: i64, c: i64, code: i64, line: i32) -> Option<i64> {
    if !faking_windows() {
        return None;
    }
    let fake_number = a >= FAKE_BASE;
    let mut f = fake()?;
    Some(match op {
        RtOp::DrawScreen => {
            if !f.windows.draw_by(a, false) {
                drop(f);
                crate::rt::panic_with(win::SCREEN_AFTER_PIXELS, line);
            }
            match f.windows.is_open(a) {
                true => f.windows.made(),
                false => crate::rt_draw::fail("the window is closed"),
            }
        }
        RtOp::DrawFrame if fake_number => f.windows.made(),
        RtOp::DrawScreenInfo if fake_number => {
            text_list(code, ["", "Bgra8UnormSrgb", ""].map(String::from))
        }
        RtOp::DrawClear if fake_number => {
            release(b);
            0
        }
        RtOp::DrawState if fake_number => {
            release(c);
            0
        }
        RtOp::DrawDraw if fake_number => {
            drop(f);
            let parts = slots(c).to_vec();
            let count = crate::heap::list_len_items_pub(parts[0] as i64);
            let ix = parts[4] as i64;
            let past = (ix != 0)
                .then(|| crate::rt_gpu::indices(ix))
                .and_then(|ixs| ixs.into_iter().find(|k| *k as usize >= count));
            release(c);
            if let Some(past) = past {
                let why = format!("index {past} is past the last of the {count} vertices");
                crate::rt::panic_with(&why, line);
            }
            0
        }
        RtOp::DrawShow | RtOp::DrawDropFrame | RtOp::DrawClose if fake_number => 0,
        _ => return None,
    })
}

/// A dialog under the fake `Window` shows nothing: the person cancels
/// (spec 14.30, 11.5). `None` with no fake.
pub(crate) fn dialog(b: i64, c: i64, code: i64) -> Option<i64> {
    if !faking_windows() {
        return None;
    }
    release(b);
    release(c);
    Some(new_str(String::new(), type_of(code)))
}

/// A tray icon under the fake `Window` (spec 14.30): none is shown; the
/// trays are numbered below 0, and the first hears the scripted clicks.
pub(crate) fn tray_open() -> i64 {
    let mut f = fake().expect("a fake `Window`");
    f.trays += 1;
    -f.trays
}

/// Fake tray `id`'s next scripted click, 0 for none.
pub(crate) fn tray_next(id: i64) -> i64 {
    let next = (id == -1).then(|| fake().and_then(|mut f| f.tray.pop_front()));
    next.flatten().unwrap_or(0)
}
