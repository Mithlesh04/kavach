// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A send to an agent (spec 8.8, decision 0076): its handler, run with
//! the agent's implementations. One that a durable agent's handler makes
//! is noted in its journal, and after a restart the same send finds its
//! event in the receiver's journal again (spec 8.5, decision 0314).

use crate::agents::Running;
use crate::calls::Args;
use crate::interp::Interp;
use crate::json::json_encode;
use crate::json_encode::request_tree;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{AgentMember, Span};
use kavach_runtime_core::journal::{Send, Sent, Start};
use kavach_runtime_core::json::Tree;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

/// An event run again after a restart that waits for a person: its
/// journal, number, handler, arguments and task (decision 0072), and
/// whether another durable agent sent it.
#[derive(Debug)]
pub(crate) struct Replay<'a> {
    pub(crate) journal: PathBuf,
    pub(crate) event: i64,
    pub(crate) sent: bool,
    pub(crate) handler: String,
    pub(crate) args: Vec<Tree>,
    pub(crate) task: Arc<crate::tasks::TaskRef<'a>>,
}

/// The sending agent, and the send.
type Sender<'a> = (Rc<Running<'a>>, Send);

/// What a send does: runs its event, or gives this outcome.
enum Begins<'a> {
    Event(Start),
    Outcome(Eval<'a>),
}

