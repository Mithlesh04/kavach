// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu.run(f, n, …, group: size)` of an unsafe kernel in the interpreter
//! (spec 15.9). The groups run one after another. Each number of a group
//! has a frame of its own, kept while the others run: the kernel's body
//! runs as stretches between its barriers, each stretch for every number
//! in order before the next starts. A loop with a barrier in it runs as
//! the group's first number counts it, its body's stretches likewise.
//! The kernel's `inout` lists and the group's memory are handed from
//! frame to frame, so the numbers change one copy of each.

use crate::interp::{Frame, Interp};
use crate::value::{Field, Flow, Value};
use kavach_ast::*;
use kavach_checker::{Prim, Ty};
use kavach_resolver::DefId;
use std::rc::Rc;

/// A group while it runs: each number's frame, and the values its
/// numbers hand from one to the next.
struct Group<'a> {
    frames: Vec<Option<Frame<'a>>>,
    shared: Vec<(DefId, Value<'a>)>,
}

/// Whether `e` is the call `gpu.<name>(…)`; the checker made sure `gpu`
/// is `std.gpu` in an unsafe kernel.
fn is_call(e: &Expr, name: &str) -> bool {
    matches!(&e.kind, ExprKind::Call { callee, .. } if matches!(&callee.kind, ExprKind::Field { base, name: n, .. } if n.name == name && matches!(&base.kind, ExprKind::Name(m) if m.name == "gpu")))
}

/// Whether statement `s` is `gpu.barrier()`, or a loop with one in it.
fn has_barrier(s: &Stmt) -> bool {
    match &s.kind {
        StmtKind::Expr(e) => is_call(e, "barrier"),
        StmtKind::For { body, .. } | StmtKind::While { body, .. } => {
            body.stmts.iter().any(has_barrier)
        }
        _ => false,
    }
}

impl<'a> Interp<'a> {
    /// Runs unsafe kernel `f` for `n` numbers in groups of `size`, over
    /// `values`: its arguments by parameter name, its item's number first.
    /// Its `inout` lists in `values` come back as the run left them.
    pub(crate) fn run_groups(
        &mut self,
        f: &'a FnDecl,
        values: &mut [(&'a str, Value<'a>)],
        (n, size): (i128, Value<'a>),
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let size = match size {
            Value::Int(s, _) if (1..=256).contains(&s) && n % s == 0 => s,
            _ => return Err(self.panic(kavach_runtime_core::GPU_RUN_GROUPS, span)),
        };
        let params: Vec<&'a Param> = f.params.iter().filter(|p| p.name.name != "self").collect();
        let (Some(body), Some(first), Some(group)) = (&f.body, params.first(), params.get(1))
        else {
            return Ok(());
        };
        let def_of = |p: &Param| self.decl.get(&p.name.span.start).copied();
        // Each `inout` list, out of `values` while the run has it.
        let mut lists = Vec::new();
        let mut shared: Vec<(DefId, Value<'a>)> = Vec::new();
        for (k, (name, v)) in values.iter_mut().enumerate() {
            if let Some(p) = params.iter().find(|p| p.name.name == *name && p.is_inout)
                && let Some(d) = def_of(p)
            {
                lists.push(k);
                shared.push((d, std::mem::replace(v, Value::Unit)));
            }
        }
        for g in 0..n / size {
            let held = shared.len();
            shared.extend(self.group_memories(body));
            let mut frames = Vec::new();
            for m in 0..size {
                let mut given = vec![
                    (
                        Some(first.name.name.as_str()),
                        Value::Int(g * size + m, Prim::Int32),
                    ),
                    (Some(group.name.name.as_str()), self.group_value(m, size)),
                ];
                given.extend((values.iter().skip(1)).map(|(name, v)| (Some(*name), v.clone())));
                let scopes = self.enter_call(f, None, None);
                let bound = self.bind_params(f, given, span);
                frames.push(self.frames.pop());
                self.fs_scopes.truncate(scopes);
                bound?;
            }
            let mut group = Group { frames, shared };
            self.group_seq(&body.stmts, &mut group)?;
            shared = group.shared;
            shared.truncate(held);
        }
        for (k, (_, v)) in lists.into_iter().zip(shared) {
            values[k].1 = v;
        }
        Ok(())
    }

    /// The group memory a group starts with: each `let` of it at the top of
    /// `body`, all zeros.
    fn group_memories(&self, body: &'a Block) -> Vec<(DefId, Value<'a>)> {
        let mut made = Vec::new();
        for s in &body.stmts {
            if let StmtKind::Let { pattern, value, .. } = &s.kind
                && is_call(value, "group_memory")
                && let PatternKind::Binding(id) = &pattern.kind
                && let Some(&d) = self.decl.get(&id.span.start)
                && let ExprKind::Call { args, .. } = &value.kind
            {
                made.push((d, self.group_memory(value, args)));
            }
        }
        made
    }

    /// `gpu.group_memory<T>(n)`: a list of `n` zeros of `T`.
    pub(crate) fn group_memory(&self, e: &Expr, args: &[Arg]) -> Value<'a> {
        let n = match args.first().map(|a| &a.value.kind) {
            Some(ExprKind::Int(n)) => usize::try_from(*n).unwrap_or(0),
            _ => 0,
        };
        let item = match self.c.expr_types.get(&(e.span.start, e.span.end)) {
            Some(Ty::List(item)) => self.zero(item),
            _ => Value::Unit,
        };
        Value::List(Rc::new(vec![item; n].into()))
    }

    /// The zero of `t`: a number, `false`, or a record or tuple of them.
    fn zero(&self, t: &Ty) -> Value<'a> {
        match t {
            Ty::Prim(Prim::Float32) => Value::Float32(0.0),
            Ty::Prim(Prim::Bool) => Value::Bool(false),
            Ty::Prim(p) => Value::Int(0, *p),
            Ty::Tuple(ts) => Value::Tuple(ts.iter().map(|t| self.zero(t)).collect()),
            Ty::Adt(def, _) => {
                let Some(TypeBody::Record(r)) = self.records.get(def).map(|d| &d.body) else {
                    return Value::Unit;
                };
                let fields = (r.fields.iter())
                    .map(|f| {
                        let t = self.c.field_types.get(&(*def, f.name.name.clone()));
                        let value = t.map_or(Value::Unit, |t| self.zero(t));
                        Field {
                            name: Rc::from(f.name.name.as_str()),
                            value,
                            secret: false,
                        }
                    })
                    .collect();
                let name = Rc::from(self.c.resolution.defs[*def].name.as_str());
                Value::Record {
                    def: *def,
                    name,
                    fields,
                    args: None,
                    life: None,
                }
            }
            _ => Value::Unit,
        }
    }

