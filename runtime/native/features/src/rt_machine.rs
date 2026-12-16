// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.system` in native code (spec 14.25, decision 0110): the machine's
//! facts from `kavach_runtime_process::machine`, and its GPUs from
//! `kavach_runtime_gpu`, as the interpreter gives them
//! (`compiler/interp/src/std_process.rs`), and the machine's changes
//! from `kavach_runtime_process::events`, keeping the screen awake
//! (`app.keep_awake`, spec 14.30), notifications (`app.notify`), tray
//! icons (`app.tray`) and a thread's priority (`tasks.set_priority`,
//! spec 9.9). An entry of its own, so only a program that asks links it
//! (decision 0024).

use crate::heap::{alloc_slots, new_str, shape};
use crate::rt::type_of;
use kavach_kir::{RtOp, Shape, Type};
use kavach_runtime_process::events::{self, Change};
use kavach_runtime_process::{machine, tray};

/// Listener `id`'s next change on the machine, waiting for one while
/// other tasks run; `None` once it is closed, or the task is cancelled.
fn next_change(id: i64, line: i32) -> Option<Change> {
    loop {
        let seen = events::count(id);
        if let Some(c) = events::next(id) {
            return Some(c);
        }
        if !events::is_open(id) || crate::rt_tasks::cancelling() {
            return None;
        }
        let me = crate::rt_tasks::me();
        let waited = crate::rt_tasks::wait_outside(None, line, |wake| {
            events::on_event(
                id,
                seen,
                Box::new(move || {
                    wake();
                    kavach_runtime_core::tasks::interrupt_queue_of(me);
                }),
            )
        });
        if !waited {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}

/// Tray `id`'s next click, waiting for one while other tasks run;
/// `None` once it is gone, or the task is cancelled.
fn next_click(id: i64, line: i32) -> Option<tray::Click> {
    loop {
        let seen = tray::count(id);
        if let Some(c) = tray::next(id) {
            return Some(c);
        }
        if !tray::is_open(id) || crate::rt_tasks::cancelling() {
            return None;
        }
        let me = crate::rt_tasks::me();
        let waited = crate::rt_tasks::wait_outside(None, line, |wake| {
            let wake = Box::new(move || {
                wake();
                kavach_runtime_core::tasks::interrupt_queue_of(me);
            });
            tray::on_event(id, seen, wake)
        });
        if !waited {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
}

crate::rt_data::entry!(kv_rt_machine, |op, a, b, c, code, line| {
    match op {
        // The zone on a fake or frozen clock, and the languages, region and the
        // system's fonts under a fake `System`, are the fakes' (spec 14.4,
        // 14.30, 14.31.2, 11.5).
        RtOp::MachineText => {
            let fake = match a {
                6 => crate::rt_fake_clock::clock_faked(),
                7..=10 => crate::rt_std::faking("System"),
                _ => false,
            };
            let text = match fake {
                true => kavach_runtime_process::locale::faked(a).to_string(),
                false => machine::text(a),
            };
            new_str(text, type_of(code))
        }
        RtOp::MachineNumber => machine::number(a),
        RtOp::MachineAct => {
            let text = crate::heap::str_of(b);
            crate::heap::release(b);
            new_str(
                kavach_runtime_process::acts::act(a, &text, c),
                type_of(code),
            )
        }
        RtOp::MachineEventsOpen => events::open(),
        RtOp::MachineEventsNext => {
            let item = match shape(type_of(code)) {
                Shape::List(t) => *t,
                _ => Type::I64,
            };
            let row = next_change(a, line).map(|c| c.row());
            let slots = (row.into_iter().flatten())
                .map(|s| new_str(s, item) as u64)
                .collect();
            alloc_slots(type_of(code), 0, slots)
        }
        RtOp::MachineEventsClose => {
            events::close(a);
            0
        }
        // Keeping the screen awake while `a` is 1 (spec 14.30); nothing
        // under `kavach test`'s fake `Window` (11.5).
        RtOp::MachineKeepAwake => {
            if !crate::rt_std::faking("Window") {
                kavach_runtime_process::awake::keep(a != 0);
            }
            0
        }
        // The calling thread's priority, `a` 0 to 2 (spec 9.9): a request
        // the system may refuse.
        RtOp::MachineThreadPriority => {
            kavach_runtime_process::priority::set_this_thread(a);
            0
        }
        // Title `a` and text `b` (owned) shown among the system's
        // notifications (spec 14.30); none under `kavach test`'s fake
        // `Window` (11.5), which succeeds.
        RtOp::MachineNotify => {
            let (title, text) = (crate::heap::str_of(a), crate::heap::str_of(b));
            crate::heap::release(a);
            crate::heap::release(b);
            let shown = match crate::rt_std::faking("Window") {
                true => Ok(()),
                false => kavach_runtime_process::notify::show(&title, &text),
            };
            shown.map_or_else(|why| crate::rt_app::fail(&why), |()| 0)
        }
        // A tray icon `a` pixels across, its RGBA bytes `b` and tooltip
        // `c` (both owned), shown (spec 14.30); under `kavach test`'s
        // fake `Window` (11.5) none is shown, and it hears only the clicks
        // the test scripted.
        RtOp::MachineTrayOpen => {
            let tip = crate::heap::str_of(c);
            crate::heap::release(c);
            let width = usize::try_from(a).unwrap_or(0);
            let opened = match crate::rt_std::faking("Window") {
                true => Ok(crate::rt_fake_window::tray_open()),
                false => crate::rt_bytes::with_bytes(b, |px| tray::open(width, px, &tip)),
            };
            crate::heap::release(b);
            opened.unwrap_or_else(|why| crate::rt_app::fail(&why))
        }
        // A fake tray hears the clicks the test scripted (spec 11.8).
        RtOp::MachineTrayNext if a < 0 => crate::rt_fake_window::tray_next(a),
        RtOp::MachineTrayNext => next_click(a, line).map_or(0, |c| c as i64),
        RtOp::MachineTrayClose => {
            tray::close(a);
            0
        }
        RtOp::MachineRows | RtOp::MachineCritical => {
            let item = match shape(type_of(code)) {
                Shape::List(t) => *t,
                _ => Type::I64,
            };
            // A critical kind only through its own op (`System.critical.read`).
            let critical = kavach_runtime_process::parts::CRITICAL.contains(&a);
            let rows = if critical == (op == RtOp::MachineCritical) {
                kavach_runtime_process::parts::rows(a)
            } else {
                Vec::new()
            };
            let slots = rows.into_iter().map(|s| new_str(s, item) as u64).collect();
            alloc_slots(type_of(code), 0, slots)
        }
        _ => {
            let item = match shape(type_of(code)) {
                Shape::List(t) => *t,
                _ => Type::I64,
            };
            let slots = (kavach_runtime_gpu::adapters().into_iter())
                .flatten()
                .map(|s| new_str(s, item) as u64)
                .collect();
            alloc_slots(type_of(code), 0, slots)
        }
    }
});
