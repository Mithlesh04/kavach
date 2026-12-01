// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A value `provide T = value { … }` gives its block (spec 3.12), on a
//! native task's scope stack. Native code counts its references itself,
//! so an entry keeps its value through `keep`: once more when the entry
//! is copied (a spawned task keeps it), once less when it is dropped (its
//! block ends). The interpreter keeps its values apart.

use super::Scope;

/// One provided value: its type's key and its word.
#[derive(Debug)]
pub struct Provided {
    pub key: u64,
    pub word: u64,
    /// Whether `word` is a counted reference, which `keep` keeps (`true`)
    /// or lets go of (`false`).
    pub counted: bool,
    pub keep: fn(u64, bool),
}

impl Provided {
    /// The word, kept once more for the caller.
    pub fn kept(&self) -> u64 {
        if self.counted {
            (self.keep)(self.word, true);
        }
        self.word
    }
}

impl Clone for Provided {
    fn clone(&self) -> Self {
        Provided {
            word: self.kept(),
            ..*self
        }
    }
}

impl Drop for Provided {
    fn drop(&mut self) {
        if self.counted {
            (self.keep)(self.word, false);
        }
    }
}

/// The innermost value of type `key`, kept for the caller, if any.
pub fn provided(scopes: &[Scope], key: u64) -> Option<u64> {
    scopes.iter().rev().find_map(|s| match s {
        Scope::Provided(p) if p.key == key => Some(p.kept()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicI64, Ordering};

    static COUNT: AtomicI64 = AtomicI64::new(0);

    fn keep(_: u64, more: bool) {
        COUNT.fetch_add(if more { 1 } else { -1 }, Ordering::SeqCst);
    }

    #[test]
    fn the_innermost_value_wins_and_copies_are_counted() {
        let entry = |key, word| {
            Scope::Provided(Provided {
                key,
                word,
                counted: true,
                keep,
            })
        };
        let mut scopes = vec![entry(1, 10), entry(2, 20), entry(1, 11)];
        assert_eq!(provided(&scopes, 1), Some(11));
        assert_eq!(provided(&scopes, 2), Some(20));
        assert_eq!(provided(&scopes, 3), None);
        assert_eq!(COUNT.load(Ordering::SeqCst), 2);
        let copy = super::super::inherited(&scopes);
        assert_eq!(COUNT.load(Ordering::SeqCst), 5);
        drop(copy);
        scopes.truncate(2);
        assert_eq!(provided(&scopes, 1), Some(10));
        assert_eq!(COUNT.load(Ordering::SeqCst), 2);
    }
}
