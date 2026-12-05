// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x.freeze(key: k)` and `f.unfreeze(key: k)` (spec 2.20). The driver
//! has already turned the rest of frozen values into plain code
//! (`compiler/driver/src/frozen.rs`). A sealed value is the hidden record
//! `Sealed<T, K>`, its value and then its key (decision 0169): here it is
//! made, and its key checked.

use crate::interp::Interp;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::*;
use kavach_resolver::DefId;
use std::rc::Rc;

/// The `def` of the record a sealed value is: no declared type has it.
pub(crate) const SEALED: DefId = usize::MAX - 1;

/// The fields `==` and hashing look at: a sealed value's value alone, or
/// every field of another record.
pub(crate) fn compared_fields<'v, 'a>(def: DefId, fields: &'v [Field<'a>]) -> &'v [Field<'a>] {
    match def {
        SEALED => &fields[..fields.len().min(1)],
        _ => fields,
    }
}

impl<'a> Value<'a> {
    /// The value inside `self` when it is a sealed value, else `self`:
    /// printing, ordering and JSON see only the value (decision 0169).
    pub(crate) fn unsealed(&self) -> &Value<'a> {
        match self {
            Value::Record {
                def: SEALED,
                fields,
                ..
            } if !fields.is_empty() => fields[0].value.unsealed(),
            _ => self,
        }
    }
}

impl<'a> Interp<'a> {
    /// The value of `x.freeze(key: k)` or `f.unfreeze(key: k)` when `e` is
    /// one: the sealed value made, or `f`'s value when `k` equals its key,
    /// else an error.
    pub(crate) fn sealed_call(
        &mut self,
        e: &'a Expr,
        callee: &'a Expr,
        args: &'a [Arg],
    ) -> Option<Eval<'a>> {
        if self.c.sealed_calls.is_empty()
            || !(self.c.sealed_calls).contains(&(e.span.start, e.span.end))
        {
            return None;
        }
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return None;
        };
        let k = args
            .iter()
            .find(|a| a.name.as_ref().is_some_and(|n| n.name == "key"))?;
        let freeze = name.name == "freeze";
        Some((|| {
            let value = self.eval(base)?;
            let key = self.eval(&k.value)?;
            if freeze {
                let field = |name: &str, value| Field {
                    name: Rc::from(name),
                    value,
                    secret: false,
                };
                return Ok(Value::Record {
                    def: SEALED,
                    name: Rc::from("Sealed"),
                    fields: vec![field("value", value), field("key", key)],
                    args: None,
                    life: None,
                });
            }
            match value {
                Value::Record {
                    def: SEALED,
                    mut fields,
                    ..
                } if fields.len() == 2 && fields[1].value == key => Ok(fields.swap_remove(0).value),
                // A wrong key fails with an `Error` (spec 2.20).
                _ => Err(Flow::Fail(Value::BuiltinError(
                    kavach_checker::WRONG_KEY.into(),
                ))),
            }
        })())
    }
}
