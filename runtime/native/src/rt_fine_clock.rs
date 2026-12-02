// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `time.monotonic_ns` in native programs (spec 14.4): read from the
//! CPU's time-stamp counter where it runs at a steady rate, a few
//! nanoseconds a read in true nanoseconds, and from the system's clock
//! (`runtime/core`'s `fine_clock`) everywhere else. The system's clock
//! costs about 30 ns a read, and on Windows moves in steps of 100 ns.
//!
//! It never goes back. A CPU that says its counter is invariant (CPUID
//! 0x80000007, EDX bit 8) runs it at one rate in every power state, and
//! keeps it in step across its cores, which start it together: the
//! reason Windows and Linux build their own clocks on it. Without that
//! bit, or on another kind of CPU, the system's clock is read instead.

/// Nanoseconds since an unspecified start; never goes back.
pub fn monotonic_ns() -> i64 {
    #[cfg(target_arch = "x86_64")]
    {
        if let Some(scale) = tsc::scale() {
            return scale.ns(tsc::ticks());
        }
    }
    kavach_runtime_core::fine_clock::monotonic_ns()
}

/// Spins until `monotonic_ns` reaches `end`, giving way to other
/// threads: the end of `time.sleep_ns`, on the clock that times it.
pub fn spin_until(end: i64) {
    while monotonic_ns() < end {
        std::hint::spin_loop();
        std::thread::yield_now();
    }
}

#[cfg(target_arch = "x86_64")]
mod tsc {
    use std::arch::x86_64::{__cpuid, _rdtsc};
    use std::sync::OnceLock;
    use std::time::{Duration, Instant};

    /// How counts of the time-stamp counter become nanoseconds.
    pub(super) struct Scale {
        /// The count when the clock started.
        pub(super) base: u64,
        /// Nanoseconds a count lasts.
        pub(super) ns_per_tick: f64,
    }

    impl Scale {
        /// Nanoseconds since `base`. A count a little behind `base` (read on
        /// another core) is 0; the steps to nanoseconds never go back, since
        /// each keeps the order of what it is given.
        pub(super) fn ns(&self, ticks: u64) -> i64 {
            (ticks.saturating_sub(self.base) as f64 * self.ns_per_tick) as i64
        }
    }

    /// The scale, measured on the first read; `None` when the counter
    /// can't be trusted.
    pub(super) fn scale() -> Option<&'static Scale> {
        static SCALE: OnceLock<Option<Scale>> = OnceLock::new();
        SCALE.get_or_init(measure).as_ref()
    }

    pub(super) fn ticks() -> u64 {
        // SAFETY: every x86-64 CPU has `rdtsc`, which only reads the
        // counter.
        unsafe { _rdtsc() }
    }

    /// Whether the CPU says its counter is invariant; leaf 0x80000007 is
    /// asked only when leaf 0x80000000 says it exists.
    fn steady() -> bool {
        let top = __cpuid(0x8000_0000).eax;
        top >= 0x8000_0007 && __cpuid(0x8000_0007).edx & (1 << 8) != 0
    }

    /// The counter's rate, against the system's clock over 10 ms: a
    /// rate the clock's steps of 100 ns change by at most 0.001%. A rate
    /// outside 100 MHz to 10 GHz means something is wrong, and the
    /// system's clock is read instead.
    fn measure() -> Option<Scale> {
        if !steady() {
            return None;
        }
        let (t0, i0) = (ticks(), Instant::now());
        std::thread::sleep(Duration::from_millis(10));
        let (t1, i1) = (ticks(), Instant::now());
        let ns = i1.duration_since(i0).as_nanos() as f64;
        let ns_per_tick = ns / t1.saturating_sub(t0).max(1) as f64;
        (0.1..=10.0).contains(&ns_per_tick).then_some(Scale {
            base: t1,
            ns_per_tick,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_never_goes_back_and_counts_real_time() {
        let mut last = monotonic_ns();
        for _ in 0..100_000 {
            let now = monotonic_ns();
            assert!(now >= last, "{now} < {last}");
            last = now;
        }
        let start = std::time::Instant::now();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let real = start.elapsed().as_nanos() as i64;
        let counted = monotonic_ns() - last;
        assert!((counted - real).abs() < 2_000_000, "{counted} vs {real}");
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn a_count_behind_the_start_is_zero() {
        let scale = tsc::Scale {
            base: 1_000,
            ns_per_tick: 0.5,
        };
        assert_eq!(scale.ns(900), 0);
        assert_eq!(scale.ns(3_000), 1_000);
    }
}
