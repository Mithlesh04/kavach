// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x.timeout(d)` (spec 9.6): a wait, or a network call, for at most `d`.
//! In a durable handler the limit's end is journaled (decision 0062).
//! And `spawn x within d`: a task that stops once `d` has passed, which
//! `.timeout` on any other call is too.

use crate::interp::Interp;
use crate::tasks::Limit;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, Span};
use kavach_kir::RtOp;
use kavach_kir::catalog::Builtin;
use std::time::Instant;

impl<'a> Interp<'a> {
    /// `x.timeout(d)` (spec 9.6), where `x` is a wait the catalog gives a
    /// `.timeout` form (`task.wait()`, `receive.take()`, `send.put(v)`,
    /// the network's waits): that wait, for at most `d`. Any other call
    /// runs as a task with a time limit. `None` when `x` is no call.
    pub(crate) fn timeout(
        &mut self,
        x: &'a Expr,
        args: &crate::calls::Args<'a>,
        span: Span,
    ) -> Option<Eval<'a>> {
        let kavach_ast::ExprKind::Call {
            callee,
            args: inner,
            ..
        } = &x.kind
        else {
            return None;
        };
        let ms = args.first().map_or(0, |(_, v)| ms_of(v));
        let kavach_ast::ExprKind::Field { base, name, .. } = &callee.kind else {
            return Some(self.timed_call(x, ms, span));
        };
        let Some(wait) = self.timed_wait(base, &name.name) else {
            return Some(self.timed_call(x, ms, span));
        };
        let run = |me: &mut Self| -> Eval<'a> {
            let d = std::time::Duration::from_millis(ms as u64);
            // `net.connect(…)` and its kin: functions of the module.
            if kavach_checker::is_function(wait) {
                let mut values = Vec::new();
                for a in inner {
                    values.push(me.eval(&a.value)?);
                }
                return me.net_call(&name.name, &values, Some(d), span);
            }
            let target = me.eval(base)?;
            if let Value::Socket(s) = &target {
                let mut args = Vec::new();
                for a in inner {
                    args.push((a.name.as_ref().map(|n| n.name.as_str()), me.eval(&a.value)?));
                }
                let values = match name.name.as_str() {
                    "start_tls" | "accept_tls" => me.tls_args(&name.name, args),
                    n => crate::json::in_order(args, kavach_checker::net_params(n)),
                };
                return me.socket_method(s, &name.name, &values, Some(d), span);
            }
            if let Value::FakeConn(c) = &target {
                let mut values = Vec::new();
                for a in inner {
                    values.push(me.eval(&a.value)?);
                }
                return me.fake_conn_method(c, &name.name, &values);
            }
            let limit = Some(me.limit_of(ms, span)?);
            match (target, wait.timed) {
                (Value::Task(t), Some(RtOp::TaskWaitFor)) => me.wait_task(&t, limit, span),
                (Value::Channel(c, Some(_)), Some(RtOp::ChanTakeFor)) => {
                    me.channel_take(&c, limit, span)
                }
                (Value::Channel(c, None), Some(RtOp::ChanPutFor)) => {
                    let v = match inner.first() {
                        Some(a) => me.eval(&a.value)?,
                        None => Value::Unit,
                    };
                    me.channel_put(&c, v, limit, span)
                }
                _ => Err(me.panic("`timeout` here", span)),
            }
        };
        Some(run(self))
    }

    /// A limit of `ms` milliseconds from now. In a durable handler its end
    /// is journaled, so after a restart it ends when it would have
    /// (decision 0062).
    pub(crate) fn limit_of(&mut self, ms: i64, span: Span) -> Result<Limit, Flow<'a>> {
        let now = crate::std_time::wall_ms();
        let due = self.journaled_time("time.timeout", now + ms as i128, span)?;
        let left = (due - now).clamp(0, ms as i128) as u64;
        Ok((Instant::now() + std::time::Duration::from_millis(left), ms))
    }

    /// The built-in `base.name(…)` calls, if it is a wait `.timeout`
    /// limits itself (spec 9.6), as the checker found.
    fn timed_wait(&self, base: &Expr, name: &str) -> Option<&'static Builtin> {
        let recv = self.c.expr_types.get(&(base.span.start, base.span.end));
        kavach_checker::timed_wait(recv, name)
    }

    /// `x.timeout(d)` on any other call (spec 9.6): `x` runs as a task
    /// that stops once `ms` milliseconds have passed, and this waits for
    /// it, as `(spawn x within d).wait()`.
    fn timed_call(&mut self, x: &'a Expr, ms: i64, span: Span) -> Eval<'a> {
        let task = self.spawn(x)?;
        let Value::Task(t) = &task else {
            return Err(self.panic("`timeout` here", span));
        };
        if let Some(tasks) = &self.tasks {
            tasks.sched.set_within(t.id, ms);
        }
        self.wait_task(t, None, span)
    }

    /// `spawn x within d` (spec 9.6): the task, which stops as if
    /// cancelled once `d` has passed.
    pub(crate) fn spawn_within(
        &mut self,
        kind: kavach_ast::SpawnKind,
        x: &'a Expr,
        within: Option<&'a Expr>,
    ) -> Eval<'a> {
        let task = match kind {
            kavach_ast::SpawnKind::Process => self.spawn_process(x)?,
            _ => self.spawn(x)?,
        };
        if let (Some(d), Value::Task(t)) = (within, &task) {
            let ms = ms_of(&self.eval(d)?);
            if let Some(tasks) = &self.tasks {
                tasks.sched.set_within(t.id, ms);
            }
        }
        Ok(task)
    }
}

/// The milliseconds of a `Duration`.
pub(crate) fn ms_of(d: &Value) -> i64 {
    match d {
        Value::Record { fields, .. } => match fields.first().map(|f| &f.value) {
            Some(Value::Int(ms, _)) => (*ms).max(0) as i64,
            _ => 0,
        },
        _ => 0,
    }
}
