// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.reflect` (spec 14.32): the compiler worked each answer out while
//! compiling. `x.has_member(name)` is its `Bool`; `T.members()` and
//! `m.members()` read its JSON with `std.reflect`'s `members_from`. An
//! embedded file (spec 10.16) was read while compiling too.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{Expr, ExprKind, Span};
use kavach_checker::TypeOf;
use kavach_driver::Embedded;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// The answer to reflection call `e`, if it is one.
    pub(crate) fn reflected(&mut self, e: &'a Expr) -> Option<Eval<'a>> {
        let at = (e.span.start, e.span.end);
        if let Some(data) = self.c.embedded.get(&at) {
            return Some(Ok(embedded_value(data)));
        }
        if let Some(answer) = self.c.unions.type_ofs.get(&at) {
            return Some(self.type_of(e, answer));
        }
        if let Some(&has) = self.c.reflect_bools.get(&at) {
            return Some(Ok(Value::Bool(has)));
        }
        let text = self.c.reflect_texts.get(&at)?.clone();
        let f = self.fns.values().copied().find(|f| {
            f.name.name == "members_from"
                && self.c.resolution.modules[self.c.resolution.module_at(f.name.span.start)].name
                    == "std.reflect"
        })?;
        Some(self.call_fn(f, None, vec![(None, Value::Str(Rc::new(text)))], e.span))
    }

    /// `reflect.type_of(x)` (spec 14.32): known while compiling, or the
    /// type of what `x` holds.
    fn type_of(&mut self, e: &'a Expr, answer: &'a TypeOf) -> Eval<'a> {
        let ExprKind::Call { args, .. } = &e.kind else {
            return Err(self.panic("`type_of` takes one value", e.span));
        };
        let held = match answer {
            TypeOf::Known(t) => return self.type_value(&t.kind, &t.name, e.span),
            TypeOf::Held(held) => held,
            // Inside generic code: the answer for the type the running
            // call gives it (spec 14.32).
            TypeOf::Generic(ty, cases) => {
                let ty = self.concrete(ty);
                let Some((_, answer)) = cases.iter().find(|(t, _)| *t == ty) else {
                    return Err(self.panic("`type_of` found no type for this value", e.span));
                };
                return self.type_of(e, answer);
            }
            // What an `Unknown` holds (spec 2.23), by its tag.
            TypeOf::Unknown => {
                let v = self.eval(&args[0].value)?;
                let Value::Member(tag, _) = v else {
                    return Err(self.panic("`type_of` found no type for this value", e.span));
                };
                let t = self.c.unions.type_name(tag);
                return self.type_value(&t.kind, &t.name, e.span);
            }
        };
        let v = self.eval(&args[0].value)?;
        let found = match &v {
            Value::Member(tag, _) => {
                let member = &self.c.unions.members[*tag as usize];
                held.iter().find(|t| t.ty == *member)
            }
            v => held
                .iter()
                .find(|t| crate::members::holds(v, &t.ty) && self.args_fit(v, &t.ty)),
        };
        match found {
            Some(t) => self.type_value(&t.kind, &t.name, e.span),
            None => Err(self.panic("`type_of` found no type for this value", e.span)),
        }
    }

    /// A `std.reflect` `Type` of kind `kind` named `name`.
    pub(crate) fn type_value(&mut self, kind: &str, name: &str, span: Span) -> Eval<'a> {
        let f = self.fns.values().copied().find(|f| {
            f.name.name == "type_from"
                && self.c.resolution.modules[self.c.resolution.module_at(f.name.span.start)].name
                    == "std.reflect"
        });
        let Some(f) = f else {
            return Err(self.panic("this needs `use std.reflect` (spec 14.32)", span));
        };
        let text = |t: &str| (None, Value::Str(Rc::new(t.to_string())));
        self.call_fn(f, None, vec![text(kind), text(name)], span)
    }
}

/// An embedded file's value (spec 10.16), made anew at each call.
fn embedded_value<'a>(data: &Embedded) -> Value<'a> {
    match data {
        Embedded::Bytes(b) => Value::Bytes(b.to_vec().into()),
        Embedded::Text(t) => Value::Str(Rc::new(t.to_string())),
        Embedded::Dir(files) => {
            let mut map = crate::map::MapValue::default();
            for (key, b) in files {
                map.insert(
                    Value::Str(Rc::new(key.clone())),
                    Value::Bytes(b.to_vec().into()),
                );
            }
            Value::Map(Rc::new(map))
        }
    }
}
