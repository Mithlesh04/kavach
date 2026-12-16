// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Evaluating expressions.

use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Closure, Eval, Flow, Value};
use kavach_ast::*;
use kavach_checker::Prim;
use kavach_runtime_core::Decimal;
use std::rc::Rc;

impl<'a> Interp<'a> {
    pub(crate) fn eval(&mut self, e: &'a Expr) -> Eval<'a> {
        // Text given to a `String<max: n>` (spec 2.1): `text_limits.rs`.
        let texts = &self.c.numbers.texts;
        if !texts.is_empty() && texts.contains_key(&(e.span.start, e.span.end)) {
            return self.eval_noted(e);
        }
        // A value made an inline union's member, or read out of one
        // (spec 2.6, 2.15): `members.rs`.
        if self.c.unions.has_wraps() {
            return self.eval_member(e);
        }
        self.eval_plain(e)
    }

    pub(crate) fn eval_plain(&mut self, e: &'a Expr) -> Eval<'a> {
        if let Some(v) = self.known_value(e) {
            return v;
        }
        // Only the forms a nested call goes through are here, written
        // without `?`: each call adds this frame several times, so the
        // locals of the other forms, in `eval_other`, would make deep
        // recursion run out of stack (spec 3.8).
        match &e.kind {
            ExprKind::Name(id) => self.name(id, e.span),
            ExprKind::Binary(op, l, r) => self.binary(*op, l, r, e.span),
            ExprKind::Compare(first, links) => self.chain(first, links, e.span),
            ExprKind::Call { callee, args, .. } => match self.call(e, callee, args) {
                Ok(made) => self.limited(e.span, made),
                Err(Flow::Fail(err)) => self.unhandled(err, e.span),
                stopped => stopped,
            },
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => match self.eval(cond) {
                Ok(Value::Bool(true)) => self.block(then),
                Ok(_) => match otherwise {
                    Some(o) => self.eval(o),
                    None => Ok(Value::Unit),
                },
                Err(stop) => Err(stop),
            },
            ExprKind::Match { scrutinee, arms } => self.match_expr(scrutinee, arms, e.span),
            ExprKind::Block(b) | ExprKind::Unsafe(b) => self.block(b),
            ExprKind::Return(Some(x)) => match self.eval(x) {
                Ok(v) => Err(Flow::Return(v)),
                stopped => stopped,
            },
            ExprKind::Return(None) => Err(Flow::Return(Value::Unit)),
            _ => self.eval_other(e),
        }
    }

    /// The value of `e` when it is known without evaluating it: held for
    /// a task, a JSON literal, or a constant the checker worked out.
    #[inline(never)]
    fn known_value(&mut self, e: &'a Expr) -> Option<Eval<'a>> {
        if !self.held.is_empty()
            && let Some(v) = self.take_held(e)
        {
            return Some(Ok(v));
        }
        if kavach_checker::json_literal_kind(e) && self.is_json_typed(e) {
            return Some(self.json_literal(e));
        }
        self.big_constant(e).map(Ok)
    }

    /// The forms `eval_plain` leaves out.
    #[inline(never)]
    fn eval_other(&mut self, e: &'a Expr) -> Eval<'a> {
        match &e.kind {
            ExprKind::BigInt(digits) => Ok(match self.literal_type(e.span) {
                Prim::Decimal | Prim::Places(..) => {
                    match kavach_runtime_core::AnyDecimal::parse(digits) {
                        Some(d) => crate::bigint::decimal_value(d),
                        None => Value::Decimal(Decimal::from_int(0)),
                    }
                }
                Prim::Float32 => Value::Float32(digits.parse().unwrap_or(0.0)),
                Prim::Float => Value::Float(digits.parse().unwrap_or(0.0)),
                p if p.is_wide() => Value::Wide(Rc::new(digits.parse().unwrap_or_default()), p),
                _ => Value::BigInt(Rc::new(digits.parse().unwrap_or_default())),
            }),
            ExprKind::Int(n) => Ok(match self.literal_type(e.span) {
                Prim::Float32 => Value::Float32(*n as f32),
                Prim::Float => Value::Float(*n as f64),
                Prim::BigInt => Value::BigInt(Rc::new((*n).into())),
                p if p.is_wide() => Value::Wide(Rc::new((*n).into()), p),
                Prim::Decimal | Prim::Places(..) => Value::Decimal(Decimal::from_int(*n as i128)),
                p => Value::Int(*n as i128, p),
            }),
            ExprKind::Float(text) => Ok(match self.literal_type(e.span) {
                Prim::Decimal | Prim::Places(..) => {
                    let d = kavach_runtime_core::AnyDecimal::parse(text);
                    crate::bigint::decimal_value(
                        d.unwrap_or(kavach_runtime_core::AnyDecimal::Small(Decimal::from_int(0))),
                    )
                }
                Prim::Float32 => Value::Float32(text.parse().unwrap_or(0.0)),
                _ => Value::Float(text.parse().unwrap_or(0.0)),
            }),
            ExprKind::Char(c) => Ok(Value::Char(*c)),
            ExprKind::Bool(b) => Ok(Value::Bool(*b)),
            ExprKind::None => Ok(Value::None),
            ExprKind::Infinity => Ok(match self.literal_type(e.span) {
                Prim::Float32 => Value::Float32(f32::INFINITY),
                _ => Value::Float(f64::INFINITY),
            }),
            // `sql"…"` (spec 10.15): its tag's record, holding the text.
            ExprKind::Tagged { args, .. } => {
                // A tag whose checker gave the value (decision 0163).
                if let Some(value) = self.literal_value(args, e.span) {
                    return value;
                }
                let def = match self.c.expr_types.get(&(e.span.start, e.span.end)) {
                    Some(kavach_checker::Ty::Adt(def, _)) => *def,
                    _ => return Err(self.panic("this tagged literal has no type", e.span)),
                };
                // A tag that takes parameters (`` sql`…{x}…` ``).
                if let Some(value) = self.tagged_template(def, args, e.span) {
                    return value;
                }
                let mut values = Vec::new();
                for a in args {
                    values.push((None, self.eval(&a.value)?));
                }
                self.construct(def, None, values, e.span)
            }
            ExprKind::Str(parts) => {
                let mut s = String::new();
                for part in parts {
                    match part {
                        StrPart::Text(t) => s.push_str(t),
                        StrPart::Expr(x) => {
                            let v = self.eval(x)?;
                            s.push_str(&self.shown(&v, true, e.span)?);
                        }
                    }
                }
                Ok(Value::Str(Rc::from(s)))
            }
            ExprKind::SelfValue => Ok(self
                .frames
                .last()
                .and_then(|f| f.self_value.clone())
                .unwrap_or(Value::Unit)),
            ExprKind::It => Ok(self
                .frames
                .last()
                .and_then(|f| f.its.last().cloned())
                .unwrap_or(Value::Unit)),
            ExprKind::List(items) => {
                let list = Value::List(Rc::new(self.eval_all(items)?.into()));
                self.limited(e.span, list)
            }
            ExprKind::ListOf(items) => {
                let list = Value::List(Rc::new(self.list_of(items)?.into()));
                self.limited(e.span, list)
            }
            ExprKind::Tuple(items) if !items.is_empty() => Ok(Value::Tuple(self.eval_all(items)?)),
            ExprKind::Tuple(_) => self.empty_parens(e.span),
            ExprKind::Map(entries) => {
                let mut map = MapValue::default();
                for (k, v) in entries {
                    let (k, v) = (self.eval(k)?, self.eval(v)?);
                    map.insert(k, v);
                }
                self.limited(e.span, Value::Map(Rc::new(map)))
            }
            ExprKind::AnonRecord(fs) => {
                // Fields are evaluated as written, kept in the order the
                // shape was first written, so equal shapes compare equal
                // and print alike (spec 2.14).
                let mut fields = Vec::new();
                for (name, x) in fs {
                    let value = self.eval(x)?;
                    fields.push(crate::value::Field {
                        name: Rc::from(name.name.as_str()),
                        value,
                        secret: false,
                    });
                }
                let name = self.made_literal(&mut fields, e.span)?;
                self.c.made.sort_fields(&mut fields, |f| &f.name);
                Ok(Value::Record {
                    def: usize::MAX,
                    name,
                    fields,
                    args: None,
                    life: None,
                })
            }
            ExprKind::Unary(op, x) => {
                let v = self.eval(x)?;
                self.unary(*op, v, e.span)
            }
            ExprKind::Is(x, _) => self.is_check(x, e.span),
            ExprKind::Field {
                base,
                name,
                optional,
            } => {
                if let Some(v) = self.static_variant(base, name, e.span) {
                    return Ok(v);
                }
                if let Some(d) = self.duration(base, name, e.span) {
                    return d;
                }
                // A distinct type's `value` is itself (spec 2.21).
                if !*optional && self.distinct_expr(base) {
                    return self.eval(base);
                }
                // `math.pi`: a constant of a standard module (spec 14.5).
                if let ExprKind::Name(id) = &base.kind {
                    let def = self.c.resolution.uses.get(&id.span.start);
                    if let Some(module) = def.and_then(|d| self.std_modules.get(d)) {
                        let v = self.std_constant(module, &name.name);
                        return v.ok_or_else(|| self.panic("no such constant", e.span));
                    }
                }
                let v = self.eval(base)?;
                if *optional && v == Value::None {
                    return Ok(Value::None);
                }
                self.get_field(&v, &name.name, e.span)
            }
            ExprKind::TupleField { base, index } => match self.eval(base)? {
                Value::Tuple(items) => {
                    Ok(items.get(*index as usize).cloned().unwrap_or(Value::Unit))
                }
                _ => Err(self.panic("not a tuple", e.span)),
            },
            ExprKind::Index { base, index } => {
                if let Some(v) = self.index_form(base, index, e.span) {
                    return v;
                }
                let (b, i) = (self.eval(base)?, self.eval(index)?);
                if let Value::Variant { union, .. } = &b
                    && crate::json::is_json(*union)
                {
                    return self.json_index(b, i, e.span);
                }
                self.index(b, i, e.span)
            }
            ExprKind::With { base, fields } => {
                if let [(name, changes)] = &fields[..]
                    && name.name.is_empty()
                {
                    return self.with_changes(base, changes, e.span);
                }
                let mut v = self.eval(base)?;
                if let Value::Record {
                    fields: fs, life, ..
                } = &mut v
                {
                    for (name, value) in fields {
                        let value = self.eval(value)?;
                        if let Some(f) = fs.iter_mut().find(|f| *f.name == *name.name) {
                            f.value = value;
                        }
                    }
                    // A new value, with an identity of its own (spec 6.1).
                    crate::drops::renew(life, fs, true);
                }
                self.check_invariants(&v, e.span)?;
                Ok(v)
            }
            ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            } => match self.eval(value)? {
                Value::None => otherwise.as_ref().map_or(Ok(Value::Unit), |o| self.eval(o)),
                v => {
                    let def = self.decl.get(&name.span.start).copied();
                    if let Some(def) = def {
                        self.frame().vars.insert(def, v);
                    }
                    let result = self.block(then);
                    // The bound value ends with its block (spec 6.1).
                    if let Some(def) = def {
                        self.frame().vars.remove(&def);
                    }
                    result
                }
            },
            ExprKind::Arena(b) => self.arena(b, e.span),
            ExprKind::Scoped { call, body } => self.scoped(call, body),
            ExprKind::Provide { value, body, .. } => self.provide(e, value, body),
            ExprKind::On { place, value } => self.placed(place, value, e.span),
            ExprKind::Lambda { params, body } => Ok(self.closure(
                params
                    .iter()
                    .map(|p| self.decl.get(&p.name.span.start).copied())
                    .collect(),
                body,
                false,
            )),
            ExprKind::DotLambda(body) => Ok(self.closure(Vec::new(), body, true)),
            ExprKind::Try { expr, context } => {
                match self.in_read_place(e.span, |me| me.eval_checked(expr)) {
                    Err(Flow::Fail(err)) => {
                        let err = self.error_joins(err, expr.span);
                        let err = match context {
                            Some(c) => {
                                let text = self.eval(c)?.display();
                                Value::Context(Rc::from(text), Box::new(err))
                            }
                            None => err,
                        };
                        self.note_try(&err, e.span);
                        self.leaving = true;
                        Err(Flow::Fail(err))
                    }
                    other => other,
                }
            }
            ExprKind::Catch {
                expr,
                binding,
                handler,
            } => {
                self.leaving = false;
                let caught = self.in_read_place(e.span, |me| me.eval_checked(expr));
                match caught {
                    // One raised by `fail` or `try` in an argument leaves the
                    // function instead (spec 5.3).
                    Err(Flow::Fail(err)) if !self.leaving => {
                        self.caught(&err);
                        if let Some(def) = binding
                            .as_ref()
                            .and_then(|b| self.decl.get(&b.span.start).copied())
                        {
                            self.frame().vars.insert(def, err);
                        }
                        self.eval(handler)
                    }
                    other => other,
                }
            }
            ExprKind::Fail(x) => {
                let v = self.eval(x)?;
                self.leaving = true;
                Err(Flow::Fail(v))
            }
            ExprKind::Break(label) => Err(Flow::Break(
                label.as_ref().map(|l| Rc::from(l.name.as_str())),
            )),
            ExprKind::Continue(label) => Err(Flow::Continue(
                label.as_ref().map(|l| Rc::from(l.name.as_str())),
            )),
            ExprKind::Spawn(kind, x, within) => self.spawn_within(*kind, x, within.as_deref()),
            ExprKind::Select(arms) => self.select(arms, e.span),
            ExprKind::Error => Err(self.panic("this code has a compile error", e.span)),
            // Only inside `[ ]`, where `index_form` reads them (spec 2.19).
            ExprKind::FromEnd(_)
            | ExprKind::Part { .. }
            | ExprKind::Dims(_)
            | ExprKind::ItemsFor { .. }
            | ExprKind::NoItem => Err(self.panic("this is only written inside `[ ]`", e.span)),
            ExprKind::Name(_)
            | ExprKind::Binary(..)
            | ExprKind::Compare(..)
            | ExprKind::Call { .. }
            | ExprKind::If { .. }
            | ExprKind::Match { .. }
            | ExprKind::Block(_)
            | ExprKind::Unsafe(_)
            | ExprKind::Return(_) => unreachable!("`eval_plain` evaluates these"),
        }
    }

    pub(crate) fn eval_all(&mut self, items: &'a [Expr]) -> Result<Vec<Value<'a>>, Flow<'a>> {
        items.iter().map(|x| self.eval(x)).collect()
    }

    /// `Door.Open`: a variant named through its union.
    fn static_variant(&self, base: &Expr, name: &Ident, at: Span) -> Option<Value<'a>> {
        let ExprKind::Name(id) = &base.kind else {
            return None;
        };
        let def = *self.c.resolution.uses.get(&id.span.start)?;
        let TypeBody::Union(vs) = &self.unions.get(&def)?.body else {
            return None;
        };
        vs.iter().any(|v| v.name.name == name.name).then(|| {
            let name = Rc::from(name.name.as_str());
            let args = self.type_args_at(at);
            let life = self.variant_life(def, &name, &[], &args);
            Value::Variant {
                union: def,
                name,
                fields: Vec::new(),
                args,
                life,
            }
        })
    }

    fn closure(
        &mut self,
        params: Vec<Option<kavach_resolver::DefId>>,
        body: &'a Expr,
        dot: bool,
    ) -> Value<'a> {
        // Only the variables the body uses (spec 3.3): the whole frame
        // would keep a `Shared` made beside the lambda, and storing the
        // lambda in it would make a cycle.
        let used = self.lambda_uses(body);
        let frame = self.frames.last().expect("a frame");
        let captured: std::collections::HashMap<_, _> = (used.iter())
            .filter_map(|d| Some((*d, frame.vars.get(d)?.clone())))
            .collect();
        // As native code keeps `self`: when the lambda's text names it.
        let uses_self = frame.self_value.is_some() && mentions_self(self.text(body.span));
        Value::Closure(Rc::new(Closure {
            params,
            body,
            dot,
            keeps_nothing: captured.is_empty() && !uses_self,
            captured,
            generics: frame.generics.clone(),
            self_value: frame.self_value.clone(),
            generation: self.generation(),
        }))
    }

    /// The definitions the names in `body` stand for, each once: worked
    /// out once for each lambda, from where each name starts.
    fn lambda_uses(&mut self, body: &Expr) -> Rc<[kavach_resolver::DefId]> {
        let key = (self.generation(), body.span.start, body.span.end);
        if let Some(found) = self.lambda_uses.get(&key) {
            return Rc::clone(found);
        }
        let uses = &self.c.resolution.uses;
        let mut found: Vec<_> = (body.span.start..body.span.end)
            .filter_map(|at| uses.get(&at).copied())
            .collect();
        found.sort_unstable();
        found.dedup();
        let found: Rc<[kavach_resolver::DefId]> = found.into();
        self.lambda_uses.insert(key, Rc::clone(&found));
        found
    }

    pub(crate) fn get_field(&self, v: &Value<'a>, name: &str, span: Span) -> Eval<'a> {
        // A `partial` value's field left out reads `none` (spec 2.24).
        let partial = matches!(v, Value::Record { name, .. } if kavach_kir::is_partial(name));
        match v {
            Value::Record { fields, .. } | Value::Variant { fields, .. } => fields
                .iter()
                .find(|f| *f.name == *name)
                .map(|f| match partial && f.value.left_out() {
                    true => Value::None,
                    false => f.value.clone(),
                })
                .map_or_else(|| self.missing_field(v, name, span), Ok),
            _ => Err(self.panic(format!("no field `{name}` on {}", v.display()), span)),
        }
    }

    /// A call that failed with `err`: passed on, unless the call's only
    /// error is a `MemoryError` left unhandled, which is then a panic
    /// with its message (spec 5.10). A `try` in its arguments that
    /// failed (`leaving`) leaves the function instead.
    #[inline(never)]
    fn unhandled(&self, err: Value<'a>, span: Span) -> Eval<'a> {
        if !self.leaving && self.c.unhandled_memory.contains(&(span.start, span.end)) {
            return Err(self.panic(err.display(), span));
        }
        Err(Flow::Fail(err))
    }
}

/// Whether lambda text uses `self`, as a word (as `compiler/lower` asks).
fn mentions_self(text: &str) -> bool {
    text.match_indices("self").any(|(i, _)| {
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        !word(text[..i].chars().next_back()) && !word(text[i + 4..].chars().next())
    })
}
