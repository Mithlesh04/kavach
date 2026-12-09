// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chunked loops on all cores (decision 0031). `kv_par_for` runs a
//! compiler-made chunk function over `lo..hi` split across threads, and
//! returns 0 when every chunk ran clean. It returns 1 — "run the plain
//! loop yourself" — when the loop is small, one core is all there is,
//! `KAVACH_CORES=1` is set, or a chunk's check failed; the caller's
//! plain loop then keeps every panic at its exact round and line.
//!
//! A chunk function does nothing but arithmetic and loads and stores on
//! buffers the loop owns, so the threads share no reference counts, no
//! allocator and no runtime state. The compiler proves it before it makes
//! a chunk: `eligible` and `reduction` in `compiler/passes/src/par/analyze.rs`
//! take only bodies of arithmetic (`value_ok`), reads of lists the loop
//! doesn't write, and stores `out[i]` at the loop's own index (`store_ok`)
//! into lists the function made and never shared (`unshare`). So chunks
//! running at once over the same captures never change a capture's count
//! and write disjoint slots; every `SAFETY:` comment below on calling a
//! chunk rests on that check, as well as on the chunk's signature.

use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

#[cfg(test)]
mod tests;

/// Fewer rounds than this run serially: waking the pool costs more
/// than the work.
const MIN_ROUNDS: i64 = 1 << 16;

/// One core is all the program may use (`KAVACH_CORES=1`, spec 4.9).
fn serial() -> bool {
    kavach_runtime_core::cores() == 1
}

/// A loop the pool is running: the chunk function, its captures by
/// value (at most six, `compiler/passes/src/par/analyze.rs`), and how the
/// rounds are grabbed.
#[derive(Clone, Copy)]
struct Job {
    f: usize,
    caps: [i64; 6],
    n: usize,
    lo: i64,
    hi: i64,
    /// Rounds one grab takes.
    step: i64,
    /// A reduction (decision 0031): the chunk also gets its grab's
    /// slot number, `(a - lo) / step`, always under `SLOTS`.
    red: bool,
    /// How many workers may join the caller: `cores(n)` less one.
    helpers: i64,
}

struct State {
    job: Option<Job>,
    /// Counts the jobs, so a worker never reruns one it finished.
    stamp: u64,
}

/// The kept workers: loops come often and threads are not free, so the
/// workers start once and park between loops. One loop runs at a time;
/// a second caller waits its turn.
struct Pool {
    workers: usize,
    state: Mutex<State>,
    /// Wakes the workers for a new job.
    go: Condvar,
    /// Wakes the caller when the job's last worker leaves, and the next
    /// caller when the job slot clears.
    done: Condvar,
    /// Where the next grab starts.
    next: AtomicI64,
    /// How many workers are inside the current job.
    busy: AtomicI64,
    failed: AtomicBool,
}

fn pool() -> &'static Pool {
    static POOL: OnceLock<Pool> = OnceLock::new();
    static START: std::sync::Once = std::sync::Once::new();
    let p = POOL.get_or_init(|| Pool {
        workers: kavach_runtime_core::cores(),
        state: Mutex::new(State {
            job: None,
            stamp: 0,
        }),
        go: Condvar::new(),
        done: Condvar::new(),
        next: AtomicI64::new(0),
        busy: AtomicI64::new(0),
        failed: AtomicBool::new(false),
    });
    // Outside the init: a worker's first `pool()` call must not nest.
    START.call_once(|| {
        for _ in 0..p.workers {
            std::thread::spawn(work);
        }
    });
    p
}

