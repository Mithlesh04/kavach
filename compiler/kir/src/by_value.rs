// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values kept by value on a board (spec 10.19, decision 0222): records,
//! tuples, unions and optionals whose parts are numbers, `Bool`, `Char`
//! or such values become their *leaves*, one local each, so they never
//! become objects on the heap. A parameter becomes its leaves; a result
//! is its first leaf, with the others left in the `inout` slots
//! (`RtOp::InoutStash`) for the caller to take, and so is an error's:
//! a failing function gives 1 as its error, its leaves in the slots after
//! the value's. A function `main` doesn't reach keeps only a panic, so
//! nothing it does needs the heap.

mod exprs;
mod layout;
mod list_eq;
mod lists;
mod print;
mod rebuild;
mod tasks;
#[cfg(test)]
mod tests;
mod text;

use crate::{Block, Expr, ExprKind, FuncId, Function, Local, Program, Stmt, Type};
use layout::Layouts;
use std::collections::{HashMap, HashSet};

/// The `inout` slots a result and an error may use (`kv_tls_inout`).
const SLOTS: usize = 8;

/// Rewrites `program` so the values it can keeps by value; each line
/// that uses one in a way not done yet, with why.
pub fn run(program: &mut Program) -> Vec<(u32, String)> {
    let reached = reached(program);
    let mut layouts = Layouts::new(&program.shapes);
    let results: Vec<Option<Vec<Type>>> = (program.functions.iter())
        .map(|f| {
            layouts
                .split(f.ret)
                .then(|| layouts.leaves(f.ret).unwrap_or_default())
        })
        .collect();
    let mut problems = Vec::new();
    let mut starters = Vec::new();
    let first_starter = program.functions.len() as FuncId;
    for (i, f) in program.functions.iter_mut().enumerate() {
        if f.external.is_some() {
            continue;
        }
        if !reached.contains(&(i as FuncId)) {
            unreached(f);
            continue;
        }
        let mut r = Rewriter {
            layouts: &mut layouts,
            results: &results,
            locals: f.locals.clone(),
            split: HashMap::new(),
            errors: HashSet::new(),
            result: results[i].clone(),
            own: 0,
            rooms: HashMap::new(),
            text_rooms: HashMap::new(),
            was: HashMap::new(),
            single: HashSet::new(),
            mutated: HashSet::new(),
            unlimited: HashSet::new(),
            ended: None,
            starters: &mut starters,
            first_starter,
            problems: &mut problems,
            line: f.line,
        };
        r.function(f);
    }
    for (thunk, types) in starters {
        let line = program.functions[thunk as usize].line;
        program.functions.push(tasks::starter(thunk, &types, line));
    }
    // Starters are ordinary functions, not the quiet chunks that would
    // otherwise come last (decision 0031).
    if program.quiet_from == first_starter {
        program.quiet_from = program.functions.len() as FuncId;
    }
    problems.sort_by_key(|(line, _)| *line);
    problems.dedup_by_key(|(line, _)| *line);
    problems
}

/// The functions `main` reaches.
fn reached(program: &Program) -> HashSet<FuncId> {
    let mut seen = HashSet::from([program.entry]);
    let mut todo = vec![program.entry];
    while let Some(f) = todo.pop() {
        crate::walk::any_in_block(&program.functions[f as usize].body, &mut |e| {
            if let ExprKind::Call(g, _) | ExprKind::Closure { func: g, .. } = e.kind
                && seen.insert(g)
            {
                todo.push(g);
            }
            false
        });
    }
    seen
}

/// A function nothing calls: it only panics, so it needs nothing.
fn unreached(f: &mut Function) {
    let panic = Expr {
        kind: ExprKind::Panic("a function a board program never calls".into()),
        ty: Type::Unit,
        line: f.line,
    };
    f.body = Block {
        stmts: vec![Stmt::Expr(panic)],
        value: None,
    };
    let number = |t: &mut Type| {
        if t.is_ref() {
            *t = Type::I64;
        }
    };
    f.locals.iter_mut().for_each(number);
    number(&mut f.ret);
}

