// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Counts per key and first rows on the GPU (spec 15.5, decision 0241):
//! `count_by`, `unique` and `unique_by` of a list or a table, and
//! `group_by(key).map_values(g => g.len())` or `g.count(test)`. Each
//! tries the GPU first (`GpuGroupCount`, `GpuUnique`) and, when it gives
//! none, does the call on the CPU: the method itself, or one pass over
//! the rows for a count per key, so no groups are made.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `receiver.name(args)`, `call`, for `count_by`, `unique` or
    /// `unique_by` of a list or a table, giving `ty`: the GPU's result,
    /// or the list method's on the rows. A table's `unique` and
    /// `unique_by` give the table with those rows.
    pub(crate) fn gpu_keyed(
        &mut self,
        name: &str,
        receiver: ir::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        call: &'a ast::Expr,
    ) -> Lowered<ir::Expr> {
        let line = self.line(call.span);
        let Some(method) = self.list_method(name) else {
            return Err(self.unsupported(format!("`{name}` here"), call.span));
        };
        let op = match name {
            "count_by" => RtOp::GpuGroupCount,
            _ => RtOp::GpuUnique,
        };
        let Some((at, rows_ty)) = self.table_rows(receiver.ty) else {
            let held = self.new_local(receiver.ty);
            let hold = Stmt::Let(held, receiver);
            let cpu = self.collection_method_call(
                method,
                self.local_expr(held, line),
                args,
                ty,
                line,
                call,
            )?;
            return self.gpu_keyed_try(op, hold, held, args, cpu, ty, line);
        };
        // A table's rows are its field `kept` (`stdlib/table/table.kav`).
        let table = self.new_local(receiver.ty);
        let rows = self.at(
            K::GetField(Box::new(self.local_expr(table, line)), at),
            rows_ty,
            line,
        );
        let held = self.new_local(rows_ty);
        let hold = Stmt::Let(held, rows);
        let out_ty = if op == RtOp::GpuUnique { rows_ty } else { ty };
        let rows = self.local_expr(held, line);
        let cpu = self.collection_method_call(method, rows, args, out_ty, line, call)?;
        let mut found = self.gpu_keyed_try(op, hold, held, args, cpu, out_ty, line)?;
        if op == RtOp::GpuUnique {
            let made = K::SetField(Box::new(self.local_expr(table, line)), at, Box::new(found));
            found = self.at(made, ty, line);
        }
        Ok(self.at(
            K::Block(Block {
                stmts: vec![Stmt::Let(table, receiver)],
                value: Some(Box::new(found)),
            }),
            ty,
            line,
        ))
    }

    /// The GPU's try at `op` on the rows in `held`, with the key lambda
    /// in `args` (none for `unique()`), else `cpu`.
    #[allow(clippy::too_many_arguments)]
    fn gpu_keyed_try(
        &mut self,
        op: RtOp,
        hold: Stmt,
        held: ir::Local,
        args: &'a [ast::Arg],
        cpu: ir::Expr,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let (key, device) = match args.first() {
            Some(a) => (
                self.gpu_closure(&a.value)?,
                self.kernel_device_line(&a.value),
            ),
            None => (self.at(K::Int(0), Type::I64, line), String::new()),
        };
        if !matches!(key.kind, K::Closure { .. } | K::Int(_)) {
            return Ok(self.at(
                K::Block(Block {
                    stmts: vec![hold],
                    value: Some(Box::new(cpu)),
                }),
                ty,
                line,
            ));
        }
        let rows = self.local_expr(held, line);
        Ok(self.gpu_try(op, hold, vec![rows, key], device, cpu, (ty, ty), line))
    }

    /// `{ hold; op(args…, kernel) ?? cpu }`: the GPU's result when op
    /// gives one, else the CPU's. `device` is a `gpu(n) fn`'s line, which
    /// stays before the kernel (spec 15.6).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn gpu_try(
        &mut self,
        op: RtOp,
        hold: Stmt,
        mut args: Vec<ir::Expr>,
        device: String,
        cpu: ir::Expr,
        (gives, ty): (Type, Type),
        line: u32,
    ) -> ir::Expr {
        let maybe = self.shapes_intern(Shape::Optional(gives));
        let got = self.new_local(maybe);
        let str_ty = self.str_type();
        args.push(self.at(K::Str(device), str_ty, line));
        let gpu = self.at(K::Rt(op, args), maybe, line);
        let on_gpu = self.at(
            K::IsSome(Box::new(self.local_expr(got, line))),
            Type::Bool,
            line,
        );
        let taken = self.at(K::Unwrap(Box::new(self.local_expr(got, line))), gives, line);
        let taken = match gives == ty {
            true => taken,
            false => self.dict_added_as(taken, ty),
        };
        let value_of = |e: ir::Expr| Block {
            stmts: Vec::new(),
            value: Some(Box::new(e)),
        };
        let choose = self.at(
            K::If(Box::new(on_gpu), value_of(taken), value_of(cpu)),
            ty,
            line,
        );
        self.at(
            K::Block(Block {
                stmts: vec![hold, Stmt::Let(got, gpu)],
                value: Some(Box::new(choose)),
            }),
            ty,
            line,
        )
    }

    /// `e`, giving `ty`, as `items.group_by(key).map_values(g => g.len())`
    /// or `g.count(test)` that may run on the GPU; `None` otherwise.
    pub(crate) fn gpu_count_per_key(
        &mut self,
        e: &'a ast::Expr,
        ty: Type,
    ) -> Option<Lowered<ir::Expr>> {
        if !self.c.gpu_maps.contains(&(e.span.start, e.span.end)) {
            return None;
        }
        let parts = kavach_checker::per_key(e, &self.c.expr_types, &self.c.resolution)?;
        let Some(Shape::Map(key_ty, Type::I64)) = self.shapes.shape(ty).cloned() else {
            return None;
        };
        (parts.reduce != "sum").then(|| self.count_per_key(&parts, ty, key_ty, e.span))
    }

    /// The count per key: the GPU's dict, or one pass over the rows that
    /// adds one for each row (that passes the test) to its key's count.
    fn count_per_key(
        &mut self,
        parts: &kavach_checker::PerKey<'a>,
        ty: Type,
        key_ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let mut list = self.expr(parts.items)?;
        if let Some((at, rows_ty)) = self.table_rows(list.ty) {
            list = self.at(K::GetField(Box::new(list), at), rows_ty, line);
        }
        let Some(Shape::List(item_ty)) = self.shapes.shape(list.ty).cloned() else {
            return Err(self.unsupported("`group_by` here", span));
        };
        let list_ty = list.ty;
        let held = self.new_local(list_ty);
        let hold = Stmt::Let(held, list);
        let (src, out) = (self.new_local(list_ty), self.new_local(ty));
        let (item, index, k) = (
            self.new_local(item_ty),
            self.new_local(Type::I64),
            self.new_local(key_ty),
        );
        let item_value = self.local_expr(item, line);
        let key = self.inline_lambda(parts.key, vec![item_value.clone()], line)?;
        let one = self.at(K::Int(1), Type::I64, line);
        let add = match parts.value {
            Some(test) => {
                let passes = self.inline_lambda(test, vec![item_value], line)?;
                let value_of = |e: ir::Expr| Block {
                    stmts: Vec::new(),
                    value: Some(Box::new(e)),
                };
                let zero = self.at(K::Int(0), Type::I64, line);
                let chosen = K::If(Box::new(passes), value_of(one), value_of(zero));
                self.at(chosen, Type::I64, line)
            }
            None => one,
        };
        let before = vec![
            self.local_expr(out, line),
            self.local_expr(k, line),
            self.at(K::Int(0), Type::I64, line),
        ];
        let before = self.at(K::Rt(RtOp::MapGetOr, before), Type::I64, line);
        let sum = self.at(
            K::Binary(BinOp::Add, Box::new(before), Box::new(add)),
            Type::I64,
            line,
        );
        let put = vec![self.local_expr(out, line), self.local_expr(k, line), sum];
        let put = self.at(K::Rt(RtOp::MapInsert, put), ty, line);
        let body = vec![
            Stmt::Let(k, key),
            Stmt::Expr(self.at(K::Assign(out, Box::new(put)), Type::Unit, line)),
        ];
        let cpu = Block {
            stmts: vec![
                Stmt::Let(src, self.local_expr(held, line)),
                Stmt::Let(out, self.at(K::Map(Vec::new()), ty, line)),
                Stmt::ForEach {
                    var: item,
                    index,
                    list: src,
                    body: Block {
                        stmts: body,
                        value: None,
                    },
                },
            ],
            value: Some(Box::new(self.local_expr(out, line))),
        };
        let cpu = self.at(K::Block(cpu), ty, line);
        // The key's closure, and the test's with it as a pair.
        let key = self.gpu_closure(parts.key)?;
        let closures = match parts.value {
            Some(test) => {
                let test = self.gpu_closure(test)?;
                let pair_ty = self.shapes_intern(Shape::Tuple(vec![key.ty, test.ty]));
                let both = [&key, &test]
                    .iter()
                    .all(|c| matches!(c.kind, K::Closure { .. }));
                both.then(|| self.at(K::Tuple(vec![key, test]), pair_ty, line))
            }
            None => matches!(key.kind, K::Closure { .. }).then_some(key),
        };
        let Some(closures) = closures else {
            return Ok(self.at(
                K::Block(Block {
                    stmts: vec![hold],
                    value: Some(Box::new(cpu)),
                }),
                ty,
                line,
            ));
        };
        let device = Some(self.kernel_device_line(parts.key))
            .filter(|d| !d.is_empty())
            .or_else(|| parts.value.map(|v| self.kernel_device_line(v)))
            .unwrap_or_default();
        let rows = self.local_expr(held, line);
        let op = RtOp::GpuGroupCount;
        Ok(self.gpu_try(op, hold, vec![rows, closures], device, cpu, (ty, ty), line))
    }
}
