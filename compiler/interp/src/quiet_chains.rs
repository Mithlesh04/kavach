// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Chains whose steps are all quiet and can't fail or panic (spec 6.1),
//! read item by item as a stream is: by a `for`, a slice, or `min`,
//! `max`, `contains` and `index_of` over whole numbers, or `first` and
//! `is_empty`. Nothing can tell
//! in which order such steps run, so no list is built.

use crate::interp::Interp;
use crate::streams::Stream;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Arg, Expr, Span};
use kavach_checker::{STREAM_SLICE, quiet_chain, written_slice};

impl<'a> Interp<'a> {
    /// Chain `e` as a stream; `None` when it isn't such a chain. With
    /// `reads_all`, one step may panic (`kavach_checker::quiet_chain`).
    pub(crate) fn quiet_stream(
        &mut self,
        e: &'a Expr,
        reads_all: bool,
    ) -> Option<Result<Stream<'a>, Flow<'a>>> {
        let (steps, root) = quiet_chain(e, &self.c.chain_steps, reads_all)?;
        Some(self.stream_through(&steps, root))
    }

    fn stream_through(
        &mut self,
        steps: &[(&'a Expr, &'a str, Option<&'a Expr>)],
        root: &'a Expr,
    ) -> Result<Stream<'a>, Flow<'a>> {
        let mut v = self.eval(root)?;
        for (call, name, g) in steps.iter().rev() {
            v = match (*name, g) {
                (STREAM_SLICE, Some(part)) => {
                    let part = self.part(part)?;
                    self.stream_slice(v, &part, call.span)?
                }
                _ => {
                    let f = g.map(|g| self.eval(g)).transpose()?;
                    self.stream_method(v, name, f.into_iter().collect(), call.span)?
                }
            };
        }
        self.as_stream(v, root.span)
    }

    /// `base[index]`, a slice at the end of such a chain, as its list.
    pub(crate) fn quiet_slice(
        &mut self,
        base: &'a Expr,
        index: &'a Expr,
        span: Span,
    ) -> Option<Eval<'a>> {
        if !written_slice(index) {
            return None;
        }
        let s = match self.quiet_stream(base, false)? {
            Ok(s) => s,
            Err(stop) => return Some(Err(stop)),
        };
        let cut = |me: &mut Self| {
            let part = me.part(index)?;
            let cut = me.stream_slice(Value::Stream(s), &part, span)?;
            me.stream_method(cut, "to_list", Vec::new(), span)
        };
        Some(cut(self))
    }

    /// `base.name(args)`, a method that reads such a chain.
    pub(crate) fn quiet_read(
        &mut self,
        base: &'a Expr,
        name: &str,
        args: &'a [Arg],
        span: Span,
    ) -> Option<Eval<'a>> {
        let s = match self.quiet_stream(base, matches!(name, "min" | "max"))? {
            Ok(s) => s,
            Err(stop) => return Some(Err(stop)),
        };
        let read = |me: &mut Self| {
            // The first item answers: the rest aren't read.
            if matches!(name, "first" | "is_empty") {
                let first = me.pull(&s, span)?;
                return Ok(match name {
                    "first" => first.unwrap_or(Value::None),
                    _ => Value::Bool(first.is_none()),
                });
            }
            let args = args.iter().map(|a| me.eval(&a.value));
            let args = args.collect::<Result<Vec<_>, _>>()?;
            me.stream_method(Value::Stream(s), name, args, span)
        };
        Some(read(self))
    }
}
