// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The order things are worked out in (spec 3.10): left to right, as
//! written. Arguments named out of their parameters' order, and record
//! fields written out of their declared order, are worked out as written
//! into locals first; a place's keys are worked out once.

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, ExprKind};
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Stmt, Type};
use kavach_kir::walk::any_expr;

/// The keys of a place worked out into locals: each key's span, and
/// the local that holds it.
pub(crate) type HeldKeys = Vec<((u32, u32), kavach_kir::ir::Local)>;

/// Whether working out `e` could be seen: it calls something, runs a
/// runtime operation, fails or panics. Reading locals and arithmetic
/// can't be.
pub(crate) fn may_act(e: &ir::Expr) -> bool {
    any_expr(e, &mut |x| {
        matches!(
            x.kind,
            K::Call(..)
                | K::CallValue(..)
                | K::Rt(..)
                | K::Panic(_)
                | K::Fail(_)
                | K::Assign(..)
                | K::Block(_)
                | K::If(..)
                | K::Fallback(..)
        )
    })
}

/// Whether setting place `e` reads an item on the way: `rows[k].n` and
/// `grid[r][c]` do. `xs[k]` doesn't, and its value stays in the write,
/// where the passes look for it (a loop `on cores`, `kavach-passes`).
fn reads_item(e: &ast::Expr) -> bool {
    match &e.kind {
        ExprKind::Index { base, .. } => has_key(base),
        _ => has_key(e),
    }
}

/// Whether place `e` is inside an item: `rows[k].n`, not `point.x`.
pub(crate) fn has_key(mut e: &ast::Expr) -> bool {
    while let ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } = &e.kind {
        e = base;
    }
    matches!(e.kind, ExprKind::Index { .. })
}

/// The `k` of `#k`, or the key itself.
fn from_end(key: &ast::Expr) -> &ast::Expr {
    match &key.kind {
        ExprKind::FromEnd(k) => k,
        _ => key,
    }
}

/// The record that the fields in `e` are set on.
fn changed_base(e: &mut ir::Expr) -> &mut ir::Expr {
    if !matches!(e.kind, K::SetField(..)) {
        return e;
    }
    let K::SetField(inner, ..) = &mut e.kind else {
        unreachable!("just checked");
    };
    changed_base(inner)
}

/// The variables working out `e` sets: a call given one as `inout` does.
pub(crate) fn sets(e: &ir::Expr) -> Vec<Local> {
    let mut set = Vec::new();
    any_expr(e, &mut |x| {
        if let K::Assign(l, _) = &x.kind {
            set.push(*l);
        }
        false
    });
    set
}

/// Whether working out `e` reads one of the locals `set`.
pub(crate) fn reads(e: &ir::Expr, set: &[Local]) -> bool {
    any_expr(
        e,
        &mut |x| matches!(&x.kind, K::Local(l) | K::Move(l) if set.contains(l)),
    )
}

impl<'a> Lowerer<'a> {
    /// `values`, in the order they are used: `written[i]` is where value
    /// `i` was written among the call's arguments, `None` for a default,
    /// worked out after every written one, and `acts[i]` whether working
    /// it out could be seen (`may_act`). When the order used could be
    /// seen to differ from the order written, the written values are
    /// worked out first, as written, into locals that the values read.
    pub(crate) fn in_written_order(
        &mut self,
        values: &mut [ir::Expr],
        written: &[Option<usize>],
        acts: &[bool],
    ) {
        let n = values.len().min(written.len()).min(acts.len());
        let swapped = |i: usize, j: usize| match (written[i], written[j]) {
            (Some(a), Some(b)) => a > b,
            (None, Some(_)) => true,
            _ => false,
        };
        // One sets a variable that the other reads: `f(b: next(n), a: n)`.
        let changes = |i: usize, j: usize| {
            acts[i] && reads(&values[j], &sets(&values[i]))
                || acts[j] && reads(&values[i], &sets(&values[j]))
        };
        let seen = |i: usize, j: usize| acts[i] && acts[j] || changes(i, j);
        let reorder = (0..n).any(|j| (0..j).any(|i| swapped(i, j) && seen(i, j)));
        if !reorder {
            return;
        }
        let mut order: Vec<usize> = (0..n).filter(|&i| written[i].is_some()).collect();
        order.sort_by_key(|&i| written[i]);
        let mut stmts = Vec::new();
        for i in order {
            let line = values[i].line;
            let local = self.new_local(values[i].ty);
            let read = self.local_expr(local, line);
            stmts.push(Stmt::Let(local, std::mem::replace(&mut values[i], read)));
        }
        // The locals are set before the first value is read.
        let first = &mut values[0];
        let (ty, line) = (first.ty, first.line);
        let value = std::mem::replace(
            first,
            ir::Expr {
                kind: K::None,
                ty,
                line,
            },
        );
        *first = ir::Expr {
            kind: K::Block(Block {
                stmts,
                value: Some(Box::new(value)),
            }),
            ty,
            line,
        };
    }

