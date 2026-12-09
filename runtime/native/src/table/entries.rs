// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A table's entries, keys and values in turn, in insertion order: a
//! `Vec<u64>` whose three parts sit at offsets C fixes, so generated code
//! can add an entry itself while there is room (`view.rs`). The address
//! of the first word is at 0, the number of words at 8 and the room, in
//! words, at 16. Everything else reads them as a slice.

use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut, Range};

#[repr(C)]
pub struct Entries {
    ptr: *mut u64,
    len: usize,
    cap: usize,
}

// SAFETY: an `Entries` owns its buffer alone, as the `Vec` it was made
// from did, so it may go to and be read from other threads as one can.
unsafe impl Send for Entries {}
// SAFETY: as above: shared, it is only read, as a `&Vec` is.
unsafe impl Sync for Entries {}

const _: () = {
    assert!(std::mem::offset_of!(Entries, ptr) == 0);
    assert!(std::mem::offset_of!(Entries, len) == 8);
    assert!(std::mem::offset_of!(Entries, cap) == 16);
};

impl Entries {
    fn from_vec(v: Vec<u64>) -> Entries {
        let mut v = ManuallyDrop::new(v);
        Entries {
            ptr: v.as_mut_ptr(),
            len: v.len(),
            cap: v.capacity(),
        }
    }

    fn into_vec(self) -> Vec<u64> {
        let e = ManuallyDrop::new(self);
        // SAFETY: the parts came from a `Vec<u64>` (`from_vec`), and words
        // generated code added are below `cap` and written before `len`
        // counts them; `e` is never dropped, so the buffer has one owner.
        unsafe { Vec::from_raw_parts(e.ptr, e.len, e.cap) }
    }

    /// Changes the entries as a `Vec`. Should `f` panic, they are empty.
    fn with_vec<R>(&mut self, f: impl FnOnce(&mut Vec<u64>) -> R) -> R {
        let mut v = std::mem::take(self).into_vec();
        let r = f(&mut v);
        *self = Entries::from_vec(v);
        r
    }

    pub fn with_capacity(words: usize) -> Entries {
        Entries::from_vec(Vec::with_capacity(words))
    }

    /// The room for words, counting those there.
    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn push(&mut self, word: u64) {
        if self.len < self.cap {
            // SAFETY: `len < cap`, so the word is inside the buffer.
            unsafe {
                self.ptr.add(self.len).write(word);
            }
            self.len += 1;
        } else {
            self.with_vec(|v| v.push(word));
        }
    }

    /// Removes the words in `range`; later words move up.
    pub fn drain(&mut self, range: Range<usize>) {
        self.with_vec(|v| {
            v.drain(range);
        });
    }
}

impl Default for Entries {
    fn default() -> Entries {
        Entries::from_vec(Vec::new())
    }
}

impl Drop for Entries {
    fn drop(&mut self) {
        drop(std::mem::take(self).into_vec());
    }
}

impl Clone for Entries {
    fn clone(&self) -> Entries {
        Entries::from_vec(self.to_vec())
    }
}

impl Deref for Entries {
    type Target = [u64];
    fn deref(&self) -> &[u64] {
        // SAFETY: the first `len` words of the buffer are written, and
        // `ptr` is never null (a `Vec`'s dangling pointer when empty).
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl DerefMut for Entries {
    fn deref_mut(&mut self) -> &mut [u64] {
        // SAFETY: as in `deref`, and `&mut self` is the only way in.
        unsafe { std::slice::from_raw_parts_mut(self.ptr, self.len) }
    }
}

#[cfg(test)]
mod tests {
    use super::Entries;

    /// Pushing past the room grows, draining moves later words up, and a
    /// copy has a buffer of its own.
    #[test]
    fn entries_act_as_a_vec() {
        let mut e = Entries::with_capacity(2);
        for w in 0..100u64 {
            e.push(w);
        }
        assert_eq!(e.len(), 100);
        assert!(e.capacity() >= 100);
        e.drain(10..20);
        assert_eq!(e[10], 20);
        let copy = e.clone();
        e[0] = 7;
        assert_eq!((copy[0], e[0], copy.len()), (0, 7, 90));
        assert_eq!(Entries::default().len(), 0);
    }
}
