// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Clock` fake in a native test (spec 11.2): given with `with Clock
//! = fake`, or from a `time.freeze` on (14.4), the interpreter's clock
//! from `kavach_runtime_core::fake_clock`, which sleeping moves on at once.

use kavach_kir::RtOp;
use kavach_runtime_core::fake_clock::Clock;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The `Clock` fake (spec 11.5), when `kavach test` gives this native
/// test one or it froze the clock (`time.freeze`, 14.4): the
/// interpreter's clock, from `kavach_runtime_core`.
fn clock() -> MutexGuard<'static, Option<Clock>> {
    static CLOCK: OnceLock<Mutex<Option<Clock>>> = OnceLock::new();
    let clock =
        CLOCK.get_or_init(|| Mutex::new(crate::rt_std::faking("Clock").then(Clock::default)));
    clock.lock().unwrap_or_else(|e| e.into_inner())
}

/// The machine's zone on a fake clock, given or frozen; `None` on the
/// real one.
pub(crate) fn zone() -> Option<String> {
    clock().as_ref().map(|c| c.zone().to_string())
}

/// `time.freeze(ms, zone:)` (spec 14.4): from now on the clock is fake,
/// its wall clock at `ms` and the machine in the zone named `zone`
/// (owned), as the interpreter's frozen clock is.
fn freeze(ms: i64, zone: i64) {
    let name = crate::heap::str_of(zone);
    crate::heap::release(zone);
    clock().get_or_insert_with(Clock::default).freeze(ms, &name);
}

/// A clock op on the fake clock: sleeping moves it on at once.
pub(crate) fn time_op(op: RtOp, a: i64, b: i64) -> Option<i64> {
    let time = matches!(
        op,
        RtOp::TimeNowMs
            | RtOp::TimeMonotonicMs
            | RtOp::TimeMonotonicNs
            | RtOp::TimeSleepNs
            | RtOp::TimeSleepMs
    );
    if op == RtOp::TimeFreeze {
        freeze(a, b);
        return Some(0);
    }
    if !time {
        return None;
    }
    let mut guard = clock();
    let clock = guard.as_mut()?;
    Some(match op {
        RtOp::TimeNowMs => clock.now_ms(),
        RtOp::TimeMonotonicMs => clock.monotonic_ms(),
        RtOp::TimeMonotonicNs => clock.monotonic_ns(),
        RtOp::TimeSleepNs => {
            clock.sleep_ns(a);
            0
        }
        _ => {
            clock.sleep_ms(a);
            0
        }
    })
}

/// A round of `time.every_ms` on the fake clock: it moves on to
/// monotonic time `ms` at once, and gives the time then. `None` on the
/// real clock.
pub(crate) fn wait_until(ms: i64) -> Option<i64> {
    let mut guard = clock();
    let clock = guard.as_mut()?;
    let left = ms.saturating_sub(clock.monotonic_ms());
    clock.sleep_ms(left);
    Some(clock.monotonic_ms())
}
