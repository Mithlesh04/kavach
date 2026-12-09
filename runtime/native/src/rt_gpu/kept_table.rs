// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The table of kept lists (`kept.rs`), one for each home: shared by
//! tasks that take turns, so a list one task kept stays kept in the task
//! that gets it, and a thread's own in an LLVM build (spec 15.7).

use super::Kept;
use crate::heap::release;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::ThreadId;

/// Lists whose items are in GPU memory too, the newest last, by whose
/// they are (`Home`).
static RESIDENT: Mutex<Vec<(Home, Vec<Kept>)>> = Mutex::new(Vec::new());

/// Counts GPU uses, so the list used longest ago is known.
static TICK: AtomicU64 = AtomicU64::new(0);

/// Whose kept lists an entry is. `None` where tasks take turns, on one
/// thread or several: a list one task kept stays kept in the task that
/// gets it (spec 15.7). A thread's own in an LLVM build, whose threads
/// run at once and share no list (`send.rs`): it reads only its own.
type Home = Option<ThreadId>;

fn home() -> Home {
    crate::rt::parallel().then(|| std::thread::current().id())
}

/// Runs `f` on the kept lists this thread may read. Nothing that keeps
/// or lets go of a list runs inside it.
pub(super) fn with<R>(f: impl FnOnce(&mut Vec<Kept>) -> R) -> R {
    let home = home();
    let mut all = RESIDENT.lock().unwrap_or_else(|e| e.into_inner());
    let at = match all.iter().position(|(h, _)| *h == home) {
        Some(at) => at,
        None => {
            if home.is_some() {
                LEAVING.with(|l| l.0.set(home));
            }
            all.push((home, Vec::new()));
            all.len() - 1
        }
    };
    f(&mut all[at].1)
}

/// A thread of an LLVM build that ends lets go of the lists it kept.
struct Leaving(std::cell::Cell<Home>);

impl Drop for Leaving {
    fn drop(&mut self) {
        let Some(home) = self.0.get() else {
            return;
        };
        let mut all = RESIDENT.lock().unwrap_or_else(|e| e.into_inner());
        let gone = (all.iter().position(|(h, _)| *h == Some(home)))
            .map(|at| all.remove(at).1)
            .unwrap_or_default();
        drop(all);
        for k in gone {
            release(k.list);
        }
    }
}

thread_local! {
    static LEAVING: Leaving = const { Leaving(std::cell::Cell::new(None)) };
}

/// A new count of GPU uses.
pub(super) fn tick() -> u64 {
    TICK.fetch_add(1, Ordering::Relaxed) + 1
}

/// Lets go of every kept list (at the end, for the leak check).
pub(super) fn forget_all() {
    let all = std::mem::take(&mut *RESIDENT.lock().unwrap_or_else(|e| e.into_inner()));
    for k in all.into_iter().flat_map(|(_, kept)| kept) {
        release(k.list);
    }
}
