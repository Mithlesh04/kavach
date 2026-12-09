// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Running out of memory is a panic (spec 5.6): an allocation the system
//! refuses ends the program with `panic: out of memory` and exit code
//! 101, as other panics do, instead of Rust's abort. Every allocation goes
//! through here, the runtime's and the interpreter's alike, since the
//! `kavach` command links this library too. Only inside
//! `kavach_runtime_core::refusals::given_back`, where `room_for` asks for
//! a tensor's memory, is a refused block given back as a null pointer, so
//! that call fails with a `MemoryError` instead (spec 5.10).
//!
//! Big blocks freed are kept a while, for the next of the same size: a new
//! one comes from the system with its pages unmapped, and the first write
//! to each page costs far more than the write. A loop that makes a list of
//! 64 MB each round spent 36 of 42 ms on that (benchmarks/gpu).
//!
//! Small blocks come from `small_blocks.rs`, for the same reason. Blocks
//! of 2 MB or more ask for huge pages (`huge_pages.rs`).

use crate::small_blocks;
use std::alloc::{GlobalAlloc, Layout, System};
use std::io::Write;
use std::sync::Mutex;

/// The sizes of block kept, and the most kept at once.
const BIG: usize = 1 << 20;
const BIGGEST: usize = 256 << 20;
const MOST_BLOCKS: usize = 4;
const MOST_BYTES: usize = 512 << 20;

/// A block kept: its address, size and alignment. `size` 0 is a free place.
#[derive(Clone, Copy)]
struct Kept {
    at: usize,
    size: usize,
    align: usize,
}

const NONE: Kept = Kept {
    at: 0,
    size: 0,
    align: 0,
};

/// The blocks kept, the oldest first.
static KEPT: Mutex<[Kept; MOST_BLOCKS]> = Mutex::new([NONE; MOST_BLOCKS]);

/// Big blocks asked for as zeros, by address. Their pages may never have
/// been written (a list only the GPU holds), so they aren't kept: the next
/// block would still fault in every page, and to make room a block whose
/// pages are all in use would go, which is slow to give back.
static ZEROED: Mutex<[usize; MOST_BLOCKS * 2]> = Mutex::new([0; MOST_BLOCKS * 2]);

fn note_zeroed(at: *mut u8) {
    let mut zeroed = ZEROED.lock().unwrap_or_else(|e| e.into_inner());
    zeroed.copy_within(1.., 0);
    zeroed[MOST_BLOCKS * 2 - 1] = at as usize;
}

/// Whether the block at `at` was asked for as zeros: forgets it.
fn was_zeroed(at: *mut u8) -> bool {
    let mut zeroed = ZEROED.lock().unwrap_or_else(|e| e.into_inner());
    let found = zeroed.iter().position(|z| *z == at as usize);
    if let Some(i) = found {
        zeroed[i] = 0;
    }
    found.is_some()
}

fn kept() -> std::sync::MutexGuard<'static, [Kept; MOST_BLOCKS]> {
    KEPT.lock().unwrap_or_else(|e| e.into_inner())
}

/// The newest block kept of this layout, taken out.
fn take_kept(layout: Layout) -> Option<*mut u8> {
    let mut blocks = kept();
    let at = blocks
        .iter()
        .rposition(|b| b.size == layout.size() && b.align == layout.align())?;
    let block = blocks[at];
    blocks.copy_within(at + 1.., at);
    blocks[MOST_BLOCKS - 1] = NONE;
    Some(block.at as *mut u8)
}

/// Keeps a block, and gives the blocks that must go to make room: none,
/// one or all, as `NONE` where none goes.
fn keep(block: Kept) -> [Kept; MOST_BLOCKS] {
    let mut gone = [NONE; MOST_BLOCKS];
    let mut blocks = kept();
    let mut bytes: usize = blocks.iter().map(|b| b.size).sum();
    let mut n = 0;
    while blocks[MOST_BLOCKS - 1].size != 0 || bytes + block.size > MOST_BYTES {
        gone[n] = blocks[0];
        n += 1;
        bytes -= blocks[0].size;
        blocks.copy_within(1.., 0);
        blocks[MOST_BLOCKS - 1] = NONE;
        if bytes == 0 {
            break;
        }
    }
    let place = blocks.iter().position(|b| b.size == 0).unwrap_or(0);
    blocks[place] = block;
    gone
}

