// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Matching a call's arguments to its parameters (spec 3.2): positional
//! ones in order, named ones by name, each checked against its type.

use crate::checker::Checker;
use crate::list_edits::POSITION;
use crate::ty::Ty;
use kavach_ast::{Arg, Code, Expr, ExprKind, Span};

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

    /// `(status: Int, body: String)`, what a call that has too many or too
    /// few arguments takes; nothing for a record's fields and a long list.
    fn takes(&self, params: &[(String, Ty, bool)], what: &str) -> String {
        if what != "argument" || params.is_empty() || params.len() > 6 {
            return String::new();
        }
        let each: Vec<String> = (params.iter())
            .map(|(name, ty, default)| {
                let rest = if *default { " = …" } else { "" };
                // A built-in method's parameters have no names.
                match name.starts_with("argument ") {
                    true => format!("{}{rest}", self.show(ty)),
                    false => format!("{name}: {}{rest}", self.show(ty)),
                }
            })
            .collect();
        format!("`({})`", each.join(", "))
    }

    /// Like `args`; `secret` says which parameters may receive a secret
    /// (spec 8.7). Any other parameter refuses one. Whether every argument
    /// fits.
    pub(crate) fn args_with(
        &mut self,
        args: &[Arg],
        params: &[(String, Ty, bool)],
        secret: &[bool],
        span: Span,
        owner: &str,
        what: &str,
    ) -> bool {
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
            return false;
        }
        // The messages of the arguments of another type, and whether there
        // are too many or too few: then that one message says it, as each
        // after a missing one is in another's place (spec 13.6).
        let mut unfit: Vec<std::ops::Range<usize>> = Vec::new();
        let mut miscounted = false;
        // Whether a name no parameter has is given: the one it is meant
        // for isn't missing too.
        let mut misnamed = false;
        self.secret_flow.checked.insert((span.start, span.end));
        let callee = std::mem::take(&mut self.frozen.callee);
        let two_way = std::mem::take(&mut self.sizes.two_way);
        let takes_floats = std::mem::take(&mut self.sizes.takes_floats);
        let base = self.sizes.literal_base.take();
        let held = self.sizes.made.base.take();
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
                        // `onClick` for `on_click` (spec 1.5).
                        let names = params.iter().map(|p| p.0.as_str());
                        let meant = kavach_resolver::same_but_case(&n.name, names)
                            .map_or(String::new(), |m| format!("; did you mean `{m}`?"));
                        let (code, message) = match crate::fields::gone_field(owner, &n.name) {
                            Some(gone) => (Code::AgentSetting, gone.to_string()),
                            None if what == "field" => (
                                Code::NoField,
                                format!("{owner} has no {what} `{}`{meant}", n.name),
                            ),
                            None => (
                                Code::Arguments,
                                format!(
                                    "{owner} has no {what} `{}`{}",
                                    n.name,
                                    match (meant.is_empty(), self.request_help(callee, &n.name)) {
                                        (false, _) => meant,
                                        (true, help) if !help.is_empty() => help,
                                        _ => match self.takes(params, what) {
                                            list if list.is_empty() => list,
                                            list => format!("; it takes {list}"),
                                        },
                                    }
                                ),
                            ),
                        };
                        self.error(n.span, code, message);
                        misnamed = true;
                        self.stray(&a.value);
                        continue;
                    }
                },
                None => {
                    next += 1;
                    if next > params.len() {
                        if !std::mem::replace(&mut miscounted, true) {
                            self.error(
                                a.value.span,
                                Code::Arguments,
                                match self.takes(params, what) {
                                    list if list.is_empty() => {
                                        format!(
                                            "too many arguments: {owner} takes {}",
                                            params.len()
                                        )
                                    }
                                    list => format!(
                                        "too many arguments: {owner} takes {}: {list}",
                                        params.len()
                                    ),
                                },
                            );
                        }
                        self.stray(&a.value);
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
            if two_way.get(index) == Some(&true) {
                self.debug_change(|| {
                    let given = crate::frozen::who(&crate::frozen::shown(&a.value));
                    format!("gives {given} to an `inout` parameter")
                });
            }
            let want = &params[index].1;
            let whole = match takes_floats {
                true => self.whole_as_float(&a.value, want),
                false => self.whole_given(&a.value, want),
            };
            let actual = match whole {
                Some(float) => float,
                None => {
                    let hint = self.worked_out(want);
                    let actual = self.value(&a.value, Some(&hint));
                    // A `T` given nothing has no type either.
                    match self.inf.is_open(want) {
                        true => self.some_value(&a.value, actual, "use"),
                        false => actual,
                    }
                }
            };
            self.rethrow = passing.take();
            self.frozen.at = Some((callee, index, a.value.span));
            self.frozen.at_name = crate::frozen::shown(&a.value);
            let fits = self.fits(&actual, want, crate::fits::Flow::Value(&a.value))
                // An `inout` one comes back, with any `Int` in it.
                || !two_way.get(index).is_some_and(|w| *w)
                    && self.range_given(&a.value, &actual, want)
                || self.number_as_tensor(&a.value, &actual, want)
                || self.c_utf16(callee, &actual, want)
                || what == POSITION && self.range_as_places(&a.value, &actual, want);
            self.frozen.at = None;
            if !fits && !(what == POSITION && self.not_a_position(&a.value, &actual, want)) {
                let before = self.errors.len();
                let back = two_way.get(index) == Some(&true);
                let told = (self.pointed_base(&base, &a.value, want, &actual))
                    .or_else(|| self.untyped_holder(held.as_ref()?, &a.value, want, &actual))
                    .or_else(|| self.range_back(&a.value, want, &actual).filter(|_| back));
                match told {
                    Some(message) => self.error(a.value.span, Code::TypeMismatch, message),
                    None => self.mismatch(&a.value, want, &actual),
                }
                // Which parameter it is, when the message is the two types
                // alone: `expected `Bool`, found `Int` for `reuse_port``.
                if what == "argument"
                    && a.name.is_none()
                    && !params[index].0.starts_with("argument ")
                    && let [e] = &mut self.errors[before..]
                    && e.message.starts_with("expected `")
                    && e.message.ends_with('`')
                    && e.message.matches('`').count() == 4
                {
                    e.message += &format!(" for `{}`", params[index].0);
                }
                unfit.push(before..self.errors.len());
            }
            passing = self.rethrow.take();
            if !secret.get(index).copied().unwrap_or(false) {
                self.check_secret_arg(&a.value, what, &params[index].0, owner);
            }
        }
        self.rethrow = passing;
        let mut told = false;
        for (p, done) in params.iter().zip(filled) {
            if !done && !p.2 {
                miscounted = true;
                if misnamed {
                    continue;
                }
                let shown = match std::mem::replace(&mut told, true) {
                    true => String::new(),
                    false => match self.takes(params, what) {
                        list if list.is_empty() => list,
                        list => format!(", which takes {list}"),
                    },
                };
                self.error(
                    span,
                    Code::Arguments,
                    match p.0.starts_with("argument ") {
                        true => format!("missing {} for {owner}{shown}", p.0),
                        false => format!("missing {what} `{}` for {owner}{shown}", p.0),
                    },
                );
            }
        }
        if miscounted && what != "field" {
            for r in unfit.iter().rev() {
                self.errors.drain(r.clone());
            }
        }
        unfit.is_empty() && !miscounted && !misnamed
    }

    /// Checks `x`, given where no parameter takes it: a lambda's names
    /// would have no types, which is no mistake of its own.
    fn stray(&mut self, x: &Expr) {
        if !matches!(x.kind, ExprKind::Lambda { .. } | ExprKind::DotLambda(_)) {
            self.value(x, None);
        }
    }
}