    /// The `Group` number `local` of a group of `size` is given.
    fn group_value(&self, local: i128, size: i128) -> Value<'a> {
        let def = self
            .c
            .resolution
            .builtin_type("std.gpu", "Group")
            .unwrap_or_default();
        let field = |name: &str, v| Field {
            name: Rc::from(name),
            value: Value::Int(v, Prim::Int32),
            secret: false,
        };
        let fields = vec![field("local", local), field("size", size)];
        Value::Record {
            def,
            name: Rc::from("Group"),
            fields,
            args: None,
            life: None,
        }
    }

    /// `stmts` for the whole group: each stretch between barriers for each
    /// number in turn; a loop with a barrier in it as its first number
    /// counts it.
    fn group_seq(&mut self, stmts: &'a [Stmt], g: &mut Group<'a>) -> Result<(), Flow<'a>> {
        let mut stretch: Vec<&'a Stmt> = Vec::new();
        for s in stmts {
            let memory =
                matches!(&s.kind, StmtKind::Let { value, .. } if is_call(value, "group_memory"));
            if !memory && !has_barrier(s) {
                stretch.push(s);
                continue;
            }
            self.group_stretch(&stretch, g)?;
            stretch.clear();
            match &s.kind {
                StmtKind::For {
                    pattern,
                    iter,
                    body,
                    ..
                } => self.group_for(pattern, iter, body, g)?,
                StmtKind::While { cond, body, .. } => {
                    while let Value::Bool(true) = self.in_member(g, 0, |i| i.eval(cond))? {
                        self.group_seq(&body.stmts, g)?;
                    }
                }
                _ => {}
            }
        }
        self.group_stretch(&stretch, g)
    }

    /// `for pattern in a..b` with a barrier in its body.
    fn group_for(
        &mut self,
        pattern: &'a Pattern,
        iter: &'a Expr,
        body: &'a Block,
        g: &mut Group<'a>,
    ) -> Result<(), Flow<'a>> {
        let ExprKind::Binary(op @ (BinaryOp::Range | BinaryOp::RangeInclusive), l, r) = &iter.kind
        else {
            return Ok(());
        };
        let ends = self.in_member(g, 0, |i| Ok(Value::Tuple(vec![i.eval(l)?, i.eval(r)?])))?;
        let Value::Tuple(ends) = ends else {
            return Ok(());
        };
        let (Value::Int(a, prim), Value::Int(b, _)) = (&ends[0], &ends[1]) else {
            return Ok(());
        };
        let end = if *op == BinaryOp::RangeInclusive {
            *b + 1
        } else {
            *b
        };
        let def = match &pattern.kind {
            PatternKind::Binding(id) => self.decl.get(&id.span.start).copied(),
            _ => None,
        };
        for v in *a..end {
            if let Some(d) = def {
                for m in 0..g.frames.len() {
                    self.in_member(g, m, |i| {
                        i.frame().vars.insert(d, Value::Int(v, *prim));
                        Ok(Value::Unit)
                    })?;
                }
            }
            self.group_seq(&body.stmts, g)?;
        }
        Ok(())
    }

    /// `stretch` run for each number of the group in turn.
    fn group_stretch(&mut self, stretch: &[&'a Stmt], g: &mut Group<'a>) -> Result<(), Flow<'a>> {
        if stretch.is_empty() {
            return Ok(());
        }
        for m in 0..g.frames.len() {
            self.in_member(g, m, |i| {
                for s in stretch {
                    i.stmt(s)?;
                }
                Ok(Value::Unit)
            })?;
        }
        Ok(())
    }

    /// `run` in the frame of number `m`, which holds the group's shared
    /// values while it runs.
    fn in_member(
        &mut self,
        g: &mut Group<'a>,
        m: usize,
        run: impl FnOnce(&mut Self) -> Result<Value<'a>, Flow<'a>>,
    ) -> Result<Value<'a>, Flow<'a>> {
        let Some(frame) = g.frames[m].take() else {
            return Ok(Value::Unit);
        };
        self.frames.push(frame);
        for (d, v) in &mut g.shared {
            let v = std::mem::replace(v, Value::Unit);
            self.frame().vars.insert(*d, v);
        }
        let result = run(self);
        for (d, v) in &mut g.shared {
            *v = self.frame().vars.remove(d).unwrap_or(Value::Unit);
        }
        g.frames[m] = self.frames.pop();
        result
    }
}
