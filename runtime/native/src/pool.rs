// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A pool for small fixed objects (records, tuples, union values,
//! closures). Freed objects wait in a list per size; new ones are cut from
//! large blocks. Taking or giving back an object is a few instructions,
//! with no locking and no per-object header from the system allocator.
//!
//! Memory in the pool is reused by later objects of the same size, and
//! returned to the system when the program ends.
//!
//! While tasks take turns, one thread runs at a time, so the pool is a
//! plain global, which `kavach run --native` code reads directly. When
//! tasks run on several threads at once (`rt::parallel`, in programs
//! built by `kavach build`), each thread has its own pool. A thread that
//! ends leaves its free objects and the rest of its block to the threads
//! after it: an `on threads` loop starts a thread a round (spec 4.9), and
//! a block kept by each would hold 4 MB a round. A thread that frees far
//! more than it takes passes objects on while it runs, as `small_blocks.rs`
//! does: with tasks on all cores, one thread makes the copies a task on
//! another core frees, and that core's lists grew without end.

use std::alloc::Layout;
use std::cell::UnsafeCell;
use std::ptr::null_mut;
use std::sync::Mutex;

/// Objects with at most this many slots come from the pool.
pub const MAX_SLOTS: usize = 16;

/// The size of each block objects are cut from, and its alignment: whole
/// 2 MB pages, so the operating system can back blocks with huge pages
/// (one page fault per 2 MB instead of one per 4 KB).
const BLOCK: usize = 4 << 20;
const BLOCK_ALIGN: usize = 2 << 20;

/// A pool's first block is smaller than a huge page, so it isn't asked
/// for on huge pages (`huge_pages.rs`): the first write to a huge page
/// clears all 2 MB of it, which made starting a program and a task
/// 0.5 ms slower (benchmarks/everyday `startup`, 2026-12-10). A pool that
/// fills it has many objects, and its next blocks are whole 2 MB pages.
const FIRST_BLOCK: usize = 1 << 20;

/// A thread's own pool passes objects on once it holds this many bytes
/// of free objects of one size, and passes half of them.
const MOST_HELD: usize = 1 << 20;

#[repr(C)]
pub struct Pool {
    /// For each slot count, the first free object; each free object holds
    /// the address of the next in its first word.
    free: [*mut u8; MAX_SLOTS + 1],
    /// The unused part of the current block.
    next: *mut u8,
    end: *mut u8,
    /// How many objects each list holds: counted in a thread's own pool
    /// (`LOCAL`) only, as generated code takes from the global one.
    held: [u32; MAX_SLOTS + 1],
}

pub struct Global(UnsafeCell<Pool>);

/// Byte offsets in `kv_pool`, for generated code: the free list of
/// objects with `n` slots is at `8 * n`.
pub const POOL_NEXT: i32 = 8 * (MAX_SLOTS as i32 + 1);
pub const POOL_END: i32 = POOL_NEXT + 8;
const _: () = assert!(std::mem::offset_of!(Pool, next) == POOL_NEXT as usize);
const _: () = assert!(std::mem::offset_of!(Pool, end) == POOL_END as usize);

// SAFETY: the global pool is used only while tasks take turns
// (`rt::parallel()` is false: `kavach run --native`, and programs built
// with Cranelift). Then one thread at a time runs the program's code, and
// the turn passes between threads through the scheduler's mutex, which
// orders one thread's writes to the pool before the next thread's reads.
// With tasks on several cores, each thread takes from its own pool
// (`LOCAL`) and generated code never reads `kv_pool`. Threads that run no
// program code take no object from it and give none back: the thread a
// stop signal runs on frees no object, as the end hooks that free run
// only when `main` returns, with no other thread running the program
// (`rt_end`).
unsafe impl Sync for Global {}

/// The pool. Generated code takes small objects from it directly (the
/// offsets above), and calls the runtime only when a block runs out.
#[unsafe(no_mangle)]
#[allow(non_upper_case_globals)]
pub static kv_pool: Global = Global(UnsafeCell::new(Pool {
    free: [null_mut(); MAX_SLOTS + 1],
    next: null_mut(),
    end: null_mut(),
    held: [0; MAX_SLOTS + 1],
}));

thread_local! {
    static LOCAL: UnsafeCell<Pool> = const {
        UnsafeCell::new(Pool {
            free: [null_mut(); MAX_SLOTS + 1],
            next: null_mut(),
            end: null_mut(),
            held: [0; MAX_SLOTS + 1],
        })
    };
    static LEAVING: Leaving = const { Leaving };
}

