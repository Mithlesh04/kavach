// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lists kept by value on a board (`by_value.rs`): a list of numbers,
//! `Bool`s or `Char`s is three leaves, its length, its limit and the
//! address of its items, which are in the stack frame of the function
//! that made them (`RtOp::BoardBuffer`). Each list variable has its own
//! room, as many items as the most any value given to it can hold, known
//! when building; giving it another list copies the items. A list passed
//! to a function is read where it is.

use super::layout::zero;
use super::{Rewriter, local};
use crate::{BinOp, Block, Expr, ExprKind as K, FastOp, Local, RtOp, Shape, Stmt, Type};
use std::collections::HashMap;

/// The bytes one item of type `t` takes.
pub(super) fn size(t: Type) -> i64 {
    match t {
        Type::I8 | Type::U8 | Type::Bool => 1,
        Type::I16 | Type::U16 => 2,
        Type::I32 | Type::U32 | Type::F32 | Type::Char => 4,
        _ => 8,
    }
}

pub(super) fn int(n: i64, line: u32) -> Expr {
    Expr {
        kind: K::Int(n as i128),
        ty: Type::I64,
        line,
    }
}

fn op(o: FastOp, a: Expr, b: Expr) -> Expr {
    let line = a.line;
    Expr {
        kind: K::Fast(o, Box::new(a), Box::new(b)),
        ty: Type::I64,
        line,
    }
}

pub(super) fn cmp(o: BinOp, a: Expr, b: Expr) -> Expr {
    let line = a.line;
    Expr {
        kind: K::Binary(o, Box::new(a), Box::new(b)),
        ty: Type::Bool,
        line,
    }
}

pub(super) fn rt(o: RtOp, args: Vec<Expr>, ty: Type, line: u32) -> Expr {
    Expr {
        kind: K::Rt(o, args),
        ty,
        line,
    }
}

pub(super) fn text(t: &str, line: u32) -> Expr {
    Expr {
        kind: K::Str(t.into()),
        ty: Type::Unit,
        line,
    }
}

