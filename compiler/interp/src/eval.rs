// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Evaluating expressions.

use crate::error_values::Wrapped;
use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Closure, Eval, Flow, Value};
use kavach_ast::*;
use kavach_checker::Prim;
use kavach_runtime_core::Decimal;
use std::rc::Rc;

impl<'a> Interp<'a> {
    pub(crate) fn eval(&mut self, e: &'a Expr) -> Eval<'a> {
        // Most expressions have nothing noted at them: their plain value,
        // with no lookups (`tables.rs`).
        if self.held.is_empty() && !self.tables.noted(e.span) {
            return self.eval_kind(e);
        }
        // A `String<max: n>`, or a range as an `Int` (2.1, `text_limits.rs`).
        let (n, at) = (&self.c.numbers, (e.span.start, e.span.end));
        if self.tables.watching {
            self.tables.reach(at);
        }
        if !n.texts.is_empty() && n.texts.contains_key(&at)
            || !n.widened.is_empty() && n.widened.contains(&at)
        {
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
        self.eval_kind(e)
    }

    /// `e`'s value, worked out from its form.
    fn eval_kind(&mut self, e: &'a Expr) -> Eval<'a> {
        // Only the forms a nested call goes through are here, written
        // without `?`: each call adds this frame several times, so the
        // locals of the other forms, in `eval_other`, would make deep
        // recursion run out of stack (spec 3.8).
        let made = match &e.kind {
            ExprKind::Name(id) => self.name(id, e.span),
            ExprKind::Binary(op, l, r) => self.binary(*op, l, r, e.span),
            ExprKind::Compare(first, links) => self.chain(first, links, e.span),
            ExprKind::Call { callee, args, .. } => self.call_expr(e, callee, args),
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => self.if_expr(cond, then, otherwise.as_deref()),
            ExprKind::Match { scrutinee, arms } => self.match_expr(scrutinee, arms, e.span),
            ExprKind::Block(b) | ExprKind::Unsafe(b) => self.block(b),
            ExprKind::Return(Some(x)) => match self.eval(x) {
                Ok(v) => Err(Flow::Return(v)),
                stopped => stopped,
            },
            ExprKind::Return(None) => Err(Flow::Return(Value::Unit)),
            _ => self.eval_other(e),
        };
        // A value nested too deeply for the stack (`stack.rs`).
        match self.walked(e.span) {
            Ok(()) => made,
            Err(stop) => Err(stop),
        }
    }

    /// The call `e`, `callee(args)`: its value, limited as its type says.
    pub(crate) fn call_expr(&mut self, e: &'a Expr, callee: &'a Expr, args: &'a [Arg]) -> Eval<'a> {
        match self.call(e, callee, args) {
            Ok(made) => self.limited(e.span, made),
            Err(Flow::Fail(err)) => self.unhandled(err, e.span),
            stopped => stopped,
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
            ExprKind::Float(text) => Ok(self.float_literal(text, e.span)),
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
                let def = match self.type_at(&e.type_key()) {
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
                            let v = self.eval_shown(x)?;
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
                // In an invariant, the record it is about (spec 7.3).
                .or_else(|| self.invariant_of.last().cloned())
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
                    fields.push(crate::value::Field::plain(&name.name, value));
                }
                let name = self.made_literal(&mut fields, e.span)?;
                self.c.made.sort_fields(&mut fields, |f| &f.name);
                Ok(Value::record(usize::MAX, name, fields, None, None))
            }
            ExprKind::Unary(op, x) => self.unary_expr(*op, x, e.span),
            ExprKind::Is(x, _) => self.is_check(x, e.span),
            ExprKind::Field {
                base,
                name,
                optional,
            } => {
                if let Some(v) = self.through_type(base, name, e.span) {
                    return Ok(v);
                }
                if let Some(d) = self.duration(base, name, e.span) {
                    return d;
                }
                // A distinct type's `value` is itself (spec 2.21).
                if self.distinct_expr(base) {
                    return self.eval(base);
                }
                // `math.pi`: a constant of a standard module (spec 14.5).
                if let ExprKind::Name(id) = &base.kind {
                    let def = self.use_at(id.span.start);
                    if let Some(module) = def.and_then(|d| self.std_modules.get(&d)) {
                        let v = self.std_constant(module, &name.name);
                        return v.ok_or_else(|| self.panic("no such constant", e.span));
                    }
                }
                if let Some(v) = self.local_field(base, name, e.span) {
                    return v;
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
                if let Value::Record { fields: fs, .. } = &mut v {
                    let fs = Rc::make_mut(fs);
                    for (name, value) in fields {
                        let value = self.eval(value)?;
                        if let Some(f) = fs.iter_mut().find(|f| *f.name == *name.name) {
                            f.value = value;
                        }
                    }
                    // A new value, with an identity of its own (spec 6.1).
                    crate::drops::renew(&mut fs.life, &fs.list, true);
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
                                Value::Context(Rc::from(text), Wrapped::new(err))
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
                        let def = binding
                            .as_ref()
                            .and_then(|b| self.decl.get(&b.span.start).copied());
                        if let Some(def) = def {
                            self.frame().vars.insert(def, err);
                        }
                        // The name ends with its handler (spec 6.1), and
                        // what the statement made before waits for its end.
                        let floor = self.hold_waiting();
                        let handled = self.eval(handler);
                        if let Some(def) = def {
                            self.frame().vars.remove(&def);
                        }
                        let handled = self.drops_at_end(handled, e.span);
                        self.drop_floor = floor;
                        handled
                    }
                    other => other,
                }
            }
            ExprKind::Fail(x) => {
                let v = self.eval_failed(x)?;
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
            | ExprKind::NoItem
            | ExprKind::Content(_) => Err(self.panic("this is only written inside `[ ]`", e.span)),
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

    fn closure(
        &mut self,
        params: Vec<Option<kavach_resolver::DefId>>,
        body: &'a Expr,
        dot: bool,
    ) -> Value<'a> {
        // Only the variables the body uses (spec 3.3): the whole frame
        // would keep a `Shared` made beside the lambda, and storing the
        // lambda in it would make a cycle.
        let used = self.uses_in(body, &[]);
        let frame = self.frames.last().expect("a frame");
        let captured: crate::vars::Vars<'a> = (used.iter())
            .filter_map(|d| Some((*d, frame.vars.get(d)?.clone())))
            .collect();
        // As native code keeps `self`: when the lambda's text names it.
        let uses_self =
            frame.self_value.is_some() && kavach_checker::mentions_self(self.text(body.span));
        Value::Closure(Rc::new(Closure {
            params,
            body,
            dot,
            keeps_nothing: captured.is_empty() && !uses_self,
            captured,
            generics: frame.generics.clone(),
            self_value: frame.self_value.clone().filter(|_| uses_self),
            generation: self.generation(),
        }))
    }

    /// The definitions the names in `body`, a lambda's or what a `spawn`
    /// runs, stand for, each once, but for the names in the parts `skip`:
    /// worked out once for each body, from where each name starts.
    pub(crate) fn uses_in(
        &mut self,
        body: &Expr,
        skip: &[(u32, u32)],
    ) -> Rc<[kavach_resolver::DefId]> {
        let key = (self.generation(), body.span.start, body.span.end);
        if let Some(found) = self.lambda_uses.get(&key) {
            return Rc::clone(found);
        }
        let uses = &self.tables.uses;
        let mut found: Vec<_> = (body.span.start..body.span.end)
            .filter(|at| !skip.iter().any(|(s, e)| s <= at && at < e))
            .filter_map(|at| uses.get(&at).copied())
            .collect();
        found.sort_unstable();
        found.dedup();
        let found: Rc<[kavach_resolver::DefId]> = found.into();
        self.lambda_uses.insert(key, Rc::clone(&found));
        found
    }

    /// The value of the float literal `text` at `span`: read from the
    /// text once, the first time it runs, but each time for a literal of
    /// a generic number type, whose type is the running call's (2.9).
    /// Kept by the text's address, which no other literal shares.
    pub(crate) fn float_literal(&self, text: &'a str, span: Span) -> Value<'a> {
        let (floats, key) = (&self.tables.floats, text.as_ptr() as usize);
        if let Some(v) = floats.borrow().get(&key) {
            return v.clone();
        }
        let value = match self.literal_type(span) {
            Prim::Decimal | Prim::Places(..) => {
                let d = kavach_runtime_core::AnyDecimal::parse(text);
                crate::bigint::decimal_value(
                    d.unwrap_or(kavach_runtime_core::AnyDecimal::Small(Decimal::from_int(0))),
                )
            }
            Prim::Float32 => Value::Float32(text.parse().unwrap_or(0.0)),
            _ => Value::Float(text.parse().unwrap_or(0.0)),
        };
        if !self.tables.param_literals.contains_key(&span.start) {
            floats.borrow_mut().insert(key, value.clone());
        }
        value
    }

    /// A call that failed with `err`: passed on, unless the call's only
    /// error is a `MemoryError` left unhandled, which is then a panic
    /// with its message (spec 5.10). A `try` in its arguments that
    /// failed (`leaving`) leaves the function instead.
    #[inline(never)]
    pub(crate) fn unhandled(&self, err: Value<'a>, span: Span) -> Eval<'a> {
        if !self.leaving && self.c.unhandled_memory.contains(&(span.start, span.end)) {
            return Err(self.panic(err.display(), span));
        }
        Err(Flow::Fail(err))
    }
}
