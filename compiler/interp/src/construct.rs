// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Making a record or a variant: its fields, with the defaults of those
//! left out worked out for the type arguments it is made with (spec 2.4,
//! 2.9), and its invariants checked.

use crate::calls::Args;
use crate::interp::Interp;
use crate::value::{Eval, Field, Value};
use kavach_ast::{Span, TypeBody};
use kavach_resolver::DefId;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// Creates a record, or a variant of a union when `variant` is set.
    pub(crate) fn construct(
        &mut self,
        def: DefId,
        variant: Option<&str>,
        mut args: Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let decl = match variant {
            Some(_) => self.unions.get(&def),
            None => self.records.get(&def),
        };
        let Some(decl) = decl.copied() else {
            return Ok(Value::Unit);
        };
        // A C union's bytes are native code's (spec 10.7).
        if let (TypeBody::Record(r), None) = (&decl.body, variant)
            && r.c_union
        {
            self.reached_c = true;
            return Err(self.panic(
                format!("`{}` is a C union: it runs in native code, so run the program with `kavach run --native` or `kavach build` (spec 10.7)", decl.name.name),
                span,
            ));
        }
        // A distinct type's value is what it holds (spec 2.21).
        if variant.is_none() && self.distinct_def(def) && args.len() == 1 {
            return Ok(args.swap_remove(0).1);
        }
        let declared: &'a [kavach_ast::Field] = match (&decl.body, variant) {
            (TypeBody::Record(r), None) => &r.fields,
            (TypeBody::Union(vs), Some(v)) => vs
                .iter()
                .find(|x| x.name.name == v)
                .map_or(&[], |x| &x.fields),
            _ => &[],
        };
        let mut fields = Vec::new();
        let types = self.type_args_at(span);
        for (i, f) in declared.iter().enumerate() {
            let given = args
                .iter()
                .position(|(n, _)| *n == Some(f.name.name.as_str()))
                .or((i < args.len() && args[i].0.is_none()).then_some(i));
            let value = match (given, &f.default) {
                (Some(j), _) => std::mem::replace(&mut args[j].1, Value::Unit),
                (None, Some(d)) => {
                    let params = types.as_ref().map(|t| self.type_params(def, t));
                    self.knowing(params.unwrap_or_default(), |i| i.eval_default(d))?
                }
                (None, None) => Value::Unit,
            };
            fields.push(Field::declared(f, value));
        }
        let value = match variant {
            Some(v) => {
                let name = Rc::from(v);
                let args = types;
                let life = self.variant_life(def, &name, &fields, &args);
                Value::Variant {
                    union: def,
                    name,
                    fields,
                    args,
                    life,
                }
            }
            None => {
                let name: Rc<str> = Rc::from(decl.name.name.as_str());
                let args = types;
                let life = self.life_for(def, &name, &fields, &args);
                Value::Record {
                    def,
                    name,
                    fields,
                    args,
                    life,
                }
            }
        };
        self.check_invariants(&value, span)?;
        Ok(value)
    }
}
