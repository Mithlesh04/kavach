// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The `Clock` fake of `kavach test` (spec 11.5): it starts at
//! 2026-01-01 00:00 UTC, and sleeping moves it on at once instead of
//! waiting. One clock for the interpreter and native code, so a test
//! reads the same times in both.

/// 2026-01-01 00:00 UTC, when every fake clock starts.
pub const START_MS: i64 = 1_767_225_600_000;

/// A fake clock: the wall clock's and the monotonic clock's
/// milliseconds, moved on together by sleeping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    now_ms: i64,
    mono_ms: i64,
}

impl Default for Clock {
    fn default() -> Clock {
        Clock {
            now_ms: START_MS,
            mono_ms: 0,
        }
    }
}

impl Clock {
    /// Milliseconds since 1970, as `time.now_ms()` gives them.
    pub fn now_ms(&self) -> i64 {
        self.now_ms
    }

    /// Milliseconds since the test began, as `time.monotonic_ms()`.
    pub fn monotonic_ms(&self) -> i64 {
        self.mono_ms
    }

    /// The clock counts milliseconds: `monotonic_ns` is them as
    /// nanoseconds.
    pub fn monotonic_ns(&self) -> i64 {
        self.mono_ms.saturating_mul(1_000_000)
    }

    /// Sleeping `ms` moves both clocks on at once.
    pub fn sleep_ms(&mut self, ms: i64) {
        let ms = ms.max(0);
        self.now_ms = self.now_ms.saturating_add(ms);
        self.mono_ms = self.mono_ms.saturating_add(ms);
    }

    /// Sleeping `ns` moves the clock on by whole milliseconds, rounded
    /// up, so a wait it times is never short.
    pub fn sleep_ns(&mut self, ns: i64) {
        self.sleep_ms(whole_ms(ns));
    }

    /// `time.freeze(ms)` (spec 14.4): sets the wall clock only, as a
    /// person changing the machine's clock would.
    pub fn freeze(&mut self, ms: i64) {
        self.now_ms = ms;
    }
}

/// `ns` nanoseconds as whole milliseconds, rounded up.
pub fn whole_ms(ns: i64) -> i64 {
    ns.max(0).saturating_add(999_999) / 1_000_000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeping_moves_both_clocks_at_once() {
        let mut c = Clock::default();
        assert_eq!((c.now_ms(), c.monotonic_ms()), (START_MS, 0));
        c.sleep_ms(1_500);
        c.sleep_ms(-7);
        c.sleep_ns(1);
        assert_eq!((c.now_ms(), c.monotonic_ms()), (START_MS + 1_501, 1_501));
        assert_eq!(c.monotonic_ns(), 1_501_000_000);
        c.freeze(5);
        assert_eq!((c.now_ms(), c.monotonic_ms()), (5, 1_501));
    }
}
