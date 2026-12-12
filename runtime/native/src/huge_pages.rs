// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Big blocks on huge pages. The first write to each fresh page of memory
//! costs a page fault: a 64 MB map index takes 16,384 of them with 4 KB
//! pages, and 32 with 2 MB pages.
//! `pool.rs` and `small_blocks.rs` cut their blocks from whole 2 MB pages
//! for this, but Linux backs memory with huge pages by itself only when
//! transparent huge pages are set to `always`. Ubuntu and most other
//! distributions set `madvise`: a program must ask for each mapping. So
//! every block of at least 2 MB is asked for here, once, when it comes
//! from the system. Measured on a server set to `madvise`
//! (benchmarks/loops, 2026-12-09): `lists`, `records` and `closures` about
//! 2× faster, `text` and `sort` 1.4–1.6×.
//!
//! The whole mapping a block is in is marked, out to its 4 KB pages, not
//! only the 2 MB pages inside the block: marking part of a mapping splits
//! it in two, and the C library can then no longer grow the block by
//! moving its pages (`mremap` needs one mapping), so it copied every big
//! block it grew. That cost `records` more than the huge pages gave
//! (68,000 page faults against 39,000 with no mark, 2026-12-09). The pages
//! next to a block are its own mapping's (mappings are whole pages), and
//! the mark changes no memory's contents. A block that is mostly unused,
//! such as a list's spare room, may hold up to 2 MB more than was written,
//! as with `always`. Other systems need nothing here: Windows gives large
//! pages only to programs given a privilege, and macOS has no such
//! setting. Only x86-64, whose pages are 4 KB, is marked.

/// Asks the system to back the mapping of the block at `at`, `size` bytes
/// long, with huge pages. A failure (huge pages turned off) leaves the
/// block as it was. Not under Miri, which refuses this `madvise` and has
/// no pages to back (`scripts/memcheck.sh miri`).
#[inline]
pub(crate) fn advise(at: *mut u8, size: usize) {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    if size >= 2 << 20 && !cfg!(feature = "memcheck") && !cfg!(miri) {
        // Pages of 4 KB; blocks under one huge page, 2 MB, aren't marked.
        const PAGE: usize = 4096;
        let start = at as usize & !(PAGE - 1);
        let end = (at as usize + size).next_multiple_of(PAGE);
        // SAFETY: `start..end` is the block's own pages, which lie in the
        // mapping the block came from. `madvise` only sets how the kernel
        // backs them: no memory's contents or addresses change. It
        // allocates nothing, so it is safe inside the allocator.
        #[allow(unsafe_code)]
        let _ = unsafe { libc::madvise(start as *mut _, end - start, libc::MADV_HUGEPAGE) };
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    let _ = (at, size);
}

#[cfg(all(test, target_os = "linux", target_arch = "x86_64"))]
mod tests {
    /// The mapping a big block is in is marked for huge pages (`hg` in its
    /// flags), whatever the system then does with the mark, and the block
    /// is still in one mapping, so it can grow by moving its pages; also
    /// after growing.
    #[test]
    fn a_big_block_asks_for_huge_pages_in_one_mapping() {
        if std::fs::metadata("/sys/kernel/mm/transparent_hugepage").is_err() {
            return; // A kernel without transparent huge pages.
        }
        let mut block = vec![1u8; 8 << 20];
        check(block.as_ptr() as usize, block.len());
        block.resize(40 << 20, 2);
        check(block.as_ptr() as usize, block.len());
        assert_eq!((block[0], block[39 << 20]), (1, 2));
    }

    /// The flags of the one mapping that holds `at..at + len`.
    fn check(at: usize, len: usize) {
        let maps = std::fs::read_to_string("/proc/self/smaps").expect("smaps");
        let mut whole = false;
        let mut flags = None;
        for line in maps.lines() {
            let range = line.split_whitespace().next().unwrap_or("");
            if let Some((lo, hi)) = range.split_once('-')
                && let (Ok(lo), Ok(hi)) =
                    (usize::from_str_radix(lo, 16), usize::from_str_radix(hi, 16))
            {
                whole = lo <= at && at + len <= hi;
            } else if whole && line.starts_with("VmFlags:") {
                flags = Some(line.to_string());
            }
        }
        let flags = flags.expect("one mapping holds the whole block");
        assert!(flags.split_whitespace().any(|f| f == "hg"), "{flags}");
    }
}