pub(super) struct Rewriter<'a, 'b> {
    layouts: &'a mut Layouts<'b>,
    /// Each function's result leaves, when its result is kept by value.
    results: &'a [Option<Vec<Type>>],
    /// The function's locals, the new ones too.
    locals: Vec<Type>,
    /// The leaves of each local kept by value.
    split: HashMap<Local, Vec<Local>>,
    /// Locals that hold a call's error: their first leaf says whether
    /// there is one.
    errors: HashSet<Local>,
    /// This function's result leaves, when kept by value.
    result: Option<Vec<Type>>,
    /// How many leaves this function's result has: its error's go in the
    /// slots after them.
    own: usize,
    /// The type each local kept by value had.
    was: HashMap<Local, Type>,
    /// Each list variable's room: the local with its address.
    rooms: HashMap<Local, Local>,
    /// Each text variable written into: its room's address, and size.
    text_rooms: HashMap<Local, (Local, i64)>,
    /// Lists set once, or parameters: moving one shares its items.
    single: HashSet<Local>,
    /// Lists changed in place.
    mutated: HashSet<Local>,
    /// Lists made from a literal: `[T]` or `[T]<len: n>`, which a board
    /// can't grow.
    unlimited: HashSet<Local>,
    /// Whether the last take from a channel found it ended (`tasks.rs`).
    ended: Option<Local>,
    /// The starters of spawned tasks to make: each task's function and
    /// the types of what it captured; the first is function
    /// `first_starter`.
    starters: &'a mut Vec<(FuncId, Vec<Type>)>,
    first_starter: FuncId,
    problems: &'a mut Vec<(u32, String)>,
    line: u32,
}

impl Rewriter<'_, '_> {
    fn function(&mut self, f: &mut Function) {
        self.own = leaf_count(&self.result, f.ret);
        let errors = error_locals(&f.body);
        for l in 0..f.locals.len() as Local {
            let t = f.locals[l as usize];
            if !self.layouts.split(t) {
                continue;
            }
            let mut leaves = self.layouts.leaves(t).unwrap_or_default();
            if errors.contains(&l) {
                leaves.insert(0, Type::Bool);
                self.errors.insert(l);
            }
            let ls = leaves.into_iter().map(|t| self.new_local(t)).collect();
            self.split.insert(l, ls);
            // The local itself is never used again.
            self.locals[l as usize] = Type::I64;
            self.was.insert(l, t);
        }
        let mut start = Vec::new();
        self.rooms(f, &mut start);
        self.texts(f, &mut start);
        f.params = (f.params.iter())
            .flat_map(|p| self.split.get(p).cloned().unwrap_or_else(|| vec![*p]))
            .collect();
        let mut body = self.block(&f.body);
        start.append(&mut body.stmts);
        body.stmts = start;
        if let Some(result) = self.result.clone() {
            if let Some(value) = body.value.take() {
                let leaves = self.agg(&value, &mut body.stmts);
                body.value = self.give(&leaves, &mut body.stmts, value.line);
            }
            f.ret = result.first().copied().unwrap_or(Type::Unit);
        }
        f.body = body;
        f.locals = std::mem::take(&mut self.locals);
    }

    /// Whether `l` is a list kept by value.
    fn list_local(&mut self, l: Local) -> bool {
        let was = self.was.get(&l).copied();
        was.is_some_and(|t| self.item(t).is_some())
    }

    pub(super) fn new_local(&mut self, t: Type) -> Local {
        self.locals.push(t);
        (self.locals.len() - 1) as Local
    }

    pub(super) fn problem(&mut self, line: u32, why: &str) {
        self.problems.push((line, why.to_string()));
    }

    /// Leaves the leaves after the first in the `inout` slots from `from`
    /// on, and gives the first.
    fn give(&mut self, leaves: &[Expr], out: &mut Vec<Stmt>, line: u32) -> Option<Box<Expr>> {
        if leaves.len() > SLOTS + 1 {
            self.problem(
                line,
                "a result of more than 9 numbers, which a board can't give back yet",
            );
        }
        for (k, leaf) in leaves.iter().enumerate().skip(1) {
            out.push(Stmt::Expr(stash(k - 1, leaf.clone())));
        }
        leaves.first().cloned().map(Box::new)
    }

