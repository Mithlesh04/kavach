// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where work runs (spec 4.9, decision 0126): how many cores a program
//! and the value being worked out may use, where its GPU work goes, and
//! how many `on threads` rounds run at once.

/// How many cores this program may use now (spec 4.9, decision 0126):
/// `program_cores`, capped by an `on cores(n)` around the value being
/// worked out.
pub fn cores() -> usize {
    let all = program_cores();
    match place().0 {
        0 => all,
        n => n.min(all),
    }
}

/// The panic of `on cores(n) x` with a count under 1 (spec 4.9).
pub fn place_count_panic(n: i64) -> String {
    format!("work runs on at least one core, but the count is {n} (spec 4.9)")
}

/// Where GPU work goes (spec 4.9, 15.6): as the system or the settings
/// choose, on the CPU (`on cpu x`), or on device `n` (`on gpu(n) x`,
/// `gpu.on(d) { … }`, `xs.map(f, on: d)`), numbered as `system.gpus()`
/// lists them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuPlace {
    #[default]
    Any,
    Cpu,
    Device(usize),
}

/// Where the value being worked out runs (`on cores(n) x`, `on cpu x`,
/// `on gpu(n) x`, spec 4.9): its most cores (0: no cap) and where its GPU
/// work goes. The native runtime keeps it per task and sets this hook.
static PLACE: std::sync::OnceLock<fn() -> (usize, GpuPlace)> = std::sync::OnceLock::new();

/// Sets the hook `cores`, `gpu_mode` and `gpu_place` ask for the place.
pub fn set_place_hook(f: fn() -> (usize, GpuPlace)) {
    let _ = PLACE.set(f);
}

pub(crate) fn place() -> (usize, GpuPlace) {
    PLACE.get().map_or((0, GpuPlace::Any), |f| f())
}

/// The innermost GPU choice around the code running now (spec 15.6).
pub fn gpu_place() -> GpuPlace {
    place().1
}

/// How many cores this program may use (spec 4.9, decision 0126): the
/// machine's, as a container or CPU affinity allows, capped by
/// `KAVACH_CORES` (`[run] cores` in `kavach.toml`); `KAVACH_SERIAL` is
/// `KAVACH_CORES=1`. At least 1.
pub fn program_cores() -> usize {
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *CORES.get_or_init(|| {
        let machine = std::thread::available_parallelism().map_or(1, |n| n.get());
        let asked = std::env::var("KAVACH_CORES")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok());
        let asked = asked.or_else(|| std::env::var_os("KAVACH_SERIAL").map(|_| 1));
        let file = FILE_CORES.load(std::sync::atomic::Ordering::Relaxed);
        let asked = asked.or((file > 0).then_some(file));
        if let Some(note) = asked.and_then(|n| cap_note(n, machine))
            && std::env::var_os("KAVACH_PAR_LOG").is_some()
        {
            eprintln!("{note}");
        }
        asked.map_or(machine, |n| n.clamp(1, machine))
    })
}

/// What `KAVACH_PAR_LOG` prints when more cores are asked for than the
/// machine has (decision 0126), or `None`.
pub fn cap_note(asked: usize, machine: usize) -> Option<String> {
    (asked > machine).then(|| {
        format!("kavach: {asked} cores asked for, and this machine has {machine}: using {machine}")
    })
}

/// `[run] cores` in `kavach.toml` (spec 4.9), 0 when not set: the
/// program's start gives it, before anything asks `cores()`.
static FILE_CORES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The `on threads` rounds running now in all of a program's loops, and
/// the most `[run] threads` lets run at once (spec 4.9), 256 when not
/// set. A native program has one (`PROGRAM_ROUNDS`); the interpreter one
/// a run, as tests run many programs in one process.
pub struct RoundCount {
    most: std::sync::atomic::AtomicUsize,
    running: std::sync::atomic::AtomicUsize,
}

impl Default for RoundCount {
    fn default() -> Self {
        RoundCount::new()
    }
}

impl RoundCount {
    pub const fn new() -> Self {
        RoundCount {
            most: std::sync::atomic::AtomicUsize::new(256),
            running: std::sync::atomic::AtomicUsize::new(0),
        }
    }

    /// Sets `[run] threads`.
    pub fn set_most(&self, n: usize) {
        self.most
            .store(n.max(1), std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether as many rounds run as `[run] threads` allows.
    pub fn full(&self) -> bool {
        use std::sync::atomic::Ordering::Relaxed;
        self.running.load(Relaxed) >= self.most.load(Relaxed)
    }

    /// A round started (`1`) or was waited for (`-1`).
    pub fn add(&self, delta: i64) {
        use std::sync::atomic::Ordering::Relaxed;
        match delta {
            1 => self.running.fetch_add(1, Relaxed),
            _ => self.running.fetch_sub(1, Relaxed),
        };
    }
}

/// A native program's rounds.
pub static PROGRAM_ROUNDS: RoundCount = RoundCount::new();

/// Sets `[run] cores`; `KAVACH_CORES` at launch still wins.
pub fn set_file_cores(n: usize) {
    FILE_CORES.store(n, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    /// More cores asked for than the machine has gives a note; as many
    /// or fewer, none (decision 0126).
    #[test]
    fn a_cap_above_the_machine_is_noted() {
        assert_eq!(
            super::cap_note(11, 10).as_deref(),
            Some("kavach: 11 cores asked for, and this machine has 10: using 10")
        );
        assert_eq!(super::cap_note(10, 10), None);
        assert_eq!(super::cap_note(1, 10), None);
    }
}
