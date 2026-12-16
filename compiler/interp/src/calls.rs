// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls: functions, closures, records, variants and methods.

use crate::interp::{Frame, Interp};
use crate::receivers::Receiver;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::rc::Rc;

pub(crate) type Args<'a> = Vec<(Option<&'a str>, Value<'a>)>;

impl<'a> Interp<'a> {
    // Without `?`: in a debug build, each `?` adds temporaries to the
    // frame every nested call adds (spec 3.8).
    #[allow(clippy::question_mark)]
    pub(crate) fn call(&mut self, e: &'a Expr, callee: &'a Expr, args: &'a [Arg]) -> Eval<'a> {
        if let Some(answer) = self.special_call(e, callee, args) {
            return answer;
        }
        // Worked out before the arguments, as written (spec 3.10): a
        // method's receiver, or the place it changes, and a function
        // worked out from an expression.
        let first = match self.first_of(callee, e.span) {
            Ok(first) => first,
            Err(stop) => return Err(stop),
        };
        // `inout` arguments whose keys call something: those keys are
        // worked out once, here, and kept for the write-back (3.10).
        let keyed = self.keyed_inout(callee, &first, args);
        let mut held = Vec::new();
        let prints =
            matches!(&callee.kind, ExprKind::Name(n) if n.name == "print" || n.name == "debug");
        let mut values: Args<'a> = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let value = match keyed.checked_shr(i as u32).unwrap_or(0) & 1 {
                1 => self.hold_inout(&a.value, &mut held, e.span),
                // `print(e)` shows an error's context (spec 5.7).
                _ if prints => self.eval_shown(&a.value),
                _ => self.eval(&a.value),
            };
            match value {
                Ok(v) => values.push((a.name.as_ref().map(|n| n.name.as_str()), v)),
                Err(stop) => return Err(stop),
            }
        }
        // `fs.read_text(path)`: a standard library call (spec 14).
        if let (ExprKind::Field { base, name, .. }, ExprKind::Call { generics, .. }) =
            (&callee.kind, &e.kind)
            && let ExprKind::Name(id) = &base.kind
            && let Some(d) = self.c.resolution.uses.get(&id.span.start)
            && let Some(module) = self.std_modules.get(d).cloned()
        {
            return self.module_call(&module, &name.name, generics, values, e);
        }
        // A function's or a method's call, written without `?`, and the
        // other calls in `call_other`: each nested call adds this frame,
        // so it is kept small (spec 3.8).
        let returned = match &callee.kind {
            ExprKind::Name(id) => {
                let f = match self.c.resolution.uses.get(&id.span.start) {
                    Some(&d) if matches!(self.c.resolution.defs[d].kind, DefKind::Fn) => {
                        self.fns[&d]
                    }
                    _ => return self.call_other(e, callee, values, first),
                };
                if !f.generics.is_empty() {
                    self.next_generics = Some(self.type_args(f, e, args));
                }
                if let Err(stop) = self.lend_inout(f, args, &held, e.span) {
                    return Err(stop);
                }
                self.call_fn(f, None, values, e.span)
            }
            ExprKind::Field { base, name, .. } => {
                self.inout_out.clear();
                let generics = match &e.kind {
                    ExprKind::Call { generics, .. } => generics.as_slice(),
                    _ => &[],
                };
                let v = self.method(e, base, name, generics, values, first);
                v.map(|v| self.kernel_len(e, &name.name, v))
            }
            _ => return self.call_other(e, callee, values, first),
        };
        match returned {
            Ok(v) => self.write_back(args, held, e.span).map(|()| v),
            stopped => stopped,
        }
    }

    /// A call answered without calling anything: `std.reflect`'s answers,
    /// a provided value, a sealed value made or opened, or sums per key.
    #[inline(never)]
    fn special_call(&mut self, e: &'a Expr, callee: &'a Expr, args: &'a [Arg]) -> Option<Eval<'a>> {
        // `std.reflect`'s answers, worked out while compiling (14.32).
        if let Some(answer) = self.reflected(e) {
            return Some(answer);
        }
        if let Some(&key) = self.c.provided.get(&(e.span.start, e.span.end)) {
            return Some(Ok(self.provided_value(key)));
        }
        if let Some(value) = self.sealed_or_made(e, callee, args) {
            return Some(value);
        }
        // A kernel run, its `inout` lists lent to it (spec 15.7).
        if let Some(ran) = self.gpu_run(e, callee, args) {
            return Some(ran);
        }
        // A sum per key in one pass (14.2); a chain as one loop (6.1).
        self.grouped_sum(e).or_else(|| self.joined_chain(e))
    }

    /// A call of something other than a function or a method: a
    /// conversion `T(x)`, a record or variant made, a prelude function,
    /// or a function value.
    #[inline(never)]
    fn call_other(
        &mut self,
        e: &'a Expr,
        callee: &'a Expr,
        values: Args<'a>,
        first: Receiver<'a>,
    ) -> Eval<'a> {
        if let ExprKind::Name(id) = &callee.kind
            && let Some(&def) = self.c.resolution.uses.get(&id.span.start)
        {
            match self.c.resolution.defs[def].kind {
                // `T(x)`: a conversion to the running call's `T` (2.9).
                DefKind::GenericParam => {
                    let t = self.concrete(&kavach_checker::Ty::Param(def));
                    let (Some((_, v)), kavach_checker::Ty::Prim(p)) =
                        (values.into_iter().next(), t)
                    else {
                        return Err(self.panic("this type isn't known here", e.span));
                    };
                    return self.convert(p.name(), v, e.span);
                }
                DefKind::Type => return self.construct(def, None, values, e.span),
                DefKind::Variant { of } => {
                    return self.construct(of, Some(&id.name), values, e.span);
                }
                DefKind::Builtin => {
                    let name = self.c.resolution.defs[def].name.as_str();
                    if name == "ask" {
                        return self.ask(values, e);
                    }
                    return self.builtin_fn(name, values, e.span);
                }
                _ => {}
            }
        }
        let f = match first {
            Receiver::Value(f) => f,
            _ => self.eval(callee)?,
        };
        self.call_value(f, values.into_iter().map(|(_, v)| v).collect(), e.span)
    }

    /// Calls a function value: a closure or a named function.
    pub(crate) fn call_value(
        &mut self,
        f: Value<'a>,
        args: Vec<Value<'a>>,
        span: Span,
    ) -> Eval<'a> {
        match f {
            Value::Closure(c) => {
                // A call, as a named function's is (spec 11.9).
                self.count_step(span)?;
                if self.frames.len() > 2_000 {
                    return Err(self.panic(
                        "stack overflow: calls are nested too deeply (spec 3.8)",
                        span,
                    ));
                }
                // A lambda runs with the type arguments of the call around
                // it, and of the function it was made in.
                let mut generics = self
                    .frames
                    .last()
                    .map(|f| f.generics.clone())
                    .unwrap_or_default();
                generics.extend(c.generics.iter().map(|(d, t)| (*d, t.clone())));
                let mut frame = Frame {
                    vars: c.captured.clone(),
                    self_value: c.self_value.clone(),
                    its: Vec::new(),
                    spawned: Vec::new(),
                    returned: None,
                    generics,
                    site: None,
                };
                if c.dot {
                    frame.its.extend(args.into_iter().take(1));
                } else {
                    for (param, value) in c.params.iter().zip(args) {
                        if let Some(def) = param {
                            frame.vars.insert(*def, value);
                        }
                    }
                }
                self.frames.push(frame);
                let result = self.in_generation(c.generation, |i| i.eval(c.body));
                let result = self.join_spawned(result, span);
                // A lambda's `try` and `fail` are its own (spec 3.3).
                self.leaving = false;
                self.frames.pop();
                match result {
                    Err(Flow::Return(v)) => Ok(v),
                    Err(Flow::Panic(..)) => {
                        self.note_call(span);
                        result
                    }
                    other => other,
                }
            }
            Value::Func(def) => {
                let f = self.fn_of(def);
                self.call_fn(f, None, args.into_iter().map(|v| (None, v)).collect(), span)
            }
            other => Err(self.panic(format!("{} is not a function", other.display()), span)),
        }
    }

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
        for (i, f) in declared.iter().enumerate() {
            let given = args
                .iter()
                .position(|(n, _)| *n == Some(f.name.name.as_str()))
                .or((i < args.len() && args[i].0.is_none()).then_some(i));
            let value = match (given, &f.default) {
                (Some(j), _) => std::mem::replace(&mut args[j].1, Value::Unit),
                (None, Some(d)) => self.eval_default(d)?,
                (None, None) => Value::Unit,
            };
            fields.push(Field {
                name: Rc::from(f.name.name.as_str()),
                value,
                secret: f.is_secret,
            });
        }
        let value = match variant {
            Some(v) => {
                let name = Rc::from(v);
                let args = self.type_args_at(span);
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
                let args = self.type_args_at(span);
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

    fn method(
        &mut self,
        call: &'a Expr,
        base: &'a Expr,
        name: &'a Ident,
        generics: &'a [kavach_ast::TypeExpr],
        mut args: Args<'a>,
        first: Receiver<'a>,
    ) -> Eval<'a> {
        let span = call.span;
        if let Some(full) = self.text_is_full(&first, span) {
            return full;
        }
        // A type's own `timeout` method, which the checker found, first.
        if name.name == "timeout"
            && !self.c.method_calls.contains_key(&name.span.start)
            && let Some(r) = self.timeout(base, &args, span)
        {
            return r;
        }
        if let ExprKind::Name(id) = &base.kind
            && let Some(&def) = self.c.resolution.uses.get(&id.span.start)
        {
            let d = &self.c.resolution.defs[def];
            match d.kind {
                DefKind::Type if self.unions.contains_key(&def) => {
                    // A type's own function first, then `all`, `parse`
                    // and `from` (spec 2.6), else a variant.
                    if let Some(f) = self
                        .methods
                        .get(&def)
                        .and_then(|m| m.get(name.name.as_str()))
                        .copied()
                    {
                        self.method_generics(f, call);
                        return self.call_fn(f, None, args, span);
                    }
                    if let Some(r) = self.enum_call(def, &name.name, args.first().map(|(_, v)| v)) {
                        return r;
                    }
                    return self.construct(def, Some(&name.name), args, span);
                }
                DefKind::Type => {
                    if let Some(f) = self
                        .methods
                        .get(&def)
                        .and_then(|m| m.get(name.name.as_str()))
                        .copied()
                    {
                        self.method_generics(f, call);
                        return self.call_fn(f, None, args, span);
                    }
                }
                DefKind::Builtin => {
                    match self.builtin_static(&d.name, &name.name, generics, args, span) {
                        Ok(r) => return r,
                        Err(given) => args = given,
                    }
                }
                DefKind::Agent if name.name == "start" => {
                    if let Some(decl) = self.agents.get(&def).copied() {
                        return self.start_agent(decl, args, span);
                    }
                }
                DefKind::Capability => {
                    if let Some(cap) = self.capabilities.get(&def).copied() {
                        return self.capability_call(cap, &name.name, args, span);
                    }
                }
                _ => {}
            }
        }
        let first = match first {
            Receiver::Later if self.in_place(base, name) => {
                Receiver::Place(self.place(base, span)?)
            }
            first => first,
        };
        if let Receiver::Place(place) = first {
            return self.change_in_place(base, (name, generics), args, place, span);
        }
        let receiver = match first {
            Receiver::Value(v) => v,
            _ => self.eval(base)?,
        };
        // A stream's methods read it item by item (spec 2.22).
        // A stream a call that can fail opened, too.
        if let Some(t) = self.c.expr_types.get(&(base.span.start, base.span.end))
            && match t {
                kavach_checker::Ty::Result(ok, _) => kavach_checker::is_stream(ok),
                t => kavach_checker::is_stream(t),
            }
        {
            let args = args.into_iter().map(|(_, v)| v).collect();
            return self.stream_method(receiver, &name.name, args, span);
        }
        if let Value::Agent(agent) = &receiver {
            return self.agent_event(agent.clone(), &name.name, args, span);
        }
        // A range is the list of its numbers to methods added to lists;
        // `to_list()` makes it, failing past 1 GB (spec 5.10).
        let receiver = match receiver {
            Value::Range(a, b, k)
                if self.ext_methods.contains_key("List") && name.name != "to_list" =>
            {
                self.range_list(a, b, k, span)?
            }
            r => r,
        };
        let user = match &receiver {
            Value::Record { def, .. } => self.methods.get(def),
            Value::Variant { union, .. } => self.methods.get(union),
            other => type_name(other).and_then(|t| self.ext_methods.get(t)),
        };
        if let Some(f) = user.and_then(|m| m.get(name.name.as_str())).copied() {
            self.method_generics(f, call);
            return self.call_fn(f, Some(receiver), args, span);
        }
        // A field holding a function: `h.on(x)` calls it (spec 3.4).
        if let Value::Record { fields, .. } = &receiver {
            let found = fields.iter().find(|f| &*f.name == name.name.as_str());
            if let Some(f) = found
                && matches!(f.value, Value::Func(_) | Value::Closure(_))
            {
                let value = f.value.clone();
                let args = args.into_iter().map(|(_, v)| v).collect();
                return self.call_value(value, args, span);
            }
        }
        if let Some(v) = self.enum_method(&receiver, &name.name) {
            return Ok(v);
        }
        if let (Value::Bytes(b), "as_list", [item]) = (&receiver, name.name.as_str(), generics) {
            return self.bytes_as_list(b, item, span);
        }
        if let (Value::Bytes(b), "read", [item]) = (&receiver, name.name.as_str(), generics) {
            return self.bytes_read(b, item, &args, span);
        }
        let args = match (&receiver, name.name.as_str()) {
            (Value::Socket(_), "start_tls" | "accept_tls") => self.tls_args(&name.name, args),
            // `xs.map(f, on: device)` (spec 15.6).
            (Value::List(_), "map") => self
                .map_on(args, span)?
                .into_iter()
                .map(|(_, v)| v)
                .collect(),
            // A regex's `text` and `new`, by position or by name (14.8).
            (Value::Regex(_), m) if !kavach_checker::regex_params(m).is_empty() => {
                crate::json::in_order(args, kavach_checker::regex_params(m))
            }
            // A connection's, such as `stream` and `done` (14.10).
            (Value::Socket(_) | Value::FakeConn(_), m)
                if !kavach_checker::net_params(m).is_empty() =>
            {
                crate::json::in_order(args, kavach_checker::net_params(m))
            }
            // `b.text(start, end)`, by position or by name (spec 2.13).
            (Value::Bytes(_), "text") if !args.is_empty() => {
                let int = |n: i128| Value::Int(n, kavach_checker::Prim::Int);
                let mut a = crate::json::arrange(args, &["start", "end"]).into_iter();
                let start = a.next().flatten().unwrap_or(int(0));
                vec![start, a.next().flatten().unwrap_or(int(i128::MAX))]
            }
            _ => args.into_iter().map(|(_, v)| v).collect(),
        };
        self.builtin_method(receiver, &name.name, args, span)
    }
}

/// The name `extend` uses for a built-in value's type.
pub(crate) fn type_name(v: &Value<'_>) -> Option<&'static str> {
    Some(match v {
        Value::Str(_) => "String",
        Value::Int(_, p) => p.name(),
        Value::Float(_) => "Float",
        Value::Float32(_) => "Float32",
        Value::Decimal(_) => "Decimal",
        Value::Bool(_) => "Bool",
        Value::Char(_) => "Char",
        Value::Bytes(_) => "Bytes",
        // Methods added with `extend<T> [T]` and the like (spec 2.5).
        Value::List(items) if items.ring => "Ring",
        Value::List(_) => "List",
        Value::Map(_) => "Dict",
        Value::Set(_) => "Set",
        _ => return None,
    })
}