/// One kept worker: waits for a job it hasn't run, helps until no
/// rounds are left, and tells the caller when it leaves.
fn work() {
    crate::rt_c_threads::mark_ours();
    let p = pool();
    let mut seen = 0;
    loop {
        let job = {
            let mut state = p.state.lock().unwrap();
            loop {
                if state.stamp != seen
                    && let Some(job) = state.job
                {
                    seen = state.stamp;
                    // `on cores(n)`: the loop has all the workers it may.
                    if p.busy.load(Ordering::Acquire) >= job.helpers {
                        continue;
                    }
                    // Committed under the lock: once the caller
                    // clears the job, no worker can still join it.
                    p.busy.fetch_add(1, Ordering::AcqRel);
                    break job;
                }
                state = p.go.wait(state).unwrap();
            }
        };
        run_shares(p, &job, false);
        // Leaving under the lock too, so the caller's check and this
        // wakeup can't miss each other.
        let _state = p.state.lock().unwrap();
        p.busy.fetch_sub(1, Ordering::AcqRel);
        p.done.notify_all();
    }
}

/// Loops being run now, by the pool or alone, on every thread.
static RUNNING: AtomicUsize = AtomicUsize::new(0);

/// Counts a loop in `RUNNING` while it lives.
struct Running;

impl Running {
    /// Counts this loop; also gives how many others run now.
    fn start() -> (Running, usize) {
        (Running, RUNNING.fetch_add(1, Ordering::AcqRel))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Grabs and runs ranges of `job` until the loop is used up. A worker
/// (not the loop's `owner`) stops grabbing while other loops run too:
/// tasks that each run one (`parallel_map`'s) keep the cores busy
/// already, and helping one of them would take a core from another.
fn run_shares(p: &Pool, job: &Job, owner: bool) {
    loop {
        if !owner && RUNNING.load(Ordering::Acquire) > 1 {
            return;
        }
        let a = p.next.fetch_add(job.step, Ordering::Relaxed);
        if a >= job.hi {
            return;
        }
        let b = (a + job.step).min(job.hi);
        let caps = &job.caps[..job.n];
        let bad = if job.red {
            let k = (a - job.lo) / job.step;
            call_red(job.f as *const u8, a, b, k, caps)
        } else {
            call(job.f as *const u8, a, b, caps)
        };
        if bad != 0 {
            p.failed.store(true, Ordering::Relaxed);
        }
    }
}

/// How many grabs a loop can have: the slot lists of a reduction hold
/// this many partial sums.
pub const SLOTS: i64 = 256;

///
/// # Safety
/// `f` is the chunk function the compiler built for this call site, which
/// takes `lo`, `hi` and the `n` captures as plain arguments, and `caps`
/// points to those `n` capture slots, alive across the call.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_par_for(
    lo: i64,
    hi: i64,
    f: *const u8,
    caps: *const i64,
    n: i64,
    cores: i64,
) -> i64 {
    // SAFETY: the caller's promise above.
    unsafe { fan_out(lo, hi, f, caps, n, cores, false, 1) }
}

/// A loop over a grid's rows (`ParForRows`): like `kv_par_for`, with each
/// round a row of `width` items, so few long rows are spread too.
///
/// # Safety
/// `f` is the chunk function the compiler built for this call site, which
/// takes `lo`, `hi` and the `n` captures as plain arguments, and `caps`
/// points to those `n` capture slots, alive across the call.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_par_for_rows(
    lo: i64,
    hi: i64,
    f: *const u8,
    caps: *const i64,
    n: i64,
    cores: i64,
    width: i64,
) -> i64 {
    // SAFETY: the caller's promise above.
    unsafe { fan_out(lo, hi, f, caps, n, cores, false, width.max(1)) }
}

/// `on cores(n)`, `on threads(n)` (spec 4.9): a count under 1 panics.
pub fn check_count(n: i64, threads: bool, line: i32) -> i64 {
    if n < 1 {
        let what = if threads { "thread" } else { "core" };
        crate::rt::panic_with(
            &format!("a loop runs on at least one {what}, but the count is {n} (spec 4.9)"),
            line,
        );
    }
    0
}

