// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Durable agents in the interpreter (spec 8.5, decision 0025): events
//! and calls go to the agent's journal (`kavach_runtime_core::journal`),
//! and the events a crash left unfinished run again when it starts.

use crate::agents::Running;
use crate::interp::Interp;
use crate::json::json_encode;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{AgentMember, FnDecl, Span, TypeExpr, TypeKind};
use kavach_checker::{Prim, Ty};
use kavach_resolver::DefKind;
use kavach_runtime_core::journal::{Journal, Outcome, Place, Unfinished};
use kavach_runtime_core::json::Tree;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

/// An event run again after a restart that waits for a person: its
/// handler, arguments and task (decision 0072).
#[derive(Debug)]
pub(crate) struct Replay<'a> {
    journal: PathBuf,
    handler: String,
    args: Vec<Tree>,
    task: Arc<crate::tasks::TaskRef<'a>>,
}

/// What the task of an event run again after a restart runs.
pub(crate) struct Replayed<'a> {
    agent: Rc<Running<'a>>,
    f: &'a FnDecl,
    args: crate::calls::Args<'a>,
    unfinished: Unfinished,
    span: Span,
}

impl Replayed<'_> {
    /// The event, as an error nobody read names it.
    pub(crate) fn event(&self) -> String {
        let u = &self.unfinished;
        format!("event #{} of {}", u.number(), u.handler)
    }
}

impl Running<'_> {
    /// Its journal's file, the same for each handle of the agent.
    fn journal_file(&self) -> PathBuf {
        let journal = self.journal.as_ref();
        journal.map_or(PathBuf::new(), |j| j.borrow().path().to_path_buf())
    }
}

impl<'a> Interp<'a> {
    /// The checker's type for a written type, to read a recorded value
    /// back; `None` for what a journal can't hold.
    pub(crate) fn ty_of(&self, t: &TypeExpr) -> Option<Ty> {
        // `Int<range: 1..=5>`, with its own limits (spec 2.1).
        if let Some(p) = self.c.numbers.wholes.get(&(t.span.start, t.span.end)) {
            return Some(Ty::Prim(*p));
        }
        Some(match &t.kind {
            TypeKind::Named { path, args } => {
                let first = &path.segments[0];
                let def = *self.c.resolution.uses.get(&first.span.start)?;
                match self.c.resolution.defs[def].kind {
                    // A generic parameter: the running call's argument.
                    DefKind::GenericParam => self.frames.last()?.generics.get(&def)?.clone(),
                    DefKind::Builtin => match (first.name.as_str(), args.as_slice()) {
                        ("List", [item]) => Ty::List(Box::new(self.ty_of(item)?)),
                        ("Dict", [k, v]) => {
                            Ty::Map(Box::new(self.ty_of(k)?), Box::new(self.ty_of(v)?))
                        }
                        (name, _) => Ty::Prim(Prim::from_name(name)?),
                    },
                    DefKind::Type => {
                        let args = args.iter().map(|a| self.ty_of(a)).collect::<Option<_>>()?;
                        Ty::Adt(def, args)
                    }
                    _ => return None,
                }
            }
            TypeKind::List(item) => Ty::List(Box::new(self.ty_of(item)?)),
            // `User without password` (spec 2.24), as the checker made it.
            TypeKind::Made { .. } | TypeKind::Partial(_) => {
                self.c.made.types.get(&(t.span.start, t.span.end))?.clone()
            }
            TypeKind::Optional(inner) => Ty::Optional(Box::new(self.ty_of(inner)?)),
            TypeKind::Map(k, v) => Ty::Map(Box::new(self.ty_of(k)?), Box::new(self.ty_of(v)?)),
            // An anonymous record (spec 2.14): its fields sorted by name,
            // as the checker keeps them.
            TypeKind::AnonRecord(fs) => {
                let mut fs = (fs.iter())
                    .map(|(n, t, _)| Some((n.name.clone(), self.ty_of(t)?)))
                    .collect::<Option<Vec<_>>>()?;
                fs.sort_by(|a, b| a.0.cmp(&b.0));
                Ty::Anon(fs, Default::default())
            }
            _ => return None,
        })
    }

