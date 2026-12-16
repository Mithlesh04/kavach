// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Agents (spec 8.2, 8.3, 8.8): `Agent.start(…)`, its handlers, and the
//! capability calls they make. A handler runs with its agent on a stack,
//! so every function it calls reaches the same implementations; a call
//! with no running agent, or none for that capability, is refused. Every
//! call goes through the agent's guard (`guard.rs`) first.

use crate::calls::Args;
use crate::guard::{Approval, RuleCode};
use crate::interp::Interp;
use crate::json_encode::request_tree;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::{AgentDecl, AgentMember, CapabilityDecl, FnDecl, ItemKind, Span, TypeKind};
use kavach_driver::AgentMode;
use kavach_runtime_core::agents::{Guard, Mode, Program, Settings};
use kavach_runtime_core::journal::Journal;
use kavach_runtime_core::json::Tree;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A started agent: its declaration, an implementation per capability,
/// its guard (`kavach_runtime_core::agents`), and the code of its limit
/// rules and approvals.
#[derive(Debug)]
pub(crate) struct Running<'a> {
    pub(crate) decl: &'a AgentDecl,
    pub(crate) impls: HashMap<String, Value<'a>>,
    pub(crate) guard: RefCell<Guard>,
    pub(crate) rules: Vec<RuleCode<'a>>,
    pub(crate) approvals: Vec<Approval<'a>>,
    /// The journal of a durable agent (spec 8.5).
    pub(crate) journal: Option<RefCell<Journal>>,
    /// The tasks of this agent that wait for a person's answer now.
    pub(crate) asking: RefCell<Vec<kavach_runtime_core::tasks::TaskId>>,
}

/// What the handles of each agent of the program share (decision 0313): an
/// agent that is started twice is one agent. Each test has its own.
#[derive(Clone, Default)]
pub(crate) struct Handles<'a> {
    pub(crate) program: Program,
    /// Events run again after a restart that went on inside their agent
    /// while they wait for a person (decision 0072): a send of the same
    /// event joins one.
    pub(crate) replays: Rc<RefCell<Vec<crate::journal::Replay<'a>>>>,
}

impl<'a> Interp<'a> {
    /// `Bot.start(Payments: impl, …)`: the checker made sure every
    /// declared capability the agent can use has one. The mode, audit log,
    /// state and journal come from the agent's `settings` (decision 0060).
    pub(crate) fn start_agent(
        &mut self,
        decl: &'a AgentDecl,
        args: Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let mut impls = self.own_impls(decl);
        impls.extend((args.into_iter()).filter_map(|(name, v)| Some((name?.to_string(), v))));
        // Its settings in code, with the defaults worked out (decision
        // 0060): under `kavach test` or a dry run, no state or journal.
        let settings = self
            .c
            .agent_config(&decl.name.name, self.no_changes || self.dry_run);
        let (rules, code, approvals) = self.guards(&decl.members);
        // One program per agent (decision 0073): its folder is locked.
        for file in [&settings.state, &settings.journal].into_iter().flatten() {
            let locked = kavach_runtime_core::agents::lock_folder(file.as_ref());
            locked.map_err(|why| self.panic(why, span))?;
        }
        let journal = (settings.journal.as_ref())
            .map(|p| Journal::open(&decl.name.name, p.into(), &self.handles.program));
        let signing_key = self.audit_seal(settings.audit_key_env.as_deref(), span)?;
        // Under `kavach test` no audit log is written or sent (spec 8.6);
        // explored (11.6), it is kept in memory.
        let exploring = self.scene.is_some();
        let settings = Settings {
            name: decl.name.name.clone(),
            mode: match settings.mode {
                AgentMode::Observe => Mode::Observe,
                AgentMode::Suggest => Mode::Suggest,
                AgentMode::Enforce => Mode::Enforce,
            },
            audit: settings
                .audit_log
                .filter(|_| !self.no_changes)
                .map(Into::into),
            audit_json: settings.audit_format.as_deref() == Some("json"),
            otlp: self.audit_otlp(settings.audit_otlp && !self.no_changes && !self.dry_run),
            signing_key,
            state: settings.state.map(Into::into),
            under_way: kavach_runtime_core::agents::UnderWay::named(&settings.under_way),
        };
        let (journal, unfinished) = match journal {
            Some((j, u)) => (Some(RefCell::new(j)), u),
            None => (None, Vec::new()),
        };
        let mut guard = Guard::new(settings, rules, &self.handles.program);
        guard.kept = exploring.then(Default::default);
        guard.unwritten = self.dry_run.then(Default::default);
        let agent = Rc::new(Running {
            decl,
            impls,
            guard: RefCell::new(guard),
            rules: code,
            approvals,
            journal,
            asking: RefCell::default(),
        });
        if let Some(j) = &agent.journal {
            agent.guard.borrow().set_aside(&j.borrow().set_aside);
        }
        // A durable agent first finishes what a crash left (spec 8.5).
        self.resume(&agent, unfinished, span)?;
        Ok(Value::Agent(agent))
    }

