// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names in expressions: variables, parameters, functions, variants, and
//! the totals a `limit` rule reads (spec 8.3).

use crate::interp::Interp;
use crate::value::{Eval, Field, Value};
use kavach_ast::{Expr, ExprKind, Ident, Span, TypeBody};
use kavach_checker::Prim;
use kavach_resolver::DefKind;
use std::cell::RefCell;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// What the name `id` stands for here: a variable's value, a function,
    /// a variant, or what a `limit` rule counts.
    pub(crate) fn name(&mut self, id: &'a Ident, span: Span) -> Eval<'a> {
        let res = &self.c.resolution;
        let Some(def) = self.use_at(id.span.start) else {
            // An ambiguous bare variant the checker settled from context.
            return Ok(Value::Unit);
        };
        match res.defs[def].kind {
            DefKind::Local { .. } | DefKind::Param => {
                match self.frames.last().and_then(|f| f.vars.get(&def).cloned()) {
                    Some(v) => Ok(self.named_value(v, span)),
                    // A module constant (spec 1.13).
                    None if res.module_consts.contains(&def) => self.module_const(def, span),
                    None => Err(self.panic(format!("`{}` has no value yet", id.name), span)),
                }
            }
            DefKind::Result => Ok(self.result.last().cloned().unwrap_or(Value::Unit)),
            DefKind::Field => Ok(match self.invariant_of.last() {
                Some(Value::Record { fields, .. }) => (fields.iter())
                    .find(|f| *f.name == *id.name)
                    .map_or(Value::Unit, |f| f.value.clone()),
                _ => Value::Unit,
            }),
            // A C variable's address (spec 10.7) is native code's.
            DefKind::Fn if self.fns.get(&def).is_some_and(|f| f.c_variable) => {
                self.reached_c = true;
                Err(self.panic(
                    format!("`{}` is a C variable: it runs in native code, so run the program with `kavach run --native` or `kavach build` (spec 10.7)", id.name),
                    span,
                ))
            }
            DefKind::Fn => Ok(Value::Func(def, self.value_types(id.span))),
            // A number parameter: the number its call was given (2.9).
            DefKind::GenericParam if self.c.numbers.params.contains(&def) => self
                .number_param(def)
                .ok_or_else(|| self.panic(format!("`{}` has no number here", id.name), span)),
            // `count` in a `limit` rule: the window's calls, this one too.
            DefKind::Builtin if id.name == "count" => match self.totals.as_mut() {
                Some(t) => {
                    t.used = true;
                    Ok(Value::Int(t.count + 1, Prim::Int))
                }
                None => Err(self.panic("`count` is only for `limit` rules", span)),
            },
            // `held`: the calls under way, this one too (spec 8.3).
            DefKind::Builtin if id.name == "held" => match self.totals.as_mut() {
                Some(t) => {
                    t.held = true;
                    Ok(Value::Int(t.held_now + 1, Prim::Int))
                }
                None => Err(self.panic("`held` is only for `limit` rules", span)),
            },
            // `tokens` in `limit Ai`: what the window's asks took, with
            // those under way counted as the settings say (spec 8.3).
            DefKind::Builtin if id.name == "tokens" => match self.totals.as_mut() {
                Some(t) => {
                    t.used = true;
                    t.tokens = true;
                    Ok(Value::Int(t.tokens_now, Prim::Int))
                }
                None => Err(self.panic("`tokens` is only for `limit Ai` rules", span)),
            },
            // `cost` in `limit Ai`: what the window's asks cost, in US
            // dollars, as `tokens` (spec 8.3).
            DefKind::Builtin if id.name == "cost" => match self.totals.as_mut() {
                Some(t) => {
                    t.used = true;
                    t.cost = true;
                    Ok(Value::Decimal(
                        t.cost_now
                            .unwrap_or(kavach_runtime_core::Decimal::from_int(0)),
                    ))
                }
                None => Err(self.panic("`cost` is only for `limit Ai` rules", span)),
            },
            DefKind::Variant { of } => {
                let name = Rc::from(id.name.as_str());
                let args = self.type_args_at(span);
                let life = self.variant_life(of, &name, &[], &args);
                Ok(Value::variant(of, name, Vec::new(), args, life))
            }
            _ => Ok(Value::Unit),
        }
    }
    /// `Door.Open`, a variant with no fields (spec 2.6), or `Money.double`,
    /// a function of a type used as a value (spec 3.4): what `name` gives
    /// through the type `base` names.
    pub(crate) fn through_type(&self, base: &Expr, name: &Ident, at: Span) -> Option<Value<'a>> {
        let ExprKind::Name(id) = &base.kind else {
            return None;
        };
        let def = self.use_at(id.span.start)?;
        if self.c.resolution.defs[def].kind != DefKind::Type {
            return None;
        }
        if let Some(f) = self.c.method_calls.get(&name.span.start) {
            return Some(Value::Func(*f, self.value_types(name.span)));
        }
        let TypeBody::Union(vs) = &self.unions.get(&def)?.body else {
            return None;
        };
        vs.iter().any(|v| v.name.name == name.name).then(|| {
            let name = Rc::from(name.name.as_str());
            let args = self.type_args_at(at);
            let life = self.variant_life(def, &name, &[], &args);
            Value::variant(def, name, Vec::new(), args, life)
        })
    }

    /// `base.name` where `base` is `self` or a variable holding a record
    /// or a variant: the field read where the value is, not from a copy
    /// of all its fields. `None` for every other `base`.
    pub(crate) fn local_field(&self, base: &Expr, name: &'a Ident, span: Span) -> Option<Eval<'a>> {
        if !self.held.is_empty() || self.tables.noted(base.span) {
            return None;
        }
        let frame = self.frames.last()?;
        let value = match &base.kind {
            ExprKind::SelfValue => frame.self_value.as_ref()?,
            ExprKind::Name(id) => {
                let def = self.use_at(id.span.start)?;
                let res = &self.c.resolution;
                if !matches!(res.defs[def].kind, DefKind::Local { .. } | DefKind::Param) {
                    return None;
                }
                frame.vars.get(&def)?
            }
            _ => return None,
        };
        match value {
            v @ (Value::Record { .. } | Value::Variant { .. }) => {
                Some(self.get_field(v, &name.name, span))
            }
            _ => None,
        }
    }

    pub(crate) fn get_field(&self, v: &Value<'a>, name: &'a str, span: Span) -> Eval<'a> {
        // A `partial` value's field left out reads `none` (spec 2.24).
        let partial = matches!(v, Value::Record { name, .. } if kavach_kir::is_partial(name));
        match v {
            Value::Record { fields, .. } | Value::Variant { fields, .. } => self
                .find_field(fields, name)
                .map(|f| match partial && f.value.left_out() {
                    true => Value::None,
                    false => f.value.clone(),
                })
                .map_or_else(|| self.missing_field(v, name, span), Ok),
            _ => Err(self.panic(format!("no field `{name}` on {}", v.display()), span)),
        }
    }

    /// The field of `fields` named `name`, a name in the program's tree.
    /// The field a read there found last is tried first: values of one
    /// type share their fields' names (`shapes.rs`), so one pointer
    /// compared finds it, and the names are compared only for others.
    pub(crate) fn find_field<'f>(
        &self,
        fields: &'f [Field<'a>],
        name: &'a str,
    ) -> Option<&'f Field<'a>> {
        // Kept by the name's address and length, which only this read has.
        let at = name.as_ptr() as usize;
        let mut reads = self.tables.field_reads.borrow_mut();
        let last = &mut reads[(at >> 3) % READS];
        if let Some((read, i, known)) = &*last
            && *read == at
            && known.len() == name.len()
            && let Some(f) = fields.get(*i)
            && Rc::ptr_eq(&f.name, known)
        {
            return Some(f);
        }
        let i = fields.iter().position(|f| *f.name == *name)?;
        *last = Some((at, i, Rc::clone(&fields[i].name)));
        Some(&fields[i])
    }
}