impl<'a> Interp<'a> {
    /// `bot.request(order)`: the handler, run with the agent's
    /// implementations.
    pub(crate) fn agent_event(
        &mut self,
        agent: Rc<Running<'a>>,
        name: &str,
        args: Args<'a>,
        span: Span,
    ) -> Eval<'a> {
        // A send on a stopped handle fails (spec 8.11).
        if agent.guard.borrow().is_stopped() {
            let why = format!("{} was stopped", agent.decl.name.name);
            return Err(Flow::Fail(Value::BuiltinError(why.into())));
        }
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
        let sender = self.sender(&agent, name, &args, span)?;
        let start = match &sender {
            Some(sender) => match self.found(sender, &agent, name, &args, span)? {
                Begins::Event(start) => start,
                Begins::Outcome(result) => return result,
            },
            // The same event, run again after a restart, waits for a person:
            // this send waits for it, and no second request is made.
            None => match self.waiting_replay(&agent, name, &args) {
                Some(waiting) => return self.wait_task(&waiting, None, span),
                None => Start::New(None),
            },
        };
        let had_ended = matches!(&start, Start::Again(u) if u.has_ended());
        agent.guard.borrow_mut().next_request();
        self.running.push(Rc::clone(&agent));
        let result = self.journaled_event(&agent, f, args, start, span);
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
                if let (true, Some((from, send))) = (had_ended, &sender) {
                    let journal = from.journal.as_ref().expect("a journal");
                    let why = journal.borrow_mut().send_stopped(send, &why);
                    return Err(self.panic(why, span));
                }
                self.send_ended(sender.as_ref(), Some(&why), span)?;
                Err(Flow::Fail(Value::BuiltinError(why.into())))
            }
            Ok(_) | Err(Flow::Fail(_)) => {
                self.send_ended(sender.as_ref(), None, span)?;
                result
            }
            other => other,
        }
    }

    /// The durable agent whose handler sends `name` to `agent` here, and
    /// the send, numbered in its journal.
    fn sender(
        &mut self,
        agent: &Running<'a>,
        name: &str,
        args: &Args<'a>,
        span: Span,
    ) -> Result<Option<Sender<'a>>, Flow<'a>> {
        let Some((from, event)) = self.event_here() else {
            return Ok(None);
        };
        let call = format!("{}.{name}", agent.decl.name.name);
        let request = (args.iter()).map(|(_, v)| request_tree(v, &self.unions));
        let request = Tree::Array(request.collect());
        self.walked(span)?;
        let (journal, outer) = (from.journal.as_ref().expect("a journal"), self.calls.last());
        let sent = journal
            .borrow_mut()
            .send(event, &mut self.place, outer, &call, &request);
        let sent = sent.map_err(|why| self.panic(why, span))?;
        Ok(sent.map(|send| (from, send)))
    }

    /// How the event of a send of a durable agent to `agent` begins: the
    /// journals may have it already.
    fn found(
        &mut self,
        sender: &Sender<'a>,
        agent: &Rc<Running<'a>>,
        name: &str,
        args: &Args<'a>,
        span: Span,
    ) -> Result<Begins<'a>, Flow<'a>> {
        let (from, send) = sender;
        if let Some(why) = send.failed() {
            let failed = Flow::Fail(Value::BuiltinError(why.into()));
            return Ok(Begins::Outcome(Err(failed)));
        }
        let args: Vec<Tree> = (args.iter())
            .map(|(_, v)| json_encode(v, &self.unions))
            .collect();
        self.walked(span)?;
        loop {
            let sent = match &agent.journal {
                Some(journal) => journal.borrow_mut().sent(send, name, &args),
                None => (send.without_journal()).map(|()| Sent::Starts(Start::New(None))),
            };
            let running = match sent {
                Ok(Sent::Starts(start)) => return Ok(Begins::Event(start)),
                Ok(Sent::Running(n)) => n,
                Err(why) => {
                    let journal = from.journal.as_ref().expect("a journal");
                    let why = journal.borrow_mut().stop(send.event(), why);
                    return Err(self.panic(why, span));
                }
            };
            let file = agent.journal_file();
            let replays = self.handles.replays.borrow();
            let task = (replays.iter())
                .find(|r| r.event == running && r.journal == file)
                .map(|r| Arc::clone(&r.task));
            drop(replays);
            let Some(task) = task else {
                // It is about to end, or to wait for a person.
                let soon = std::time::Instant::now() + std::time::Duration::from_millis(10);
                self.sleep_until(soon, span)?;
                continue;
            };
            // It may wait for a person, and then this task does too.
            self.handles.asking.borrow_mut().push(self.task);
            let result = self.wait_task(&task, None, span);
            self.handles.asking.borrow_mut().retain(|t| *t != self.task);
            let journal = agent.journal.as_ref().expect("a journal");
            let ended = || journal.borrow().has_ended(running);
            let panicked = match &result {
                Err(Flow::Fail(e)) if !ended() => Some(e.reported()),
                Ok(_) | Err(Flow::Fail(_)) => None,
                Err(_) => return Ok(Begins::Outcome(result)),
            };
            self.send_ended(Some(sender), panicked.as_deref(), span)?;
            return Ok(Begins::Outcome(result));
        }
    }

    /// The handler that a send ran ended, or `panicked`: its sender's
    /// journal notes it.
    fn send_ended(
        &self,
        sender: Option<&Sender<'a>>,
        panicked: Option<&str>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let Some((from, send)) = sender else {
            return Ok(());
        };
        let journal = from.journal.as_ref().expect("a journal");
        let written = journal.borrow_mut().send_ended(send, panicked);
        written.map_err(|why| self.panic(why, span))
    }

    /// The task of an event run again after a restart, of handler `name`
    /// with arguments equal to `args`, that still waits for a person. One
    /// that another durable agent sent is only for that agent.
    fn waiting_replay(
        &self,
        agent: &Running<'a>,
        name: &str,
        args: &Args<'a>,
    ) -> Option<Arc<crate::tasks::TaskRef<'a>>> {
        let replays = self.handles.replays.borrow();
        if replays.is_empty() {
            return None;
        }
        let trees: Vec<Tree> = (args.iter())
            .map(|(_, v)| json_encode(v, &self.unions))
            .collect();
        let journal = agent.journal_file();
        (replays.iter())
            .filter(|w| !w.sent && w.journal == journal)
            .find(|w| w.handler == name && w.args == trees)
            .map(|w| Arc::clone(&w.task))
    }

    /// `bot.wait()`: until no event that the agent's `start` went on with
    /// after a restart is under way. One that ended, a panic too, is done;
    /// its outcome is in the audit log (spec 8.5, decision 0318).
    pub(crate) fn agent_wait(&mut self, agent: &Running<'a>, span: Span) -> Eval<'a> {
        let Some(sched) = self.tasks.as_ref().map(|t| Arc::clone(&t.sched)) else {
            return Ok(Value::Unit);
        };
        let journal = agent.journal_file();
        loop {
            let left = (self.handles.replays.borrow().iter()).any(|r| {
                r.journal == journal && r.task.id != self.task && !sched.is_done(r.task.id)
            });
            if !left {
                return Ok(Value::Unit);
            }
            let soon = std::time::Instant::now() + std::time::Duration::from_millis(10);
            self.sleep_until(soon, span)?;
        }
    }
}