/// Reached by a thread's first block, and by an object given back to an
/// empty list of its own pool: when the thread ends, what its pool holds
/// goes to `LEFT`. A thread that only frees still leaves what it freed.
struct Leaving;

impl Drop for Leaving {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        let _ = LOCAL.try_with(|p| {
            // SAFETY: only this thread reaches its pool, and nothing else
            // holds a reference to it while its destructors run.
            let pool = unsafe { &mut *p.get() };
            let mut left = left();
            for n in 1..=MAX_SLOTS {
                if !pool.free[n].is_null() {
                    left.free[n].push((pool.free[n] as usize, pool.held[n]));
                    pool.free[n] = null_mut();
                    pool.held[n] = 0;
                }
            }
            if pool.next < pool.end {
                left.blocks.push((pool.next as usize, pool.end as usize));
            }
            pool.next = null_mut();
            pool.end = null_mut();
        });
    }
}

/// What threads left or passed on: per slot count, lists of free objects
/// (their first, and how many), and the unused parts of blocks.
struct Left {
    free: [Vec<(usize, u32)>; MAX_SLOTS + 1],
    blocks: Vec<(usize, usize)>,
}

static LEFT: Mutex<Left> = Mutex::new(Left {
    free: [const { Vec::new() }; MAX_SLOTS + 1],
    blocks: Vec::new(),
});

fn left() -> std::sync::MutexGuard<'static, Left> {
    LEFT.lock().unwrap_or_else(|e| e.into_inner())
}

/// This crate's unit tests run on many threads at once, with no turns
/// between them, so each use of the global pool waits for this lock.
#[cfg(test)]
static TEST_TURN: Mutex<()> = Mutex::new(());

/// The global pool's turn, in this crate's unit tests only.
fn test_turn() -> Option<std::sync::MutexGuard<'static, ()>> {
    #[cfg(test)]
    return Some(TEST_TURN.lock().unwrap_or_else(|e| e.into_inner()));
    #[cfg(not(test))]
    None
}

/// The pool of the running thread.
fn pool() -> *mut Pool {
    if crate::rt::parallel() {
        LOCAL.with(|p| p.get())
    } else {
        kv_pool.0.get()
    }
}

/// Memory for an object of `size` bytes with `n` slots (`n <= MAX_SLOTS`),
/// aligned to 8 bytes. Its contents are undefined.
#[allow(unsafe_code)]
pub fn take(n: usize, size: usize) -> *mut u8 {
    if cfg!(feature = "memcheck") {
        return checked::take(n);
    }
    let _turn = test_turn();
    // SAFETY: the pool is this thread's, or the global one while only one
    // thread runs (see above); no reference to it lives past this call.
    let pool = unsafe { &mut *pool() };
    take_from(pool, n, size, crate::rt::parallel())
}

/// `take` from `pool`, which is this thread's own when `own`.
#[allow(unsafe_code)]
#[inline]
fn take_from(pool: &mut Pool, n: usize, size: usize, own: bool) -> *mut u8 {
    let first = pool.free[n];
    if !first.is_null() {
        // SAFETY: a free object's first word holds the next free object.
        pool.free[n] = unsafe { *(first as *mut *mut u8) };
        pool.held[n] = pool.held[n].saturating_sub(1);
        return first;
    }
    if (pool.end as usize) - (pool.next as usize) < size {
        if own && let Some(p) = from_left(pool, n, size) {
            return p;
        }
        let bytes = if pool.end.is_null() {
            FIRST_BLOCK
        } else {
            BLOCK
        };
        let layout = Layout::from_size_align(bytes, BLOCK_ALIGN).expect("a block layout");
        // SAFETY: the layout's size is not zero. Blocks are never freed:
        // their objects are reused through the free lists.
        let block = unsafe { std::alloc::alloc(layout) };
        if block.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        pool.next = block;
        // SAFETY: `end` is one past the block's last byte.
        pool.end = unsafe { block.add(layout.size()) };
    }
    let p = pool.next;
    // SAFETY: `size` bytes fit between `next` and `end` (checked above).
    pool.next = unsafe { p.add(size) };
    p
}

