// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call with a part of a `require` that reads only arguments known
//! while compiling (spec 7.7): the part is worked out once, whatever it
//! calls, and one that is false is a compile error, `always-fails`. So is
//! a record made from known fields that breaks an `invariant` (7.3). The
//! checker picks the calls, the records and the parts (`KnownCheck`).

use crate::interp::Interp;
use crate::value::{Field, Value};
use kavach_ast::{Expr, FnDecl, Span, TypeBody};
use kavach_checker::{KnownArg, KnownCall, KnownCheck, KnownMake, Part, parts_of};
use kavach_driver::{Message, Severity};
use kavach_resolver::DefId;

/// About a second of work for one call's `require`s.
const CHECK_STEPS: u64 = 1_000_000;

impl<'a> Interp<'a> {
    pub(crate) fn broken_requires(&mut self) -> Vec<Message> {
        let mut out = Vec::new();
        for check in &self.c.known_calls {
            out.extend(match check {
                KnownCheck::Call(call) => self.broken_call(call),
                KnownCheck::Make(made) => self.broken_record(made),
            });
        }
        out
    }

    /// The first part of a known call's `require`s that is false.
    fn broken_call(&mut self, call: &'a KnownCall) -> Option<Message> {
        let f = self.declared_at(call.callee)?;
        // A method's known receiver: `1.seconds` in `1.seconds * n`.
        let receiver = match &call.receiver {
            Some(e) => Some(self.eval(e).ok()?),
            None => None,
        };
        let mut values = Vec::new();
        for p in f.params.iter().filter(|p| p.name.name != "self") {
            let given = call.args.iter().find(|(n, ..)| *n == p.name.name);
            let read = call.parts.iter().any(|x| x.reads.contains(&p.name.name));
            let value = match (given, &p.default) {
                _ if !read => continue,
                (Some((.., a)), _) => self.given_value(a)?,
                (None, Some(d)) => self.eval(d).ok()?,
                (None, None) => return None,
            };
            values.push((*self.decl.get(&p.name.span.start)?, value));
        }
        // The numbers in a generic function's `require` are its `T`s.
        let mut types = std::collections::HashMap::new();
        self.types_at(call.span, &mut types);
        self.next_generics = Some(types);
        let scopes = self.enter_call(f, receiver, None);
        self.frame().vars.extend(values);
        let broken = self.false_part(&call.parts, &f.requires);
        self.fs_scopes.truncate(scopes);
        self.frames.pop();
        let (part, e) = broken?;
        let given = (call.args.iter())
            .filter(|(n, ..)| part.reads.contains(n))
            .map(|(_, at, _)| *at);
        let receiver = call.receiver.iter().filter(|_| part.reads.contains("self"));
        let shown: Vec<String> = (receiver.map(|e| e.span).chain(given))
            .map(|at| format!("`{}`", self.text(at)))
            .collect();
        let text = format!(
            "this call always breaks `require {}` of `{}`, from its known arguments {} (spec 7.7)",
            self.text(e.span),
            call.name,
            shown.join(", ")
        );
        // `format("%Y-%m-%d")`: other languages' date patterns.
        let percent = text.contains("patterns.fits") && shown.iter().any(|s| s.contains('%'));
        let help = match percent {
            true => ": a pattern is written with letters, as in `YYYY-MM-DD HH:mm:ss` (spec 14.4)",
            false => "",
        };
        Some(always_fails(text + help, call.span))
    }

    /// The first of `parts`, some of those of `contracts`, that is false.
    fn false_part(
        &mut self,
        parts: &'a [Part],
        contracts: &'a [Expr],
    ) -> Option<(&'a Part, &'a Expr)> {
        let all = parts_of(contracts);
        self.steps = 0;
        self.step_limit = Some(CHECK_STEPS);
        let broken = parts.iter().find_map(|p| {
            let e = *all.get(p.place)?;
            matches!(self.eval(e), Ok(Value::Bool(false))).then_some((p, e))
        });
        self.step_limit = None;
        broken
    }

    /// What is known of an argument or a field: its value, or a list of
    /// as many items, which a contract only counts.
    fn given_value(&mut self, a: &'a KnownArg) -> Option<Value<'a>> {
        match a {
            KnownArg::Value(e) => self.eval(e).ok(),
            KnownArg::Len(n) => Some(Value::List(std::rc::Rc::new(vec![Value::None; *n].into()))),
            KnownArg::Default | KnownArg::Unknown => None,
        }
    }

    /// The first of a known record's invariants that is false (spec 7.3).
    fn broken_record(&mut self, made: &'a KnownMake) -> Option<Message> {
        let TypeBody::Record(r) = &self.records.get(&made.record)?.body else {
            return None;
        };
        let mut fields = Vec::new();
        for (name, a) in &made.fields {
            let value = match a {
                // No part of `made` reads it.
                KnownArg::Unknown => Value::Unit,
                a => self.given_value(a)?,
            };
            fields.push(Field::plain(name, value));
        }
        let record = Value::record(
            made.record,
            self.c.resolution.defs[made.record].name.as_str().into(),
            fields.clone(),
            None,
            None,
        );
        let outer = self.enter_invariant(&record);
        let broken = self.false_part(&made.parts, &r.invariants);
        self.leave_invariant(outer);
        let (part, inv) = broken?;
        let all = part.reads.contains("self");
        let shown: Vec<String> = (made.fields.iter().zip(&fields))
            .filter(|((name, _), _)| all || part.reads.contains(name))
            .map(|((name, a), f)| match a {
                KnownArg::Len(1) => format!("`{name}` has 1 item"),
                KnownArg::Len(n) => format!("`{name}` has {n} items"),
                _ => format!("`{name}` is {}", f.value.display_code()),
            })
            .collect();
        let text = format!(
            "this always breaks `invariant {}` of `{}`, from its known fields: {} (spec 7.7)",
            self.text(inv.span),
            self.c.resolution.defs[made.record].name,
            shown.join(", ")
        );
        Some(always_fails(text, made.span))
    }

    /// The function `def` names: a type's own, kept once it is asked for
    /// (`Money.double`, spec 3.4).
    pub(crate) fn fn_of(&mut self, def: DefId) -> &'a FnDecl {
        if let Some(f) = self.fns.get(&def) {
            return f;
        }
        let start = self.c.resolution.defs[def].span.map_or(0, |s| s.start);
        let f = self
            .declared_at(start)
            .expect("a function value's function");
        self.fns.insert(def, f);
        f
    }

    /// The function or method whose name is declared at `start`.
    fn declared_at(&self, start: u32) -> Option<&'a FnDecl> {
        let methods = self.methods.values().flat_map(|m| m.values());
        (self.fns.values().chain(methods))
            .find(|f| f.name.span.start == start)
            .copied()
    }
}

fn always_fails(text: String, span: Span) -> Message {
    Message {
        severity: Severity::Error,
        code: "always-fails",
        text,
        span,
    }
}
