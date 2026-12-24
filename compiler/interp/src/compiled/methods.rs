// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Method calls compiled, `base.name(args)`, as `call` works them out: a
//! standard module's function, a type's own function or variant, a
//! method that changes its receiver in place, or a method on a value.
//! The receiver is worked out before the arguments (spec 3.10), as
//! `receiver_first` does.

use super::{Code, plain};
use crate::interp::Interp;
use crate::receivers::Receiver;
use crate::value::Value;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::cell::Cell;

/// How a method call's receiver is worked out.
enum First<'a> {
    /// Not at all: `Point.origin()`, a type's or a built-in's function.
    Later,
    /// The place a method that changes it in place changes.
    Place,
    /// Its value: a stream's or an optional's `any` through
    /// `method_value` when `true`, else straight to `method_plain`.
    Value(Code<'a>, bool),
}

impl<'a> Interp<'a> {
    pub(super) fn method_code(
        &self,
        e: &'a Expr,
        callee: &'a Expr,
        (base, name): (&'a Expr, &'a Ident),
    ) -> Option<Code<'a>> {
        let ExprKind::Call { args, generics, .. } = &e.kind else {
            return None;
        };
        // `timeout` times the call it is on; a range's `to_list`.
        let ranged = matches!(
            base.kind,
            ExprKind::Binary(BinaryOp::Range | BinaryOp::RangeInclusive, ..)
        );
        if name.name == "timeout" || ranged && name.name == "to_list" {
            return None;
        }
        let mut later = false;
        if let ExprKind::Name(id) = &base.kind {
            let def = self.use_at(id.span.start)?;
            match self.c.resolution.defs[def].kind {
                DefKind::Local { .. } | DefKind::Param => {}
                DefKind::Result | DefKind::Variant { .. } | DefKind::Field => return None,
                _ => later = true,
            }
            if let Some(module) = self.std_modules.get(&def) {
                return (module != "gpu")
                    .then(|| self.module_code(e, module, (name, args, generics)));
            }
        }
        let at = (base.span.start, base.span.end);
        let first = if later {
            First::Later
        } else if self.in_place(base, name) || self.c.inout_receivers.contains(&at) {
            First::Place
        } else {
            // A stream's methods, and an optional's `any`.
            let whole = match self.type_at(&base.type_key()) {
                Some(kavach_checker::Ty::Result(ok, _)) => kavach_checker::is_stream(ok),
                Some(kavach_checker::Ty::Optional(_)) => name.name == "any",
                Some(t) => kavach_checker::is_stream(t),
                None => false,
            };
            First::Value(self.expr_code(base), whole)
        };
        let (codes, span) = (self.arg_codes(args), e.span);
        let last = Cell::new(None);
        Some(plain(e, move |i| {
            // A receiver worked out already (`receivers.rs`).
            if i.held_receiver.is_some() {
                return i.call_expr(e, callee, args);
            }
            let (first, whole) = match &first {
                First::Later => (Receiver::Later, false),
                First::Place => match i.place(base, span) {
                    Ok(place) => (Receiver::Place(place), false),
                    Err(stop) => return i.call_made(Err(stop), span),
                },
                First::Value(code, whole) => match code(i) {
                    Ok(v @ Value::Context(..)) => {
                        let v = crate::error_values::bare(&v).clone();
                        (Receiver::Value(v), *whole)
                    }
                    Ok(v) => (Receiver::Value(v), *whole),
                    stopped => return i.call_made(stopped, span),
                },
            };
            let values = match i.arg_values(&codes) {
                Ok(values) => values,
                Err(stop) => return i.call_made(Err(stop), span),
            };
            i.inout_out.clear();
            let called = match (first, whole) {
                (Receiver::Value(v), true) => i.method_value(e, base, name, generics, values, v),
                (Receiver::Value(v), false) => match own_method(i, &last, &v, &name.name) {
                    Some(f) => {
                        i.method_generics(f, e);
                        i.call_fn(f, Some(v), values, span)
                    }
                    None => i.method_plain(e, name, generics, values, v),
                },
                (first, _) => i.method(e, base, name, generics, values, first),
            };
            let returned = match called {
                Ok(v) => {
                    let v = i.kernel_len(e, &name.name, v);
                    i.write_back(args, Vec::new(), span).map(|()| v)
                }
                stopped => stopped,
            };
            i.call_made(returned, span)
        }))
    }

    /// `module.name(args)`, a standard module's function (spec 14).
    fn module_code(
        &self,
        e: &'a Expr,
        module: &str,
        (name, args, generics): (&'a Ident, &'a [Arg], &'a [TypeExpr]),
    ) -> Code<'a> {
        let (module, codes, span) = (module.to_string(), self.arg_codes(args), e.span);
        plain(e, move |i| match i.arg_values(&codes) {
            Ok(values) => {
                let made = i.module_call(&module, &name.name, generics, values, e);
                i.call_made(made, span)
            }
            Err(stop) => i.call_made(Err(stop), span),
        })
    }
}

/// The program's own method `name` of `v`, a record or a variant, as
/// `method_plain` finds it; `last` is the one this call found last, by
/// its type.
fn own_method<'a>(
    i: &Interp<'a>,
    last: &Cell<Option<(DefId, &'a FnDecl)>>,
    v: &Value<'a>,
    name: &str,
) -> Option<&'a FnDecl> {
    let def = match v {
        Value::Record { def, .. } => *def,
        Value::Variant { union, .. } => *union,
        _ => return None,
    };
    if let Some((d, f)) = last.get()
        && d == def
    {
        return Some(f);
    }
    let f = i.methods.get(&def).and_then(|m| m.get(name)).copied()?;
    last.set(Some((def, f)));
    Some(f)
}
