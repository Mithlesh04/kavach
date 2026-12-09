// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu kernel fn`s in native code (spec 15.7). `gpu.run(f, n, …)` asks
//! the runtime to run the kernel on the GPU (`GpuRun`, with the WGSL that
//! `compiler/backend/wgsl` writes for it); when it doesn't, a loop on the
//! CPU calls the kernel once for each number from 0 to `n - 1`, in order.
//! Each argument is worked out once. A list in a variable is given as it
//! is, so it stays the variable's on the GPU (`gpu_stay.rs`); any other
//! argument goes into a local, an `inout` list in a field leaving its
//! place for the run. On the CPU an `inout` list goes from call to call,
//! handed over each time so it changes in place, and back to its place at
//! the end. A kernel's list keys and lengths are `Int32`s. A texture it
//! stores into goes to the GPU as its number, among the values.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `gpu.run(f, n, …)`, which gives nothing.
    pub(crate) fn gpu_run(
        &mut self,
        args: &'a [ast::Arg],
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let def = match args.first().map(|a| &a.value.kind) {
            Some(ast::ExprKind::Name(id)) => self.c.resolution.uses.get(&id.span.start).copied(),
            _ => None,
        };
        let fid = def.and_then(|d| self.fn_ids.get(&d).copied());
        let (Some(fid), Some(n)) = (fid, args.get(1)) else {
            return Err(self.unsupported("this `gpu.run`", span));
        };
        let f = self.decl_of(fid);
        let params: Vec<&ast::Param> = (f.params.iter())
            .filter(|p| p.name.name != "self")
            .collect();
        let count = self.new_local(Type::I64);
        let n = self.expr(&n.value)?;
        let int = |v: i128| ir::Expr {
            kind: K::Int(v),
            ty: Type::I64,
            line,
        };
        let compare = |op, v| ir::Expr {
            kind: K::Binary(op, Box::new(self.local_expr(count, line)), Box::new(int(v))),
            ty: Type::Bool,
            line,
        };
        let fits = ir::Expr {
            kind: K::And(
                Box::new(compare(BinOp::Ge, 0)),
                Box::new(compare(BinOp::Le, i128::from(i32::MAX))),
            ),
            ty: Type::Bool,
            line,
        };
        let mut stmts = vec![
            Stmt::Let(count, n),
            Stmt::Check {
                cond: fits,
                message: kavach_runtime_core::GPU_RUN_COUNT.to_string(),
                line,
            },
        ];
        // An unsafe kernel's group, given by `group:` (spec 15.9).
        let group = self.run_group_size(f, args, count, &mut stmts, line)?;
        let skip = 1 + usize::from(group.is_some());
        // The other arguments by their parameters' places, each with
        // whether it was put in a local of its own.
        let mut given: Vec<Option<(Local, &'a ast::Expr, bool)>> = vec![None; params.len()];
        let mut k = skip;
        for a in args.iter().skip(2) {
            let at = match &a.name {
                Some(name) => params.iter().position(|p| p.name.name == name.name),
                None => Some(k),
            };
            k += usize::from(a.name.is_none());
            let Some(at) = at.filter(|at| *at < params.len()) else {
                continue;
            };
            let v = self.expr(&a.value)?;
            let list = matches!(self.shapes.shape(v.ty), Some(Shape::List(_)));
            if let (true, K::Local(l)) = (list, &v.kind) {
                given[at] = Some((*l, &a.value, false));
                continue;
            }
            let (ty, inout) = (v.ty, params[at].is_inout);
            let l = self.new_local(ty);
            stmts.push(Stmt::Let(l, v));
            // A list in a field leaves it for the run, so only the run holds
            // it; it is put back below.
            if inout && list && crate::lower_concat::simple_path(&a.value) {
                self.emptying = true;
                let emptied = self.assign_path(&a.value, self.at(K::Int(0), ty, line));
                self.emptying = false;
                stmts.push(emptied?);
            }
            given[at] = Some((l, &a.value, true));
        }
        // On the GPU: the kernel's address (which keeps it as written),
        // the count and the values; then the lists.
        let address = self.at(
            K::Closure {
                func: fid,
                env: Type::Unit,
                captures: Vec::new(),
            },
            Type::I64,
            line,
        );
        let mut values = vec![address, self.local_expr(count, line)];
        values.extend(group.map(|g| self.local_expr(g, line)));
        let mut lists = Vec::new();
        let i = self.new_local(Type::I64);
        let number = K::Convert(Box::new(self.local_expr(i, line)), false);
        let mut call = vec![self.at(number, Type::I32, line)];
        let mut inout = Vec::new();
        for (p, g) in params.iter().zip(&given).skip(skip) {
            let Some((l, arg, own)) = *g else {
                return Err(
                    self.unsupported("a `gpu.run` without each of its kernel's arguments", span)
                );
            };
            let ty = self.locals[l as usize];
            match self.shapes.shape(ty) {
                Some(Shape::List(_)) => lists.push(self.local_expr(l, line)),
                Some(Shape::Record { name, .. }) if name == "Texture" => {
                    let (id, id_ty) = self.field_index(ty, "id", span)?;
                    let get = K::GetField(Box::new(self.local_expr(l, line)), id);
                    values.push(self.at(get, id_ty, line));
                }
                _ => values.push(self.local_expr(l, line)),
            }
            let kind = match p.is_inout {
                true => K::Move(l),
                false => K::Local(l),
            };
            call.push(self.at(kind, ty, line));
            if p.is_inout {
                inout.push((l, arg, own));
            }
        }
        let checked: Vec<Local> = (lists.iter())
            .filter_map(|e| match e.kind {
                K::Local(l) => Some(l),
                _ => None,
            })
            .collect();
        let tuple = |l: &mut Self, items: Vec<ir::Expr>| {
            let ty = l.shapes_intern(Shape::Tuple(items.iter().map(|e| e.ty).collect()));
            l.at(K::Tuple(items), ty, line)
        };
        let (values, lists) = (tuple(self, values), tuple(self, lists));
        let device = self.kernel_device_line(&args[0].value);
        let str_ty = self.str_type();
        let text = self.at(K::Str(device), str_ty, line);
        let ran = K::Rt(RtOp::GpuRun, vec![values, lists, text]);
        let ran = self.at(ran, Type::Bool, line);
        let mut cpu = match group {
            Some(size) => self.cpu_groups(fid, &params, call, &inout, (count, size), span)?,
            None => vec![self.cpu_run(fid, call, &inout, count, i, line)],
        };
        // With `KAVACH_GPU=check`, each list against the GPU's.
        for l in checked {
            let ty = self.locals[l as usize];
            let moved = self.at(K::Move(l), ty, line);
            let against = self.at(K::Rt(RtOp::GpuCheck, vec![moved]), ty, line);
            let kind = K::Assign(l, Box::new(against));
            cpu.push(Stmt::Expr(self.at(kind, Type::Unit, line)));
        }
        let cpu = Block {
            stmts: cpu,
            value: None,
        };
        let choose = K::If(Box::new(ran), Block::default(), cpu);
        stmts.push(Stmt::Expr(self.at(choose, Type::Unit, line)));
        for (l, arg, own) in inout {
            if own {
                let back = self.local_expr(l, line);
                stmts.push(self.assign_inout(arg, back)?);
            }
        }
        let all = K::Block(Block { stmts, value: None });
        Ok(self.at(all, Type::Unit, line))
    }

    /// The loop on the CPU: kernel `fid` called with `call` for each
    /// number `i` from 0 to `count - 1`, each of its `inout` lists as the
    /// call before left it.
    fn cpu_run(
        &mut self,
        fid: ir::FuncId,
        call: Vec<ir::Expr>,
        inout: &[(Local, &'a ast::Expr, bool)],
        count: Local,
        i: Local,
        line: u32,
    ) -> Stmt {
        let types: Vec<Type> = (inout.iter())
            .map(|(l, ..)| self.locals[*l as usize])
            .collect();
        let mut body = Vec::new();
        if types.is_empty() {
            body.push(Stmt::Expr(self.at(K::Call(fid, call), Type::Unit, line)));
        } else {
            let tuple = self.inout_tuple(Type::Unit, &types, false);
            let held = self.new_local(tuple);
            body.push(Stmt::Let(held, self.at(K::Call(fid, call), tuple, line)));
            let (_, parts) = self.inout_parts(held, tuple, Type::Unit, &types, line);
            for ((l, ..), part) in inout.iter().zip(parts) {
                let kind = K::Assign(*l, Box::new(part));
                body.push(Stmt::Expr(self.at(kind, Type::Unit, line)));
            }
        }
        Stmt::ForRange {
            var: i,
            start: self.at(K::Int(0), Type::I64, line),
            end: self.local_expr(count, line),
            inclusive: false,
            body: Block {
                stmts: body,
                value: None,
            },
        }
    }

    /// `gpu.atomic_add(xs[j], v)`, `atomic_min`, `atomic_max` and
    /// `gpu.compare_exchange(xs[j], expected, new)` in a kernel (spec
    /// 15.7). On the CPU, where a kernel's numbers run one after another,
    /// each reads the item, sets it and gives its old value; the value it
    /// sets is its own op's (`GpuAtomicAdd`, …), which the WGSL backend
    /// writes, with the set, as the GPU's atomic.
    pub(crate) fn gpu_atomic(
        &mut self,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let op = match name {
            "atomic_add" => RtOp::GpuAtomicAdd,
            "atomic_min" => RtOp::GpuAtomicMin,
            "atomic_max" => RtOp::GpuAtomicMax,
            _ => RtOp::GpuCompareExchange,
        };
        let Some(ast::ExprKind::Index { base, index }) = args.first().map(|a| &a.value.kind) else {
            return Err(self.unsupported("this atomic", span));
        };
        let list = self.expr(base)?;
        let item = match (self.shapes.shape(list.ty), &list.kind) {
            (Some(Shape::List(item)), K::Local(_)) => *item,
            _ => return Err(self.unsupported("this atomic", span)),
        };
        let K::Local(l) = list.kind else {
            return Err(self.unsupported("this atomic", span));
        };
        // The key as written, an `Int32` in a kernel, made an `Int` where
        // the list takes it (as `list_key` does), so the GPU reads it too.
        let key = self.expr(index)?;
        let k = self.new_local(key.ty);
        let mut stmts = vec![Stmt::Let(k, key)];
        let at = |l: &Self| {
            let k = l.local_expr(k, line);
            match k.ty {
                Type::I32 => l.at(K::Convert(Box::new(k), false), Type::I64, line),
                _ => k,
            }
        };
        let mut values = Vec::new();
        for a in &args[1..] {
            let v = self.expr(&a.value)?;
            let v = self.coerce(v, item)?;
            let x = self.new_local(item);
            stmts.push(Stmt::Let(x, v));
            values.push(x);
        }
        let old = self.new_local(item);
        let read = K::Index(Box::new(self.local_expr(l, line)), Box::new(at(self)));
        stmts.push(Stmt::Let(old, self.at(read, item, line)));
        let mut operands = vec![self.local_expr(old, line)];
        operands.extend(values.iter().map(|x| self.local_expr(*x, line)));
        let new = self.at(K::Rt(op, operands), item, line);
        let set = vec![self.local_expr(l, line), at(self), new];
        let set = self.at(K::Rt(RtOp::ListSet, set), list.ty, line);
        stmts.push(Stmt::Expr(self.at(
            K::Assign(l, Box::new(set)),
            Type::Unit,
            line,
        )));
        let value = match (op, values.first()) {
            (RtOp::GpuCompareExchange, Some(expected)) => {
                let same = K::Binary(
                    BinOp::Eq,
                    Box::new(self.local_expr(old, line)),
                    Box::new(self.local_expr(*expected, line)),
                );
                let same = self.at(same, Type::Bool, line);
                self.at(K::Tuple(vec![self.local_expr(old, line), same]), ty, line)
            }
            _ => self.local_expr(old, line),
        };
        let all = K::Block(Block {
            stmts,
            value: Some(Box::new(value)),
        });
        Ok(self.at(all, ty, line))
    }

    /// `gpu.subgroup_add(x)` and its kin in a kernel (spec 15.8): `x` and
    /// which call it is, for the runtime, where each number is a subgroup
    /// of one, and for the WGSL backend, which writes the GPU's own.
    pub(crate) fn gpu_subgroup(
        &mut self,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let which = RtOp::SUBGROUP_CALLS.iter().position(|c| *c == name);
        let (Some(which), Some(x)) = (which, args.first()) else {
            return Err(self.unsupported("this subgroup call", span));
        };
        let x = self.expr(&x.value)?;
        let x = self.coerce(x, ty)?;
        let which = self.at(K::Int(which as i128), Type::I64, line);
        Ok(self.at(K::Rt(RtOp::GpuSubgroup, vec![x, which]), ty, line))
    }

    /// A list's key, an `Int` or (in a kernel) an `Int32`, as the `Int`
    /// a list takes.
    pub(crate) fn list_key(&mut self, index: &'a ast::Expr) -> Lowered<ir::Expr> {
        let key = self.expr(index)?;
        Ok(match key.ty {
            Type::I32 => {
                let line = key.line;
                self.at(K::Convert(Box::new(key), false), Type::I64, line)
            }
            _ => key,
        })
    }

    /// A kernel's `xs.len()`, an `Int32` (spec 15.7); `None` for any other
    /// call.
    pub(crate) fn kernel_len(
        &mut self,
        base: &'a ast::Expr,
        name: &'a ast::Ident,
        args: &'a [ast::Arg],
        ty: Type,
        call: &'a ast::Expr,
    ) -> Option<Lowered<ir::Expr>> {
        let list = matches!(
            self.c.expr_types.get(&(base.span.start, base.span.end)),
            Some(kavach_checker::Ty::List(_))
        );
        if ty != Type::I32 || name.name != "len" || !args.is_empty() || !list {
            return None;
        }
        let line = self.line(call.span);
        Some(
            self.method_call(base, name, args, Type::I64, line, call)
                .map(|n| {
                    let line = n.line;
                    self.at(K::Convert(Box::new(n), true), Type::I32, line)
                }),
        )
    }
}