/// Gives the blocks kept back to the system. Whether there were any.
fn give_back() -> bool {
    let blocks = std::mem::replace(&mut *kept(), [NONE; MOST_BLOCKS]);
    free_all(&blocks);
    blocks.iter().any(|b| b.size != 0)
}

fn free_all(blocks: &[Kept]) {
    for b in blocks.iter().filter(|b| b.size != 0) {
        // SAFETY: a block kept came from `System` with this layout, which
        // `dealloc` checked was valid, and nothing else holds it.
        unsafe {
            System.dealloc(
                b.at as *mut u8,
                Layout::from_size_align_unchecked(b.size, b.align),
            );
        }
    }
}

/// Whether a block of this layout comes from `small_blocks`: never with
/// the `memcheck` feature, which gives a memory checker every block
/// straight from the system (`scripts/memcheck.sh`).
#[inline]
fn small_block(layout: Layout) -> bool {
    !cfg!(feature = "memcheck") && small_blocks::serves(layout)
}

/// Whether a freed block of `size` bytes is kept for the next of its
/// size: never with the `memcheck` feature, as above.
#[inline]
fn kept_size(size: usize) -> bool {
    !cfg!(feature = "memcheck") && (BIG..=BIGGEST).contains(&size)
}

/// A block given out, through a pointer that reaches all of it. Blocks
/// are given out again (small blocks, kept big blocks, a block grown in
/// place) as their last owner's pointer, which may reach less: a 56-byte
/// buffer's pointer, handed on as a 64-byte block, couldn't write its end
/// (Miri, `docs/architecture/memcheck.md`). So every block's address is
/// exposed when first given out, and each pointer given out takes the
/// exposed one. Both casts cost nothing.
#[inline]
fn whole(p: *mut u8) -> *mut u8 {
    std::ptr::with_exposed_provenance_mut(p.expose_provenance())
}

struct Allocator;

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

/// The program ends: nothing more may be asked of the allocator, so the
/// message is written without making text, and no end hooks run. Nor do
/// destructors (`rt_end::quit`), which may free and allocate; output is
/// not flushed either, as reaching it the first time allocates its buffer.
#[cold]
fn out_of_memory(size: usize) -> ! {
    let mut err = std::io::stderr().lock();
    let _ = writeln!(err, "panic: out of memory (asked for {size} bytes)");
    let _ = err.flush();
    drop(err);
    crate::rt_end::quit(101)
}

/// A block of `size` bytes the system refused: a null pointer for a call
/// that asked to be given refusals back, or the end of the program.
#[cold]
fn refused(size: usize) -> *mut u8 {
    if kavach_runtime_core::refusals::wanted_back() {
        return std::ptr::null_mut();
    }
    out_of_memory(size)
}

