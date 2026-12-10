// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `select { … }` (spec 9.10), as the interpreter runs it
//! (`compiler/interp/src/select.rs`): the channels, the values to put
//! and `after`'s end are worked out first, in the order written. Then a
//! loop tries the arms in order, and when none can go on, notes the task
//! on each channel and waits once (`runtime/native/src/rt_channels/
//! select.rs`). The loop only chooses an arm; the arms' bodies run after
//! it, so a `break` in one leaves the loop around the `select`.
//!
//! ```text
//! { let c0 = …; let v1 = …; let end = ChanSelectLimit(ms); let chosen = -1
//!   let got0 = none; let out0 = false
//!   while true {
//!     if not out0 { got0 = ChanSelectTake(c0)
//!                   if got0 is some { if Item { chosen = 0; break } else { out0 = true } } }
//!     if ChanSelectPut(c1, v1) { chosen = 1; break }
//!     if out0 { chosen = else; break }      (no `else`: a panic)
//!     if not out0 { ChanSelectWatch(c0, 0) }; ChanSelectWatch(c1, 1)
//!     if ChanSelectWait(end) { chosen = after; break } }
//!   ChanSelectEnd()
//!   if chosen == 0 { let t = got0.unwrap(); … } else if chosen == 1 { … } else { … } }
//! ```

use super::{at, local};
use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, PatternKind, SelectWait};
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Shape, Stmt, Type};

/// What lowering keeps of an arm that waits.
struct Wait {
    chan: (Local, Type),
    /// A `put`'s value; `None` for a `take`.
    value: Option<Local>,
    /// A `take`'s `Taken<T>?`, and its `Taken<T>`.
    got: Option<(Local, Type)>,
    /// For an arm with a `Taken.Item(…)` pattern: whether it is left out.
    out: Option<Local>,
    /// The arm's line, where a `put` into a closed channel panics.
    line: u32,
}