/// A thread's block ran out: an object from what ended threads left, a
/// list of free objects with `n` slots or the rest of a block, or `None`
/// when they left nothing that fits. Either way, what this thread holds
/// is left when it ends.
#[allow(unsafe_code)]
#[cold]
fn from_left(pool: &mut Pool, n: usize, size: usize) -> Option<*mut u8> {
    let _ = LEAVING.try_with(|_| {});
    let mut left = left();
    if let Some((first, count)) = left.free[n].pop() {
        let first = first as *mut u8;
        // SAFETY: a free object's first word holds the next free object;
        // this thread's list for `n` is empty (`take` came here).
        pool.free[n] = unsafe { *(first as *mut *mut u8) };
        pool.held[n] = count.saturating_sub(1);
        return Some(first);
    }
    while let Some((next, end)) = left.blocks.pop() {
        if end - next >= size {
            pool.next = (next + size) as *mut u8;
            pool.end = end as *mut u8;
            return Some(next as *mut u8);
        }
    }
    None
}

/// Gives back an object taken with `take(n, …)`.
#[allow(unsafe_code)]
pub fn give(p: *mut u8, n: usize) {
    if cfg!(feature = "memcheck") {
        return checked::give(p, n);
    }
    let own = crate::rt::parallel();
    let _turn = test_turn();
    // SAFETY: as in `take`.
    let pool = unsafe { &mut *pool() };
    give_to(pool, p, n, own);
}

/// `give` to `pool`, which is this thread's own when `own`.
#[allow(unsafe_code)]
#[inline]
fn give_to(pool: &mut Pool, p: *mut u8, n: usize, own: bool) {
    if own && pool.free[n].is_null() {
        let _ = LEAVING.try_with(|_| {});
    }
    // SAFETY: `p` is at least 8 bytes and no longer used.
    unsafe { *(p as *mut *mut u8) = pool.free[n] };
    pool.free[n] = p;
    if own {
        pool.held[n] += 1;
        if pool.held[n] as usize * (crate::heap::FIELDS as usize + 8 * n) > MOST_HELD {
            pass_on(pool, n);
        }
    }
}

/// Half of this thread's list `n` goes to `LEFT`, for threads whose
/// blocks run out.
#[allow(unsafe_code)]
#[cold]
fn pass_on(pool: &mut Pool, n: usize) {
    let keep = pool.held[n] / 2;
    let mut last = pool.free[n];
    // SAFETY: `held` counts the objects on this thread's list, all free,
    // each holding the next's address in its first word.
    let passed = unsafe {
        for _ in 1..keep {
            last = *(last as *mut *mut u8);
        }
        let passed = *(last as *mut *mut u8);
        *(last as *mut *mut u8) = null_mut();
        passed
    };
    left().free[n].push((passed as usize, pool.held[n] - keep));
    pool.held[n] = keep;
}

/// With the `memcheck` feature, every object comes from the system
/// allocator and goes back to it, so a memory checker sees each one
/// (`scripts/memcheck.sh`). The pool's lists and block stay empty, so
/// generated code always calls the runtime for an object, which comes
/// here.
mod checked {
    use std::alloc::Layout;

    /// An object with `n` slots: its header and slots, as `take` is asked.
    fn layout(n: usize) -> Layout {
        Layout::from_size_align(crate::heap::FIELDS as usize + 8 * n, 8).expect("an object")
    }

    #[allow(unsafe_code)]
    pub(super) fn take(n: usize) -> *mut u8 {
        // SAFETY: the layout's size is not zero (the header).
        let p = unsafe { std::alloc::alloc(layout(n)) };
        if p.is_null() {
            std::alloc::handle_alloc_error(layout(n));
        }
        p
    }

