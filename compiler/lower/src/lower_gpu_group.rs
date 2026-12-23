// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Unsafe kernels, run in groups (spec 15.9), in native code. On the GPU
//! `GpuRun` runs them as any kernel, with the group's size after the
//! count. On the CPU `GpuGroups` runs each number of a group as a
//! coroutine that gives way at each barrier: a member function, made
//! here, takes the kernel's arguments from the run (`GpuGroupTake`),
//! calls the kernel and gives its `inout` lists back (`GpuGroupGive`).
//! The kernel hands its `inout` lists and group memory back at each
//! barrier and takes them again after it, so the numbers of a group pass
//! one copy of each from one to the next. Each is a slot: the kernel's
//! arguments after its group, in order, then its group memory.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::Ty;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, FuncId, Local, Stmt, Type};
use kavach_resolver::DefId;

/// What an unsafe kernel's numbers hand on: its `inout` lists and group
/// memory, by definition, each with its slot; and each group memory's
/// call, by where it starts, with its slot and size.
pub(crate) struct GroupKernel {
    held: Vec<(DefId, i64)>,
    memories: Vec<(u32, i64)>,
}

/// Whether `e` is `gpu.group_memory<T>(n)`; the checker made sure `gpu`
/// is `std.gpu` (spec 15.9).
fn is_memory(e: &ast::Expr) -> bool {
    matches!(&e.kind, ast::ExprKind::Call { callee, .. } if matches!(&callee.kind, ast::ExprKind::Field { name, .. } if name.name == "group_memory"))
}

impl<'a> Lowerer<'a> {
    /// The slots of kernel `f`, when it is unsafe.
    pub(crate) fn start_group_kernel(&mut self, f: &'a ast::FnDecl) {
        self.group_kernel = None;
        if !f.is_unsafe {
            return;
        }
        let params: Vec<&ast::Param> = (f.params.iter())
            .filter(|p| p.name.name != "self")
            .collect();
        let mut held = Vec::new();
        for (k, p) in params.iter().enumerate().skip(2) {
            if let (true, Some(&d)) = (p.is_inout, self.decl.get(&p.name.span.start)) {
                held.push((d, k as i64 - 2));
            }
        }
        let mut memories = Vec::new();
        let first = params.len().saturating_sub(2) as i64;
        for s in f.body.iter().flat_map(|b| &b.stmts) {
            if let ast::StmtKind::Let { pattern, value, .. } = &s.kind
                && is_memory(value)
                && let ast::PatternKind::Binding(id) = &pattern.kind
                && let Some(&d) = self.decl.get(&id.span.start)
            {
                let slot = first + memories.len() as i64;
                memories.push((value.span.start, slot));
                held.push((d, slot));
            }
        }
        self.group_kernel = Some(GroupKernel { held, memories });
    }

    /// At the end of an unsafe kernel's body: its group memory given back
    /// to its group, for the next number.
    pub(crate) fn end_group_kernel(&mut self, body: &mut Block, line: u32) {
        let Some(g) = self.group_kernel.take() else {
            return;
        };
        let memory = |slot: i64| g.memories.iter().any(|(_, s)| *s == slot);
        for &(d, slot) in g.held.iter().filter(|(_, s)| memory(*s)) {
            if let Some(&l) = self.local_ids.get(&d) {
                body.stmts.push(self.give(slot, l, line));
            }
        }
    }

    /// `GpuGroupGive` of local `l` to `slot`.
    fn give(&self, slot: i64, l: Local, line: u32) -> Stmt {
        let ty = self.locals[l as usize];
        let v = self.at(K::Move(l), ty, line);
        let given = K::Rt(
            RtOp::GpuGroupGive,
            vec![self.at(K::Int(slot.into()), Type::I64, line), v],
        );
        Stmt::Expr(self.at(given, Type::Unit, line))
    }

    /// `GpuGroupTake` of `slot`, of type `ty`: read only (`keep`), or
    /// group memory of `n` items.
    fn take(&self, slot: i64, keep: bool, n: i128, ty: Type, line: u32) -> ir::Expr {
        let int = |v: i128| self.at(K::Int(v), Type::I64, line);
        let args = vec![int(slot.into()), int(i128::from(keep)), int(n)];
        self.at(K::Rt(RtOp::GpuGroupTake, args), ty, line)
    }