impl<'a> Lowerer<'a> {
    pub(crate) fn select(
        &mut self,
        arms: &'a [ast::SelectArm],
        want_value: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let mut stmts = Vec::new();
        let mut waits = Vec::new();
        let (mut end, mut after, mut otherwise) = (None, None, None);
        for (i, arm) in arms.iter().enumerate() {
            waits.push(match &arm.wait {
                SelectWait::Call { pattern, call } => {
                    Some(self.select_wait(pattern.as_ref(), call, &mut stmts)?)
                }
                SelectWait::After(d) => {
                    let d = self.expr(d)?;
                    let ms = at(K::GetField(Box::new(d), 0), Type::I64, line);
                    let l = self.new_local(Type::I64);
                    let limit = K::Rt(RtOp::ChanSelectLimit, vec![ms]);
                    stmts.push(Stmt::Let(l, at(limit, Type::I64, line)));
                    (end, after) = (Some(l), Some(i));
                    None
                }
                SelectWait::Else => {
                    otherwise = Some(i);
                    None
                }
            });
        }
        let chosen = self.new_local(Type::I64);
        stmts.push(Stmt::Let(chosen, at(K::Int(-1), Type::I64, line)));
        let choose = |i: usize| {
            vec![
                Stmt::Expr(at(
                    K::Assign(chosen, Box::new(at(K::Int(i as i128), Type::I64, line))),
                    Type::Unit,
                    line,
                )),
                Stmt::Break,
            ]
        };
        let mut round = Vec::new();
        for (i, (arm, w)) in arms.iter().zip(&waits).enumerate() {
            let Some(w) = w else { continue };
            let chan = local(w.chan.0, w.chan.1, line);
            let Some((got, got_ty)) = w.got else {
                let value = self.local_expr(w.value.expect("a put's value"), line);
                let put = at(
                    K::Rt(RtOp::ChanSelectPut, vec![chan, value]),
                    Type::Bool,
                    w.line,
                );
                round.push(when(put, choose(i), Vec::new(), line));
                continue;
            };
            let opt_ty = self.locals[got as usize];
            let take = at(K::Rt(RtOp::ChanSelectTake, vec![chan]), opt_ty, line);
            let mut try_arm = vec![Stmt::Expr(at(
                K::Assign(got, Box::new(take)),
                Type::Unit,
                line,
            ))];
            let present = at(
                K::IsSome(Box::new(local(got, opt_ty, line))),
                Type::Bool,
                line,
            );
            let mut chose = choose(i);
            if let (
                Some(out),
                SelectWait::Call {
                    pattern: Some(p), ..
                },
            ) = (w.out, &arm.wait)
            {
                // An `Item` arm: `Closed` leaves it out instead.
                let t = self.new_local(got_ty);
                let unwrap = K::Unwrap(Box::new(local(got, opt_ty, line)));
                let (conds, _) = self.pattern_parts(p, t, got_ty)?;
                let item = (conds.into_iter())
                    .reduce(|a, b| at(K::And(Box::new(a), Box::new(b)), Type::Bool, line))
                    .unwrap_or(at(K::Bool(true), Type::Bool, line));
                let left_out = vec![Stmt::Expr(at(
                    K::Assign(out, Box::new(at(K::Bool(true), Type::Bool, line))),
                    Type::Unit,
                    line,
                ))];
                chose = vec![
                    Stmt::Let(t, at(unwrap, got_ty, line)),
                    when(item, chose, left_out, line),
                ];
            }
            try_arm.push(when(present, chose, Vec::new(), line));
            round.extend(self.unless_out(w.out, try_arm, line));
        }
        // Every arm left out: `else` runs, or the `select` panics.
        let outs: Vec<Local> = waits.iter().flatten().filter_map(|w| w.out).collect();
        if outs.len() == waits.iter().flatten().count() {
            let all = (outs.iter().map(|&o| local(o, Type::Bool, line)))
                .reduce(|a, b| at(K::And(Box::new(a), Box::new(b)), Type::Bool, line))
                .expect("a wait");
            let then = match otherwise {
                Some(i) => choose(i),
                None => vec![Stmt::Expr(at(
                    K::Panic("every channel of this select is closed".into()),
                    Type::Unit,
                    line,
                ))],
            };
            round.push(when(all, then, Vec::new(), line));
        }
        for w in waits.iter().flatten() {
            let put = at(K::Int(i128::from(w.got.is_none())), Type::I64, line);
            let chan = local(w.chan.0, w.chan.1, line);
            let watch = at(
                K::Rt(RtOp::ChanSelectWatch, vec![chan, put]),
                Type::Unit,
                line,
            );
            round.extend(self.unless_out(w.out, vec![Stmt::Expr(watch)], line));
        }
        let limit = match end {
            Some(l) => local(l, Type::I64, line),
            None => at(K::Int(-1), Type::I64, line),
        };
        let wait = at(K::Rt(RtOp::ChanSelectWait, vec![limit]), Type::Bool, line);
        round.push(match after {
            Some(i) => when(wait, choose(i), Vec::new(), line),
            None => Stmt::Expr(wait),
        });
        stmts.push(Stmt::While {
            cond: at(K::Bool(true), Type::Bool, line),
            body: Block {
                stmts: round,
                value: None,
            },
        });
        let done = at(K::Rt(RtOp::ChanSelectEnd, Vec::new()), Type::Unit, line);
        stmts.push(Stmt::Expr(done));
        let chain = self.select_bodies(arms, &waits, chosen, want_value, ty, line)?;
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(chain)),
            }),
            ty,
            line,
        ))
    }

    /// Works out an arm's channel, and a `put`'s value, into locals.
    fn select_wait(
        &mut self,
        pattern: Option<&'a ast::Pattern>,
        call: &'a ast::Expr,
        stmts: &mut Vec<Stmt>,
    ) -> Lowered<Wait> {
        let line = self.line(call.span);
        let ast::ExprKind::Call { callee, args, .. } = &call.kind else {
            return Err(self.unsupported("this `select` arm", call.span));
        };
        let ast::ExprKind::Field { base, .. } = &callee.kind else {
            return Err(self.unsupported("this `select` arm", call.span));
        };
        let end = self.expr(base)?;
        let chan = (self.new_local(end.ty), end.ty);
        stmts.push(Stmt::Let(chan.0, end));
        if let Some(a) = args.first() {
            let Some(Shape::Channel(item)) = self.shapes.shape(chan.1).cloned() else {
                return Err(self.unsupported("this `select` arm", call.span));
            };
            let v = self.expr(&a.value)?;
            let v = self.coerce(v, item)?;
            let value = self.new_local(item);
            stmts.push(Stmt::Let(value, v));
            return Ok(Wait {
                chan,
                value: Some(value),
                got: None,
                out: None,
                line,
            });
        }
        let taken = self.ty_of(call)?;
        let opt_ty = self.shapes_intern(Shape::Optional(taken));
        let got = self.new_local(opt_ty);
        stmts.push(Stmt::Let(got, at(K::None, opt_ty, line)));
        let item = pattern.is_some_and(|p| matches!(p.kind, PatternKind::Variant { .. }));
        let out = item.then(|| self.new_local(Type::Bool));
        if let Some(o) = out {
            stmts.push(Stmt::Let(o, at(K::Bool(false), Type::Bool, line)));
        }
        Ok(Wait {
            chan,
            value: None,
            got: Some((got, taken)),
            out,
            line,
        })
    }

    /// `stmts`, run only while the arm isn't left out.
    fn unless_out(&self, out: Option<Local>, stmts: Vec<Stmt>, line: u32) -> Vec<Stmt> {
        match out {
            None => stmts,
            Some(o) => {
                let open = K::Unary(ir::UnOp::Not, Box::new(local(o, Type::Bool, line)));
                vec![when(at(open, Type::Bool, line), stmts, Vec::new(), line)]
            }
        }
    }

    /// The bodies, as `if chosen == i { … } else …`, the last arm innermost.
    fn select_bodies(
        &mut self,
        arms: &'a [ast::SelectArm],
        waits: &[Option<Wait>],
        chosen: Local,
        want_value: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let mut rest = None;
        for (i, (arm, w)) in arms.iter().zip(waits).enumerate().rev() {
            let mut body = Block::default();
            if let (
                Some(w),
                SelectWait::Call {
                    pattern: Some(p), ..
                },
            ) = (w, &arm.wait)
                && let Some((got, taken)) = w.got
            {
                let t = self.new_local(taken);
                let opt_ty = self.locals[got as usize];
                let unwrap = K::Unwrap(Box::new(local(got, opt_ty, line)));
                body.stmts.push(Stmt::Let(t, at(unwrap, taken, line)));
                let (_, binds) = self.pattern_parts(p, t, taken)?;
                body.stmts
                    .extend(binds.into_iter().map(|(l, e)| Stmt::Let(l, e)));
            }
            if want_value {
                let v = self.expr(&arm.body)?;
                body.value = Some(Box::new(self.coerce(v, ty)?));
            } else {
                self.expr_stmt(&arm.body, &mut body.stmts)?;
            }
            rest = Some(match rest {
                None => at(K::Block(body), ty, line),
                Some(other) => {
                    let n = at(K::Int(i as i128), Type::I64, line);
                    let c = K::Binary(
                        BinOp::Eq,
                        Box::new(local(chosen, Type::I64, line)),
                        Box::new(n),
                    );
                    let other = crate::lower_expr::wrap(other, want_value);
                    at(
                        K::If(Box::new(at(c, Type::Bool, line)), body, other),
                        ty,
                        line,
                    )
                }
            });
        }
        Ok(rest.expect("a select has an arm"))
    }
}

/// `if cond { then } else { otherwise }` as a statement.
fn when(cond: ir::Expr, then: Vec<Stmt>, otherwise: Vec<Stmt>, line: u32) -> Stmt {
    let block = |stmts| Block { stmts, value: None };
    Stmt::Expr(at(
        K::If(Box::new(cond), block(then), block(otherwise)),
        Type::Unit,
        line,
    ))
}