    pub(super) fn block(&mut self, b: &Block) -> Block {
        let mut stmts = Vec::new();
        for s in &b.stmts {
            self.stmt(s, &mut stmts);
        }
        let value = b.value.as_ref().map(|v| match self.layouts.split(v.ty) {
            // A block's value kept by value is taken by `agg` (exprs.rs).
            true => v.clone(),
            false => Box::new(self.scalar(v)),
        });
        Block { stmts, value }
    }

    fn stmt(&mut self, s: &Stmt, out: &mut Vec<Stmt>) {
        match s {
            Stmt::Let(l, e) if self.list_local(*l) => self.give_list(*l, e, out),
            Stmt::Let(l, e) if self.text_local(*l) => self.give_text(*l, e, out),
            Stmt::Let(l, e) if self.split.contains_key(l) => {
                let leaves = self.agg(e, out);
                let locals = self.split[l].clone();
                for (local, leaf) in locals.into_iter().zip(leaves) {
                    out.push(Stmt::Let(local, leaf));
                }
            }
            Stmt::Let(l, e) => out.push(Stmt::Let(*l, self.scalar(e))),
            Stmt::Expr(e) if self.layouts.split(e.ty) => {
                let _ = self.agg(e, out);
            }
            Stmt::Expr(e) => out.push(Stmt::Expr(self.scalar(e))),
            Stmt::Return(Some(e)) if self.result.is_some() => {
                let leaves = self.agg(e, out);
                let first = self.give(&leaves, out, e.line);
                out.push(Stmt::Return(first.map(|b| *b)));
            }
            Stmt::Return(e) => out.push(Stmt::Return(e.as_ref().map(|e| self.scalar(e)))),
            Stmt::Break | Stmt::Continue => out.push(s.clone()),
            Stmt::While { cond, body } => out.push(Stmt::While {
                cond: self.scalar(cond),
                body: self.block(body),
            }),
            Stmt::ForRange {
                var,
                start,
                end,
                inclusive,
                body,
            } => out.push(Stmt::ForRange {
                var: *var,
                start: self.scalar(start),
                end: self.scalar(end),
                inclusive: *inclusive,
                body: self.block(body),
            }),
            Stmt::ForEach {
                var,
                index,
                list,
                body,
            } if self.list_local(*list) => self.for_each(*var, *index, *list, body, out),
            Stmt::ForEach {
                var,
                index,
                list,
                body,
            } => {
                if self.split.contains_key(var) {
                    self.problem(
                        self.line,
                        "a loop over a list of records, not built for boards yet",
                    );
                }
                out.push(Stmt::ForEach {
                    var: *var,
                    index: *index,
                    list: *list,
                    body: self.block(body),
                });
            }
            Stmt::Check {
                cond,
                message,
                line,
            } => out.push(Stmt::Check {
                cond: self.scalar(cond),
                message: message.clone(),
                line: *line,
            }),
            Stmt::Print(parts) => self.print(parts, out),
            Stmt::LetResult { value, error, call } => self.let_result(*value, *error, call, out),
        }
    }

