// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Making a record or a variant: its fields, with the defaults of those
//! left out worked out for the type arguments it is made with (spec 2.4,
//! 2.9), and its invariants checked.

use crate::calls::Args;
use crate::interp::Interp;
use crate::shapes::Shape;
use crate::value::{Eval, Value};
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
        // The declaration the names come from: the type's for a record,
        // the variant's for a variant (`shapes.rs`).
        let t = &self.tables;
        let (declared, shape): (&'a [kavach_ast::Field], _) = match (&decl.body, variant) {
            (TypeBody::Record(r), None) => {
                let key = std::ptr::from_ref(decl).addr();
                (&r.fields, t.shape(key, &decl.name.name, &r.fields))
            }
            (TypeBody::Union(vs), Some(v)) => match vs.iter().find(|x| x.name.name == v) {
                Some(x) => {
                    let key = std::ptr::from_ref(x).addr();
                    (&x.fields, t.shape(key, v, &x.fields))
                }
                None => (&[], Rc::new(Shape::new(v, &[]))),
            },
            _ => {
                let name = variant.unwrap_or(&decl.name.name);
                (&[], Rc::new(Shape::new(name, &[])))
            }
        };
        let mut fields = Vec::with_capacity(declared.len());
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
            fields.push(shape.field(i, f, value));
        }
        let value = match variant {
            Some(_) => {
                let name = Rc::clone(&shape.name);
                let args = types;
                let life = self.variant_life(def, &name, &fields, &args);
                Value::variant(def, name, fields, args, life)
            }
            None => {
                let name = Rc::clone(&shape.name);
                let args = types;
                let life = self.life_for(def, &name, &fields, &args);
                Value::record(def, name, fields, args, life)
            }
        };
        self.check_invariants(&value, span)?;
        Ok(value)
    }
}