    #[allow(unsafe_code)]
    pub(super) fn give(p: *mut u8, n: usize) {
        // SAFETY: `take(n)` made `p` with this layout, and it is no
        // longer used.
        unsafe { std::alloc::dealloc(p, layout(n)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pool's first block is under a huge page, so a program or task
    /// that makes few objects never clears a whole 2 MB page; the blocks
    /// after it are whole huge pages.
    #[test]
    #[allow(unsafe_code)]
    fn only_a_pools_later_blocks_are_huge() {
        let mut pool = Pool {
            free: [null_mut(); MAX_SLOTS + 1],
            next: null_mut(),
            end: null_mut(),
            held: [0; MAX_SLOTS + 1],
        };
        let first = take_from(&mut pool, 3, 32, false);
        assert_eq!(pool.end as usize - first as usize, FIRST_BLOCK);
        pool.next = pool.end;
        let second = take_from(&mut pool, 3, 32, false);
        assert_eq!(pool.end as usize - second as usize, BLOCK);
        // This pool ends with the test, so its blocks are freed here; a
        // pool of a program's keeps them (LeakSanitizer found them lost).
        for (block, bytes) in [(first, FIRST_BLOCK), (second, BLOCK)] {
            let layout = Layout::from_size_align(bytes, BLOCK_ALIGN).expect("a block layout");
            // SAFETY: each object is the first of a block `take_from` asked
            // for with this layout, and nothing uses the pool after this.
            unsafe { std::alloc::dealloc(block, layout) };
        }
    }

    /// A thread that ends leaves the rest of its block, and the next
    /// thread cuts its objects from it instead of taking a new block.
    #[test]
    #[allow(unsafe_code)]
    fn an_ending_thread_leaves_its_block() {
        let in_thread = || {
            std::thread::spawn(|| {
                // SAFETY: this thread's own pool, used only here.
                LOCAL.with(|p| take_from(unsafe { &mut *p.get() }, 3, 32, true) as usize)
            })
            .join()
            .expect("the thread ends")
        };
        let first = in_thread();
        let second = in_thread();
        // Only this test leaves blocks (no test runs tasks on threads),
        // so the second object comes right after the first.
        assert_eq!(second, first + 32, "{first:#x} then {second:#x}");
    }

    /// A thread that only gives objects back, and never takes a block,
    /// still leaves them for the threads after it.
    #[test]
    #[allow(unsafe_code)]
    fn a_thread_that_only_frees_leaves_its_objects() {
        // Memory no pool knows, so neither thread below touches a block,
        // and no other test uses lists of `MAX_SLOTS` slots.
        let object = Box::leak(Box::new([0u64; MAX_SLOTS + 1])).as_mut_ptr() as usize;
        std::thread::spawn(move || {
            // SAFETY: this thread's own pool, used only here.
            LOCAL.with(|p| give_to(unsafe { &mut *p.get() }, object as *mut u8, MAX_SLOTS, true))
        })
        .join()
        .expect("the thread ends");
        let taken = std::thread::spawn(|| {
            let size = 8 * (MAX_SLOTS + 1);
            // SAFETY: as above.
            LOCAL.with(|p| take_from(unsafe { &mut *p.get() }, MAX_SLOTS, size, true) as usize)
        })
        .join()
        .expect("the thread ends");
        assert_eq!(taken, object, "the object the first thread freed");
    }

    /// A thread that frees far more than it takes passes objects on while
    /// it runs: another thread whose block runs out gets them. A task on
    /// another core frees the copies the spawning thread made for it, and
    /// that core's lists grew without end (`docs/architecture/memcheck.md`).
    #[test]
    #[allow(unsafe_code)]
    fn a_thread_that_frees_much_passes_objects_on() {
        // A slot count no other test uses, with objects from memory no
        // pool knows.
        const N: usize = 9;
        let size = crate::heap::FIELDS as usize + 8 * N;
        let count = 2 * MOST_HELD / size + 2;
        let objects: Vec<usize> = (0..count)
            .map(|_| Box::leak(vec![0u64; size / 8].into_boxed_slice()).as_mut_ptr() as usize)
            .collect();
        let given = objects.clone();
        let (done, freed) = std::sync::mpsc::channel();
        let (go, ending) = std::sync::mpsc::channel::<()>();
        // The freeing thread stays alive, so nothing is left by its end.
        let freer = std::thread::spawn(move || {
            LOCAL.with(|p| {
                for o in given {
                    // SAFETY: this thread's own pool, used only here.
                    give_to(unsafe { &mut *p.get() }, o as *mut u8, N, true);
                }
            });
            done.send(()).expect("the test waits");
            ending.recv().expect("the test says when");
        });
        freed.recv().expect("the thread freed them");
        let taken = std::thread::spawn(move || {
            // SAFETY: this thread's own pool, used only here.
            LOCAL.with(|p| take_from(unsafe { &mut *p.get() }, N, size, true) as usize)
        })
        .join()
        .expect("the thread ends");
        go.send(()).expect("the thread waits");
        freer.join().expect("the thread ends");
        assert!(objects.contains(&taken), "{taken:#x} is a new object");
    }
}