// SAFETY: every method passes its arguments on to the system allocator
// unchanged, and gives back what it gave, so the contract of `GlobalAlloc`
// holds as it does for `System`; a null pointer, the only refusal, ends
// the program instead of being given back, except inside
// `refusals::given_back`, where it is given back as `GlobalAlloc` allows
// (and `realloc` then leaves the old block as it was, never freed or
// moved). A big block freed is kept
// instead of passed on, and given out again only as a block of the same
// size and alignment, uninitialized as `alloc` may be, so what `alloc`
// promises holds for it too; nothing else can reach it while it is kept.
// A layout `small_blocks::serves` goes there both ways, as it is given the
// same layout when freed, and gets a block at least as long and as aligned.
//
// Threads: small blocks come from the calling thread's own `Local` lists
// (no other thread reaches them), and from `small_blocks`' `SHARED` and
// this file's `KEPT` and `ZEROED` behind mutexes; std's `Mutex` never
// allocates, so taking one here can't call back in. Re-entry: nothing
// here allocates through the global allocator, with one exception that
// doesn't call back either. A thread's first span, or first block given
// back, registers a thread-local destructor (`small_blocks::leaving`),
// and std keeps its list of those in the C library's memory or in memory
// from `System`, never from the global allocator. `refusals::wanted_back`
// reads a thread-local `Cell` set up at compile time, which needs no
// memory and registers no destructor. Tests: `small_blocks/tests.rs`
// (`blocks_freed_on_other_threads_stay_whole`,
// `a_thread_that_ends_leaves_its_blocks_for_others`,
// `a_thread_that_only_frees_leaves_its_blocks_too`), which allocate
// through this allocator from many threads at once.
unsafe impl GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if small_block(layout) {
            // SAFETY: `dealloc` gives it back with the same layout.
            let mut p = unsafe { small_blocks::take(layout.size()) };
            if p.is_null() && give_back() {
                // SAFETY: as above.
                p = unsafe { small_blocks::take(layout.size()) };
            }
            if p.is_null() {
                return refused(layout.size());
            }
            #[cfg(test)]
            watch::took(p, layout.size());
            return whole(p);
        }
        if kept_size(layout.size())
            && let Some(p) = take_kept(layout)
        {
            #[cfg(test)]
            watch::took(p, layout.size());
            return whole(p);
        }
        // SAFETY: as above.
        let mut p = unsafe { System.alloc(layout) };
        if p.is_null() && give_back() {
            // SAFETY: as above.
            p = unsafe { System.alloc(layout) };
        }
        if p.is_null() {
            return refused(layout.size());
        }
        crate::huge_pages::advise(p, layout.size());
        #[cfg(test)]
        watch::took(p, layout.size());
        whole(p)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if small_block(layout) {
            // SAFETY: as above, and `alloc` gave `size` bytes to write,
            // unless it gave a refusal back.
            unsafe {
                let p = self.alloc(layout);
                if !p.is_null() {
                    std::ptr::write_bytes(p, 0, layout.size());
                }
                return p;
            }
        }
        // SAFETY: as above.
        let mut p = unsafe { System.alloc_zeroed(layout) };
        if p.is_null() && give_back() {
            // SAFETY: as above.
            p = unsafe { System.alloc_zeroed(layout) };
        }
        if p.is_null() {
            return refused(layout.size());
        }
        if kept_size(layout.size()) {
            note_zeroed(p);
        }
        crate::huge_pages::advise(p, layout.size());
        #[cfg(test)]
        watch::took(p, layout.size());
        whole(p)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        #[cfg(test)]
        watch::gave(ptr, layout.size());
        if small_block(layout) {
            // SAFETY: `alloc` took it there, with this size. The list's
            // next address is written into the block, which may be longer
            // than the caller's pointer reaches (a 2-byte text), so it is
            // given on through the whole block's pointer.
            unsafe { small_blocks::give(whole(ptr), layout.size()) };
            return;
        }
        if kept_size(layout.size()) && !was_zeroed(ptr) {
            let gone = keep(Kept {
                at: ptr as usize,
                size: layout.size(),
                align: layout.align(),
            });
            free_all(&gone);
            return;
        }
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: the caller promises a valid size for this alignment.
        let new = unsafe { Layout::from_size_align_unchecked(new_size, layout.align()) };
        let (small, new_small) = (small_block(layout), small_block(new));
        if small && new_small {
            let same =
                small_blocks::size_index(layout.size()) == small_blocks::size_index(new_size);
            if same {
                #[cfg(test)]
                watch::moved(ptr, layout.size(), ptr, new_size);
                return whole(ptr);
            }
        }
        if small || new_small {
            // SAFETY: both blocks are as long as what is copied, and apart;
            // a refusal given back leaves the old block as it was.
            unsafe {
                let p = self.alloc(new);
                if p.is_null() {
                    return p;
                }
                std::ptr::copy_nonoverlapping(ptr, p, layout.size().min(new_size));
                self.dealloc(ptr, layout);
                return p;
            }
        }
        // SAFETY: as above.
        let mut p = unsafe { System.realloc(ptr, layout, new_size) };
        if p.is_null() && give_back() {
            // SAFETY: as above.
            p = unsafe { System.realloc(ptr, layout, new_size) };
        }
        if p.is_null() {
            return refused(new_size);
        }
        crate::huge_pages::advise(p, new_size);
        #[cfg(test)]
        watch::moved(ptr, layout.size(), p, new_size);
        whole(p)
    }
}

/// Tests only: the blocks one thread takes while it watches, with their
/// sizes, so a test can check that each goes back with the size it was
/// taken with (the contract of `GlobalAlloc`) and that none is lost.
/// Nothing here allocates, as it runs inside the allocator.
#[cfg(test)]
pub(crate) mod watch {
    use std::cell::{Cell, RefCell};

