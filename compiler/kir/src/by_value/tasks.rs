// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tasks and channels on a board (`by_value.rs`, spec 10.19): a task is
//! its handle (`runtime/bare/src/tasks.rs`); `spawn` puts what the task
//! captured in its slot and starts a *starter*, a function made here that
//! takes them back and runs the task's code. A channel is the address of
//! its header and items, in the frame of the function that made it: the
//! number of items held, the first one's place, its room and whether it
//! is closed, then the items, in a ring. Putting and taking are loads and
//! stores here; only waiting is the runtime's.

use super::lists::{int, read, size};
use super::{Rewriter, local};
use crate::{BinOp, Block, Expr, ExprKind as K, FastOp, Local, RtOp, Shape, Stmt, Type};

/// The bytes of a channel's header, before its items.
const HEADER: i64 = 32;

fn rt(o: RtOp, args: Vec<Expr>, ty: Type, line: u32) -> Expr {
    Expr {
        kind: K::Rt(o, args),
        ty,
        line,
    }
}

fn fast(o: FastOp, a: Expr, b: Expr) -> Expr {
    let line = a.line;
    Expr {
        kind: K::Fast(o, Box::new(a), Box::new(b)),
        ty: Type::I64,
        line,
    }
}

/// Header number `k` of the channel at `ch`.
fn head(ch: &Expr, k: i64) -> Expr {
    let line = ch.line;
    rt(
        RtOp::PtrRead,
        vec![fast(FastOp::Add, ch.clone(), int(8 * k, line))],
        Type::I64,
        line,
    )
}

fn set_head(ch: &Expr, k: i64, v: Expr) -> Stmt {
    let line = ch.line;
    let at = fast(FastOp::Add, ch.clone(), int(8 * k, line));
    Stmt::Expr(rt(RtOp::PtrWrite, vec![at, v], Type::Unit, line))
}

/// The item at place `i` of the channel at `ch`.
fn items(ch: &Expr) -> Expr {
    fast(FastOp::Add, ch.clone(), int(HEADER, ch.line))
}

pub(super) fn is_task_op(o: RtOp) -> bool {
    matches!(
        o,
        RtOp::TaskMark
            | RtOp::TaskJoin
            | RtOp::TaskCancelling
            | RtOp::TaskDone
            | RtOp::TaskFail
            | RtOp::ChanPut
            | RtOp::ChanClose
            | RtOp::ChanTakeValue
            | RtOp::ChanEnded
            | RtOp::ChanTryPut
    )
}