/// A reduction: like `kv_par_for`, and each grab's chunk call also gets
/// its slot number. The last three captures are the slot lists for the
/// partial sums and the prefix bounds, zeroed here first, so slots no
/// grab wrote read as "no rounds ran".
///
/// # Safety
/// `f` is the chunk function the compiler built for this call site, which
/// takes `lo`, `hi`, the slot number and the `n` captures as plain arguments, and `caps`
/// points to those `n` capture slots, alive across the call.
#[unsafe(no_mangle)]
pub unsafe extern "C-unwind" fn kv_par_for_red(
    lo: i64,
    hi: i64,
    f: *const u8,
    caps: *const i64,
    n: i64,
    cores: i64,
) -> i64 {
    if n < 3 {
        return 1;
    }
    for back in 1..=3 {
        // SAFETY: the compiler passes `n` capture slots next to each
        // other on the caller's stack; the last three hold the lists.
        let list = unsafe { *caps.add((n - back) as usize) };
        let slots = crate::heap::slots_mut(list);
        if slots.len() < SLOTS as usize {
            return 1;
        }
        slots[..SLOTS as usize].fill(0);
    }
    // SAFETY: the caller's promise above.
    unsafe { fan_out(lo, hi, f, caps, n, cores, true, 1) }
}

/// Runs the loop on at most `cores` cores (0: all the program may use).
/// Each round does `weight` rounds' work: a grid's row.
///
/// # Safety
/// As for `kv_par_for` (`kv_par_for_red` when `red`).
#[expect(clippy::too_many_arguments, reason = "the generated code's calls")]
unsafe fn fan_out(
    lo: i64,
    hi: i64,
    f: *const u8,
    caps: *const i64,
    n: i64,
    cores: i64,
    red: bool,
    weight: i64,
) -> i64 {
    if hi.saturating_sub(lo).saturating_mul(weight) < MIN_ROUNDS || n > 6 || serial() {
        return 1;
    }
    let p = pool();
    // More cores asked than the program may use: all it may (spec 4.9),
    // under the `on cores(n)` around the value being worked out.
    let all = p.workers.min(kavach_runtime_core::cores());
    let workers = match cores {
        1.. => all.min(cores as usize),
        _ => all,
    };
    if workers < 2 {
        return 1;
    }
    let mut slots = [0i64; 6];
    for (k, slot) in slots.iter_mut().take(n as usize).enumerate() {
        // SAFETY: the compiler passes `n` capture slots next to each
        // other on the caller's stack, alive across this call.
        *slot = unsafe { *caps.add(k) };
    }
    let (_running, others) = Running::start();
    if others > 0 {
        // The other loops' threads are busy: this one runs alone.
        return alone(f, lo, hi, &slots[..n as usize], red);
    }
    let step = ((hi - lo) / (workers as i64 * 4))
        .max(4096 / weight)
        .max((hi - lo).div_euclid(SLOTS) + 1);
    {
        let mut state = p.state.lock().unwrap();
        // One loop at a time. A loop that finds the pool busy (tasks
        // that each run one, as `parallel_map`'s do) runs on its own
        // thread, which is free, instead of waiting for the pool.
        if state.job.is_some() {
            return alone(f, lo, hi, &slots[..n as usize], red);
        }
        p.next.store(lo, Ordering::Relaxed);
        p.failed.store(false, Ordering::Relaxed);
        state.job = Some(Job {
            f: f as usize,
            caps: slots,
            n: n as usize,
            lo,
            hi,
            step,
            red,
            helpers: workers as i64 - 1,
        });
        state.stamp += 1;
        p.go.notify_all();
    }
    // This thread helps too; the rounds are gone when it comes back.
    run_shares(
        p,
        &Job {
            f: f as usize,
            caps: slots,
            n: n as usize,
            lo,
            hi,
            step,
            red,
            helpers: workers as i64 - 1,
        },
        true,
    );
    let mut state = p.state.lock().unwrap();
    while p.busy.load(Ordering::Acquire) > 0 {
        state = p.done.wait(state).unwrap();
    }
    state.job = None;
    p.done.notify_all();
    drop(state);
    p.failed.load(Ordering::Relaxed) as i64
}