/// The field each read of a field found last: the address of the name
/// read, the field's place among the value's fields, and the name the
/// value holds, kept so that no other name gets its address. Reads
/// whose addresses fall in one place take turns in it.
pub(crate) type FieldReads = RefCell<Box<[Option<(usize, usize, Rc<str>)>]>>;

/// How many places `FieldReads` has.
const READS: usize = 1024;

/// Field reads with none found yet.
pub(crate) fn field_reads() -> FieldReads {
    RefCell::new(vec![None; READS].into_boxed_slice())
}

#[cfg(test)]
mod tests {
    use crate::interp::Interp;
    use crate::value::{Field, Value};
    use kavach_checker::Prim;
    use std::rc::Rc;

    /// A read finds its field in values of the type it read before, and
    /// by name in values of any other.
    #[test]
    fn a_field_read_finds_its_field_in_values_of_any_type() {
        let program = kavach_driver::compile("print(1)\n", "reads.kav", Default::default());
        let i = Interp::new(&program);
        let field = |name: &str, n: i128| Field {
            name: Rc::from(name),
            value: Value::Int(n, Prim::Int),
            secret: false,
            stream: false,
            json: None,
        };
        let a = vec![field("name", 1), field("price", 2)];
        let b = vec![field("price", 3), field("count", 4)];
        let price: &'static str = "price";
        for (fields, want) in [(&a, 2), (&a, 2), (&b, 3), (&b, 3), (&a, 2)] {
            let found = i.find_field(fields, price).map(|f| f.value.clone());
            assert!(found == Some(Value::Int(want, Prim::Int)));
        }
        assert!(i.find_field(&a, "count").is_none());
    }
}
