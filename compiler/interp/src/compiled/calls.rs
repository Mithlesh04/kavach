// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls compiled, each as `call` works it out, for a call with nothing
//! special about it: not answered without calling, no GPU call or sum per
//! key, no `inout` argument whose keys call something. Here a call by
//! name: a program's function that isn't generic, a built-in function,
//! a record or variant made. Method calls are in `methods.rs`; every
//! other call runs `call_expr`, as the tree walk does.

use super::{Code, plain};
use crate::interp::Interp;
use crate::value::{Eval, Flow};
use kavach_ast::*;
use kavach_resolver::DefKind;

/// A call's arguments: each one's name, if it has one, and its code.
pub(super) type ArgCodes<'a> = Vec<(Option<&'a str>, Code<'a>)>;

impl<'a> Interp<'a> {
    /// The code for the call `e`, `callee(args)`.
    pub(super) fn call_code(&self, e: &'a Expr, callee: &'a Expr, args: &'a [Arg]) -> Code<'a> {
        let plain_call = !self.tables.special(e.span)
            && args.iter().all(|a| a.value.has_plain_keys())
            && kavach_checker::grouped_sum(e, &self.c.expr_types, &self.c.resolution).is_none();
        let code = match &callee.kind {
            ExprKind::Name(id) if plain_call => self.name_call_code(e, id, args),
            ExprKind::Field { base, name, .. } if plain_call => {
                self.method_code(e, callee, (base, name))
            }
            _ => None,
        };
        code.unwrap_or_else(|| plain(e, move |i| i.call_expr(e, callee, args)))
    }

    pub(super) fn arg_codes(&self, args: &'a [Arg]) -> ArgCodes<'a> {
        let name = |a: &'a Arg| a.name.as_ref().map(|n| n.name.as_str());
        args.iter()
            .map(|a| (name(a), self.expr_code(&a.value)))
            .collect()
    }

    /// `f(args)`, by the name `f`.
    fn name_call_code(&self, e: &'a Expr, id: &'a Ident, args: &'a [Arg]) -> Option<Code<'a>> {
        let def = self.use_at(id.span.start)?;
        // `print` and `debug` show an error's context (spec 5.7).
        if id.name == "print" || id.name == "debug" {
            return None;
        }
        let codes = self.arg_codes(args);
        let span = e.span;
        let c = self.c;
        let d = &c.resolution.defs[def];
        Some(match d.kind {
            DefKind::Fn => {
                let f = *self.fns.get(&def)?;
                if !f.generics.is_empty() {
                    return None;
                }
                let inout = f.params.iter().any(|p| p.is_inout);
                plain(e, move |i| {
                    let values = match i.arg_values(&codes) {
                        Ok(values) => values,
                        Err(stop) => return i.call_made(Err(stop), span),
                    };
                    if inout && let Err(stop) = i.lend_inout(f, args, &Vec::new(), span) {
                        return i.call_made(Err(stop), span);
                    }
                    let returned = match i.call_fn(f, None, values, span) {
                        Ok(v) => i.write_back(args, Vec::new(), span).map(|()| v),
                        stopped => stopped,
                    };
                    i.call_made(returned, span)
                })
            }
            // `ask` takes its call too (spec 8.4).
            DefKind::Builtin if d.name != "ask" => {
                let name = d.name.as_str();
                plain(e, move |i| match i.arg_values(&codes) {
                    Ok(values) => {
                        let made = i.builtin_fn(name, values, span);
                        i.call_made(made, span)
                    }
                    Err(stop) => i.call_made(Err(stop), span),
                })
            }
            DefKind::Type | DefKind::Variant { .. } => {
                let (of, variant) = match d.kind {
                    DefKind::Variant { of } => (of, Some(id.name.as_str())),
                    _ => (def, None),
                };
                plain(e, move |i| match i.arg_values(&codes) {
                    Ok(values) => {
                        let made = i.construct(of, variant, values, span);
                        i.call_made(made, span)
                    }
                    Err(stop) => i.call_made(Err(stop), span),
                })
            }
            _ => return None,
        })
    }

    /// The values of a call's arguments, in a spare list.
    pub(super) fn arg_values(
        &mut self,
        codes: &ArgCodes<'a>,
    ) -> Result<crate::calls::Args<'a>, Flow<'a>> {
        let mut values = match codes.is_empty() {
            true => Vec::new(),
            false => self.spare_args(),
        };
        for (name, code) in codes {
            match code(self) {
                Ok(v) => values.push((*name, v)),
                Err(stop) => return Err(stop),
            }
        }
        Ok(values)
    }

    /// What a call that gave `returned` gives, as `call_expr` has it.
    pub(super) fn call_made(&mut self, returned: Eval<'a>, span: Span) -> Eval<'a> {
        match returned {
            Ok(made) => self.limited(span, made),
            Err(Flow::Fail(err)) => self.unhandled(err, span),
            stopped => stopped,
        }
    }
}
