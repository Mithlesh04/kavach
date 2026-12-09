// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Coroutine stacks kept for the next task. Making a stack reserves its
//! address space and maps its first pages; freeing one unmaps them, which
//! on Windows stops every core running the program to flush its address
//! cache. A server spawning a task or two for each request paid that, and
//! a fault for each page its stack touched, many thousand times a second.
//! So a host keeps the stacks of ended tasks and gives them to new ones.
//! Only stacks that stayed shallow are kept, so a deep recursion's memory
//! goes back to the system when its task ends.
//!
//! A program that starts many tasks at once (a game loading its assets, a
//! server under a burst) made each a new stack and freed it again: about
//! 30–45 µs a task, against 1.5 µs for a kept one (benchmarks/tasks). So a
//! host keeps up to `KEPT`: never more than it had tasks at once, as a
//! stack comes back only from a task that ended, and each holds about
//! `SHALLOW` of memory at most.
//!
//! Looking at how deep a stack grew is a system call on Linux, which cost
//! about as much as the rest of a task's start and end together. A stack
//! grows only by the system mapping a page for it, about a microsecond
//! each, so a stack whose tasks ran less than `UNLOOKED` in all since it
//! was last looked at can't have grown by more than a few dozen pages: it
//! is kept without a look, and looked at once they have run longer.

use corosensei::stack::{DefaultStack, Stack};
use std::cell::RefCell;
use std::time::Duration;

/// How many stacks a host keeps at most.
const KEPT: usize = 4096;

/// How deep a kept stack may have grown: deeper, it is freed.
const SHALLOW: usize = 64 * 1024;

/// How long tasks may run on a kept stack before it is looked at again.
const UNLOOKED: Duration = Duration::from_micros(10);

thread_local! {
    /// This host's stacks of ended tasks, with how long tasks ran on
    /// each since it was last looked at.
    static SPARE: RefCell<Vec<(DefaultStack, Duration)>> = const { RefCell::new(Vec::new()) };
}

/// A stack for a new task: a kept one, or a new one of `size` bytes; with
/// how long tasks ran on it since it was last looked at.
pub(super) fn take(size: usize) -> Option<(DefaultStack, Duration)> {
    let kept = SPARE.with(|s| s.borrow_mut().pop());
    kept.or_else(|| {
        let stack = DefaultStack::new(size).ok().map(small_pages)?;
        Some((stack, Duration::ZERO))
    })
}

/// On Linux with transparent huge pages set to `always`, the first touch
/// of a stack's top could map a whole 2 MB page: each task would then
/// hold 2 MB, not the few KB it used, and a shallow stack would look deep.
/// Asks for small pages before the stack is used.
#[cfg(target_os = "linux")]
fn small_pages(stack: DefaultStack) -> DefaultStack {
    let low = stack.limit().get();
    let len = stack.base().get() - low;
    // SAFETY: `low..low + len` is the stack's own mapping, page-aligned
    // (corosensei maps it whole), and not in use yet; `madvise` only sets
    // how the kernel backs it. A failure leaves it as it was.
    #[allow(unsafe_code)]
    let _ = unsafe { libc::madvise(low as *mut _, len, libc::MADV_NOHUGEPAGE) };
    stack
}

#[cfg(not(target_os = "linux"))]
fn small_pages(stack: DefaultStack) -> DefaultStack {
    stack
}

/// The stack of a task that ended, on which tasks ran for `ran` since it
/// was last looked at: kept for the next one, or freed.
pub(super) fn give(stack: DefaultStack, mut ran: Duration) {
    if ran >= UNLOOKED {
        if !shallow(&stack) {
            return;
        }
        ran = Duration::ZERO;
    }
    SPARE.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() < KEPT {
            s.push((stack, ran));
        }
    });
}

/// How many stacks this host keeps now.
#[cfg(test)]
pub(super) fn kept() -> usize {
    SPARE.with(|s| s.borrow().len())
}

/// Whether `stack` never grew past `SHALLOW`: Windows notes how far down
/// its pages are mapped.
#[cfg(windows)]
fn shallow(stack: &DefaultStack) -> bool {
    let teb = stack.teb_fields();
    teb.StackBase.saturating_sub(teb.StackLimit) <= SHALLOW
}

/// Whether `stack` never grew past `SHALLOW`: its page that deep is not
/// in memory.
#[cfg(unix)]
fn shallow(stack: &DefaultStack) -> bool {
    let probe = stack.base().get() - SHALLOW;
    let mut resident = 0u8;
    // SAFETY: `probe` is page-aligned (the base and `SHALLOW` both are)
    // and inside the stack's mapping, which is far larger than `SHALLOW`;
    // `mincore` only reports on that one page into `resident`.
    #[allow(unsafe_code)]
    let looked = unsafe { libc::mincore(probe as *mut _, 1, (&raw mut resident).cast()) };
    looked == 0 && resident & 1 == 0
}

#[cfg(not(any(windows, unix)))]
fn shallow(_: &DefaultStack) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use corosensei::{Coroutine, CoroutineResult};

    /// Runs `depth` KB deep on a stack from `take`, then gives it back
    /// with the time it ran, or with `ran` when given.
    fn run(depth: usize, ran: Option<Duration>) {
        let (stack, before) = take(8 * 1024 * 1024).unwrap();
        let mut co = Coroutine::with_stack(stack, move |_: &corosensei::Yielder<(), ()>, ()| {
            fill(depth, &mut Vec::new());
        });
        let start = std::time::Instant::now();
        assert!(matches!(co.resume(()), CoroutineResult::Return(())));
        give(co.into_stack(), before + ran.unwrap_or(start.elapsed()));
    }

    /// Uses about `kb` KB of stack.
    #[inline(never)]
    fn fill(kb: usize, out: &mut Vec<u8>) {
        let page = [kb as u8; 1024];
        if kb > 0 {
            fill(kb - 1, out);
        }
        out.push(std::hint::black_box(&page)[0]);
    }

    #[test]
    fn shallow_stacks_are_kept_and_deep_ones_freed() {
        run(16, None);
        assert_eq!(kept(), 1);
        // Taken again, and given back.
        run(16, None);
        assert_eq!(kept(), 1);
        // Growing a megabyte maps 256 pages: far longer than `UNLOOKED`.
        run(1024, None);
        assert_eq!(kept(), 0);
        // Once its tasks have run `UNLOOKED`, a stack is looked at, however
        // short the last one.
        run(1024, Some(Duration::ZERO));
        assert_eq!(kept(), 1);
        run(0, Some(UNLOOKED));
        assert_eq!(kept(), 0);
        // At most `KEPT`, however many tasks end at once.
        let many: Vec<_> = (0..KEPT + 4)
            .map(|_| take(8 * 1024 * 1024).unwrap())
            .collect();
        many.into_iter().for_each(|(s, _)| give(s, Duration::ZERO));
        assert_eq!(kept(), KEPT);
    }
}