    /// Works out the keys of place `target` that could be seen working
    /// out (a call), once, as written, into locals, before the statement
    /// that changes the place: `xs[pick()] += 1` calls `pick` once. Gives
    /// the keys held; `release` lets go of them after the statement.
    pub(crate) fn hold_keys(
        &mut self,
        target: &'a ast::Expr,
        out: &mut Vec<Stmt>,
    ) -> Lowered<Vec<(u32, u32)>> {
        self.hold_some_keys(target, out, |key, _| !key.is_plain())
    }

    /// The keys of place `target` that `hold` says must be worked out
    /// here, given each and its value; the others are read with the place.
    fn hold_some_keys(
        &mut self,
        target: &'a ast::Expr,
        out: &mut Vec<Stmt>,
        hold: impl Fn(&ast::Expr, &ir::Expr) -> bool,
    ) -> Lowered<Vec<(u32, u32)>> {
        let mut keys = Vec::new();
        let mut root = target;
        loop {
            match &root.kind {
                ExprKind::Field { base, .. } | ExprKind::TupleField { base, .. } => root = base,
                ExprKind::Index { base, index } => {
                    match &index.kind {
                        // `xs[#k]` and `xs[a:b:step]` (spec 2.19).
                        ExprKind::Part { start, end, step } => {
                            let ends = [step, end, start].into_iter().flatten();
                            keys.extend(ends.map(|x| from_end(x)));
                        }
                        _ => keys.push(from_end(index)),
                    }
                    root = base;
                }
                _ => break,
            }
        }
        let mut held = Vec::new();
        for key in keys.into_iter().rev() {
            let span = (key.span.start, key.span.end);
            if self.held_parts.contains_key(&span) {
                continue;
            }
            let value = self.expr(key)?;
            if !hold(key, &value) {
                continue;
            }
            let local = self.new_local(value.ty);
            out.push(Stmt::Let(local, value));
            self.held_parts.insert(span, (local, false));
            held.push(span);
        }
        Ok(held)
    }

    /// `hold_keys` of a place given to a call with `args`, or changed by
    /// it: a name among the keys is held too when another argument may
    /// change it, as in `rows[i].push(next(i))`.
    pub(crate) fn hold_keys_before(
        &mut self,
        place: &'a ast::Expr,
        args: &'a [ast::Arg],
        out: &mut Vec<Stmt>,
    ) -> Lowered<Vec<(u32, u32)>> {
        let others = (args.iter()).any(|a| !std::ptr::eq(&a.value, place) && !a.value.is_plain());
        self.hold_some_keys(place, out, |key, worked_out| {
            !key.is_plain()
                || others && any_expr(worked_out, &mut |x| matches!(x.kind, K::Local(_)))
        })
    }

    /// `p with { x: moved(p) }`: the old `p`, when a field's value changes
    /// it, kept before the values are worked out.
    pub(crate) fn base_first(&mut self, mut value: ir::Expr) -> ir::Expr {
        let mut set = Vec::new();
        let mut at = &value;
        while let K::SetField(inner, _, field) = &at.kind {
            set.extend(sets(field));
            at = inner;
        }
        if !reads(at, &set) {
            return value;
        }
        let base = changed_base(&mut value);
        let (ty, line) = (base.ty, base.line);
        let local = self.new_local(ty);
        let read = self.local_expr(local, line);
        let stmts = vec![Stmt::Let(local, std::mem::replace(base, read))];
        let (ty, line) = (value.ty, value.line);
        let kind = K::Block(Block {
            stmts,
            value: Some(Box::new(value)),
        });
        ir::Expr { kind, ty, line }
    }

