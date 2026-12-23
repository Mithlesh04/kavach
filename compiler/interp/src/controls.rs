// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An agent's controls in the interpreter (spec 8.11, decision 0321):
//! `agents.control`, which `RefundBot.unfinished()` and the others call
//! through std.agents; `bot.pause()`, `resume()` and `stop()`; and the
//! lifecycle events, `on agent.restarted(…)` and the others.

use crate::agents::Running;
use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{AgentMember, Span};
use kavach_runtime_core::journal::controls::{self, ControlError};
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `agents.control(fields)`: the agent's name, the control and its
    /// arguments.
    pub(crate) fn control_call(&mut self, args: &[Value<'a>]) -> Eval<'a> {
        let fields: Vec<String> = match args.first() {
            Some(Value::List(items)) => items.iter().map(|v| v.display()).collect(),
            _ => Vec::new(),
        };
        let agent = fields.first().cloned().unwrap_or_default();
        // Under `kavach test` and in a dry run agents keep nothing.
        let journal = (self.c)
            .control_journal(&agent, self.no_changes || self.dry_run)
            .map(std::path::PathBuf::from);
        match controls::run(journal.as_deref(), &fields) {
            Ok(texts) => {
                let items = texts.iter().map(|t| self.str_value(t)).collect();
                Ok(Value::List(Rc::new(items)))
            }
            Err(e) => {
                let error = match e {
                    ControlError::NotFound => {
                        let id = fields.get(2).cloned().unwrap_or_default();
                        self.builtin_variant(
                            "AgentError",
                            "NotFound",
                            vec![("id", self.str_value(&id))],
                        )
                    }
                    ControlError::Failed(why) => self.builtin_variant(
                        "AgentError",
                        "Failed",
                        vec![("message", self.str_value(&why))],
                    ),
                };
                Err(Flow::Fail(error))
            }
        }
    }

    /// `bot.pause()`, `bot.resume()` or `bot.stop()`, and the agent's
    /// lifecycle event for it, if it has one: before a pause or a stop,
    /// so its own calls run, and after a resume.
    pub(crate) fn agent_control(
        &mut self,
        agent: &Rc<Running<'a>>,
        name: &str,
        span: Span,
    ) -> Eval<'a> {
        let by = "the program";
        let mut args = vec![(None, self.str_value(by))];
        match name {
            "pause" => {
                args.push((None, self.str_value("")));
                self.lifecycle(agent, "agent.paused", args, span)?;
                agent.guard.borrow().pause(true, by);
            }
            "resume" => {
                agent.guard.borrow().pause(false, by);
                self.lifecycle(agent, "agent.resumed", args, span)?;
            }
            _ => {
                self.lifecycle(agent, "agent.stopped", args, span)?;
                agent.guard.borrow().stop(by);
            }
        }
        Ok(Value::Unit)
    }

    /// Lifecycle event `event` with `args`, when the agent has it. One
    /// that fails is in the audit log; it stops nothing (spec 8.11).
    fn lifecycle(
        &mut self,
        agent: &Rc<Running<'a>>,
        event: &str,
        args: crate::calls::Args<'a>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let has = agent
            .decl
            .members
            .iter()
            .any(|m| matches!(m, AgentMember::On(f) if f.name.name == event));
        if !has {
            return Ok(());
        }
        match self.agent_event(Rc::clone(agent), event, args, span) {
            Ok(_) => Ok(()),
            Err(Flow::Fail(e)) => {
                let _ = agent
                    .guard
                    .borrow()
                    .note(&format!("{event} failed: {}", e.reported()));
                Ok(())
            }
            Err(f) => Err(f),
        }
    }

    /// After a durable agent's journal was opened, before its events go
    /// on: `agent.restarted` with them, and `agent.set_aside` with each
    /// event set aside.
    pub(crate) fn start_lifecycle(
        &mut self,
        agent: &Rc<Running<'a>>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let name = agent.decl.name.name.clone();
        let Some(f) = (self
            .c
            .resolution
            .builtin_fn("std.agents", "lifecycle_events"))
        .and_then(|d| self.fns.get(&d).copied()) else {
            return Ok(());
        };
        for (event, kind) in [
            ("agent.restarted", "restarted"),
            ("agent.set_aside", "set_aside"),
        ] {
            let args = vec![(None, self.str_value(&name)), (None, self.str_value(kind))];
            let Value::List(events) = self.call_fn(f, None, args, span)? else {
                continue;
            };
            if events.is_empty() {
                continue;
            }
            match kind {
                "restarted" => {
                    self.lifecycle(agent, event, vec![(None, Value::List(events))], span)?
                }
                _ => {
                    for e in events.iter() {
                        self.lifecycle(agent, event, vec![(None, e.clone())], span)?;
                    }
                }
            }
        }
        Ok(())
    }
}