    /// `bot.request(order)`: the handler, run with the agent's
    /// implementations.
    pub(crate) fn agent_event(
        &mut self,
        agent: Rc<Running<'a>>,
        name: &str,
        args: Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let handler = agent.decl.members.iter().find_map(|m| match m {
            AgentMember::On(f) if f.name.name == name => Some(f),
            _ => None,
        });
        let Some(f) = handler else {
            let agent_name = &agent.decl.name.name;
            return Err(self.panic(
                format!("agent `{agent_name}` has no handler `{name}`"),
                span,
            ));
        };
        // The same event, run again after a restart, waits for a person:
        // this send waits for it, and no second request is made.
        if let Some(waiting) = self.waiting_replay(&agent, name, &args) {
            return self.wait_task(&waiting, None, span);
        }
        agent.guard.borrow_mut().next_request();
        self.running.push(Rc::clone(&agent));
        let result = self.journaled_event(&agent, f, args, None, span);
        self.running.pop();
        // A handler that panics is stopped; the agent goes on serving, and
        // the send fails (5.6, decision 0076).
        match result {
            Err(Flow::Panic(message, at)) => {
                let (path, line) = self.c.shown_location(at.start);
                let shown = self.panic_lines(&message, at);
                self.err.push_str(&shown);
                // The `drop`s of what the handler held run now (5.6); one
                // that panics ends the program (decision 0160).
                if let Err(f @ (Flow::Panic(..) | Flow::Exit(_))) = self.run_drops(span) {
                    return Err(f);
                }
                let why = format!("panicked: {message} at {path}:{line}");
                kavach_runtime_core::tasks::panic_shown(&why);
                let _ = agent.guard.borrow().note(&format!("{name} {why}"));
                self.show_audit(&agent);
                Err(Flow::Fail(Value::BuiltinError(why.into())))
            }
            other => other,
        }
    }

    /// `Payments.refund(…)`: through the guard, then the running agent's
    /// implementation.
    pub(crate) fn capability_call(
        &mut self,
        cap: &'a CapabilityDecl,
        method: &str,
        args: Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        let decl = cap.methods.iter().find_map(|m| match &m.kind {
            ItemKind::Fn(f) if f.name.name == method => Some(f),
            _ => None,
        });
        let Some(decl) = decl else {
            return Err(self.panic(
                format!("`{}` has no function `{method}`", cap.name.name),
                span,
            ));
        };
        let cap_name = cap.name.name.as_str();
        // The implementation a `test` block gives (11.8), outside an agent.
        let given = (self.test_impls.iter()).find(|(name, _)| name == cap_name);
        if let (true, Some((_, implementation))) = (self.running.is_empty(), given.cloned()) {
            let f = self.method_of(&implementation, decl, cap_name, method, span)?;
            return self.call_fn(f, Some(implementation), args, span);
        }
        // In a generated test, outside an agent: a fake answer (11.5).
        if self.testing && self.running.is_empty() {
            return self.fake(decl);
        }
        // An agent explored (11.6): its guard, then a fake answer.
        if self.scene.is_some() && !self.running.is_empty() {
            return self.explored_call(decl, &format!("{}.{method}", cap.name.name), args, span);
        }
        if self.dry_run && self.running.is_empty() {
            let call = format!("{cap_name}.{method}");
            let shown = self.shown_call(&call, &named_args(decl, &args), decl);
            return Ok(self.simulate(decl.ret.as_ref(), &shown));
        }
        // In a plugin's host program, outside an agent: the game answers
        // (spec 8.10).
        if self.running.is_empty() && self.plugin_ask.is_some() {
            let named = named_args(decl, &args);
            return self.plugin_capability(&format!("{cap_name}.{method}"), decl, named);
        }
        let agent = self.running.last().cloned();
        let implementation = agent.as_ref().and_then(|a| a.impls.get(cap_name)).cloned();
        let (Some(agent), Some(implementation)) = (agent, implementation) else {
            return Err(self.denied(decl, &format!("no implementation of {cap_name}")));
        };
        // The capability's own body (8.2), which takes no `self`.
        let own = self.is_own_impl(&implementation);
        let (f, implementation) = match own {
            true => (decl, None),
            false => (
                self.method_of(&implementation, decl, cap_name, method, span)?,
                Some(implementation),
            ),
        };
        // Its arguments with the defaults left out, as native code has them.
        let args = self.all_args(decl, args, span)?;
        let named = named_args(decl, &args);
        let call = format!("{cap_name}.{method}");
        // An event run again after a crash: a call the journal has gives
        // its recorded outcome, without running (spec 8.5).
        // Its types as the checker gave them, with their limits (2.1).
        let checked = (self.decl.get(&decl.name.span.start)).and_then(|d| self.c.fn_results.get(d));
        let (ok_ty, err_ty) = match checked.cloned() {
            Some((ok, err)) => (Some(ok), err),
            None => (
                decl.ret.as_ref().and_then(|t| self.ty_of(t)),
                decl.errors.as_ref().and_then(|t| self.ty_of(t)),
            ),
        };
        let request = (named.iter()).map(|(_, v)| request_tree(v, &self.unions));
        let request = Tree::Array(request.collect());
        if let Some(recorded) = self.journal_call(&call, request, (ok_ty, err_ty), span)? {
            return recorded;
        }
        let result = self.guarded_call(&agent, decl, f, implementation, args, named, &call, span);
        self.journal_record(&result, span)?;
        result
    }

