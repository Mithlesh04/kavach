// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Coroutine stacks kept for the next task. Making a stack reserves its
//! address space and maps its first pages; freeing one unmaps them, which
//! on Windows stops every core running the program to flush its address
//! cache. A server spawning a task or two for each request paid that, and
//! a fault for each page its stack touched, many thousand times a second.
//! So a host keeps a few stacks of ended tasks and gives them to new
//! ones. Only stacks that stayed shallow are kept, so a deep recursion's
//! memory goes back to the system when its task ends.

use corosensei::stack::{DefaultStack, Stack};
use std::cell::RefCell;

/// How many stacks a host keeps at most.
const KEPT: usize = 16;

/// How deep a kept stack may have grown: deeper, it is freed.
const SHALLOW: usize = 256 * 1024;

thread_local! {
    /// This host's stacks of ended tasks.
    static SPARE: RefCell<Vec<DefaultStack>> = const { RefCell::new(Vec::new()) };
}

/// A stack for a new task: a kept one, or a new one of `size` bytes.
pub(super) fn take(size: usize) -> Option<DefaultStack> {
    let kept = SPARE.with(|s| s.borrow_mut().pop());
    kept.or_else(|| DefaultStack::new(size).ok().map(small_pages))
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

/// The stack of a task that ended: kept for the next one, or freed.
pub(super) fn give(stack: DefaultStack) {
    if !shallow(&stack) {
        return;
    }
    SPARE.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() < KEPT {
            s.push(stack);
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

    /// Runs `depth` KB deep on a stack from `take`, then gives it back.
    fn run(depth: usize) {
        let stack = take(8 * 1024 * 1024).unwrap();
        let mut co = Coroutine::with_stack(stack, move |_: &corosensei::Yielder<(), ()>, ()| {
            fill(depth, &mut Vec::new());
        });
        assert!(matches!(co.resume(()), CoroutineResult::Return(())));
        give(co.into_stack());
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
        run(16);
        assert_eq!(kept(), 1);
        // Taken again, and given back.
        run(16);
        assert_eq!(kept(), 1);
        run(1024);
        assert_eq!(kept(), 0);
        // At most `KEPT`, however many tasks end at once.
        let many: Vec<_> = (0..KEPT + 4)
            .map(|_| take(8 * 1024 * 1024).unwrap())
            .collect();
        many.into_iter().for_each(give);
        assert_eq!(kept(), KEPT);
    }
}