    /// `gpu.barrier()` and `gpu.group_memory<T>(n)` in an unsafe kernel.
    /// A barrier hands the kernel's `inout` lists and group memory made so
    /// far to its group, gives way, and takes them back (`GpuBarrier`,
    /// which the GPU's barrier is); group memory is taken from its group.
    pub(crate) fn group_call(
        &mut self,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let Some(g) = &self.group_kernel else {
            return Err(self.unsupported("this group call outside an unsafe kernel", span));
        };
        if name == "group_memory" {
            let slot = g.memories.iter().find(|(at, _)| *at == span.start);
            let n = match args.first().map(|a| &a.value.kind) {
                Some(ast::ExprKind::Int(n)) => i128::from(*n),
                _ => 0,
            };
            let Some(&(_, slot)) = slot.filter(|_| n > 0) else {
                return Err(self.unsupported("this group memory", span));
            };
            return Ok(self.take(slot, false, n, ty, line));
        }
        let held: Vec<(Local, i64)> = (g.held.iter())
            .filter_map(|(d, slot)| self.local_ids.get(d).map(|l| (*l, *slot)))
            .collect();
        let mut stmts: Vec<Stmt> = held.iter().map(|&(l, s)| self.give(s, l, line)).collect();
        stmts.push(Stmt::Expr(self.at(
            K::Rt(RtOp::GpuBarrier, Vec::new()),
            Type::Unit,
            line,
        )));
        for (l, slot) in held {
            let back = self.take(slot, false, 0, self.locals[l as usize], line);
            stmts.push(Stmt::Expr(self.at(
                K::Assign(l, Box::new(back)),
                Type::Unit,
                line,
            )));
        }
        let all = K::Block(Block { stmts, value: None });
        Ok(self.at(all, Type::Unit, line))
    }

    /// `group: size` of a `gpu.run` of kernel `f`, when it is unsafe: a
    /// local holding it, checked with `count` (spec 15.9).
    pub(crate) fn run_group_size(
        &mut self,
        f: &'a ast::FnDecl,
        args: &'a [ast::Arg],
        count: Local,
        stmts: &mut Vec<Stmt>,
        line: u32,
    ) -> Lowered<Option<Local>> {
        let given = args
            .iter()
            .skip(2)
            .find(|a| a.name.as_ref().is_some_and(|n| n.name == "group"));
        let (true, Some(a)) = (f.is_unsafe, given) else {
            return Ok(None);
        };
        let size = self.new_local(Type::I64);
        let v = self.expr(&a.value)?;
        stmts.push(Stmt::Let(size, v));
        let int = |l: &Self, v: i128| l.at(K::Int(v), Type::I64, line);
        let compare = |l: &Self, a: ir::Expr, op, b: ir::Expr| {
            l.at(K::Binary(op, Box::new(a), Box::new(b)), Type::Bool, line)
        };
        let and = |l: &Self, a: ir::Expr, b: ir::Expr| {
            l.at(K::And(Box::new(a), Box::new(b)), Type::Bool, line)
        };
        let s = |l: &Self| l.local_expr(size, line);
        let low = compare(self, s(self), BinOp::Ge, int(self, 1));
        let high = compare(self, s(self), BinOp::Le, int(self, 256));
        let rest = self.at(
            K::Binary(
                BinOp::Rem,
                Box::new(self.local_expr(count, line)),
                Box::new(s(self)),
            ),
            Type::I64,
            line,
        );
        let whole = compare(self, rest, BinOp::Eq, int(self, 0));
        let fits = and(self, low, high);
        let cond = and(self, fits, whole);
        let message = kavach_runtime_core::GPU_RUN_GROUPS.to_string();
        stmts.push(Stmt::Check {
            cond,
            message,
            line,
        });
        Ok(Some(size))
    }

