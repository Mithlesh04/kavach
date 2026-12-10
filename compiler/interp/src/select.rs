// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `select { … }` (spec 9.10): the channels, the values to put and
//! `after`'s end are worked out first, in the order written. Then the
//! arms are tried in order, and the first that can go on runs. When none
//! can, the task waits on every channel at once, through the scheduler,
//! and tries again, as native code does
//! (`runtime/native/src/rt_channels/select.rs`).
//!
//! The channel that wakes the task takes it off its waiters; the others
//! still hold it, and the wait takes it off them. A wake-up the `select`
//! didn't use goes on to the next task waiting there once an arm is
//! chosen, so tasks waiting on a channel keep their order (spec 9.4).

use crate::channels::Channel;
use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, ExprKind, SelectArm, SelectWait, Span};
use kavach_runtime_core::tasks::Stop;
use std::time::Instant;

/// An arm's wait, worked out.
enum End<'a> {
    Take(Channel<'a>),
    Put(Channel<'a>, Value<'a>),
}

impl<'a> Interp<'a> {
    pub(crate) fn select(&mut self, arms: &'a [SelectArm], span: Span) -> Eval<'a> {
        let mut ends = Vec::new();
        let (mut limit, mut after, mut otherwise) = (None, None, None);
        for (i, arm) in arms.iter().enumerate() {
            ends.push(match &arm.wait {
                SelectWait::Call { call, .. } => Some(self.select_end(call)?),
                SelectWait::After(d) => {
                    let ms = crate::timeouts::ms_of(&self.eval(d)?);
                    (limit, after) = (Some(self.limit_of(ms, span)?), Some(i));
                    None
                }
                SelectWait::Else => {
                    otherwise = Some(i);
                    None
                }
            });
        }
        let mut left_out = vec![false; arms.len()];
        let mut owed: Vec<(Channel<'a>, bool)> = Vec::new();
        loop {
            let chosen = self.select_round(arms, &ends, &mut left_out)?;
            for (c, put) in owed.drain(..) {
                self.pass_on(&c, put);
            }
            if let Some((i, taken)) = chosen {
                return self.select_body(&arms[i], taken);
            }
            let open: Vec<(Channel<'a>, bool)> = (ends.iter().zip(&left_out))
                .filter(|(_, out)| !**out)
                .filter_map(|(end, _)| match end {
                    Some(End::Take(c)) => Some((c.clone(), false)),
                    Some(End::Put(c, _)) => Some((c.clone(), true)),
                    None => None,
                })
                .collect();
            if open.is_empty() {
                return match otherwise {
                    Some(i) => self.eval(&arms[i].body),
                    None => Err(self.panic("every channel of this select is closed", span)),
                };
            }
            if let (Some(i), Some((at, _))) = (after, limit)
                && at <= Instant::now()
            {
                return self.eval(&arms[i].body);
            }
            for (c, put) in &open {
                self.watch(c, *put);
            }
            let waited = self.park(limit);
            for (c, put) in open {
                if self.forget(&c, put) {
                    owed.push((c, put));
                }
            }
            match (waited, after) {
                (Ok(()), _) => {}
                (Err(Stop::TimedOut), Some(i)) => {
                    for (c, put) in owed.drain(..) {
                        self.pass_on(&c, put);
                    }
                    return self.eval(&arms[i].body);
                }
                (Err(stop), _) => {
                    for (c, put) in owed.drain(..) {
                        self.pass_on(&c, put);
                    }
                    return Err(self.wait_ended(stop, None, span));
                }
            }
        }
    }

    /// The channel of `receive.take()` or `send.put(v)`, and the value.
    fn select_end(&mut self, call: &'a Expr) -> Result<End<'a>, Flow<'a>> {
        let ExprKind::Call { callee, args, .. } = &call.kind else {
            return Err(self.panic("this `select` arm", call.span));
        };
        let ExprKind::Field { base, .. } = &callee.kind else {
            return Err(self.panic("this `select` arm", call.span));
        };
        let Value::Channel(c, _) = self.eval(base)? else {
            return Err(self.panic("this `select` arm", call.span));
        };
        Ok(match args.first() {
            Some(a) => End::Put(c, self.eval(&a.value)?),
            None => End::Take(c),
        })
    }

    /// One try of every arm, in order: the arm that went on, with what it
    /// took. An `Item` arm whose channel is closed and empty is left out.
    fn select_round(
        &mut self,
        arms: &'a [SelectArm],
        ends: &[Option<End<'a>>],
        left_out: &mut [bool],
    ) -> Result<Option<(usize, Option<Value<'a>>)>, Flow<'a>> {
        for (i, (arm, end)) in arms.iter().zip(ends).enumerate() {
            let SelectWait::Call { pattern, call } = &arm.wait else {
                continue;
            };
            match end {
                Some(End::Take(c)) if !left_out[i] => {
                    let Some(got) = self.poll_take(c) else {
                        continue;
                    };
                    let item = pattern
                        .as_ref()
                        .is_some_and(|p| matches!(p.kind, kavach_ast::PatternKind::Variant { .. }));
                    if got.is_none() && item {
                        left_out[i] = true;
                        continue;
                    }
                    return Ok(Some((i, Some(self.taken(got, call.span)))));
                }
                Some(End::Put(c, v)) if self.poll_put(c, v, call.span)? => {
                    return Ok(Some((i, None)));
                }
                _ => {}
            }
        }
        Ok(None)
    }

    /// Runs the chosen arm, its pattern's names bound to what it took.
    fn select_body(&mut self, arm: &'a SelectArm, taken: Option<Value<'a>>) -> Eval<'a> {
        let (
            SelectWait::Call {
                pattern: Some(p), ..
            },
            Some(taken),
        ) = (&arm.wait, taken)
        else {
            return self.eval(&arm.body);
        };
        // The arm's names end with the arm (spec 6.1).
        let Some(bound) = self.bind_all(p, &taken)? else {
            return Err(self.panic("the select's pattern didn't match", arm.body.span));
        };
        let ran = self.eval(&arm.body);
        self.unbind(&bound);
        ran
    }
}