    /// `value, error = call`, the error kept by value: the call gives 1
    /// as its error when it fails, with the error's leaves in the slots
    /// after the value's.
    fn let_result(&mut self, value: Local, error: Local, call: &Expr, out: &mut Vec<Stmt>) {
        if let ExprKind::Rt(crate::RtOp::TaskWait, args) = &call.kind {
            return self.task_wait(value, error, &args[0], out);
        }
        let ExprKind::Call(f, args) = &call.kind else {
            let call = self.scalar(call);
            out.push(Stmt::LetResult { value, error, call });
            return;
        };
        let args = self.args(args, out);
        let result = self.results[*f as usize].clone();
        let first = match &result {
            Some(r) => r.first().copied().unwrap_or(Type::Unit),
            None => call.ty,
        };
        let line = call.line;
        let call = Expr {
            kind: ExprKind::Call(*f, args),
            ty: first,
            line,
        };
        let values = self
            .split
            .get(&value)
            .cloned()
            .unwrap_or_else(|| vec![value]);
        let errors = self.split.get(&error).cloned();
        let word = match errors {
            Some(_) => self.new_local(Type::I64),
            None => error,
        };
        let given = values.first().copied().unwrap_or(value);
        out.push(Stmt::LetResult {
            value: given,
            error: word,
            call,
        });
        for (k, l) in values.iter().enumerate().skip(1) {
            let t = self.locals[*l as usize];
            out.push(Stmt::Let(*l, take(k - 1, t, line)));
        }
        let Some(errors) = errors else { return };
        let failed = Expr {
            kind: ExprKind::Binary(
                crate::BinOp::Ne,
                Box::new(local(word, Type::I64, line)),
                Box::new(layout::zero(Type::I64, line)),
            ),
            ty: Type::Bool,
            line,
        };
        out.push(Stmt::Let(errors[0], failed));
        let from = leaf_count(&result, first).saturating_sub(1);
        for (k, l) in errors.iter().enumerate().skip(1) {
            let t = self.locals[*l as usize];
            out.push(Stmt::Let(*l, take(from + k - 1, t, line)));
        }
    }
}

/// How many leaves a result has: kept by value, a number, or nothing.
pub(super) fn leaf_count(result: &Option<Vec<Type>>, ty: Type) -> usize {
    match result {
        Some(r) => r.len(),
        None => usize::from(ty != Type::Unit),
    }
}

/// The locals a `LetResult` sets as its error, at any depth.
fn error_locals(body: &Block) -> HashSet<Local> {
    fn block(b: &Block, out: &mut HashSet<Local>) {
        for s in &b.stmts {
            let mut exprs: Vec<&Expr> = Vec::new();
            match s {
                Stmt::LetResult { error, call, .. } => {
                    out.insert(*error);
                    exprs.push(call);
                }
                Stmt::Let(_, e) | Stmt::Expr(e) | Stmt::Return(Some(e)) => exprs.push(e),
                Stmt::Check { cond, .. } => exprs.push(cond),
                Stmt::While { cond, body } => {
                    exprs.push(cond);
                    block(body, out);
                }
                Stmt::ForRange {
                    start, end, body, ..
                } => {
                    exprs.extend([start, end]);
                    block(body, out);
                }
                Stmt::ForEach { body, .. } => block(body, out),
                Stmt::Print(parts) => exprs.extend(parts.iter().filter_map(|p| match p {
                    crate::PrintPart::Value(e) => Some(e),
                    crate::PrintPart::Text(_) => None,
                })),
                Stmt::Return(None) | Stmt::Break | Stmt::Continue => {}
            }
            for e in exprs {
                expr(e, out);
            }
        }
        if let Some(v) = &b.value {
            expr(v, out);
        }
    }
    fn expr(e: &Expr, out: &mut HashSet<Local>) {
        let (exprs, blocks) = crate::walk::kids(e);
        for x in exprs {
            expr(x, out);
        }
        for b in blocks {
            block(b, out);
        }
    }
    let mut out = HashSet::new();
    block(body, &mut out);
    out
}

pub(super) fn local(l: Local, ty: Type, line: u32) -> Expr {
    Expr {
        kind: ExprKind::Local(l),
        ty,
        line,
    }
}

fn stash(slot: usize, value: Expr) -> Expr {
    let line = value.line;
    let at = Expr {
        kind: ExprKind::Int(slot as i128),
        ty: Type::I64,
        line,
    };
    Expr {
        kind: ExprKind::Rt(crate::RtOp::InoutStash, vec![at, value]),
        ty: Type::Unit,
        line,
    }
}

pub(super) fn take(slot: usize, ty: Type, line: u32) -> Expr {
    let at = Expr {
        kind: ExprKind::Int(slot as i128),
        ty: Type::I64,
        line,
    };
    Expr {
        kind: ExprKind::Rt(crate::RtOp::InoutTake, vec![at]),
        ty,
        line,
    }
}
