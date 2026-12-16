// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call of a standard function whose `require`s read only arguments
//! known while compiling (spec 7.7): its `require`s are worked out once,
//! whatever they call, and one that is false is a compile error,
//! `always-fails`. So is a record made from known fields that breaks an
//! `invariant` (7.3). The checker picks the calls and the records
//! (`KnownCheck`).

use crate::interp::Interp;
use crate::value::{Field, Flow, Value};
use kavach_ast::{FnDecl, TypeBody};
use kavach_checker::{KnownCheck, KnownMake};
use kavach_driver::{Message, Severity};
use kavach_resolver::DefId;

/// About a second of work for one call's `require`s.
const CHECK_STEPS: u64 = 1_000_000;

impl<'a> Interp<'a> {
    pub(crate) fn broken_requires(&mut self) -> Vec<Message> {
        let c = self.c;
        let mut out = Vec::new();
        'calls: for check in &c.known_calls {
            let call = match check {
                KnownCheck::Call(call) => call,
                KnownCheck::Make(made) => {
                    out.extend(self.broken_record(made));
                    continue;
                }
            };
            let Some(f) = self.declared_at(call.callee) else {
                continue;
            };
            let mut args = Vec::new();
            for (name, e) in &call.args {
                match self.eval(e) {
                    Ok(v) => args.push((name.as_deref(), v)),
                    Err(_) => continue 'calls,
                }
            }
            // A method's known receiver: `1.seconds` in `1.seconds * n`.
            let receiver = match &call.receiver {
                Some(e) => match self.eval(e) {
                    Ok(v) => Some(v),
                    Err(_) => continue 'calls,
                },
                None => None,
            };
            self.steps = 0;
            self.step_limit = Some(CHECK_STEPS);
            // The numbers in a generic function's `require` are its `T`s.
            let mut types = std::collections::HashMap::new();
            self.types_at(call.span, &mut types);
            self.next_generics = Some(types);
            let scopes = self.enter_call(f, receiver, None);
            let bound = self.bind_params(f, args, call.span);
            self.fs_scopes.truncate(scopes);
            self.frames.pop();
            self.step_limit = None;
            let Err(Flow::Panic(_, at)) = bound else {
                continue;
            };
            let Some(broken) = f.requires.iter().find(|r| r.span == at) else {
                continue;
            };
            let given = call.args.iter().map(|(_, e)| e);
            let shown: Vec<String> = (call.receiver.iter().chain(given))
                .filter(|e| !matches!(e.kind, kavach_ast::ExprKind::None))
                .map(|e| format!("`{}`", self.text(e.span)))
                .collect();
            let text = format!(
                "this call always breaks `require {}` of `{}`, from its known arguments {} (spec 7.7)",
                self.text(broken.span),
                call.name,
                shown.join(", ")
            );
            out.push(Message {
                severity: Severity::Error,
                code: "always-fails",
                text,
                span: call.span,
            });
        }
        out
    }

    /// The first of a known record's invariants that is false (spec 7.3).
    fn broken_record(&mut self, made: &'a KnownMake) -> Option<Message> {
        let TypeBody::Record(r) = &self.records.get(&made.record)?.body else {
            return None;
        };
        let mut fields = Vec::new();
        for (name, e) in &made.fields {
            fields.push(Field::plain(name, self.eval(e).ok()?));
        }
        self.invariant_fields.push(fields.clone());
        self.steps = 0;
        self.step_limit = Some(CHECK_STEPS);
        let mut broken = None;
        for (i, reads) in &made.invariants {
            let inv = r.invariants.get(*i)?;
            if let Ok(Value::Bool(false)) = self.eval(inv) {
                broken = Some((inv, reads));
                break;
            }
        }
        self.step_limit = None;
        self.invariant_fields.pop();
        let (inv, reads) = broken?;
        let shown: Vec<String> = (fields.iter())
            .filter(|f| reads.contains(&*f.name))
            .map(|f| format!("`{}` is {}", f.name, f.value.display_code()))
            .collect();
        let text = format!(
            "this always breaks `invariant {}` of `{}`, from its known fields: {} (spec 7.7)",
            self.text(inv.span),
            self.c.resolution.defs[made.record].name,
            shown.join(", ")
        );
        Some(Message {
            severity: Severity::Error,
            code: "always-fails",
            text,
            span: made.span,
        })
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
