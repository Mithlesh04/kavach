// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What decoding JSON (spec 2.12) keeps beside the value it makes: the
//! problems found so far, and what to do with fields a type doesn't have.
//! Native code keeps the same (`rt_json_problems.rs`).

use crate::interp::Interp;
use crate::json::names::with_own;
use crate::value::{Eval, Flow, Value};
use kavach_runtime_core::json::names::{self as json_names, Unknown};
use std::cell::{Cell, RefCell};

thread_local! {
    /// While `json.decode` decodes: the problems found so far, each where
    /// and what was wanted. Decoding then goes on after one, so the error
    /// lists every problem (spec 2.12, decision 0086).
    static PROBLEMS: RefCell<Option<Vec<(String, String)>>> = const { RefCell::new(None) };
    /// What decoding does with fields its type doesn't have: what
    /// `json.decode` and its kin are given as `unknown:` (decision 0306).
    static UNKNOWN: Cell<Unknown> = const { Cell::new(Unknown::CheckNames) };
}

/// What decoding does with fields its type doesn't have.
pub(crate) fn unknown() -> Unknown {
    UNKNOWN.get()
}

/// Sets that, giving what it was.
pub(crate) fn set_unknown(unknown: Unknown) -> Unknown {
    UNKNOWN.replace(unknown)
}

/// The choice given as `unknown:`, or the default.
pub(crate) fn unknown_of(given: &Option<Value<'_>>) -> Unknown {
    match given {
        Some(Value::Variant { name, .. }) if &**name == "Refuse" => Unknown::Refuse,
        Some(Value::Variant { name, .. }) if &**name == "Ignore" => Unknown::Ignore,
        _ => Unknown::CheckNames,
    }
}

/// How many problems are noted so far, to try an inline union's member
/// and take its problems back (`members.rs`), and how many of those are a
/// field's own name in place of its JSON name (decision 0306).
pub(crate) fn problems_noted() -> (usize, usize) {
    let all = PROBLEMS.with(|p| p.borrow().as_ref().map_or(0, Vec::len));
    (all, json_names::mistakes())
}

/// Takes back the problems noted after `noted`.
pub(crate) fn take_back_problems((n, mistakes): (usize, usize)) {
    PROBLEMS.with(|p| {
        if let Some(all) = p.borrow_mut().as_mut() {
            all.truncate(n);
        }
    });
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
pub(crate) fn collected() -> Vec<(String, String)> {
    PROBLEMS.take().unwrap_or_default()
}

impl<'a> Interp<'a> {
    /// A problem at `path`, where decoding wanted `want`: noted, with an
    /// empty value in its place, while every problem is collected;
    /// otherwise the error at once. A field's value named another way in
    /// JSON says the field's own name too.
    pub(crate) fn problem(&self, path: &str, want: &str) -> Eval<'a> {
        self.no_field_at(path, &with_own(path, want))
    }

    /// The same for a field missing from the object at `path`.
    pub(crate) fn no_field_at(&self, path: &str, want: &str) -> Eval<'a> {
        let noted = PROBLEMS.with(|p| match p.borrow_mut().as_mut() {
            Some(all) => {
                all.push((path.to_string(), want.to_string()));
                true
            }
            None => false,
        });
        match noted {
            true => Ok(Value::Unit),
            false => Err(Flow::Fail(
                self.invalid(&[(path.to_string(), want.to_string())]),
            )),
        }
    }
}