    /// The function `method` of `implementation`, a value given for the
    /// capability `cap_name`, whose own is `decl`.
    fn method_of(
        &self,
        implementation: &Value<'a>,
        decl: &'a FnDecl,
        cap_name: &str,
        method: &str,
        span: Span,
    ) -> Result<&'a FnDecl, Flow<'a>> {
        let def = match implementation {
            Value::Record { def, .. } => *def,
            Value::Variant { union, .. } => *union,
            _ => return Err(self.denied(decl, &format!("no implementation of {cap_name}"))),
        };
        (self.methods.get(&def).and_then(|m| m.get(method)).copied()).ok_or_else(|| {
            self.panic(
                format!("the implementation of {cap_name} has no `{method}`"),
                span,
            )
        })
    }

    /// The guard's checks, then the call, and the audit log. With no
    /// `implementation`, `f` is the capability's own, with its body.
    #[allow(clippy::too_many_arguments)]
    fn guarded_call(
        &mut self,
        agent: &Rc<Running<'a>>,
        decl: &'a FnDecl,
        f: &'a FnDecl,
        implementation: Option<Value<'a>>,
        args: Args<'a>,
        named: Vec<(String, Value<'a>)>,
        call: &str,
        span: Span,
    ) -> Eval<'a> {
        let shown = self.shown_call(call, &named, decl);
        let starts = !self.dry_run;
        let mut check = self.check_call(agent, (call, &shown, 0), None, &named, starts, span)?;
        if let Some(why) = check.refused.clone() {
            agent
                .guard
                .borrow()
                .audit(&check, &format!("denied: {why}"));
            if self.dry_run && !self.testing {
                self.err
                    .push_str(&format!("[dry run] {shown} refused: {why}\n"));
            }
            self.show_audit(agent);
            return Err(self.denied(decl, &why));
        }
        if self.dry_run {
            let v = self.simulate(decl.ret.as_ref(), &shown);
            check.notes.push("dry run".into());
            let outcome = format!("simulated {}", self.shown_value(decl, &v));
            let mut guard = agent.guard.borrow_mut();
            guard.record(&check);
            guard.audit(&check, &outcome);
            drop(guard);
            self.show_audit(agent);
            return Ok(v);
        }
        let result = match &implementation {
            None if self.no_changes => self.own_body_in_test(decl, call),
            _ => self.call_fn(f, implementation, args, span),
        };
        match &result {
            Ok(v) => {
                let shown_result = if *v == Value::Unit {
                    "ok".to_string()
                } else {
                    format!("ok {}", self.shown_value(decl, v))
                };
                let mut guard = agent.guard.borrow_mut();
                guard.record(&check);
                guard.audit(&check, &shown_result);
            }
            Err(Flow::Fail(e)) => {
                let shown_result = format!("error {}", self.shown_in_line(e, true));
                let mut guard = agent.guard.borrow_mut();
                guard.unrecord(&check);
                guard.audit(&check, &shown_result);
            }
            // A panic or a cancel: the call still counts, but it no
            // longer holds a place (`held`, spec 8.3).
            Err(_) => agent.guard.borrow_mut().let_go(&check),
        }
        result
    }

