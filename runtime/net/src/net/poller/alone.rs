// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Waiting without the scheduler: a thread waits for one event itself.

use super::idle::{idle_unless, interrupt_on};
use super::{Ready, Waits, Want};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Without tasks: the program's only thread waits for `r`'s next event
/// after `seen`, or until `at`: on the queue itself, or asleep until the
/// other thread wakes it.
pub fn wait_alone(r: &dyn Ready, want: Want, seen: u64, at: Option<Instant>) {
    let ready = Arc::new(AtomicBool::new(false));
    let (flag, thread) = (Arc::clone(&ready), std::thread::current());
    // Several threads may wait alone on one queue (the model call's
    // helpers). The one on the queue may take another's event: then it
    // ends the other's wait on the queue too, and the other sees `ready`
    // once the queue is its own (`idle_unless`).
    let (queue, on_queue) = (
        kavach_runtime_core::tasks::this_worker(),
        r.waits() == Waits::OnQueue,
    );
    let wake = Box::new(move || {
        flag.store(true, Ordering::Release);
        thread.unpark();
        if on_queue {
            interrupt_on(queue);
        }
    });
    if !r.on_event_for(seen, want, wake) {
        return;
    }
    while !ready.load(Ordering::Acquire) {
        let left = at.map(|at| at.saturating_duration_since(Instant::now()));
        match (left, r.waits()) {
            (Some(Duration::ZERO), _) => return,
            (_, Waits::OnQueue) => idle_unless(queue, left, Some(&ready)),
            (Some(left), _) => std::thread::park_timeout(left),
            (None, _) => std::thread::park(),
        }
    }
}
