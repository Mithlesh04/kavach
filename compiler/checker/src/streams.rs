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
use kavach_ast::{Code, Expr, ExprKind, Span};

/// A stream's methods that give a new stream: nothing is read yet.
pub const STREAM_STEPS: [&str; 4] = ["map", "filter", "flat_map", "enumerate"];

/// A stream's methods that read it.
pub const STREAM_READS: [&str; 14] = [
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
    "fold",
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

    /// Why stream `recv`'s method `name` doesn't take its items, when the
    /// stream has the method (spec 2.22): `join` needs text or `Char`s,
    /// and `min` and `max` items with an order.
    pub(crate) fn stream_item_lacks(&self, recv: &Ty, name: &str) -> Option<String> {
        let Ty::Builtin("Stream", args) = recv else {
            return None;
        };
        let item = self.inf.resolve(args.first()?);
        let shown = self.show(&item);
        match name {
            "join" => Some(format!(
                "`join` joins text, and these items are `{shown}`: make each one text first, as `s.map(x => String(x)).join(\"-\")` (spec 2.22)"
            )),
            "min" | "max" => Some(format!(
                "`{name}` needs items with an order, and `{shown}` has none: give it one with `Comparable` (spec 2.16), or map each item to a key that has one (spec 2.22)"
            )),
            _ => None,
        }
    }
}

impl Checker<'_> {
    /// The type of `base`, the receiver of method `method`. A stream
    /// opened by a call that can fail, read or stepped by the method, is
    /// the stream: the method's call passes the error on (`opened_error`),
    /// so `try fs.lines(p).count(f)` sends a failed open or read to its
    /// `try` (spec 2.22).
    pub(crate) fn stream_base(&mut self, base: &Expr, method: &str) -> Ty {
        let t = self.infer(base, None);
        match self.opened_by(&t, method) {
            Some(ok) => ok,
            None => self.handled(base, t),
        }
    }

    /// The stream a call of type `t` opens, when it can fail and `method`
    /// steps or reads it.
    fn opened_by(&mut self, t: &Ty, method: &str) -> Option<Ty> {
        let Ty::Result(ok, _) = t else {
            return None;
        };
        let stepped = STREAM_STEPS.contains(&method) || STREAM_READS.contains(&method);
        (stepped && is_stream(&self.inf.resolve(ok))).then(|| (**ok).clone())
    }

    /// `t`, the type of method `method`'s call on `base`, with the error of
    /// the call that opened the stream `base` is, when it is one.
    pub(crate) fn opened_error(&mut self, base: &Expr, method: &str, t: Ty, span: Span) -> Ty {
        let Some(Ty::Result(ok, err)) = self.type_at(base.type_span()) else {
            return t;
        };
        if self
            .opened_by(&Ty::Result(ok, err.clone()), method)
            .is_none()
        {
            return t;
        }
        let err = *err;
        match t {
            Ty::Result(ok, own) => {
                if !self.inf.unify(&own, &err) {
                    let (a, b) = (self.show(&err), self.show(&own));
                    self.error(span, Code::Check, format!("the stream fails with `{a}` and the function given here with `{b}`: give them one error type (spec 5.2)"));
                }
                Ty::Result(ok, own)
            }
            Ty::Error => Ty::Error,
            t => Ty::Result(Box::new(t), Box::new(err)),
        }
    }

    /// A stream printed, compared with `==` or `!=`, or indexed: each
    /// needs every item, so it is an error that says to keep them with
    /// `.to_list()` first (spec 2.22). `what` is the use, `t` the value's
    /// type.
    pub(crate) fn stream_misuse(&mut self, e: &Expr, t: &Ty, what: &str) -> bool {
        if !is_stream(&self.inf.resolve(t)) {
            return false;
        }
        let name = match &e.kind {
            ExprKind::Name(id) => id.name.as_str(),
            _ => "s",
        };
        let fix = match what {
            "index" => format!(
                "`{name}[i]` needs the items before it: write `{name}.to_list()[i]` to keep them all in memory"
            ),
            "print" => format!(
                "printing a stream needs every item: print `{name}.to_list()` to keep them all in memory"
            ),
            op => format!(
                "`{op}` on a stream needs every item: compare `{name}.to_list()` to keep them all in memory"
            ),
        };
        // `==` is an operator a stream doesn't have (spec 13.6).
        let code = match what {
            "index" | "print" => Code::TypeMismatch,
            _ => Code::Operators,
        };
        self.error(e.span, code, format!("{fix} (spec 2.22)"));
        true
    }
}