    /// The CPU's run of unsafe kernel `fid` over `call`'s arguments (the
    /// number first), `count` numbers in groups of `size`: `GpuGroups`
    /// with the member function, each `inout` list put back after.
    pub(crate) fn cpu_groups(
        &mut self,
        fid: FuncId,
        params: &[&'a ast::Param],
        call: Vec<ir::Expr>,
        inout: &[(Local, &'a ast::Expr, bool)],
        (count, size): (Local, Local),
        span: ast::Span,
    ) -> Lowered<Vec<Stmt>> {
        let line = self.line(span);
        let given: Vec<ir::Expr> = call.into_iter().skip(1).collect();
        let types: Vec<Type> = given.iter().map(|e| e.ty).collect();
        let member = self.member_function(fid, params, &types, span)?;
        let address = K::Closure {
            func: member,
            env: Type::Unit,
            captures: Vec::new(),
        };
        let address = self.at(address, Type::I64, line);
        let counts = vec![self.local_expr(count, line), self.local_expr(size, line)];
        let counts_ty = self.shapes_intern(kavach_kir::Shape::Tuple(vec![Type::I64, Type::I64]));
        let counts = self.at(K::Tuple(counts), counts_ty, line);
        let tuple = self.shapes_intern(kavach_kir::Shape::Tuple(types.clone()));
        let given = self.at(K::Tuple(given), tuple, line);
        let held = self.new_local(tuple);
        let run = K::Rt(RtOp::GpuGroups, vec![address, counts, given]);
        let mut stmts = vec![Stmt::Let(held, self.at(run, tuple, line))];
        for (k, p) in params.iter().enumerate().skip(2) {
            if !p.is_inout {
                continue;
            }
            let local = self.inout_local(inout, params, k);
            let part = self.tuple_item(held, tuple, k - 2, types[k - 2], line);
            stmts.push(Stmt::Expr(self.at(
                K::Assign(local, Box::new(part)),
                Type::Unit,
                line,
            )));
        }
        Ok(stmts)
    }

    /// The local of the `k`th parameter's `inout` argument: `inout` holds
    /// them in the parameters' order.
    fn inout_local(
        &self,
        inout: &[(Local, &'a ast::Expr, bool)],
        params: &[&'a ast::Param],
        k: usize,
    ) -> Local {
        let before = params[..k].iter().skip(2).filter(|p| p.is_inout).count();
        inout[before].0
    }

    /// `fn(i, local, size) -> 0`: one number of a group, on its own
    /// coroutine. It takes the kernel's arguments of `types` from the run,
    /// calls kernel `fid` with its group and gives its `inout` lists back.
    fn member_function(
        &mut self,
        fid: FuncId,
        params: &[&'a ast::Param],
        types: &[Type],
        span: ast::Span,
    ) -> Lowered<FuncId> {
        let line = self.line(span);
        let Some(group) = self.c.resolution.std_type("Group") else {
            return Err(self.unsupported("a kernel's group without std.gpu", span));
        };
        let group = self.kir_type(&Ty::Adt(group, Vec::new()), span)?;
        let saved = self.save_function(Type::I64);
        let (i, local, size) = (
            self.new_local(Type::I64),
            self.new_local(Type::I64),
            self.new_local(Type::I64),
        );
        let int32 = |l: &Self, x: Local| {
            l.at(
                K::Convert(Box::new(l.local_expr(x, line)), false),
                Type::I32,
                line,
            )
        };
        let fields = vec![int32(self, local), int32(self, size)];
        let mut stmts = Vec::new();
        let mut values = vec![
            int32(self, i),
            self.at(K::Record { variant: 0, fields }, group, line),
        ];
        let mut outs = Vec::new();
        for (k, p) in params.iter().enumerate().skip(2) {
            let ty = types[k - 2];
            let a = self.new_local(ty);
            stmts.push(Stmt::Let(
                a,
                self.take(k as i64 - 2, !p.is_inout, 0, ty, line),
            ));
            values.push(self.at(K::Move(a), ty, line));
            if p.is_inout {
                outs.push((k as i64 - 2, ty));
            }
        }
        let outs_types: Vec<Type> = outs.iter().map(|(_, t)| *t).collect();
        let ret = match outs.is_empty() {
            true => Type::Unit,
            false => self.inout_tuple(Type::Unit, &outs_types, false),
        };
        let called = self.at(K::Call(fid, values), ret, line);
        if outs.is_empty() {
            stmts.push(Stmt::Expr(called));
        } else {
            let r = self.new_local(ret);
            stmts.push(Stmt::Let(r, called));
            let (_, parts) = self.inout_parts(r, ret, Type::Unit, &outs_types, line);
            for ((slot, _), part) in outs.iter().zip(parts) {
                let int = self.at(K::Int((*slot).into()), Type::I64, line);
                let given = K::Rt(RtOp::GpuGroupGive, vec![int, part]);
                stmts.push(Stmt::Expr(self.at(given, Type::Unit, line)));
            }
        }
        let body = Block {
            stmts,
            value: Some(Box::new(self.at(K::Int(0), Type::I64, line))),
        };
        let made = ir::Function {
            name: format!("{} member", self.decl_of(fid).name.name),
            params: vec![i, local, size],
            ret: Type::I64,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body,
            line,
            fails: false,
            external: None,
            variadic: false,
        };
        self.restore_function(saved);
        Ok(self.add_function(made))
    }
}
