// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What decoding JSON (spec 2.12) keeps beside the value it makes: the
//! problems found so far, and what to do with fields a type doesn't have.

use kavach_runtime_core::json::names::{self as json_names, Unknown};
use std::cell::{Cell, RefCell};

/// Where decoding failed, and what it wanted there.
pub(crate) type Failed = (String, String);

thread_local! {
    /// While `json.decode` decodes: the problems found so far. Decoding
    /// then goes on after one, with an empty slot in its place, so the
    /// error lists every problem (spec 2.12, decision 0086). Other callers
    /// stop at the first.
    static PROBLEMS: RefCell<Option<Vec<Failed>>> =
        const { RefCell::new(None) };
    /// What decoding does with fields its type doesn't have: what
    /// `json.decode` and its kin are given as `unknown:` (decision 0306).
    pub(crate) static UNKNOWN: Cell<Unknown> = const { Cell::new(Unknown::CheckNames) };
}

/// `e`, unless the problems are being collected: then it is noted, and
/// decoding goes on.
pub(crate) fn stop_at(e: Failed) -> Option<Failed> {
    PROBLEMS.with(|p| match p.borrow_mut().as_mut() {
        Some(all) => {
            all.push(e);
            None
        }
        None => Some(e),
    })
}

/// How many problems have been noted so far, and how many of those are a
/// field's own name in place of its JSON name (decision 0306).
pub(crate) fn problems_noted() -> (usize, usize) {
    let all = PROBLEMS.with(|p| p.borrow().as_ref().map_or(0, Vec::len));
    (all, json_names::mistakes())
}

/// Takes back the problems noted after `noted`, to try another member of
/// an inline union (`rt_json_members.rs`).
pub(crate) fn take_back_problems((n, mistakes): (usize, usize)) {
    PROBLEMS.with(|p| p.borrow_mut().as_mut().map(|all| all.truncate(n)));
    json_names::set_mistakes(mistakes);
}

/// Starts collecting problems, unless they are already: whether it did.
pub(crate) fn start_collecting() -> bool {
    PROBLEMS.with(|p| {
        let mut p = p.borrow_mut();
        let start = p.is_none();
        p.get_or_insert_default();
        start
    })
}

/// The problems collected since `start_collecting`, which ends.
pub(crate) fn collected() -> Vec<Failed> {
    PROBLEMS.take().unwrap_or_default()
}
