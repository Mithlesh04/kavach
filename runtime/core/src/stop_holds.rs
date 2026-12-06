// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Holds on a program's stop (spec 5.8, decision 0088), for the
//! interpreter and native code alike. While a hold is kept, the first
//! stop signal doesn't end the program: the signal's thread marks the
//! stop as asked and waits, until every hold is let go of or the longest
//! grace has passed, before the program ends with the signal's code.
//! A hold may name more signals that stop the program (`also`, spec 5.8):
//! `SIGUSR1` and `SIGUSR2`, which otherwise end it at once.

use std::sync::atomic::{AtomicI32, AtomicU8, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// The holds kept: each one's number and grace, in milliseconds.
static HOLDS: Mutex<Vec<(u64, u64)>> = Mutex::new(Vec::new());
static NEXT: AtomicU64 = AtomicU64::new(1);
/// The exit code of the stop asked for; 0 while none has been.
static ASKED: AtomicI32 = AtomicI32::new(0);
/// The named signals that stop the program, one bit each: 1 `SIGUSR1`,
/// 2 `SIGUSR2`.
static NAMED: AtomicU8 = AtomicU8::new(0);

fn holds() -> MutexGuard<'static, Vec<(u64, u64)>> {
    HOLDS.lock().unwrap_or_else(|e| e.into_inner())
}

/// A new hold with `grace_ms` to finish in: its number.
pub fn hold(grace_ms: i64) -> i64 {
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    holds().push((id, grace_ms.max(0) as u64));
    id as i64
}

/// Lets go of hold `id`.
pub fn done(id: i64) {
    holds().retain(|(h, _)| *h != id as u64);
}

/// Signal `which` (1 `SIGUSR1`, 2 `SIGUSR2`) stops the program from now
/// on; other numbers are ignored.
pub fn stop_on(which: i64) {
    if matches!(which, 1 | 2) {
        NAMED.fetch_or(1 << (which - 1), Ordering::SeqCst);
    }
}

/// Whether a hold named signal `which` (1 `SIGUSR1`, 2 `SIGUSR2`).
pub fn stops_on(which: i64) -> bool {
    matches!(which, 1 | 2) && NAMED.load(Ordering::SeqCst) & (1 << (which - 1)) != 0
}

/// Whether a stop has been asked for.
pub fn asked() -> bool {
    ASKED.load(Ordering::SeqCst) != 0
}

/// The exit code of the stop asked for, if one was.
pub fn asked_code() -> Option<i32> {
    match ASKED.load(Ordering::SeqCst) {
        0 => None,
        code => Some(code),
    }
}

/// A stop signal with exit `code` came: marks it asked, then waits while
/// any hold is kept, at most the longest grace. Called on the signal's
/// own thread, before the program ends.
pub fn let_holders_finish(code: i32) {
    ASKED.store(code, Ordering::SeqCst);
    let longest = holds().iter().map(|(_, g)| *g).max().unwrap_or(0);
    let until = Instant::now() + Duration::from_millis(longest);
    while !holds().is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holders_finish_or_their_grace_runs_out() {
        let id = hold(5_000);
        let waiter = std::thread::spawn(|| {
            let start = Instant::now();
            let_holders_finish(143);
            start.elapsed()
        });
        while !asked() {
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(asked_code(), Some(143));
        done(id);
        let waited = waiter.join().unwrap();
        assert!(waited < Duration::from_millis(4_000), "{waited:?}");
        // No hold left: nothing to wait for.
        let start = Instant::now();
        let_holders_finish(130);
        assert!(start.elapsed() < Duration::from_millis(500));
        // A hold never let go of waits only its grace.
        let _stuck = hold(50);
        let start = Instant::now();
        let_holders_finish(130);
        assert!(start.elapsed() >= Duration::from_millis(50));
    }

    #[test]
    fn a_named_signal_stops_and_only_it() {
        assert!(!stops_on(2));
        stop_on(2);
        stop_on(7);
        assert!(stops_on(2));
        assert!(!stops_on(1));
        assert!(!stops_on(7));
    }
}
