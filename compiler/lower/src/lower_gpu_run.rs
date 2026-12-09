// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu kernel fn`s in native code (spec 15.7). `gpu.run(f, n, …)` is a
//! loop on the CPU, which calls the kernel once for each number from 0 to
//! `n - 1`, in order, as it runs with no GPU. Each argument is worked out
//! once; an `inout` list goes from call to call in a local, handed over
//! each time so it changes in place, and back to its place at the end. A
//! kernel's list keys and lengths are `Int32`s.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Local, Stmt, Type};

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
        // The other arguments, each in a local, by its parameter's place;
        // an `inout` list a variable holds leaves it for the run.
        let mut given: Vec<Option<(Local, &'a ast::Expr)>> = vec![None; params.len()];
        for (k, a) in args.iter().skip(2).enumerate() {
            let at = match &a.name {
                Some(name) => params.iter().position(|p| p.name.name == name.name),
                None => Some(k + 1),
            };
            let Some(at) = at.filter(|at| *at < params.len()) else {
                continue;
            };
            let mut v = self.expr(&a.value)?;
            if params[at].is_inout
                && let K::Local(l) = v.kind
                && v.ty.is_ref()
            {
                v.kind = K::Move(l);
            }
            let l = self.new_local(v.ty);
            stmts.push(Stmt::Let(l, v));
            given[at] = Some((l, &a.value));
        }
        let i = self.new_local(Type::I64);
        let number = K::Convert(Box::new(self.local_expr(i, line)), false);
        let mut values = vec![self.at(number, Type::I32, line)];
        let mut inout = Vec::new();
        for (p, g) in params.iter().zip(&given).skip(1) {
            let Some((l, arg)) = *g else {
                return Err(
                    self.unsupported("a `gpu.run` without each of its kernel's arguments", span)
                );
            };
            let kind = match p.is_inout {
                true => K::Move(l),
                false => K::Local(l),
            };
            values.push(self.at(kind, self.locals[l as usize], line));
            if p.is_inout {
                inout.push((l, arg));
            }
        }
        let types: Vec<Type> = (inout.iter())
            .map(|(l, _)| self.locals[*l as usize])
            .collect();
        let mut body = Vec::new();
        if types.is_empty() {
            body.push(Stmt::Expr(self.at(K::Call(fid, values), Type::Unit, line)));
        } else {
            // Each `inout` list as the call left it, for the next number.
            let tuple = self.inout_tuple(Type::Unit, &types, false);
            let held = self.new_local(tuple);
            body.push(Stmt::Let(held, self.at(K::Call(fid, values), tuple, line)));
            let (_, parts) = self.inout_parts(held, tuple, Type::Unit, &types, line);
            for ((l, _), part) in inout.iter().zip(parts) {
                let kind = K::Assign(*l, Box::new(part));
                body.push(Stmt::Expr(self.at(kind, Type::Unit, line)));
            }
        }
        stmts.push(Stmt::ForRange {
            var: i,
            start: int(0),
            end: self.local_expr(count, line),
            inclusive: false,
            body: Block {
                stmts: body,
                value: None,
            },
        });
        for (l, arg) in inout {
            let back = self.local_expr(l, line);
            stmts.push(self.assign_inout(arg, back)?);
        }
        let all = K::Block(Block { stmts, value: None });
        Ok(self.at(all, Type::Unit, line))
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