/// Runs the whole loop on this thread, in one share (slot 0 for a
/// reduction): 0 when it ran clean, 1 when the plain loop must run.
fn alone(f: *const u8, lo: i64, hi: i64, caps: &[i64], red: bool) -> i64 {
    let bad = if red {
        call_red(f, lo, hi, 0, caps)
    } else {
        call(f, lo, hi, caps)
    };
    i64::from(bad != 0)
}

/// Calls a reduction chunk: its slot number, then the captures. Several
/// threads call it at once with the same captures (see the top of this
/// file for why that is sound), each with its own slot.
fn call_red(f: *const u8, lo: i64, hi: i64, k: i64, caps: &[i64]) -> i64 {
    // SAFETY: `f` is the chunk function the compiler built for this
    // very call site, taking `lo`, `hi`, the slot and these captures.
    unsafe {
        use std::mem::transmute as t;
        type P = *const u8;
        match *caps {
            [] => t::<P, extern "C-unwind" fn(i64, i64, i64) -> i64>(f)(lo, hi, k),
            [a] => t::<P, extern "C-unwind" fn(i64, i64, i64, i64) -> i64>(f)(lo, hi, k, a),
            [a, b] => {
                t::<P, extern "C-unwind" fn(i64, i64, i64, i64, i64) -> i64>(f)(lo, hi, k, a, b)
            }
            [a, b, c] => t::<P, extern "C-unwind" fn(i64, i64, i64, i64, i64, i64) -> i64>(f)(
                lo, hi, k, a, b, c,
            ),
            [a, b, c, d] => t::<P, extern "C-unwind" fn(i64, i64, i64, i64, i64, i64, i64) -> i64>(
                f,
            )(lo, hi, k, a, b, c, d),
            [a, b, c, d, e] => t::<
                P,
                extern "C-unwind" fn(i64, i64, i64, i64, i64, i64, i64, i64) -> i64,
            >(f)(lo, hi, k, a, b, c, d, e),
            [a, b, c, d, e, g] => t::<
                P,
                extern "C-unwind" fn(i64, i64, i64, i64, i64, i64, i64, i64, i64) -> i64,
            >(f)(lo, hi, k, a, b, c, d, e, g),
            _ => 1,
        }
    }
}

/// Calls the chunk with its captures spread as plain arguments. Several
/// threads call it at once with the same captures, over disjoint rounds
/// (see the top of this file for why that is sound).
fn call(f: *const u8, lo: i64, hi: i64, caps: &[i64]) -> i64 {
    // SAFETY: `f` is the chunk function the compiler built for this
    // very call site, taking `lo`, `hi` and exactly these captures.
    unsafe {
        use std::mem::transmute as t;
        type P = *const u8;
        match *caps {
            [] => t::<P, extern "C-unwind" fn(i64, i64) -> i64>(f)(lo, hi),
            [a] => t::<P, extern "C-unwind" fn(i64, i64, i64) -> i64>(f)(lo, hi, a),
            [a, b] => t::<P, extern "C-unwind" fn(i64, i64, i64, i64) -> i64>(f)(lo, hi, a, b),
            [a, b, c] => {
                t::<P, extern "C-unwind" fn(i64, i64, i64, i64, i64) -> i64>(f)(lo, hi, a, b, c)
            }
            [a, b, c, d] => t::<P, extern "C-unwind" fn(i64, i64, i64, i64, i64, i64) -> i64>(f)(
                lo, hi, a, b, c, d,
            ),
            [a, b, c, d, e] => {
                t::<P, extern "C-unwind" fn(i64, i64, i64, i64, i64, i64, i64) -> i64>(f)(
                    lo, hi, a, b, c, d, e,
                )
            }
            [a, b, c, d, e, g] => t::<
                P,
                extern "C-unwind" fn(i64, i64, i64, i64, i64, i64, i64, i64) -> i64,
            >(f)(lo, hi, a, b, c, d, e, g),
            _ => 1,
        }
    }
}
