// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Generic calls whose types grow (spec 2.9): a generic function is
//! compiled once for each type it is called with, so a call that gives a
//! type made from the caller's own type parameter (`[T]` for `T`) and
//! comes back to the caller would need new copies without end.
//!
//! Each type parameter is a node. A call gives each of the callee's
//! parameters a type; for each of the caller's parameters in that type,
//! there is an edge from it to the callee's parameter, which grows when
//! the type is more than the parameter itself. An edge that grows and lies
//! on a cycle is the error.

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

impl Checker<'_> {
    pub(crate) fn check_growing_calls(&mut self) {
        // From each type parameter: the parameters it is given to.
        let mut edges: HashMap<DefId, Vec<DefId>> = HashMap::new();
        let mut growing = Vec::new();
        for (caller, callee, args, span) in &self.generic_calls {
            if caller.is_none() {
                continue;
            }
            for (to, ty) in args {
                let ty = self.inf.resolve(ty);
                for from in self.inf.params(&ty) {
                    edges.entry(from).or_default().push(*to);
                    if ty != Ty::Param(from) {
                        growing.push((from, *to, *callee, ty.clone(), *span));
                    }
                }
            }
        }
        let mut told = HashSet::new();
        for (from, to, callee, ty, span) in growing {
            if !reaches(&edges, to, from) || !told.insert(span.start) {
                continue;
            }
            let (t, p, f) = (
                self.show(&ty),
                self.def_name(to).to_string(),
                self.def_name(callee).to_string(),
            );
            let message = match from == to {
                true => format!(
                    "`{f}` calls itself with `{t}` for `{p}`, so each call needs a new copy of it, and the copies never end: give it `{p}` (spec 2.9)"
                ),
                false => format!(
                    "this call gives `{f}` `{t}` for its parameter `{p}` (the `{}` in `{t}` is this function's), and the calls come back here, so each round needs new copies of these functions, and the copies never end (spec 2.9)",
                    self.def_name(from)
                ),
            };
            self.error(span, Code::TypeMismatch, message);
        }
    }
}

/// Whether `to` can be reached from `from` along `edges`.
fn reaches(edges: &HashMap<DefId, Vec<DefId>>, from: DefId, to: DefId) -> bool {
    let (mut seen, mut todo) = (HashSet::new(), vec![from]);
    while let Some(n) = todo.pop() {
        if n == to {
            return true;
        }
        if seen.insert(n) {
            todo.extend(edges.get(&n).into_iter().flatten().copied());
        }
    }
    false
}
