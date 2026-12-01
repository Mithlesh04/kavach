// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tagged literals whose checker gives the value (spec 10.15, decision
//! 0163): the value it gave while the program was compiled is kept as a
//! constant, and each evaluation of the literal makes it from that, with
//! no checker run and no text read.

use crate::interp::Interp;
use crate::value::{Eval, Value};
use kavach_ast::{Arg, Span};
use kavach_driver::Constant;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// The value of the tagged literal whose text is `args`, when its
    /// checker gave one; `None` for any other.
    pub(crate) fn literal_value(&mut self, args: &'a [Arg], span: Span) -> Option<Eval<'a>> {
        let at = args.first()?.value.span;
        let c = self.c;
        let found = (c.literal_values.get()).and_then(|m| m.get(&(at.start, at.end)));
        if let Some(constant) = found {
            return Some(self.constant_value(constant, span));
        }
        // Only a program whose literals weren't checked gets here.
        let gives = c.literal_uses.iter().any(|u| u.span == at && u.gives);
        gives.then(|| Err(self.panic("this tagged literal's value wasn't worked out: its tag's checker runs when the program is compiled (spec 10.15)", span)))
    }

    fn constant_value(&mut self, constant: &'a Constant, span: Span) -> Eval<'a> {
        Ok(match constant {
            Constant::Int(n, prim) => Value::Int(*n, *prim),
            Constant::Float(f) => Value::Float(*f),
            Constant::Float32(f) => Value::Float32(*f),
            Constant::Bool(b) => Value::Bool(*b),
            Constant::Char(ch) => Value::Char(*ch),
            Constant::Str(s) => self.str_value(s),
            Constant::List(items) => {
                let mut values = Vec::new();
                for item in items {
                    values.push(self.constant_value(item, span)?);
                }
                Value::List(Rc::new(values.into()))
            }
            Constant::Record {
                def,
                variant,
                fields,
            } => {
                let mut values = Vec::new();
                for field in fields {
                    values.push((None, self.constant_value(field, span)?));
                }
                return self.construct(*def, variant.as_deref(), values, span);
            }
        })
    }
}

/// `value` as a constant, when it is made only of what one can hold.
pub(crate) fn constant(value: &Value<'_>) -> Option<Constant> {
    let fields = |fields: &[crate::value::Field<'_>]| -> Option<Vec<Constant>> {
        fields.iter().map(|f| constant(&f.value)).collect()
    };
    Some(match value {
        Value::Int(n, prim) => Constant::Int(*n, *prim),
        Value::Float(f) => Constant::Float(*f),
        Value::Float32(f) => Constant::Float32(*f),
        Value::Bool(b) => Constant::Bool(*b),
        Value::Char(ch) => Constant::Char(*ch),
        Value::Str(s) => Constant::Str(s.to_string()),
        Value::List(items) => Constant::List(items.iter().map(constant).collect::<Option<_>>()?),
        Value::Record { def, fields: f, .. } => Constant::Record {
            def: *def,
            variant: None,
            fields: fields(f)?,
        },
        Value::Variant {
            union,
            name,
            fields: f,
            ..
        } => Constant::Record {
            def: *union,
            variant: Some(name.to_string()),
            fields: fields(f)?,
        },
        _ => return None,
    })
}
