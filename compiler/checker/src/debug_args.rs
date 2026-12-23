// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The arguments of `debug(…)` (spec 1.10). Native code leaves them out,
//! so one that changes things changes them only under `kavach run`: it
//! gets a warning. Each argument is checked as a lambda is, so the
//! capabilities it needs, through the functions it calls too, are known
//! once every function's are.

use crate::cap_parts::{Outside, caps_of};
use crate::capabilities::NeedAt;
use crate::checker::Checker;
use kavach_ast::{Code, Span};
use kavach_resolver::DefId;
use std::collections::{BTreeSet, HashMap, HashSet};

/// The arguments of `debug` calls, and the first change seen in each.
#[derive(Default)]
pub(crate) struct DebugArgs {
    /// The arguments being checked, innermost last: places in `all`.
    open: Vec<usize>,
    all: Vec<(Span, Option<String>)>,
}

impl Checker<'_> {
    /// Starts checking an argument of `debug`, at `span`.
    pub(crate) fn open_debug_arg(&mut self, span: Span) {
        self.debug_args.open.push(self.debug_args.all.len());
        self.debug_args.all.push((span, None));
        self.lambdas.push(span);
    }

    pub(crate) fn close_debug_arg(&mut self) {
        self.debug_args.open.pop();
        self.lambdas.pop();
    }

    /// The code being checked changes things, as `what` says (`starts a
    /// task`): so does each argument of `debug` around it.
    pub(crate) fn debug_change(&mut self, what: impl FnOnce() -> String) {
        let DebugArgs { open, all } = &mut self.debug_args;
        if open.is_empty() {
            return;
        }
        let what = what();
        for &i in open.iter() {
            all[i].1.get_or_insert_with(|| what.clone());
        }
    }

    /// Once every function's capabilities are known: a warning on each
    /// argument that changes things or uses a capability.
    pub(crate) fn settle_debug_args(
        &mut self,
        effective: &HashMap<DefId, BTreeSet<String>>,
        outside: &HashMap<Outside, Vec<NeedAt>>,
    ) {
        let mut told = HashSet::new();
        for (span, change) in std::mem::take(&mut self.debug_args.all) {
            if !told.insert((span.start, span.end)) {
                continue;
            }
            let needs = self.lambda_needs.get(&(span.start, span.end));
            let caps: BTreeSet<String> = (needs.into_iter().flatten())
                .flat_map(|n| caps_of(n, effective, outside, 0))
                .collect();
            let why = match change {
                Some(why) => why,
                None if caps.is_empty() => continue,
                None => {
                    let caps: Vec<&str> = caps.iter().map(String::as_str).collect();
                    format!("uses {}", caps.join(", "))
                }
            };
            let message = format!(
                "this argument {why}, but native code leaves out `debug` and its arguments, so that would happen only under `kavach run`: call it before `debug` and pass the result (spec 1.10)"
            );
            self.warn(span, Code::Check, &message);
        }
    }
}