    /// `xs.push(next(xs))`: the op `changed` on a place, with its other
    /// operands worked out first when they change the place.
    pub(crate) fn operands_first(
        &mut self,
        mut changed: ir::Expr,
        out: &mut Vec<Stmt>,
    ) -> ir::Expr {
        if let K::Rt(_, operands) = &mut changed.kind
            && let Some((place, rest)) = operands.split_first_mut()
            && let set = rest.iter().flat_map(sets).collect::<Vec<_>>()
            && reads(place, &set)
        {
            for x in rest {
                let local = self.new_local(x.ty);
                let read = self.local_expr(local, x.line);
                out.push(Stmt::Let(local, std::mem::replace(x, read)));
            }
        }
        changed
    }

    /// `target = value` and `target op= value`, with `target`'s keys held.
    pub(crate) fn assign_stmt(
        &mut self,
        target: &'a ast::Expr,
        op: ast::AssignOp,
        value: &'a ast::Expr,
        line: u32,
        span: ast::Span,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        // `m[k] += v` on a dict's entry of a program's own type (spec 2.2).
        let own = self.c.chain_ops.get(&(target.span.start, value.span.end));
        let own = own.cloned();
        // `s = match s { … }`: `s` lets go of its value (`match_expr`).
        if let (ast::AssignOp::Set, ExprKind::Name(id), ExprKind::Match { scrutinee, .. }) =
            (op, &target.kind, &value.kind)
            && kavach_checker::rebuilds_itself(id, value)
            && (self.c.expr_types.get(&scrutinee.type_key()))
                .is_some_and(|t| !self.may_hold_drop(t))
        {
            self.rebuilt = Some(scrutinee.span);
        }
        let value = self.expr(value)?;
        // `xs[i] = f(xs, i)` with `inout` parameters: the keys are what
        // they were before the call, and the place is changed after it.
        let set = sets(&value);
        let held = match set.is_empty() {
            true => Vec::new(),
            false => self.hold_some_keys(target, out, |_, key| reads(key, &set))?,
        };
        let done = match own {
            Some(m) => self.own_entry(target, (&m, value), line, out),
            None => self.assign_value(target, op, (value, &set), line, span, out),
        };
        self.release(held);
        done
    }

    /// `target op= value`, with every key that `value` may change held;
    /// `set` is the variables working `value` out sets.
    fn assign_value(
        &mut self,
        target: &'a ast::Expr,
        op: ast::AssignOp,
        (mut value, set): (ir::Expr, &[Local]),
        line: u32,
        span: ast::Span,
        out: &mut Vec<Stmt>,
    ) -> Lowered<()> {
        let changed = !set.is_empty() && self.expr(target).is_ok_and(|place| reads(&place, set));
        // `log += ["step"]`: pushes onto the variable, or onto a field's or
        // an item's list (spec 2.2); with `KAVACH_PASSES=-extend`, onto a
        // copy put back (spec 10.11), as when `value` changes the list.
        if op == ast::AssignOp::Add && !changed && self.passes.on("extend") {
            if let ExprKind::Name(id) = &target.kind
                && let Ok(local) = self.local(id)
                && self.is_list_type(self.locals[local as usize])
            {
                out.extend(self.list_extend(local, value, line)?);
                return Ok(());
            }
            match self.extend_in_place(target, value, line, out)? {
                Some(v) => value = v,
                None => return Ok(()),
            }
        }
        if let Some(bin) = op.binary() {
            value = self.compound(bin, target, value, line, span)?;
            value = self.appended_text(value, target.span)?;
        }
        // The place is read once the value is worked out.
        if !matches!(target.kind, ExprKind::Name(_)) {
            if changed {
                let local = self.new_local(value.ty);
                let read = self.local_expr(local, line);
                out.push(Stmt::Let(local, std::mem::replace(&mut value, read)));
            } else if op.binary().is_none() && reads_item(target) {
                self.value_first(&mut value, out);
            }
        }
        out.push(self.assign_path(target, value)?);
        Ok(())
    }

