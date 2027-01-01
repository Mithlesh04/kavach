// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Work on many files or programs at once, so that an answer about a big
//! workspace comes fast (spec 13.13).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

/// As much as the command line gives the compiler.
const STACK: usize = 256 * 1024 * 1024;

/// `work` on each of `all`, at most `most` at once, in the order of `all`.
pub fn each<T: Sync, R: Send>(all: &[T], most: usize, work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    let threads = cores.min(most).min(all.len());
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(all.len()));
    let until_none = || {
        while let i = next.fetch_add(1, Ordering::Relaxed)
            && let Some(one) = all.get(i)
        {
            let result = work(one);
            let mut done = done.lock().unwrap_or_else(PoisonError::into_inner);
            done.push((i, result));
        }
    };
    if threads > 1 {
        std::thread::scope(|s| {
            for _ in 0..threads {
                let thread = std::thread::Builder::new().stack_size(STACK);
                let _ = thread.spawn_scoped(s, until_none);
            }
        });
    }
    // Here, when one thread is enough or none could start.
    until_none();
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}
