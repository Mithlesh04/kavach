// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call of a standard function whose `require`s read only arguments
//! known while compiling (spec 7.7): its `require`s are worked out once,
//! whatever they call, and one that is false is a compile error,
//! `always-fails`. The checker picks the calls (`KnownCall`).

use crate::interp::Interp;
use crate::value::Flow;
use kavach_ast::FnDecl;
use kavach_driver::{Message, Severity};

/// About a second of work for one call's `require`s.
const CHECK_STEPS: u64 = 1_000_000;

impl<'a> Interp<'a> {
    pub(crate) fn broken_requires(&mut self) -> Vec<Message> {
        let c = self.c;
        let mut out = Vec::new();
        'calls: for call in &c.known_calls {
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

    /// The function or method whose name is declared at `start`.
    fn declared_at(&self, start: u32) -> Option<&'a FnDecl> {
        let methods = self.methods.values().flat_map(|m| m.values());
        (self.fns.values().chain(methods))
            .find(|f| f.name.span.start == start)
            .copied()
    }
}
