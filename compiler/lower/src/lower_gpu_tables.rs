// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Grouping and tables on the GPU (spec 15.5, decision 0240): a table's
//! `filter`, which is its rows' `filter` with the table made again, and
//! the GPU's try at a sum per key (`grouped_sums.rs`), which gives the
//! dict, or `none` for the CPU's loop.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// Where a `std.table` table of type `t` keeps its rows: its field
    /// `kept` (`stdlib/table/table.kav`), and that field's type.
    pub(crate) fn table_rows(&self, t: Type) -> Option<(u32, Type)> {
        let Some(Shape::Record { fields, .. }) = self.shapes.shape(t) else {
            return None;
        };
        let at = fields.iter().position(|f| f.name == "kept")?;
        let rows = fields[at].ty;
        matches!(self.shapes.shape(rows), Some(Shape::List(_))).then_some((at as u32, rows))
    }

    /// `table.filter(f)` that may run on the GPU: the table, with its rows
    /// those of `rows.filter(f)` (spec 15.5).
    pub(crate) fn gpu_table_filter(
        &mut self,
        table: ir::Expr,
        f: &'a ast::Expr,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let Some((at, rows_ty)) = self.table_rows(table.ty) else {
            return Err(self.unsupported("`filter` of this table", span));
        };
        let held = self.new_local(table.ty);
        let rows = self.at(
            K::GetField(Box::new(self.local_expr(held, line)), at),
            rows_ty,
            line,
        );
        let kept = self.gpu_list_op(RtOp::GpuFilter, "filter", rows, f, rows_ty, span)?;
        let made = K::SetField(Box::new(self.local_expr(held, line)), at, Box::new(kept));
        Ok(self.at(
            K::Block(Block {
                stmts: vec![Stmt::Let(held, table)],
                value: Some(Box::new(self.at(made, ty, line))),
            }),
            ty,
            line,
        ))
    }

    /// Whether the sum per key at `span`, with keys of `key` and sums of
    /// `sum`, may run on the GPU (spec 15.5): the checker chose it, and
    /// the types are those the GPU's table holds.
    pub(crate) fn gpu_group_sum_fits(&self, span: ast::Span, key: Type, sum: Type) -> bool {
        self.c.gpu_maps.contains(&(span.start, span.end))
            && matches!(key, Type::I32 | Type::U32 | Type::Bool)
            && matches!(sum, Type::I32 | Type::U32 | Type::F32)
    }

    /// The sum per key on the GPU, `key` and `value` its lambdas, with
    /// `list` the held rows and `cpu` the CPU's loop over them: the
    /// GPU's dict when it gives one, else the CPU's.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn gpu_group_sum(
        &mut self,
        hold: Stmt,
        list: ir::Expr,
        key: &'a ast::Expr,
        value: &'a ast::Expr,
        cpu: ir::Expr,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let (k, v) = (self.gpu_closure(key)?, self.gpu_closure(value)?);
        if !matches!(k.kind, K::Closure { .. }) || !matches!(v.kind, K::Closure { .. }) {
            return Ok(self.at(
                K::Block(Block {
                    stmts: vec![hold],
                    value: Some(Box::new(cpu)),
                }),
                ty,
                line,
            ));
        }
        let maybe = self.shapes_intern(Shape::Optional(ty));
        let got = self.new_local(maybe);
        // Both closures, as a pair: the kernel calls each on the item.
        let pair_ty = self.shapes_intern(Shape::Tuple(vec![k.ty, v.ty]));
        let pair = self.at(K::Tuple(vec![k, v]), pair_ty, line);
        let device = Some(self.kernel_device_line(key))
            .filter(|d| !d.is_empty())
            .unwrap_or_else(|| self.kernel_device_line(value));
        let str_ty = self.str_type();
        let text = self.at(K::Str(device), str_ty, line);
        let gpu = self.at(
            K::Rt(RtOp::GpuGroupSum, vec![list, pair, text]),
            maybe,
            line,
        );
        let on_gpu = self.at(
            K::IsSome(Box::new(self.local_expr(got, line))),
            Type::Bool,
            line,
        );
        let taken = self.at(K::Unwrap(Box::new(self.local_expr(got, line))), ty, line);
        let value_of = |e: ir::Expr| Block {
            stmts: Vec::new(),
            value: Some(Box::new(e)),
        };
        let choose = self.at(
            K::If(Box::new(on_gpu), value_of(taken), value_of(cpu)),
            ty,
            line,
        );
        Ok(self.at(
            K::Block(Block {
                stmts: vec![hold, Stmt::Let(got, gpu)],
                value: Some(Box::new(choose)),
            }),
            ty,
            line,
        ))
    }
}