    /// Reads a recorded outcome back as the call's value, or its error.
    fn outcome_value(
        &mut self,
        o: Outcome,
        ok: Option<Ty>,
        err: Option<Ty>,
        span: Span,
    ) -> Eval<'a> {
        let (tree, ty, failed) = match o {
            Outcome::Ok(t) => (t, ok.unwrap_or(Ty::Unit), false),
            Outcome::Err(t) => (t, err.unwrap_or(Ty::Unit), true),
        };
        let value = if ty == Ty::Unit {
            Value::Unit
        } else {
            self.as_state(|i| i.decode(&tree, &ty, ""))
                .map_err(|_| self.panic("the journal holds a value of another type", span))?
        };
        if failed {
            Err(Flow::Fail(value))
        } else {
            Ok(value)
        }
    }

    /// The journal that what runs here goes to, and its event: that of the
    /// running agent, when it is durable and inside an event.
    fn event_here(&self) -> Option<(Rc<Running<'a>>, i64)> {
        let agent = self.running.last().filter(|a| a.journal.is_some())?;
        Some((Rc::clone(agent), *self.events.last()?))
    }

    /// The key of the call running now (spec 14.16), which its approval's
    /// request has too (8.3): `None` outside a durable agent's event.
    pub(crate) fn call_key(&self) -> Option<String> {
        let (agent, _) = self.event_here()?;
        Some(Journal::key(self.calls.last()?, &agent.decl.name.name))
    }

    /// A call of the running agent (`Cap.method`, or `Ai.ask`) starts, with
    /// `request` as its arguments: its recorded outcome, if the event is
    /// being run again and its journal has it. Otherwise it runs, and
    /// `journal_record` follows.
    pub(crate) fn journal_call(
        &mut self,
        name: &str,
        request: Tree,
        (ok, err): (Option<Ty>, Option<Ty>),
        span: Span,
    ) -> Result<Option<Eval<'a>>, Flow<'a>> {
        let Some((agent, event)) = self.event_here() else {
            return Ok(None);
        };
        let journal = agent.journal.as_ref().expect("a journal");
        let outer = self.calls.last();
        let started = journal
            .borrow_mut()
            .call(event, &mut self.place, outer, name, &request);
        match started {
            Ok((_, Some(outcome))) => Ok(Some(self.outcome_value(outcome, ok, err, span))),
            Ok((call, None)) => {
                self.calls.push(call);
                Ok(None)
            }
            Err(why) => Err(self.panic(why, span)),
        }
    }

    /// The call that `journal_call` started ended: its outcome. A journal
    /// that can't be written stops the program (spec 8.5).
    pub(crate) fn journal_record(&mut self, result: &Eval<'a>, span: Span) -> Result<(), Flow<'a>> {
        let Some((agent, _)) = self.event_here() else {
            return Ok(());
        };
        let Some(call) = self.calls.pop() else {
            return Ok(());
        };
        let mut journal = agent.journal.as_ref().expect("a journal").borrow_mut();
        let written = match result {
            Ok(v) => journal.record(&call, Outcome::Ok(json_encode(v, &self.unions))),
            Err(Flow::Fail(e)) => journal.record(&call, Outcome::Err(json_encode(e, &self.unions))),
            Err(_) => Ok(()),
        };
        written.map_err(|why| self.panic(why, span))
    }

    /// A durable handler's clock read or a wait's end, `call` (spec 8.5,
    /// decision 0062): the moment the journal has for it, or `now`,
    /// journaled. Inside a capability's implementation nothing is: the
    /// call's outcome is.
    pub(crate) fn journaled_time(
        &mut self,
        call: &str,
        now: i128,
        span: Span,
    ) -> Result<i128, Flow<'a>> {
        let Some((agent, event)) = self.event_here().filter(|_| self.calls.is_empty()) else {
            return Ok(now);
        };
        let journal = agent.journal.as_ref().expect("a journal");
        let now = i64::try_from(now).unwrap_or(i64::MAX);
        let read = journal.borrow_mut().time(event, &mut self.place, call, now);
        read.map(i128::from).map_err(|why| self.panic(why, span))
    }

    /// `wait` for at most `ms` milliseconds (spec 9.6). In a durable
    /// handler that has started a task, whether the limit passed goes to
    /// the journal: a run after a crash must not find it otherwise.
    pub(crate) fn at_most(
        &mut self,
        ms: i64,
        span: Span,
        wait: impl FnOnce(&mut Self, Option<crate::tasks::Limit>) -> Eval<'a>,
    ) -> Eval<'a> {
        let here = self.event_here().filter(|_| self.calls.is_empty());
        let was = here.as_ref().and_then(|(agent, event)| {
            let mut journal = agent.journal.as_ref()?.borrow_mut();
            journal.waits(*event, &mut self.place)
        });
        let limit = self.limit_of(ms, span)?;
        let timed_out = |ms| kavach_runtime_core::tasks::timed_out(ms);
        let (Some((agent, event)), Some((at, was))) = (here, was) else {
            return wait(self, Some(limit));
        };
        match was {
            Some(Some(ms)) => return Err(Flow::Fail(Value::BuiltinError(timed_out(ms).into()))),
            Some(None) => return wait(self, None),
            None => {}
        }
        let result = wait(self, Some(limit));
        let passed = match &result {
            Ok(_) => None,
            Err(Flow::Fail(Value::BuiltinError(why))) if **why == *timed_out(ms) => Some(ms),
            Err(Flow::Fail(_)) => None,
            Err(_) => return result,
        };
        let journal = agent.journal.as_ref().expect("a journal");
        let written = journal.borrow_mut().waited(event, &at, passed);
        written.map_err(|why| self.panic(why, span))?;
        result
    }

    /// The time limit at which this task stopped before a crash: it isn't
    /// run again (spec 8.5).
    pub(crate) fn stopped_before(&self) -> Option<i64> {
        let (agent, event) = self.event_here().filter(|_| self.calls.is_empty())?;
        let mut journal = agent.journal.as_ref()?.borrow_mut();
        journal.stopped_at(event, &self.place)
    }

    /// This task stops at its time limit of `ms`.
    pub(crate) fn stops_now(&mut self, ms: i64, span: Span) -> Result<(), Flow<'a>> {
        let Some((agent, event)) = self.event_here().filter(|_| self.calls.is_empty()) else {
            return Ok(());
        };
        let journal = agent.journal.as_ref().expect("a journal");
        let written = journal.borrow_mut().stops_at(event, &self.place, ms);
        written.map_err(|why| self.panic(why, span))
    }

    /// Runs handler `f` of `agent` as an event: a new one (written to the
    /// journal), or one being run again (`unfinished`).
    pub(crate) fn journaled_event(
        &mut self,
        agent: &Rc<Running<'a>>,
        f: &'a FnDecl,
        args: crate::calls::Args<'a>,
        unfinished: Option<Unfinished>,
        span: Span,
    ) -> Eval<'a> {
        // An agent that a capability's implementation started journals its
        // own calls, if it is durable.
        let outer = (
            std::mem::take(&mut self.calls),
            std::mem::replace(&mut self.place, Place::handler()),
        );
        let result = self.event_run(agent, f, args, unfinished, span);
        (self.calls, self.place) = outer;
        result
    }

    fn event_run(
        &mut self,
        agent: &Rc<Running<'a>>,
        f: &'a FnDecl,
        args: crate::calls::Args<'a>,
        unfinished: Option<Unfinished>,
        span: Span,
    ) -> Eval<'a> {
        let Some(journal) = &agent.journal else {
            return self.call_fn(f, None, args, span);
        };
        let begun = match unfinished {
            Some(u) => journal.borrow_mut().again(u),
            None => {
                let trees = args
                    .iter()
                    .map(|(_, v)| json_encode(v, &self.unions))
                    .collect();
                journal.borrow_mut().begin(&f.name.name, trees)
            }
        };
        let event = begun.map_err(|why| self.panic(why, span))?;
        self.events.push(event);
        let result = self.call_fn(f, None, args, span);
        self.events.pop();
        // Only a handler that returned ends its event (spec 8.5). A panic,
        // `cli.exit` or the program ending while it waits (its task is
        // cancelled) leaves it unfinished, as a crash does: it runs again
        // next time.
        if !matches!(result, Ok(_) | Err(Flow::Fail(_))) {
            journal.borrow_mut().left(event);
        } else {
            let ended = journal.borrow_mut().end(event);
            if let Some(text) = ended.map_err(|why| self.panic(why, span))? {
                let _ = agent.guard.borrow().note(&text);
            }
        }
        result
    }

    /// When a durable agent starts: its events that never ended run again,
    /// in order (spec 8.5), each in a task of its own. `start` waits for
    /// each until it ends or waits for a person; then the event goes on
    /// inside the agent, until the function that started the agent
    /// returns (decision 0072, spec 9.2).
    pub(crate) fn resume(
        &mut self,
        agent: &Rc<Running<'a>>,
        unfinished: Vec<Unfinished>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        for u in unfinished {
            let handler = agent.decl.members.iter().find_map(|m| match m {
                AgentMember::On(f) if f.name.name == u.handler => Some(f),
                _ => None,
            });
            let Some(f) = handler else {
                return Err(self.panic(
                    format!(
                        "the journal has an event of `{}`, which this agent no longer handles",
                        u.handler
                    ),
                    span,
                ));
            };
            let mut args = Vec::new();
            for (p, t) in f.params.iter().zip(&u.args) {
                // The parameter's type as the checker gave it, with its
                // limits (`UInt<bits: 12>`, spec 2.1).
                let checked = (self.decl.get(&p.name.span.start))
                    .and_then(|d| self.c.local_types.get(d))
                    .cloned();
                let Some(ty) = checked.or_else(|| p.ty.as_ref().and_then(|t| self.ty_of(t))) else {
                    return Err(self.panic("the journal can't hold this handler's arguments", span));
                };
                let v = self
                    .as_state(|i| i.decode(t, &ty, ""))
                    .map_err(|_| self.panic("the journal holds a value of another type", span))?;
                args.push((None, v));
            }
            let (handler, trees) = (u.handler.clone(), u.args.clone());
            let replayed = Replayed {
                agent: Rc::clone(agent),
                f,
                args,
                unfinished: u,
                span,
            };
            let Some(sched) = self.tasks.as_ref().map(|t| Arc::clone(&t.sched)) else {
                // No tasks: the event runs to its end here.
                let event = replayed.event();
                match self.replay(replayed) {
                    Err(e @ (Flow::Panic(..) | Flow::Exit(_))) => return Err(e),
                    Err(Flow::Fail(e)) => {
                        eprint!("{}", crate::task_errors::replay_error(&event, &e.display()));
                    }
                    _ => {}
                }
                continue;
            };
            // Started in another agent's handler, it is no task of that
            // event: what the handler does next has the same place.
            let place = self.place.clone();
            let spawned = self.spawn_work(crate::tasks::Work::Replay(replayed), span);
            self.place = place;
            let Value::Task(task) = spawned? else {
                continue;
            };
            loop {
                if sched.is_done(task.id) {
                    break;
                }
                if agent.asking.borrow().contains(&task.id) {
                    self.handles.replays.borrow_mut().push(Replay {
                        journal: agent.journal_file(),
                        handler,
                        args: trees,
                        task,
                    });
                    break;
                }
                let soon = std::time::Instant::now() + std::time::Duration::from_millis(10);
                self.sleep_until(soon, span)?;
            }
        }
        Ok(())
    }

    /// Runs event `r` again. It has no sender: its outcome goes to the
    /// audit log (spec 8.6).
    pub(crate) fn replay(&mut self, r: Replayed<'a>) -> Eval<'a> {
        let (agent, n) = (r.agent, r.unfinished.number());
        let handler = r.unfinished.handler.clone();
        agent.guard.borrow_mut().next_request();
        self.running.push(Rc::clone(&agent));
        let result = self.journaled_event(&agent, r.f, r.args, Some(r.unfinished), r.span);
        self.running.pop();
        // A panic goes to the audit log, as any handler's does (8.6); the
        // task's end prints it.
        let panicked = match &result {
            Err(Flow::Panic(message, at)) => {
                let (path, line) = self.c.shown_location(at.start);
                let why = format!("panicked: {message} at {path}:{line}");
                let _ = agent.guard.borrow().note(&format!("{handler} {why}"));
                Some(why)
            }
            _ => None,
        };
        let task = self.task;
        self.handles
            .replays
            .borrow_mut()
            .retain(|w| w.task.id != task);
        let outcome = match &result {
            Ok(_) if r.f.ret_secret => Some("ok <secret>".to_string()),
            Ok(v) => Some(format!("ok {}", v.display_code())),
            Err(Flow::Fail(e)) => Some(format!("error {}", e.display_code())),
            Err(_) => panicked.map(|why| {
                let error = Value::BuiltinError(why.into());
                format!("error {}", error.display_code())
            }),
        };
        if let Some(o) = outcome {
            let text = format!("finished after a restart: event #{n} of {handler}: {o}");
            let _ = agent.guard.borrow().note(&text);
        }
        result
    }

    /// The task of an event run again after a restart, of handler `name`
    /// with arguments equal to `args`, that still waits for a person.
    pub(crate) fn waiting_replay(
        &self,
        agent: &Running<'a>,
        name: &str,
        args: &crate::calls::Args<'a>,
    ) -> Option<Arc<crate::tasks::TaskRef<'a>>> {
        let replays = self.handles.replays.borrow();
        if replays.is_empty() {
            return None;
        }
        let trees: Vec<Tree> = args
            .iter()
            .map(|(_, v)| json_encode(v, &self.unions))
            .collect();
        let journal = agent.journal_file();
        (replays.iter())
            .find(|w| w.journal == journal && w.handler == name && w.args == trees)
            .map(|w| Arc::clone(&w.task))
    }
}
