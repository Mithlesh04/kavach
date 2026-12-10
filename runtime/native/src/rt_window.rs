// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.window` in native code (spec 14.22, decision 0104), from
//! `kavach_runtime_window`, by the window's number, as the interpreter
//! does. An entry of its own, so only a program that opens windows links
//! `winit` (decision 0024).

use crate::heap::{alloc_slots, new_str, release, shape, str_of};
use crate::rt::type_of;
use crate::rt_errors::set_error;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_window as win;

/// Leaves `why` as a `WindowError.Unavailable` for `kv_take_error`.
fn fail(why: &str) -> i64 {
    let Some(ty) = crate::shapes::find_union("WindowError", "Unavailable") else {
        return 0;
    };
    let text = crate::shapes::new_text(why, crate::heap::first_of(&Shape::Str));
    set_error(crate::rt_json::new_variant(
        ty,
        "Unavailable",
        &[text as u64],
    ));
    0
}

/// The whole numbers in list `p`, which it lets go.
fn ints(p: i64) -> Vec<i64> {
    let all = crate::heap::slots(p).iter().map(|s| *s as i64).collect();
    release(p);
    all
}

/// The item type of the list type `code`.
fn item(code: i64) -> Type {
    match shape(type_of(code)) {
        Shape::List(t) => *t,
        _ => Type::I64,
    }
}

// `a` is the window's number, or the title (owned) for `WindowOpen`;
// `b` and `c` are a flag, a title or a list (owned), or a number.
/// Waits until window `n` has an event or is closed, while other tasks
/// run (spec 14.22); without tasks, `take` waits alone.
fn wait_for_events(n: i64, line: i32) {
    while !win::ready(n) {
        let me = crate::rt_tasks::me();
        let tasks = crate::rt_tasks::wait_outside(None, line, |wake| {
            win::on_event(
                n,
                Box::new(move || {
                    wake();
                    kavach_runtime_core::tasks::interrupt_queue_of(me);
                }),
            )
        });
        if !tasks || crate::rt_tasks::cancelling() {
            return;
        }
    }
}