    /// `rows[9].n = say(1)`: the value, worked out before the place it
    /// goes to is read, which panics for a key out of range (spec 3.10).
    pub(crate) fn value_first(&mut self, value: &mut ir::Expr, out: &mut Vec<Stmt>) {
        let seen = any_expr(value, &mut |x| {
            matches!(x.kind, K::Index(..) | K::Binary(..)) || may_act(x)
        });
        if seen {
            let (ty, line) = (value.ty, value.line);
            let local = self.new_local(ty);
            let kind = K::Move(local);
            let read = ir::Expr { kind, ty, line };
            out.push(Stmt::Let(local, std::mem::replace(value, read)));
        }
    }

    /// Lets go of the keys `hold_keys` held.
    pub(crate) fn release(&mut self, held: Vec<(u32, u32)>) {
        for span in held {
            self.held_parts.remove(&span);
        }
    }

    /// Argument `a` of a call of `decl` with arguments `args`: an `inout`
    /// one through `inout_arg`, any other worked out as it is.
    pub(crate) fn arg_of(
        &mut self,
        decl: Option<&'a ast::FnDecl>,
        args: &'a [ast::Arg],
        a: &'a ast::Arg,
    ) -> Lowered<ir::Expr> {
        let positional = args.iter().filter(|b| b.name.is_none());
        let at = positional.take_while(|b| !std::ptr::eq(*b, a)).count();
        let inout = decl.and_then(|d| {
            let mut params = d.params.iter().filter(|p| p.name.name != "self");
            match &a.name {
                Some(n) => params.find(|p| p.name.name == n.name),
                None => params.nth(at),
            }
        });
        match inout.is_some_and(|p| p.is_inout) {
            true => self.inout_arg(&a.value, args),
            false => self.expr(&a.value),
        }
    }

    /// An `inout` argument (spec 3.9): its keys that could be seen working
    /// out (a call) are worked out once, here, with the call's other
    /// arguments, as written, and kept for the place its value goes back
    /// to (`assign_inout`): `bump(xs[pick()])` calls `pick` once (3.10).
    /// A name among them is too, when another of `args` may change it.
    pub(crate) fn inout_arg(
        &mut self,
        value: &'a ast::Expr,
        args: &'a [ast::Arg],
    ) -> Lowered<ir::Expr> {
        let mut stmts = Vec::new();
        let held = self.hold_keys_before(value, args, &mut stmts)?;
        if held.is_empty() {
            return self.expr(value);
        }
        let keys = (held.iter())
            .filter_map(|s| self.held_parts.get(s).map(|(l, _)| (*s, *l)))
            .collect();
        let read = self.expr(value);
        self.release(held);
        let read = read?;
        self.inout_keys
            .insert((value.span.start, value.span.end), keys);
        let (ty, line) = (read.ty, read.line);
        let value = Some(Box::new(read));
        let kind = K::Block(Block { stmts, value });
        Ok(ir::Expr { kind, ty, line })
    }

    /// Puts `value` into the place `inout` argument `target` names, with
    /// the keys `inout_arg` worked out for it, not worked out again.
    /// `self = value`, as an `inout self` method sets it or a call it
    /// makes gives it back: there, `self` is a variable (spec 2.5).
    pub(crate) fn assign_self(&mut self, value: ir::Expr, span: ast::Span) -> Lowered<Stmt> {
        let Some(local) = self.self_local else {
            return Err(self.unsupported("`self` here", span));
        };
        let line = value.line;
        let value = self.coerce(value, self.locals[local as usize])?;
        Ok(Stmt::Expr(ir::Expr {
            kind: K::Assign(local, Box::new(value)),
            ty: Type::Unit,
            line,
        }))
    }

    pub(crate) fn assign_inout(&mut self, target: &'a ast::Expr, value: ir::Expr) -> Lowered<Stmt> {
        let at = (target.span.start, target.span.end);
        let keys = self.inout_keys.remove(&at).unwrap_or_default();
        for (span, local) in &keys {
            self.held_parts.insert(*span, (*local, false));
        }
        let stmt = self.assign_path(target, value);
        self.release(keys.into_iter().map(|(span, _)| span).collect());
        stmt
    }
}
