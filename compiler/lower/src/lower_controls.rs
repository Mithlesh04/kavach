// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A running agent's own methods (spec 8.5, 8.11): `bot.wait()`, and
//! `pause()`, `resume()` and `stop()`, each followed by the agent's
//! lifecycle event, `on agent.paused(by, reason)` and the others, when it
//! has one; and the lifecycle events of a `start`, `agent.restarted` and
//! `agent.set_aside`.

use crate::lower::{Lowerer, Owner};
use crate::lower_agents::{expr, rt, when};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Stmt, Type};
use kavach_resolver::DefId;

/// The methods every running agent has.
pub(crate) const OWN: [&str; 4] = ["wait", "pause", "resume", "stop"];

impl Lowerer<'_> {
    /// `bot.<name>()` on agent `def`'s running `receiver`.
    pub(crate) fn agent_own_method(
        &mut self,
        def: DefId,
        name: &str,
        receiver: ir::Expr,
        line: u32,
    ) -> crate::lower::Lowered<ir::Expr> {
        let (op, event) = match name {
            "wait" => (RtOp::AgentWaitAll, None),
            "pause" => (RtOp::AgentPause, Some("agent.paused")),
            "resume" => (RtOp::AgentResume, Some("agent.resumed")),
            _ => (RtOp::AgentStop, Some("agent.stopped")),
        };
        let bot = self.new_local(receiver.ty);
        let handle = expr(
            K::GetField(Box::new(self.local_expr(bot, line)), 0),
            Type::I64,
            line,
        );
        let control = Stmt::Expr(rt(op, vec![handle], Type::Unit, line));
        let mut stmts = vec![Stmt::Let(bot, receiver)];
        // The lifecycle event comes before a pause or a stop, so its own
        // calls run, and after a resume.
        match event {
            None => stmts.push(control),
            Some(event) => {
                let text = self.str_type();
                let mut values = vec![expr(K::Str("the program".into()), text, line)];
                if event == "agent.paused" {
                    values.push(expr(K::Str(String::new()), text, line));
                }
                let sends = self.lifecycle_send(def, event, bot, values, line);
                if event == "agent.resumed" {
                    stmts.push(control);
                    stmts.extend(sends);
                } else {
                    stmts.extend(sends);
                    stmts.push(control);
                }
            }
        }
        Ok(expr(
            K::Block(Block { stmts, value: None }),
            Type::Unit,
            line,
        ))
    }

    /// The send of lifecycle event `event` to the running agent in local
    /// `bot`, with `values`, when agent `def` has it; its error is left:
    /// the audit log has it (spec 8.11).
    pub(crate) fn lifecycle_send(
        &mut self,
        def: DefId,
        event: &str,
        bot: ir::Local,
        values: Vec<ir::Expr>,
        line: u32,
    ) -> Vec<Stmt> {
        let Some(&fid) = self.method_ids.get(&(Owner::Adt(def), event.to_string())) else {
            return Vec::new();
        };
        let mut args = vec![self.local_expr(bot, line)];
        args.extend(values);
        let error_ty = self.error_type();
        let (value, error) = (self.new_local(Type::Unit), self.new_local(error_ty));
        let call = expr(K::Call(fid, args), Type::Unit, line);
        vec![Stmt::LetResult { value, error, call }]
    }

    /// After a durable `start` opened the journal of agent `def`, running
    /// in local `bot`: `agent.restarted` with the events going on, when
    /// there are any, and `agent.set_aside` with each event set aside.
    pub(crate) fn start_lifecycle(&mut self, def: DefId, bot: ir::Local, line: u32) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        let name = self.agent_decl(def).name.name.clone();
        for (event, kind) in [
            ("agent.restarted", "restarted"),
            ("agent.set_aside", "set_aside"),
        ] {
            if !self
                .method_ids
                .contains_key(&(Owner::Adt(def), event.to_string()))
            {
                continue;
            }
            let Some(list) = self.lifecycle_list(&name, kind, line) else {
                continue;
            };
            let events = self.new_local(list.ty);
            stmts.push(Stmt::Let(events, list));
            let len = rt(
                RtOp::ListLen,
                vec![self.local_expr(events, line)],
                Type::I64,
                line,
            );
            let some = expr(
                K::Binary(
                    ir::BinOp::Gt,
                    Box::new(len),
                    Box::new(expr(K::Int(0), Type::I64, line)),
                ),
                Type::Bool,
                line,
            );
            let sends = match kind {
                "restarted" => {
                    let all = self.local_expr(events, line);
                    self.lifecycle_send(def, event, bot, vec![all], line)
                }
                _ => self.each_set_aside(def, event, bot, events, line),
            };
            stmts.push(when(some, sends, line));
        }
        stmts
    }

    /// `agents.lifecycle_events(name, kind)` of std.agents: the events
    /// the last start of agent `name` found going on or set aside.
    fn lifecycle_list(&mut self, name: &str, kind: &str, line: u32) -> Option<ir::Expr> {
        let def = self
            .c
            .resolution
            .builtin_fn("std.agents", "lifecycle_events")?;
        let fid = *self.fn_ids.get(&def)?;
        let event = self.c.resolution.std_type("AgentEvent")?;
        let span = self.def_span(event);
        let item = self.adt_instance(event, Vec::new(), span).ok()?;
        let list = self.list_type(item);
        let text = self.str_type();
        let args = vec![
            expr(K::Str(name.to_string()), text, line),
            expr(K::Str(kind.to_string()), text, line),
        ];
        Some(expr(K::Call(fid, args), list, line))
    }

    /// `agent.set_aside(event)` for each event in the list in local
    /// `events`.
    fn each_set_aside(
        &mut self,
        def: DefId,
        event: &str,
        bot: ir::Local,
        events: ir::Local,
        line: u32,
    ) -> Vec<Stmt> {
        let list_ty = self.locals[events as usize];
        let Some(kavach_kir::Shape::List(item)) = self.shapes.shape(list_ty).cloned() else {
            return Vec::new();
        };
        let i = self.new_local(Type::I64);
        let int = |n: i128| expr(K::Int(n), Type::I64, line);
        let len = rt(
            RtOp::ListLen,
            vec![self.local_expr(events, line)],
            Type::I64,
            line,
        );
        let more = expr(
            K::Binary(
                ir::BinOp::Lt,
                Box::new(self.local_expr(i, line)),
                Box::new(len),
            ),
            Type::Bool,
            line,
        );
        let one = K::Index(
            Box::new(self.local_expr(events, line)),
            Box::new(self.local_expr(i, line)),
        );
        let mut body = vec![];
        let e = self.new_local(item);
        body.push(Stmt::Let(e, expr(one, item, line)));
        let each = self.local_expr(e, line);
        body.extend(self.lifecycle_send(def, event, bot, vec![each], line));
        let next = K::Binary(
            ir::BinOp::Add,
            Box::new(self.local_expr(i, line)),
            Box::new(int(1)),
        );
        body.push(Stmt::Expr(expr(
            K::Assign(i, Box::new(expr(next, Type::I64, line))),
            Type::Unit,
            line,
        )));
        vec![
            Stmt::Let(i, int(0)),
            Stmt::While {
                cond: more,
                body: Block {
                    stmts: body,
                    value: None,
                },
            },
        ]
    }
}