crate::rt_data::entry!(kv_rt_window, |op, a, b, c, code, line| {
    // Under `kavach test`, windows live in memory (spec 11.2, 11.5).
    if crate::rt_fake_window::faking_windows() {
        return crate::rt_fake_window::window_op(op, a, b, c, code, line);
    }
    match op {
        // `b` is the list (owned) of the settings (spec 14.22.3).
        RtOp::WindowOpen => {
            let title = str_of(a);
            release(a);
            let settings = ints(b);
            win::open(&title, &settings).unwrap_or_else(|why| fail(&why))
        }
        // `b` says which setting; `c` is the list (owned) of its numbers.
        RtOp::WindowSet => {
            win::set(a, b, ints(c));
            0
        }
        RtOp::WindowMonitors => {
            let numbers = win::monitor_numbers().iter().map(|f| f.to_bits()).collect();
            alloc_slots(type_of(code), 0, numbers)
        }
        RtOp::WindowMonitorNames => {
            let t = item(code);
            let names = (win::monitor_names().into_iter())
                .map(|s| new_str(s, t) as u64)
                .collect();
            alloc_slots(type_of(code), 0, names)
        }
        // The desktop's preferences, only read (spec 14.22.4).
        RtOp::WindowPreferences => {
            let numbers = (win::preference_numbers().iter())
                .map(|f| f.to_bits())
                .collect();
            alloc_slots(type_of(code), 0, numbers)
        }
        RtOp::WindowInfo => {
            let got = win::info(a, b).into_iter().map(|v| v as u64).collect();
            alloc_slots(type_of(code), 0, got)
        }
        // Other tasks run while it waits (spec 14.22).
        RtOp::WindowEvents => {
            if b != 0 {
                wait_for_events(a, line);
            }
            let numbers = win::take_numbers(a, b != 0);
            alloc_slots(
                type_of(code),
                0,
                numbers.iter().map(|f| f.to_bits()).collect(),
            )
        }
        RtOp::WindowTexts => {
            let t = item(code);
            let texts = win::texts(a)
                .into_iter()
                .map(|s| new_str(s, t) as u64)
                .collect();
            alloc_slots(type_of(code), 0, texts)
        }
        RtOp::WindowSize => {
            let (w, h) = win::size(a);
            alloc_slots(type_of(code), 0, vec![w as u64, h as u64])
        }
        RtOp::WindowScale => win::scale(a).to_bits() as i64,
        RtOp::WindowListen => {
            win::listen_input(a);
            0
        }
        RtOp::WindowTitle => {
            let title = str_of(b);
            release(b);
            win::set_title(a, &title);
            0
        }
        RtOp::WindowFullscreen => {
            win::set_fullscreen(a, b != 0);
            0
        }
        RtOp::WindowLockCursor => {
            win::lock_cursor(a, b != 0);
            0
        }
        RtOp::WindowWake => {
            win::wake(a);
            0
        }
        RtOp::WindowTextInput => {
            win::set_text_input(a, b != 0);
            0
        }
        // `b` is the list (owned) of `x`, `y`, width and height.
        RtOp::WindowCaret => {
            let all: Vec<f64> = (crate::heap::slots(b).iter())
                .map(|s| f64::from_bits(*s))
                .collect();
            release(b);
            let part = |k: usize| all.get(k).copied().unwrap_or(0.0);
            win::set_caret(a, [part(0), part(1), part(2), part(3)]);
            0
        }
        // `b` the pixels and `c` the width and height, both lists
        // (owned): shown with no GPU (spec 14.22.5).
        RtOp::WindowPresent => {
            let pixels = crate::rt_bytes::list_bytes(b);
            release(b);
            let size = ints(c);
            let side = |k: usize| size.get(k).copied().unwrap_or(0);
            match win::present(a, &pixels, side(0), side(1)) {
                Ok(()) => 0,
                Err(win::PresentError::Misuse(why)) => crate::rt::panic_with(&why, line),
                Err(win::PresentError::Unavailable(why)) => fail(&why),
            }
        }
        // `b` the files and `c` the text, both owned: dragged out to
        // another program, waited for (spec 14.22.7).
        RtOp::WindowDragOut => {
            let files = crate::rt_net::texts_of(b);
            release(b);
            let text = str_of(c);
            release(c);
            win::drag_out(a, &files, &text)
        }
        // `b` the numbers and `c` the names and values of the nodes,
        // both owned: window `a`'s accessibility tree (spec 14.22.8).
        RtOp::WindowAccess => {
            let numbers: Vec<f64> = (crate::heap::slots(b).iter())
                .map(|s| f64::from_bits(*s))
                .collect();
            release(b);
            let texts = crate::rt_net::texts_of(c);
            release(c);
            match win::set_access(a, &numbers, &texts) {
                Ok(()) => 0,
                Err(why) => {
                    crate::rt::panic_with(&format!("a broken accessibility tree: {why}"), line)
                }
            }
        }
        RtOp::WindowAccessNumbers => {
            let numbers = win::access_numbers(a).iter().map(|f| f.to_bits()).collect();
            alloc_slots(type_of(code), 0, numbers)
        }
        RtOp::WindowAccessTexts => {
            let t = item(code);
            let texts = (win::access_texts(a).into_iter())
                .map(|s| new_str(s, t) as u64)
                .collect();
            alloc_slots(type_of(code), 0, texts)
        }
        // `b` the menu's texts and `c` its place, `[]` for the bar, both
        // owned (spec 14.22.9).
        RtOp::WindowMenu => {
            let texts = crate::rt_net::texts_of(b);
            release(b);
            let at: Vec<f64> = (crate::heap::slots(c).iter())
                .map(|s| f64::from_bits(*s))
                .collect();
            release(c);
            let place = (at.len() == 2).then(|| (at[0], at[1]));
            match win::menu(a, &texts, place) {
                Ok(()) => 0,
                Err(why) => fail(&why),
            }
        }
        _ => {
            win::close(a);
            0
        }
    }
});
