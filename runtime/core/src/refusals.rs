// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A block the system refuses, given back to the call that asked for it
//! instead of ending the program (spec 5.10): `room_for`, the memory of a
//! tensor's numbers, asks for this, and its `try_reserve` then fails.
//! Kavach's allocator (`runtime/native/src/rt_memory.rs`) reads it; any
//! other refused allocation still ends the program (5.6).

use std::cell::Cell;

thread_local! {
    /// Whether this thread is inside `given_back`.
    static ASKING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f`, in which a block the system refuses is given back as a null
/// pointer, so `try_reserve` fails, instead of ending the program.
pub fn given_back<R>(f: impl FnOnce() -> R) -> R {
    /// Puts back what was there before, even when `f` panics.
    struct Reset(bool);
    impl Drop for Reset {
        fn drop(&mut self) {
            let _ = ASKING.try_with(|a| a.set(self.0));
        }
    }
    let _reset = Reset(ASKING.with(|a| a.replace(true)));
    f()
}

/// Whether a block refused on this thread is given back (inside
/// `given_back`). It never allocates, as the allocator calls it.
pub fn wanted_back() -> bool {
    ASKING.try_with(Cell::get).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_inside_given_back() {
        assert!(!wanted_back());
        assert!(given_back(wanted_back));
        assert!(given_back(|| given_back(wanted_back) && wanted_back()));
        assert!(!wanted_back());
    }

    #[test]
    fn a_panic_inside_puts_it_back() {
        let _ = std::panic::catch_unwind(|| given_back(|| panic!("inside")));
        assert!(!wanted_back());
    }
}