impl Rewriter<'_, '_> {
    /// The leaves of a task or channel made by `e`.
    pub(super) fn task_agg(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Option<Vec<Expr>> {
        let line = e.line;
        match &e.kind {
            K::Rt(RtOp::TaskSpawn, args) => {
                let K::Closure { func, captures, .. } = &args[0].kind else {
                    return None;
                };
                let leaves: Vec<Expr> =
                    captures.iter().flat_map(|c| self.part_of(c, out)).collect();
                let types: Vec<Type> = leaves.iter().map(|l| l.ty).collect();
                let starter = self.starter(*func, types);
                let at = Expr {
                    kind: K::Closure {
                        func: starter,
                        env: Type::Unit,
                        captures: Vec::new(),
                    },
                    ty: Type::I64,
                    line,
                };
                let handle = self.materialize(rt(RtOp::BoardSpawn, vec![at], Type::I64, line), out);
                for (k, leaf) in leaves.into_iter().enumerate() {
                    let args = vec![handle.clone(), int(k as i64, line), leaf];
                    out.push(Stmt::Expr(rt(RtOp::BoardSetArg, args, Type::Unit, line)));
                }
                Some(vec![handle])
            }
            // `try_take`: the next item if there is one (spec 9.4).
            K::Rt(RtOp::ChanTryTake, args) => {
                let Some(Shape::Optional(item)) = self.layouts.shape(e.ty).cloned() else {
                    return None;
                };
                if item.is_ref() {
                    return None;
                }
                let ch = self.part_of(&args[0], out).remove(0);
                let got = self.new_local(Type::Bool);
                let any = rt(RtOp::BoardTryItem, vec![ch.clone()], Type::I64, line);
                out.push(Stmt::Let(got, cmp(BinOp::Ne, any, int(0, line))));
                let value = self.new_local(item);
                out.push(Stmt::Let(value, super::layout::zero(item, line)));
                let take = self.take_one(&ch, value, item);
                out.push(if_then(local(got, Type::Bool, line), take));
                Some(vec![local(got, Type::Bool, line), local(value, item, line)])
            }
            K::Rt(RtOp::ChanNew, args) => {
                let K::Int(room) = args[0].kind else {
                    return None;
                };
                let item = self.channel_item(e.ty)?;
                let bytes = HEADER + room as i64 * size(item);
                let buffer = self.new_local(Type::I64);
                out.push(Stmt::Let(
                    buffer,
                    rt(RtOp::BoardBuffer, vec![int(bytes, line)], Type::I64, line),
                ));
                let ch = local(buffer, Type::I64, line);
                for (k, v) in [0, 0, room as i64, 0].into_iter().enumerate() {
                    out.push(set_head(&ch, k as i64, int(v, line)));
                }
                Some(vec![ch.clone(), ch])
            }
            _ => None,
        }
    }

    /// The item type of the channels a `Channel(…)` gives.
    fn channel_item(&self, t: Type) -> Option<Type> {
        let Some(Shape::Tuple(ends)) = self.layouts.shape(t) else {
            return None;
        };
        match self.layouts.shape(*ends.first()?) {
            Some(Shape::Channel(item)) if !item.is_ref() => Some(*item),
            _ => None,
        }
    }

    /// A task or channel operation that gives no task or channel.
    pub(super) fn task_scalar(&mut self, e: &Expr, pre: &mut Vec<Stmt>) -> Expr {
        let line = e.line;
        let K::Rt(o, args) = &e.kind else {
            return e.clone();
        };
        let unit = super::exprs::block_of(Vec::new(), None, Type::Unit, line);
        match o {
            RtOp::TaskMark => rt(RtOp::BoardMark, vec![], Type::I64, line),
            RtOp::TaskJoin => {
                let mark = self.scalar_in(&args[0], pre);
                rt(RtOp::BoardJoin, vec![mark], Type::Unit, line)
            }
            RtOp::TaskCancelling => {
                let asked = rt(RtOp::BoardCancelling, vec![], Type::I64, line);
                cmp(BinOp::Ne, asked, int(0, line))
            }
            RtOp::TaskDone => {
                for (k, leaf) in self.part_of(&args[0], pre).into_iter().enumerate() {
                    let args = vec![int(k as i64, line), leaf];
                    pre.push(Stmt::Expr(rt(RtOp::BoardDone, args, Type::Unit, line)));
                }
                unit
            }
            RtOp::TaskFail => {
                let why = "a task failed with an error, which a board doesn't keep for `wait` yet (spec 10.19)";
                Expr {
                    kind: K::Panic(why.into()),
                    ty: Type::Unit,
                    line,
                }
            }
            RtOp::ChanPut => {
                let ch = self.part_of(&args[0], pre).remove(0);
                let v = self.scalar_in(&args[1], pre);
                let v = self.materialize(v, pre);
                let wait = vec![ch.clone(), int(line as i64, line)];
                pre.push(Stmt::Expr(rt(RtOp::BoardWaitRoom, wait, Type::Unit, line)));
                pre.extend(self.put(&ch, v));
                unit
            }
            // `try_put`: written only when there is room (spec 9.4).
            RtOp::ChanTryPut => {
                let ch = self.part_of(&args[0], pre).remove(0);
                let v = self.scalar_in(&args[1], pre);
                let v = self.materialize(v, pre);
                let ok = self.new_local(Type::Bool);
                let room = rt(RtOp::BoardTryRoom, vec![ch.clone()], Type::I64, line);
                pre.push(Stmt::Let(ok, cmp(BinOp::Ne, room, int(0, line))));
                let put = self.put(&ch, v);
                pre.push(if_then(local(ok, Type::Bool, line), put));
                local(ok, Type::Bool, line)
            }
            RtOp::ChanClose => {
                let ch = self.part_of(&args[0], pre).remove(0);
                pre.push(set_head(&ch, 3, int(1, line)));
                unit
            }
            RtOp::ChanTakeValue => {
                let ch = self.part_of(&args[0], pre).remove(0);
                let got = self.new_local(Type::I64);
                pre.push(Stmt::Let(
                    got,
                    rt(RtOp::BoardWaitItem, vec![ch.clone()], Type::I64, line),
                ));
                let value = self.new_local(e.ty);
                pre.push(Stmt::Let(value, super::layout::zero(e.ty, line)));
                let take = self.take_one(&ch, value, e.ty);
                let any = cmp(BinOp::Ne, local(got, Type::I64, line), int(0, line));
                pre.push(if_then(any.clone(), take));
                let ended = self.ended();
                pre.push(Stmt::Let(
                    ended,
                    cmp(BinOp::Eq, local(got, Type::I64, line), int(0, line)),
                ));
                local(value, e.ty, line)
            }
            RtOp::ChanEnded => {
                let ended = self.ended();
                local(ended, Type::Bool, line)
            }
            _ => e.clone(),
        }
    }

    /// Puts `v` in channel `ch`, which has room.
    fn put(&mut self, ch: &Expr, v: Expr) -> Vec<Stmt> {
        let line = ch.line;
        let place = fast(
            FastOp::RemPositive,
            fast(FastOp::Add, head(ch, 1), head(ch, 0)),
            head(ch, 2),
        );
        vec![
            write_item(ch, place, v),
            set_head(ch, 0, fast(FastOp::Add, head(ch, 0), int(1, line))),
        ]
    }

    /// Takes the first item of channel `ch`, which has one, into `value`.
    fn take_one(&mut self, ch: &Expr, value: Local, item: Type) -> Vec<Stmt> {
        let line = ch.line;
        let first = head(ch, 1);
        vec![
            Stmt::Let(value, read(&items(ch), first.clone(), item)),
            set_head(
                ch,
                1,
                fast(
                    FastOp::RemPositive,
                    fast(FastOp::Add, first, int(1, line)),
                    head(ch, 2),
                ),
            ),
            set_head(ch, 0, fast(FastOp::Sub, head(ch, 0), int(1, line))),
        ]
    }

    /// `value, error = task.wait()`: on a board a task's error ends the
    /// program, so the error is never there.
    pub(super) fn task_wait(
        &mut self,
        value: Local,
        error: Local,
        task: &Expr,
        out: &mut Vec<Stmt>,
    ) {
        let line = task.line;
        let handle = self.part_of(task, out).remove(0);
        out.push(Stmt::Expr(rt(
            RtOp::BoardWait,
            vec![handle.clone()],
            Type::Unit,
            line,
        )));
        let values = self
            .split
            .get(&value)
            .cloned()
            .unwrap_or_else(|| vec![value]);
        for (k, l) in values.into_iter().enumerate() {
            let t = self.locals[l as usize];
            if t == Type::Unit {
                continue;
            }
            let args = vec![handle.clone(), int(k as i64, line)];
            out.push(Stmt::Let(l, rt(RtOp::BoardResult, args, t, line)));
        }
        let errors = self
            .split
            .get(&error)
            .cloned()
            .unwrap_or_else(|| vec![error]);
        let none = Expr {
            kind: K::Bool(false),
            ty: Type::Bool,
            line,
        };
        out.push(Stmt::Let(errors[0], none));
    }

    /// The leaves of `e`, or `e` itself kept in a local.
    fn part_of(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Vec<Expr> {
        if self.layouts.split(e.ty) {
            return self.agg(e, out);
        }
        let mut pre = Vec::new();
        let x = self.scalar_in(e, &mut pre);
        out.extend(pre);
        if x.ty == Type::Unit {
            return vec![int(0, e.line)];
        }
        vec![self.materialize(x, out)]
    }

    /// The local saying whether the last take found its channel ended.
    fn ended(&mut self) -> Local {
        match self.ended {
            Some(l) => l,
            None => {
                let l = self.new_local(Type::Bool);
                self.ended = Some(l);
                l
            }
        }
    }

    /// The starter of `thunk`, taking these leaves as its arguments.
    fn starter(&mut self, thunk: u32, types: Vec<Type>) -> u32 {
        self.starters.push((thunk, types));
        self.first_starter + self.starters.len() as u32 - 1
    }
}

/// A starter: takes the task's arguments back from its slot, and runs
/// `thunk` with them.
pub(super) fn starter(thunk: u32, types: &[Type], line: u32) -> crate::Function {
    let mut stmts = Vec::new();
    let mut args = Vec::new();
    for (k, t) in types.iter().enumerate() {
        stmts.push(Stmt::Let(
            k as Local,
            rt(RtOp::BoardArg, vec![int(k as i64, line)], *t, line),
        ));
        args.push(local(k as Local, *t, line));
    }
    let call = Expr {
        kind: K::Call(thunk, args),
        ty: Type::Unit,
        line,
    };
    stmts.push(Stmt::Expr(call));
    crate::Function {
        name: "task starter".into(),
        params: Vec::new(),
        ret: Type::Unit,
        locals: types.to_vec(),
        names: Vec::new(),
        body: Block { stmts, value: None },
        line,
        fails: false,
        external: None,
        variadic: false,
    }
}

fn write_item(ch: &Expr, place: Expr, v: Expr) -> Stmt {
    let line = ch.line;
    let at = fast(
        FastOp::Add,
        items(ch),
        fast(FastOp::Mul, place, int(size(v.ty), line)),
    );
    Stmt::Expr(rt(RtOp::PtrWrite, vec![at, v], Type::Unit, line))
}

fn cmp(o: BinOp, a: Expr, b: Expr) -> Expr {
    let line = a.line;
    Expr {
        kind: K::Binary(o, Box::new(a), Box::new(b)),
        ty: Type::Bool,
        line,
    }
}

fn if_then(cond: Expr, then: Vec<Stmt>) -> Stmt {
    let line = cond.line;
    Stmt::Expr(Expr {
        kind: K::If(
            Box::new(cond),
            Block {
                stmts: then,
                value: None,
            },
            Block::default(),
        ),
        ty: Type::Unit,
        line,
    })
}
