// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values read from JSON through generic code (spec 2.12):
//! `json.decode<T>` of a type parameter is checked where `T` becomes a
//! real type, at the generic call, as it is when the type is written out.
//! A generic function that reads a type parameter from JSON passes that on
//! to whatever calls it with another type parameter, until a real type
//! arrives: `http.get_json<T>` learns at build time that its `T` can't
//! hold a function. `ask<T>` is followed the same way, for a `T` that
//! holds itself and so has no schema (spec 8.4).

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Span};
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// A call of a generic function: the function it is in, the one it calls,
/// each type parameter with its type there, and where.
pub(crate) type GenericCall = (Option<DefId>, DefId, Vec<(DefId, Ty)>, Span);

/// A type read from JSON, now real, and where: the read itself, or a
/// generic call, with the function called and its type parameter.
type Arrival = (Ty, Span, Option<(DefId, DefId)>);

impl Checker<'_> {
    pub(crate) fn check_generic_json(&mut self) {
        let calls = std::mem::take(&mut self.generic_calls);
        let reads = std::mem::take(&mut self.json_reads);
        for (t, span, through) in self.arrivals(reads, &calls) {
            let Some((callee, param)) = through else {
                if let Some(why) = self.not_decodable(&t)
                    && !self.errors.iter().any(|e| e.span == span)
                {
                    self.error(span, Code::TypeMismatch, why);
                }
                continue;
            };
            let name = self.res.defs[callee].name.clone();
            let call = format!("`{name}`, which reads its type from JSON,");
            // A call gives its `T` without limits, so nothing would check
            // them there (spec 2.12).
            if crate::made_unions::holds_limit(&t) {
                let message = format!(
                    "`{name}` reads its `{}` from JSON, and doesn't get the limit of `{}`, so nothing would check it: read it without the limit, then make the limited value with `try` (spec 2.12)",
                    self.res.defs[param].name,
                    self.show(&t)
                );
                self.error(span, Code::TypeMismatch, message);
                continue;
            }
            self.check_decode_access(&t, span, &call);
            if let Some(why) = self.not_decodable(&t) {
                let param_name = &self.res.defs[param].name;
                let message = format!(
                    "`{name}` reads its `{param_name}` from JSON, and here that is `{}`: {why}",
                    self.show(&t)
                );
                self.error(span, Code::TypeMismatch, message);
            }
        }
        // An `ask<T>` sends `T`'s schema (spec 8.4), which a type that
        // holds itself doesn't have (2.12): refused at the `ask`.
        let asks = std::mem::take(&mut self.ask_reads);
        for (t, span, through) in self.arrivals(asks, &calls) {
            let Some(why) = self.no_ask_schema(&t) else {
                continue;
            };
            if self.errors.iter().any(|e| e.span == span) {
                continue;
            }
            let message = match through {
                Some((callee, param)) => format!(
                    "`{}` asks a model for its `{}`, and here that is `{}`: {why}",
                    self.res.defs[callee].name,
                    self.res.defs[param].name,
                    self.show(&t)
                ),
                None => why,
            };
            self.error(span, Code::TypeMismatch, message);
        }
    }

    /// The real types that `reads` come to: at once, or where a generic
    /// call gives a type parameter they read a real type, followed until
    /// no function learns of another parameter it reads. Each call and
    /// parameter once.
    fn arrivals(
        &self,
        reads: Vec<(Option<DefId>, Ty, Span)>,
        calls: &[GenericCall],
    ) -> Vec<Arrival> {
        let mut found = Vec::new();
        // The type parameters each function reads.
        let mut wanted: HashMap<Option<DefId>, HashSet<DefId>> = HashMap::new();
        for (f, ty, span) in reads {
            let params = self.inf.params(&ty);
            if params.is_empty() {
                // Known only now, after the call was checked.
                found.push((self.inf.resolve(&ty), span, None));
            }
            wanted.entry(f).or_default().extend(params);
        }
        let mut seen = HashSet::new();
        loop {
            let mut grew = false;
            for (caller, callee, args, span) in calls {
                let read = wanted.get(&Some(*callee)).cloned().unwrap_or_default();
                for (param, ty) in args.iter().filter(|(p, _)| read.contains(p)) {
                    let inner = self.inf.params(ty);
                    let whole = self.inf.resolve_keep(ty);
                    // A limit, as `n` in `[Int]<max: n>`, is no type.
                    if matches!(whole, Ty::Num(_)) {
                        continue;
                    }
                    let limited = crate::made_unions::holds_limit(&whole);
                    if limited && seen.insert((span.start, *param)) {
                        found.push((whole, *span, Some((*callee, *param))));
                    }
                    if !inner.is_empty() {
                        // Another type parameter: its own callers decide.
                        let mine = wanted.entry(*caller).or_default();
                        let before = mine.len();
                        mine.extend(inner);
                        grew |= mine.len() > before;
                    } else if seen.insert((span.start, *param)) {
                        let t = self.inf.resolve(ty);
                        found.push((t, *span, Some((*callee, *param))));
                    }
                }
            }
            // Until no function learns of another parameter it reads.
            if !grew {
                break;
            }
        }
        found
    }
}