    /// A capability's fake in a generated test (spec 11.5): one call in
    /// three fails with one of the method's errors, the others give a
    /// generated value of its return type.
    pub(crate) fn fake(&mut self, decl: &'a FnDecl) -> Eval<'a> {
        self.dry_calls += 1;
        let mut rng = crate::testing::values::Rng::new(self.dry_calls);
        if let (Some(errors), 0) = (&decl.errors, rng.below(3)) {
            let g = self.gen_of(errors);
            let pick = crate::testing::values::Pick::Random;
            if let Some(e) = g.and_then(|g| self.generate(&g, pick, &[], &mut rng, 0)) {
                return Err(Flow::Fail(e));
            }
        }
        Ok(self.simulate(decl.ret.as_ref(), ""))
    }

    /// A dry run's answer (spec 8.5): a value of `ret` generated like a
    /// test input, from a seed that is the same on every run; printed
    /// (not in a generated test, whose fakes are quiet).
    pub(crate) fn simulate(
        &mut self,
        ret: Option<&'a kavach_ast::TypeExpr>,
        shown: &str,
    ) -> Value<'a> {
        self.dry_calls += 1;
        let mut rng = crate::testing::values::Rng::new(self.dry_calls);
        let (pick, near) = match &self.scene {
            Some(scene) => scene.borrow().pick(&mut rng),
            None => (crate::testing::values::Pick::Random, Vec::new()),
        };
        let value = ret
            .and_then(|t| self.gen_of(t))
            .and_then(|g| self.generate(&g, pick, &near, &mut rng, 0))
            .unwrap_or(Value::Unit);
        if self.testing || self.fake_ai {
            return value;
        }
        if value == Value::Unit {
            self.err.push_str(&format!("[dry run] {shown}\n"));
        } else {
            let value = self.shown_in_line(&value, true);
            self.err
                .push_str(&format!("[dry run] {shown} -> {value}\n"));
        }
        value
    }

    /// The error `Denied(reason)` of the capability method `f` (spec 8.2):
    /// its error type has that variant, as the checker made sure.
    pub(crate) fn denied(&self, f: &FnDecl, reason: &str) -> Flow<'a> {
        let union = f.errors.as_ref().and_then(|e| match &e.kind {
            TypeKind::Named { path, .. } => path
                .segments
                .last()
                .and_then(|s| self.c.resolution.uses.get(&s.span.start).copied()),
            _ => None,
        });
        let Some(union) = union else {
            return Flow::Fail(Value::BuiltinError(format!("denied: {reason}").into()));
        };
        Flow::Fail(Value::Variant {
            union,
            name: "Denied".into(),
            fields: vec![Field::plain("reason", self.str_value(reason))],
            args: None,
            life: None,
        })
    }
}

/// The call's arguments by the names of the method's parameters.
pub(crate) fn named_args<'a>(decl: &FnDecl, args: &Args<'a>) -> Vec<(String, Value<'a>)> {
    let params: Vec<&str> = decl
        .params
        .iter()
        .map(|p| p.name.name.as_str())
        .filter(|n| *n != "self")
        .collect();
    let mut next = 0;
    args.iter()
        .filter_map(|(name, v)| {
            let name = match name {
                Some(n) => n.to_string(),
                None => {
                    next += 1;
                    params.get(next - 1)?.to_string()
                }
            };
            Some((name, v.clone()))
        })
        .collect()
}

impl<'a> Interp<'a> {
    /// In a dry run, prints the entries `agent`'s audit log would have
    /// got since the last time (spec 8.5, 8.6).
    pub(crate) fn show_audit(&mut self, agent: &Running<'a>) {
        if let Some(entries) = &agent.guard.borrow().unwritten {
            let entries = std::mem::take(&mut *entries.lock().unwrap_or_else(|e| e.into_inner()));
            self.err.push_str(&entries);
        }
    }

    /// Where `agent`'s audit entries go besides its file (spec 8.6); the
    /// first such agent sets how they are sent.
    fn audit_otlp(&self, wanted: bool) -> Option<(String, String)> {
        let target = wanted.then(|| self.c.config.otlp_collector()).flatten()?;
        kavach_runtime_core::agents::set_audit_sink(crate::otlp::export_audit);
        Some(target)
    }

    /// Chains the audit log's records (decision 0186), and gives the key
    /// in the variable `key_env` that signs them, or stops with a panic.
    fn audit_seal(
        &self,
        key_env: Option<&str>,
        span: Span,
    ) -> Result<Option<kavach_runtime_core::agents::SigningKey>, Flow<'a>> {
        #[cfg(feature = "crypto")]
        kavach_runtime_core::agents::set_audit_seal(kavach_runtime_net::audit_seal::audit_seal());
        let Some(var) = key_env else {
            return Ok(None);
        };
        let key = kavach_runtime_core::agents::signing_key(var);
        key.map(Some).map_err(|why| self.panic(why, span))
    }
}
