// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls: functions, closures and methods.

use crate::interp::{Frame, Interp};
use crate::receivers::Receiver;
use crate::value::{Eval, Flow, Value};
use kavach_ast::*;
use kavach_resolver::DefKind;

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
        // A spare list, kept from an earlier call (`call_frames.rs`).
        let mut values: Args<'a> = match args.is_empty() {
            true => Vec::new(),
            false => self.spare_args(),
        };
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
            && let Some(d) = self.use_at(id.span.start)
            && let Some(module) = self.std_modules.get(&d).cloned()
        {
            return self.module_call(&module, &name.name, generics, values, e);
        }
        // A function's or a method's call, written without `?`, and the
        // other calls in `call_other`: each nested call adds this frame,
        // so it is kept small (spec 3.8).
        let returned = match &callee.kind {
            ExprKind::Name(id) => {
                let f = match self.use_at(id.span.start) {
                    Some(d) if matches!(self.c.resolution.defs[d].kind, DefKind::Fn) => {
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
        // Most calls are none of these: two cheap checks, not ten lookups.
        if !self.tables.special(e.span) {
            if let Some(ran) = self.gpu_run(e, callee, args) {
                return Some(ran);
            }
            return self.grouped_sum(e);
        }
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
            && let Some(def) = self.use_at(id.span.start)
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
                    let (p, places) = match p {
                        kavach_checker::Prim::Places(..) => {
                            (kavach_checker::Prim::Decimal, Some(p))
                        }
                        p => (p, None),
                    };
                    return self.convert_to(p, places, v, e.span);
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
        let args = self.values_of(values);
        self.call_value(f, args, e.span)
    }

    /// Calls a function value: a closure or a named function.
    pub(crate) fn call_value(
        &mut self,
        f: Value<'a>,
        mut args: Vec<Value<'a>>,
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
                    frame.its.extend(args.drain(..).take(1));
                } else {
                    for (param, value) in c.params.iter().zip(args.drain(..)) {
                        if let Some(def) = param {
                            frame.vars.insert(*def, value);
                        }
                    }
                }
                self.spare_values(args);
                self.frames.push(frame);
                let floor = self.hold_waiting();
                let result = self.in_generation(c.generation, |i| i.run_lambda(&c.params, c.body));
                let result = self.join_spawned(result, span);
                // A lambda's `try` and `fail` are its own (spec 3.3).
                self.leaving = false;
                self.end_frame();
                // What it made without a name ends with it (spec 6.1).
                let result = self.drops_at_end(result, span);
                self.drop_floor = floor;
                match result {
                    Err(Flow::Return(v)) => Ok(v),
                    Err(Flow::Panic(..)) => {
                        self.note_call(span);
                        result
                    }
                    other => other,
                }
            }
            Value::Func(def, types) => {
                let f = self.fn_of(def);
                self.next_generics = types.map(|t| (*t).clone());
                let mut given = self.spare_args();
                given.extend(args.drain(..).map(|v| (None, v)));
                self.spare_values(args);
                self.call_fn(f, None, given, span)
            }
            other => Err(self.panic(format!("{} is not a function", other.display()), span)),
        }
    }

    pub(crate) fn method(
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
            && let Some(def) = self.use_at(id.span.start)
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
                        // Each by the key the checker picked (spec 8.8).
                        if let ExprKind::Call { args: written, .. } = &call.kind {
                            for ((name, _), a) in args.iter_mut().zip(written) {
                                let at = a.name.as_ref().map(|n| (n.span.start, n.span.end));
                                if let Some(key) = at.and_then(|at| self.c.start_caps.get(&at)) {
                                    *name = Some(key.as_str());
                                }
                            }
                        }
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
            let at = (base.span.start, base.span.end);
            if self.c.inout_receivers.contains(&at) {
                return self.call_inout_self(call, base, name, args, place);
            }
            return self.change_in_place(base, (name, generics), args, place, span);
        }
        let receiver = match first {
            Receiver::Value(v) => v,
            _ => self.eval(base)?,
        };
        self.method_value(call, base, name, generics, args, receiver)
    }

    /// `base.name(args)` on `receiver`, the value of `base`.
    pub(crate) fn method_value(
        &mut self,
        call: &'a Expr,
        base: &'a Expr,
        name: &'a Ident,
        generics: &'a [kavach_ast::TypeExpr],
        args: Args<'a>,
        receiver: Value<'a>,
    ) -> Eval<'a> {
        let span = call.span;
        // A stream's methods read it item by item (spec 2.22).
        // A stream a call that can fail opened, too.
        if let Some(t) = self.type_at(&base.type_key())
            && match t {
                kavach_checker::Ty::Result(ok, _) => kavach_checker::is_stream(ok),
                t => kavach_checker::is_stream(t),
            }
        {
            let args = args.into_iter().map(|(_, v)| v).collect();
            return self.stream_method(receiver, &name.name, args, span);
        }
        // An optional's `any` (spec 2.7): a value it holds is the value
        // itself, so the type tells it from a list's `any`.
        if name.name == "any"
            && let Some(kavach_checker::Ty::Optional(_)) = self.type_at(&base.type_key())
        {
            let Some((_, test)) = args.into_iter().next() else {
                return Err(self.panic("`any` takes a test", span));
            };
            return match receiver {
                Value::None => Ok(Value::Bool(false)),
                v => Ok(Value::Bool(
                    self.call_value(test, vec![v], span)? == Value::Bool(true),
                )),
            };
        }
        self.method_plain(call, name, generics, args, receiver)
    }

    /// `method_value` for a receiver that is no stream, and a method that
    /// is no optional's `any`.
    pub(crate) fn method_plain(
        &mut self,
        call: &'a Expr,
        name: &'a Ident,
        generics: &'a [kavach_ast::TypeExpr],
        args: Args<'a>,
        receiver: Value<'a>,
    ) -> Eval<'a> {
        let span = call.span;
        if let Value::Agent(agent) = &receiver {
            if name.name == "wait" && args.is_empty() {
                return self.agent_wait(agent, span);
            }
            if matches!(name.name.as_str(), "pause" | "resume" | "stop") && args.is_empty() {
                return self.agent_control(agent, &name.name, span);
            }
            return self.agent_event(agent.clone(), &name.name, args, span);
        }
        // A range is the list of its numbers to methods added to lists;
        // `to_list()` makes it, failing past 1 GB (spec 5.10).
        let receiver = match receiver {
            Value::Range(r) if self.ext_methods.contains_key("List") && name.name != "to_list" => {
                self.range_list(r.0, r.1, r.2, span)?
            }
            r => r,
        };
        let user = match &receiver {
            Value::Record { def, .. } => self.methods.get(def),
            Value::Variant { union, .. } => self.methods.get(union),
            other => crate::collect::type_name(other).and_then(|t| self.ext_methods.get(t)),
        };
        if let Some(f) = user.and_then(|m| m.get(name.name.as_str())).copied() {
            self.method_generics(f, call);
            return self.call_fn(f, Some(receiver), args, span);
        }
        // A field holding a function: `h.on(x)` calls it (spec 3.4).
        if let Value::Record { fields, .. } = &receiver {
            let found = fields.iter().find(|f| &*f.name == name.name.as_str());
            if let Some(f) = found
                && matches!(f.value, Value::Func(..) | Value::Closure(_))
            {
                let value = f.value.clone();
                let args = self.values_of(args);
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
        let args = self.method_args(&receiver, &name.name, args, span)?;
        self.builtin_method(receiver, &name.name, args, span)
    }
}