pub(super) fn if_then(cond: Expr, then: Vec<Stmt>) -> Stmt {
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

/// `panic` with a message of these parts, written one by one.
pub(super) fn panic(mut parts: Vec<Expr>, line: u32) -> Stmt {
    // About a secret: its values aren't shown (spec 8.7), nor whether
    // there is one item or byte.
    if line & crate::SECRET_LINE != 0 {
        for p in &mut parts {
            match &p.kind {
                K::Str(s) => {
                    let many = s
                        .strip_prefix(" byte ")
                        .map(|rest| format!(" bytes {rest}"));
                    match many {
                        Some(many) => *p = text(&many, line),
                        None if s == " item" => *p = text(" items", line),
                        None => {}
                    }
                }
                _ => *p = text("<secret>", line),
            }
        }
    }
    let message = Expr {
        kind: K::Format(parts),
        ty: Type::Unit,
        line,
    };
    Stmt::Expr(rt(RtOp::PanicText, vec![message], Type::Unit, line))
}

/// Item `i` of the items at `addr`.
pub(super) fn read(addr: &Expr, i: Expr, item: Type) -> Expr {
    let line = i.line;
    let at = op(
        FastOp::Add,
        addr.clone(),
        op(FastOp::Mul, i, int(size(item), line)),
    );
    rt(RtOp::PtrRead, vec![at], item, line)
}

fn write(addr: &Expr, i: Expr, v: Expr) -> Stmt {
    let line = i.line;
    let item = v.ty;
    let at = op(
        FastOp::Add,
        addr.clone(),
        op(FastOp::Mul, i, int(size(item), line)),
    );
    Stmt::Expr(rt(RtOp::PtrWrite, vec![at, v], Type::Unit, line))
}

impl Rewriter<'_, '_> {
    /// The item type of a list kept by value.
    pub(super) fn item(&mut self, t: Type) -> Option<Type> {
        match self.layouts.shape(t) {
            Some(Shape::List(item)) if self.layouts.leaves(t).is_some() => Some(*item),
            _ => None,
        }
    }

    pub(super) fn is_list(&self, t: Type) -> bool {
        matches!(self.layouts.shape(t), Some(Shape::List(_)))
    }

    /// Each list variable's room, found from what is given to it, and a
    /// local for its room's address, set at the function's start.
    pub(super) fn rooms(&mut self, f: &crate::Function, out: &mut Vec<Stmt>) {
        let mut room: HashMap<Local, Option<i64>> = HashMap::new();
        let mut given: Vec<(Local, Expr)> = Vec::new();
        collect(&f.body, &mut given);
        for _ in 0..4 {
            for (l, e) in &given {
                if !self.split.contains_key(l) || !self.is_list(f.locals[*l as usize]) {
                    continue;
                }
                let n = match &e.kind {
                    K::Rt(RtOp::ListCapacity, args) => match args[0].kind {
                        K::Int(n) => Some(n as i64),
                        _ => None,
                    },
                    K::List(items) => Some(items.len() as i64),
                    K::Local(m) | K::Move(m) if m == l => continue,
                    K::Local(m) | K::Move(m) => room.get(m).copied().flatten(),
                    K::Rt(_, args) if matches!(args.first().map(|a| &a.kind), Some(K::Move(m) | K::Local(m)) if m == l) =>
                    {
                        continue;
                    }
                    _ => None,
                };
                if matches!(e.kind, K::List(_))
                    || matches!(e.kind, K::Local(m) | K::Move(m) if self.unlimited.contains(&m))
                {
                    self.unlimited.insert(*l);
                }
                let old = room.get(l).copied();
                let new = match (old, n) {
                    (Some(None), _) | (_, None) => None,
                    (Some(Some(a)), Some(b)) => Some(a.max(b)),
                    (None, Some(b)) => Some(b),
                };
                room.insert(*l, new);
            }
        }
        let mut once: HashMap<Local, usize> = HashMap::new();
        for (l, e) in &given {
            *once.entry(*l).or_default() += 1;
            if let K::Rt(_, args) = &e.kind
                && matches!(args.first().map(|a| &a.kind), Some(K::Move(m) | K::Local(m)) if m == l)
            {
                self.mutated.insert(*l);
            }
        }
        for (l, n) in room {
            let Some(item) = self.item(f.locals[l as usize]) else {
                continue;
            };
            if once.get(&l) == Some(&1) {
                self.single.insert(l);
            }
            let Some(n) = n else { continue };
            let buffer = self.new_local(Type::I64);
            let bytes = int(n * self.stride(item), f.line);
            out.push(Stmt::Let(
                buffer,
                rt(RtOp::BoardBuffer, vec![bytes], Type::I64, f.line),
            ));
            self.rooms.insert(l, buffer);
        }
        for p in &f.params {
            self.single.insert(*p);
        }
    }

    /// `l = e` for a list variable `l`.
    pub(super) fn give_list(&mut self, l: Local, e: &Expr, out: &mut Vec<Stmt>) {
        let line = e.line;
        let mine = |x: &Expr| matches!(x.kind, K::Move(m) | K::Local(m) if m == l);
        let leaves = self.split[&l].clone();
        match &e.kind {
            K::Local(_) | K::Move(_) if mine(e) => {}
            K::Rt(_, args) if args.first().is_some_and(mine) => {
                let _ = self.agg(e, out);
            }
            K::Move(m) if self.single.contains(m) && !self.mutated.contains(&l) => {
                let from = self.agg(e, out);
                for (to, v) in leaves.into_iter().zip(from) {
                    out.push(Stmt::Let(to, v));
                }
            }
            _ => {
                let from = self.agg(e, out);
                let Some(&room) = self.rooms.get(&l) else {
                    self.problem(
                        line,
                        "a list whose room isn't known when building, which a board can't copy",
                    );
                    return;
                };
                let item = self.item(e.ty).unwrap_or(Type::I64);
                let to = local(room, Type::I64, line);
                self.copy(&from[2], &from[0], &to, item, out);
                out.push(Stmt::Let(leaves[0], from[0].clone()));
                out.push(Stmt::Let(leaves[1], from[1].clone()));
                out.push(Stmt::Let(leaves[2], to));
            }
        }
    }

    /// Copies `len` items from `from` to `to`.
    fn copy(&mut self, from: &Expr, len: &Expr, to: &Expr, item: Type, out: &mut Vec<Stmt>) {
        let line = len.line;
        // Items kept as words: as many words as they have.
        let (len, item) = match self.words(item) {
            Some(w) => (
                op(FastOp::Mul, len.clone(), int(w.len() as i64, line)),
                Type::I64,
            ),
            None => (len.clone(), item),
        };
        let k = self.new_local(Type::I64);
        out.push(Stmt::Let(k, int(0, line)));
        let at = local(k, Type::I64, line);
        let body = vec![
            write(to, at.clone(), read(from, at.clone(), item)),
            Stmt::Let(k, op(FastOp::Add, at.clone(), int(1, line))),
        ];
        out.push(Stmt::While {
            cond: cmp(BinOp::Lt, at, len.clone()),
            body: Block {
                stmts: body,
                value: None,
            },
        });
    }

    /// The leaves of a list made or changed by `e`; `None` for anything
    /// else.
    pub(super) fn list_agg(&mut self, e: &Expr, out: &mut Vec<Stmt>) -> Option<Vec<Expr>> {
        let line = e.line;
        let item = self.item(e.ty);
        match &e.kind {
            K::List(items) => {
                let item = item?;
                let n = items.len() as i64;
                let room = self.new_local(Type::I64);
                let bytes = int(n * self.stride(item), line);
                out.push(Stmt::Let(
                    room,
                    rt(RtOp::BoardBuffer, vec![bytes], Type::I64, line),
                ));
                let at = local(room, Type::I64, line);
                for (k, x) in items.iter().enumerate() {
                    let v = self.item_leaves(x, out);
                    let writes = self.write_item(&at, &int(k as i64, line), &v, item);
                    out.extend(writes);
                }
                Some(vec![int(n, line), int(n, line), at])
            }
            K::Rt(RtOp::ListCapacity, args) => {
                let K::Int(n) = args[0].kind else { return None };
                let item = item?;
                let first = self.agg(&args[1], out);
                let room = self.new_local(Type::I64);
                let bytes = int(n as i64 * self.stride(item), line);
                out.push(Stmt::Let(
                    room,
                    rt(RtOp::BoardBuffer, vec![bytes], Type::I64, line),
                ));
                let at = local(room, Type::I64, line);
                self.copy(&first[2], &first[0], &at, item, out);
                Some(vec![first[0].clone(), int(n as i64, line), at])
            }
            K::Rt(o @ (RtOp::ListPush | RtOp::ListSet | RtOp::ListTruncate), args) => {
                let item = item?;
                let grows =
                    matches!(args[0].kind, K::Move(m) | K::Local(m) if self.unlimited.contains(&m));
                if *o == RtOp::ListPush && grows {
                    let why = "a list without a limit known when building, which a board can't grow: give it a type with `max` (spec 10.19)";
                    self.problem(line, why);
                }
                let list = self.agg(&args[0], out);
                let K::Local(len) = list[0].kind else {
                    return None;
                };
                let parts: Vec<Expr> = match o {
                    RtOp::ListPush => self.item_leaves(&args[1], out),
                    RtOp::ListSet => {
                        let mut parts = vec![self.scalar(&args[1])];
                        parts.extend(self.item_leaves(&args[2], out));
                        parts
                    }
                    _ => args[1..].iter().map(|a| self.scalar(a)).collect(),
                };
                match o {
                    RtOp::ListPush => {
                        let full = vec![
                            text("the list is full (max ", line),
                            list[1].clone(),
                            text(")", line),
                        ];
                        out.push(if_then(
                            cmp(BinOp::Ge, list[0].clone(), list[1].clone()),
                            vec![panic(full, line)],
                        ));
                        let writes = self.write_item(&list[2], &list[0], &parts, item);
                        out.extend(writes);
                        out.push(Stmt::Let(
                            len,
                            op(FastOp::Add, list[0].clone(), int(1, line)),
                        ));
                    }
                    RtOp::ListSet => {
                        let i = self.materialize(parts[0].clone(), out);
                        out.push(self.index_check(&i, &list[0]));
                        let writes = self.write_item(&list[2], &i, &parts[1..], item);
                        out.extend(writes);
                    }
                    _ => {
                        let n = self.materialize(parts[0].clone(), out);
                        // `pop` of an empty list asks for -1 items: none.
                        let shorter = Expr {
                            kind: K::And(
                                Box::new(cmp(BinOp::Ge, n.clone(), int(0, line))),
                                Box::new(cmp(BinOp::Lt, n.clone(), list[0].clone())),
                            ),
                            ty: Type::Bool,
                            line,
                        };
                        out.push(if_then(shorter, vec![Stmt::Let(len, n)]));
                    }
                }
                let _ = item;
                Some(list)
            }
            K::Rt(o @ (RtOp::ListLast | RtOp::ListFirst | RtOp::ListGet), args) => {
                let Some(Shape::Optional(item)) = self.layouts.shape(e.ty).cloned() else {
                    return None;
                };
                let list = self.agg(&args[0], out);
                let at = match o {
                    RtOp::ListLast => op(FastOp::Sub, list[0].clone(), int(1, line)),
                    RtOp::ListFirst => int(0, line),
                    _ => {
                        let mut pre = Vec::new();
                        let i = self.scalar_in(&args[1], &mut pre);
                        out.extend(pre);
                        self.materialize(i, out)
                    }
                };
                let at = self.materialize(at, out);
                let inside = Expr {
                    kind: K::And(
                        Box::new(cmp(BinOp::Ge, at.clone(), int(0, line))),
                        Box::new(cmp(BinOp::Lt, at.clone(), list[0].clone())),
                    ),
                    ty: Type::Bool,
                    line,
                };
                let present = self.materialize(inside, out);
                let types = self.words(item).unwrap_or_else(|| vec![item]);
                let values: Vec<Local> = types.iter().map(|t| self.new_local(*t)).collect();
                for (v, t) in values.iter().zip(&types) {
                    out.push(Stmt::Let(*v, zero(*t, line)));
                }
                let read = self.read_item(&list[2], &at, item);
                let gets = (values.iter().zip(read))
                    .map(|(v, r)| Stmt::Let(*v, r))
                    .collect();
                out.push(if_then(present.clone(), gets));
                let mut leaves = vec![present];
                leaves.extend(values.iter().zip(&types).map(|(v, t)| local(*v, *t, line)));
                Some(leaves)
            }
            _ => None,
        }
    }

    /// A panic when `i` is not an index of a list of `len` items.
    pub(super) fn index_check(&mut self, i: &Expr, len: &Expr) -> Stmt {
        let line = i.line;
        let outside = Expr {
            kind: K::Or(
                Box::new(cmp(BinOp::Lt, i.clone(), int(0, line))),
                Box::new(cmp(BinOp::Ge, i.clone(), len.clone())),
            ),
            ty: Type::Bool,
            line,
        };
        let message = |items: &str| {
            vec![
                text("index ", line),
                i.clone(),
                text(" is out of range: the list has ", line),
                len.clone(),
                text(items, line),
            ]
        };
        let one = cmp(BinOp::Eq, len.clone(), int(1, line));
        let which = Stmt::Expr(Expr {
            kind: K::If(
                Box::new(one),
                Block {
                    stmts: vec![panic(message(" item"), line)],
                    value: None,
                },
                Block {
                    stmts: vec![panic(message(" items"), line)],
                    value: None,
                },
            ),
            ty: Type::Unit,
            line,
        });
        if_then(outside, vec![which])
    }
}

/// Every `let` and assignment in `b`, at any depth: the local and its
/// value.
pub(super) fn collect(b: &Block, out: &mut Vec<(Local, Expr)>) {
    for s in &b.stmts {
        if let Stmt::Let(l, e) = s {
            out.push((*l, e.clone()));
        }
        let mut exprs: Vec<&Expr> = Vec::new();
        match s {
            Stmt::Let(_, e) | Stmt::Expr(e) | Stmt::Return(Some(e)) => exprs.push(e),
            Stmt::While { cond, body } => {
                exprs.push(cond);
                collect(body, out);
            }
            Stmt::ForRange { body, .. } | Stmt::ForEach { body, .. } => collect(body, out),
            Stmt::LetResult { call, .. } => exprs.push(call),
            _ => {}
        }
        for e in exprs {
            expr(e, out);
        }
    }
    if let Some(v) = &b.value {
        expr(v, out);
    }
    fn expr(e: &Expr, out: &mut Vec<(Local, Expr)>) {
        if let K::Assign(l, v) = &e.kind {
            out.push((*l, (**v).clone()));
        }
        let (exprs, blocks) = crate::walk::kids(e);
        for x in exprs {
            expr(x, out);
        }
        for b in blocks {
            collect(b, out);
        }
    }
}
