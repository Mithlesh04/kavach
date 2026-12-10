// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Text inside values kept by value, and text given back (`by_value.rs`,
//! spec 10.19). A text in a record, union, tuple or optional is two of
//! its leaves, its length and its address (`layout.rs`). A variable that
//! holds text written while running (`text_info.rs`) has a room for
//! each such text, in its function's frame: each value given to it has
//! its texts copied in. A function that gives back such text is given a
//! room for each by its caller, a hidden argument after the others, and
//! copies the text there as it returns; text that is only literals is
//! given back as it is.

use super::lists::{int, rt};
use super::text_info::Info;
use super::{Rewriter, local};
use crate::{Expr, FuncId, Function, Local, RtOp, Stmt, Type};

/// The room each text given back needs, for each function: `None` for
/// text that is only literals.
pub(super) fn out_rooms(
    results: &[Vec<Info>],
    functions: &[Function],
    problems: &mut Vec<(u32, String)>,
) -> Vec<Vec<Option<i64>>> {
    (results.iter().zip(functions))
        .map(|(texts, f)| {
            (texts.iter())
                .map(|t| match (t.stays, t.most) {
                    (true, _) => None,
                    (false, Some(n)) => Some(n),
                    (false, None) => {
                        let why = "text given back whose size isn't known when building: give the result a type `String<max: n>` (spec 10.19)";
                        problems.push((f.line, why.into()));
                        None
                    }
                })
                .collect()
        })
        .collect()
}

impl Rewriter<'_, '_> {
    /// A room for each text written while running that a variable kept
    /// by value holds, set aside at the function's start.
    pub(super) fn held_rooms(&mut self, f: &Function, out: &mut Vec<Stmt>) {
        let mut locals: Vec<Local> = self.split.keys().copied().collect();
        locals.sort_unstable();
        for l in locals {
            let t = f.locals[l as usize];
            if self.is_text(t) {
                continue;
            }
            let pairs = self.layouts.pairs(t);
            let Some(texts) = self.texts_of.get(&l).cloned() else {
                continue;
            };
            let mut rooms = Vec::new();
            for (pos, info) in pairs.into_iter().zip(texts) {
                if info.kept {
                    continue;
                }
                let Some(n) = info.most else {
                    let why = "text in a value whose size isn't known when building: give it a type `String<max: n>` (spec 10.19)";
                    self.problem(f.line, why);
                    continue;
                };
                let room = self.new_local(Type::I64);
                let bytes = rt(RtOp::BoardBuffer, vec![int(n, f.line)], Type::I64, f.line);
                out.push(Stmt::Let(room, bytes));
                rooms.push((pos, room, n));
            }
            if !rooms.is_empty() {
                self.held.insert(l, rooms);
            }
        }
    }

    /// After `l` was given a value: its texts copied into its rooms.
    pub(super) fn keep_held(&mut self, l: Local, out: &mut Vec<Stmt>) {
        let Some(rooms) = self.held.get(&l).cloned() else {
            return;
        };
        let leaves = self.split[&l].clone();
        let skip = usize::from(self.errors.contains(&l));
        for (pos, room, n) in rooms {
            let (len, at) = (leaves[skip + pos], leaves[skip + pos + 1]);
            let line = self.line;
            let room = local(room, Type::I64, line);
            let (len_e, at_e) = (local(len, Type::I64, line), local(at, Type::I64, line));
            self.copy_text(room.clone(), n, len_e, at_e, out);
            out.push(Stmt::Let(at, room));
        }
    }

    /// Copies the `len` bytes at `at` into the `n` bytes at `room`, as
    /// `print` writes text (`RtOp::BoardCapture`): a copy onto itself, or
    /// one that overlaps, is right too.
    pub(super) fn copy_text(
        &mut self,
        room: Expr,
        n: i64,
        len: Expr,
        at: Expr,
        out: &mut Vec<Stmt>,
    ) {
        let line = len.line;
        let begin = rt(
            RtOp::BoardCapture,
            vec![room, int(n, line), int(0, line)],
            Type::Unit,
            line,
        );
        out.push(Stmt::Expr(begin));
        out.push(Stmt::Expr(rt(
            RtOp::BoardText,
            vec![at, len],
            Type::Unit,
            line,
        )));
        let done = self.new_local(Type::I64);
        out.push(Stmt::Let(
            done,
            rt(RtOp::BoardCaptured, Vec::new(), Type::I64, line),
        ));
    }

    /// The rooms a call of `f` gives for the texts `f` gives back, after
    /// its other arguments.
    pub(super) fn out_args(
        &mut self,
        f: FuncId,
        args: &mut Vec<Expr>,
        out: &mut Vec<Stmt>,
        line: u32,
    ) {
        for n in self.out_rooms[f as usize].clone().into_iter().flatten() {
            let room = self.new_local(Type::I64);
            out.push(Stmt::Let(
                room,
                rt(RtOp::BoardBuffer, vec![int(n, line)], Type::I64, line),
            ));
            args.push(local(room, Type::I64, line));
        }
    }

    /// This function's own rooms for the texts it gives back: hidden
    /// parameters after the others.
    pub(super) fn out_params(&mut self, f: &mut Function, i: usize) {
        let pairs = self.layouts.pairs(f.ret);
        for (pos, n) in pairs.into_iter().zip(self.out_rooms[i].clone()) {
            if let Some(n) = n {
                let room = self.new_local(Type::I64);
                f.params.push(room);
                self.outs.push((pos, room, n));
            }
        }
    }

    /// The leaves of a value given back, its texts copied into the
    /// caller's rooms.
    pub(super) fn texts_to_outs(&mut self, leaves: &mut [Expr], out: &mut Vec<Stmt>) {
        for (pos, room, n) in self.outs.clone() {
            let line = self.line;
            let room = local(room, Type::I64, line);
            let (len, at) = (leaves[pos].clone(), leaves[pos + 1].clone());
            self.copy_text(room.clone(), n, len, at, out);
            leaves[pos + 1] = room;
        }
    }
}
