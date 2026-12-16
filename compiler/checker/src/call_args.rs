// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Matching a call's arguments to its parameters (spec 3.2): positional
//! ones in order, named ones by name, each checked against its type.

use crate::checker::Checker;
use crate::list_edits::POSITION;
use crate::ty::Ty;
use kavach_ast::{Arg, Code, Span};

impl Checker<'_> {
    /// Matches arguments to parameters `(name, type, has_default)`.
    /// Positional ones fill parameters in order, named ones by name.
    pub(crate) fn args(
        &mut self,
        args: &[Arg],
        params: &[(String, Ty, bool)],
        span: Span,
        owner: &str,
        what: &str,
    ) {
        self.args_with(args, params, &[], span, owner, what);
    }

    /// Like `args`; `secret` says which parameters may receive a secret
    /// (spec 8.7). Any other parameter refuses one.
    pub(crate) fn args_with(
        &mut self,
        args: &[Arg],
        params: &[(String, Ty, bool)],
        secret: &[bool],
        span: Span,
        owner: &str,
        what: &str,
    ) {
        // `total(4, 8, 15)` for `fn total(prices: [Int])`: Kavach has no
        // rest parameters, so the values go in a list (spec 3.1).
        if let [(name, Ty::List(_), _)] = params
            && args.len() > 1
            && args.iter().all(|a| a.name.is_none())
        {
            let called = owner.trim_matches('`');
            self.error(
                    span,
                    Code::Arguments, format!(
                        "{owner} takes one list, `{name}`, not separate values: put them in a list, as in `{called}([…])` (spec 3.1)"
                    ),
                );
            for a in args {
                self.value(&a.value, None);
            }
            return;
        }
        self.secret_flow.checked.insert((span.start, span.end));
        let callee = std::mem::take(&mut self.frozen.callee);
        let mut filled = vec![false; params.len()];
        let mut next = 0;
        // A built-in method passes on the errors of the functions it is
        // given, not of those used inside its arguments (spec 5.2).
        let mut passing = self.rethrow.take();
        for a in args {
            let index = match &a.name {
                Some(n) => match params.iter().position(|p| p.0 == n.name) {
                    Some(i) => i,
                    None => {
                        let (code, message) = match crate::fields::gone_field(owner, &n.name) {
                            Some(gone) => (Code::AgentSetting, gone.to_string()),
                            None if what == "field" => {
                                (Code::NoField, format!("{owner} has no {what} `{}`", n.name))
                            }
                            None => (
                                Code::Arguments,
                                format!(
                                    "{owner} has no {what} `{}`{}",
                                    n.name,
                                    self.request_help(callee, &n.name)
                                ),
                            ),
                        };
                        self.error(n.span, code, message);
                        self.value(&a.value, None);
                        continue;
                    }
                },
                None => {
                    next += 1;
                    if next > params.len() {
                        self.error(
                            a.value.span,
                            Code::Arguments,
                            format!("too many arguments: {owner} takes {}", params.len()),
                        );
                        self.value(&a.value, None);
                        continue;
                    }
                    next - 1
                }
            };
            if filled[index] {
                self.error(
                    a.value.span,
                    Code::Duplicate,
                    format!("`{}` is given twice", params[index].0),
                );
            }
            filled[index] = true;
            let want = &params[index].1;
            let actual = self.value(&a.value, Some(want));
            self.rethrow = passing.take();
            self.frozen.at = Some((callee, index, a.value.span));
            self.frozen.at_name = crate::frozen::shown(&a.value);
            let fits = self.fits(&actual, want, crate::fits::Flow::Value(&a.value))
                || self.number_as_tensor(&a.value, &actual, want)
                || self.c_utf16(callee, &actual, want)
                || what == POSITION && self.range_as_places(&a.value, &actual, want);
            self.frozen.at = None;
            if !fits && !(what == POSITION && self.not_a_position(&a.value, &actual, want)) {
                self.mismatch(&a.value, want, &actual);
            }
            passing = self.rethrow.take();
            // A `T` given nothing has no type either.
            let open = self.inf.is_open(want);
            let actual = match open {
                true => self.some_value(&a.value, actual, "use"),
                false => actual,
            };
            if !secret.get(index).copied().unwrap_or(false) {
                self.check_secret_arg(&a.value, what, &params[index].0, owner);
            }
        }
        self.rethrow = passing;
        for (p, done) in params.iter().zip(filled) {
            if !done && !p.2 {
                self.error(
                    span,
                    Code::Arguments,
                    format!("missing {what} `{}` for {owner}", p.0),
                );
            }
        }
    }
}