    /// The most blocks watched at once; more are not watched.
    const MOST: usize = 1024;

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
        /// Address and size of each block held; address 0 is a free place.
        static HELD: RefCell<[(usize, usize); MOST]> = const { RefCell::new([(0, 0); MOST]) };
        /// Blocks given back with a size other than the one they were taken with.
        static WRONG: Cell<usize> = const { Cell::new(0) };
    }

    fn on() -> bool {
        ON.try_with(Cell::get).unwrap_or(false)
    }

    pub(super) fn took(p: *mut u8, size: usize) {
        if on() {
            let _ = HELD.try_with(|h| {
                if let Some(e) = h.borrow_mut().iter_mut().find(|e| e.0 == 0) {
                    *e = (p as usize, size);
                }
            });
        }
    }

    pub(super) fn gave(p: *mut u8, size: usize) {
        if on() {
            let _ = HELD.try_with(|h| {
                if let Some(e) = h.borrow_mut().iter_mut().find(|e| e.0 == p as usize) {
                    if e.1 != size {
                        let _ = WRONG.try_with(|w| w.set(w.get() + 1));
                    }
                    *e = (0, 0);
                }
            });
        }
    }

    pub(super) fn moved(old: *mut u8, old_size: usize, new: *mut u8, new_size: usize) {
        gave(old, old_size);
        took(new, new_size);
    }

    /// Runs `f` watching this thread's blocks: how many it gave back with
    /// the wrong size, and how many it took and still holds.
    pub(crate) fn watch(f: impl FnOnce()) -> (usize, usize) {
        HELD.with(|h| *h.borrow_mut() = [(0, 0); MOST]);
        WRONG.with(|w| w.set(0));
        ON.with(|on| on.set(true));
        f();
        ON.with(|on| on.set(false));
        let held = HELD.with(|h| h.borrow().iter().filter(|e| e.0 != 0).count());
        (WRONG.with(Cell::get), held)
    }
}

#[cfg(test)]
mod tests {
    /// A small block grown in place reaches its new end through the
    /// pointer `realloc` gives back. Natively it always did; under Miri
    /// (`scripts/memcheck.sh miri`), the pointer reached only the old size.
    #[test]
    fn a_block_grown_in_place_reaches_its_new_end() {
        let mut text = String::with_capacity(56);
        text.push_str(&"a".repeat(56));
        // 56 and 59 bytes are one size of small block: grown in place.
        text.reserve_exact(3);
        text.push_str("bcd");
        assert_eq!(text.len(), 59);
        assert!(text.ends_with("abcd"));
    }

    /// A small block freed and given out again reaches its whole length,
    /// not only what its last owner used: under Miri the test harness
    /// itself failed, writing a test's name into a reused block.
    #[test]
    fn a_block_given_out_again_reaches_its_whole_length() {
        let old: Box<[u8]> = vec![1; 56].into_boxed_slice();
        drop(old);
        // 56 and 64 bytes are one size of small block: the same one.
        let mut new = Vec::with_capacity(64);
        new.resize(64, 2u8);
        assert!(new.iter().all(|b| *b == 2));
    }

    /// A block the system refuses, asked for inside `given_back`, fails
    /// the `try_reserve` that asked, and the program goes on (spec 5.10).
    /// 4 EB is past every machine's address space, so nothing is taken.
    /// Not under Miri, which stops the program at a block it can't give
    /// ("resource exhaustion") instead of refusing it.
    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_refused_block_is_given_back_when_asked() {
        use kavach_runtime_core::refusals::given_back;
        let mut huge: Vec<u8> = Vec::new();
        assert!(given_back(|| huge.try_reserve_exact(1 << 62)).is_err());
        // A big block, grown by the system, and a small one, moved.
        let mut words: Vec<u64> = vec![7; 1 << 18];
        assert!(given_back(|| words.try_reserve_exact(1 << 59)).is_err());
        assert!(
            words.iter().all(|w| *w == 7),
            "a refused growth leaves the block"
        );
        let mut small = vec![1u8; 8];
        assert!(given_back(|| small.try_reserve_exact(1 << 62)).is_err());
        assert_eq!(small, [1; 8]);
    }

    /// A block shorter than the address its free list writes into it is
    /// freed through a pointer to the whole block (Miri found the write).
    #[test]
    fn a_block_shorter_than_an_address_is_freed() {
        let short: Box<str> = "ab".into();
        assert_eq!(&*short, "ab");
        drop(short);
    }
}
