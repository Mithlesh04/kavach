// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Stream<T>` (spec 2.22, decision 0177): a source of `T`s read one at a
//! time. It has the list methods that read the items in order, with the
//! same names; a list, a range or a receiver fits where one is expected
//! (`fits.rs`). That it is read once is `streams_once.rs`.

use crate::builtins::MethodSig;
use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Expr, ExprKind};

/// A stream's methods that give a new stream: nothing is read yet.
pub const STREAM_STEPS: [&str; 4] = ["map", "filter", "flat_map", "enumerate"];

/// A stream's methods that read it.
pub const STREAM_READS: [&str; 13] = [
    "sum",
    "count",
    "any",
    "all",
    "find",
    "find_index",
    "contains",
    "index_of",
    "min",
    "max",
    "for_each",
    "join",
    "to_list",
];

/// The item type of a value that fits where a stream is expected: a
/// list, a range or a channel's receiver (spec 2.22).
pub(crate) fn source_item(t: &Ty) -> Option<Ty> {
    match t {
        Ty::List(x) | Ty::Range(x) => Some((**x).clone()),
        Ty::Builtin("Receiver", xs) => xs.first().cloned(),
        _ => None,
    }
}

/// Whether `t` is a stream.
pub fn is_stream(t: &Ty) -> bool {
    matches!(t, Ty::Builtin("Stream", _))
}

/// Why a list method a stream doesn't have needs `.to_list()` first: it
/// needs every item (spec 2.22).
pub(crate) fn needs_list(recv: &Ty, base: &Expr, method: &str) -> Option<String> {
    if !is_stream(recv) {
        return None;
    }
    let name = match &base.kind {
        ExprKind::Name(id) => id.name.as_str(),
        _ => "s",
    };
    Some(format!(
        "`{method}` needs every item: write `{name}.to_list().{method}(…)` to keep them all in memory (spec 2.22)"
    ))
}

impl Checker<'_> {
    /// A stream's method: as the list's of the same name, a step giving a
    /// stream of what the list's would hold.
    pub(crate) fn stream_method(&mut self, recv: &Ty, name: &str) -> Option<MethodSig> {
        let Ty::Builtin("Stream", args) = recv else {
            return None;
        };
        let item = args.first().cloned().unwrap_or(Ty::Error);
        let list = Ty::List(Box::new(item));
        if name == "to_list" {
            return Some(MethodSig {
                params: Vec::new(),
                ret: list,
                named: Vec::new(),
            });
        }
        let step = STREAM_STEPS.contains(&name);
        if !step && !STREAM_READS.contains(&name) {
            return None;
        }
        let mut m = self.builtin_method(&list, name)?;
        if step && let Ty::List(made) = m.ret {
            m.ret = Ty::Builtin("Stream", vec![*made]);
        }
        Some(m)
    }
}
