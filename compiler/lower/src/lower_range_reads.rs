// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a range answers from its ends, with no list made (spec 2.2):
//! `(1..=12).contains(month)`, `r.len()`, `r.last()`. The interpreter's
//! twin is `compiler/interp/src/range_reads.rs`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Stmt, Type, UnOp};

/// A range's ends, held, and whether it is inclusive.
struct Ends {
    start: ir::Expr,
    end: ir::Expr,
    inclusive: ir::Expr,
}

impl<'a> Lowerer<'a> {
    /// `base.name(args)` of a range of numbers up to 64 bits, worked out
    /// from its ends; `None` for another receiver or method.
    pub(crate) fn range_read(
        &mut self,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Option<Lowered<ir::Expr>> {
        let known = match args {
            [] => matches!(name, "len" | "is_empty" | "first" | "last" | "min" | "max"),
            [_] => name == "contains",
            _ => false,
        };
        let written = matches!(
            base.kind,
            ast::ExprKind::Binary(ast::BinaryOp::Range | ast::BinaryOp::RangeInclusive, ..)
        );
        let held = self
            .c
            .range_lists
            .contains(&(base.span.start, base.span.end));
        if !known || !(written || held) || self.wide_bytes(base).is_some() {
            return None;
        }
        Some(self.range_answer(base, name, args, ty, line))
    }

    fn range_answer(
        &mut self,
        base: &'a ast::Expr,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let mut stmts = Vec::new();
        let ends = self.range_ends(base, &mut stmts, line)?;
        let item = ends.start.ty;
        let value = match (name, args) {
            ("contains", [x]) => {
                let x = self.expr(&x.value)?;
                let x = self.coerce(x, item)?;
                let held = self.new_local(item);
                stmts.push(Stmt::Let(held, x));
                let x = || self.local_expr(held, line);
                let from = self.two(BinOp::Ge, x(), ends.start.clone(), Type::Bool);
                let to = self.before_end(&ends, x());
                self.at(K::And(Box::new(from), Box::new(to)), Type::Bool, line)
            }
            ("is_empty", _) => {
                let any = self.before_end(&ends, ends.start.clone());
                self.at(K::Unary(UnOp::Not, Box::new(any)), Type::Bool, line)
            }
            ("len", _) => {
                let count = self.range_count(&ends, line);
                let none = block(self.at(K::Int(0), Type::I64, line));
                let any = self.before_end(&ends, ends.start.clone());
                self.at(K::If(Box::new(any), count, none), Type::I64, line)
            }
            _ => {
                let number = match name {
                    "first" | "min" => ends.start.clone(),
                    _ => self.last_number(&ends),
                };
                let some = block(self.at(K::Some(Box::new(number)), ty, line));
                let none = block(self.at(K::None, ty, line));
                let any = self.before_end(&ends, ends.start.clone());
                self.at(K::If(Box::new(any), some, none), ty, line)
            }
        };
        let answer = Block {
            stmts,
            value: Some(Box::new(value)),
        };
        Ok(self.at(K::Block(answer), ty, line))
    }

    /// The ends of `base`, a range written there or held in a value, each
    /// worked out once.
    fn range_ends(
        &mut self,
        base: &'a ast::Expr,
        stmts: &mut Vec<Stmt>,
        line: u32,
    ) -> Lowered<Ends> {
        let list = self.ty_of(base)?;
        let Some(ir::Shape::List(item)) = self.shapes.shape(list).cloned() else {
            return Err(self.unsupported("this range", base.span));
        };
        if let ast::ExprKind::Binary(op, lo, hi) = &base.kind {
            let (start, end) = (self.expr(lo)?, self.expr(hi)?);
            let (start, end) = (self.coerce(start, item)?, self.coerce(end, item)?);
            let mut hold = |me: &mut Self, e: ir::Expr| {
                let held = me.new_local(item);
                stmts.push(Stmt::Let(held, e));
                me.local_expr(held, line)
            };
            let inclusive = *op == ast::BinaryOp::RangeInclusive;
            return Ok(Ends {
                start: hold(self, start),
                end: hold(self, end),
                inclusive: self.at(K::Bool(inclusive), Type::Bool, line),
            });
        }
        let range_ty = self.range_type(item);
        let range = self.expr_as(base, range_ty)?;
        let held = self.new_local(range_ty);
        stmts.push(Stmt::Let(held, range));
        let part = |i, ty| {
            let whole = Box::new(self.local_expr(held, line));
            self.at(K::GetField(whole, i), ty, line)
        };
        Ok(Ends {
            start: part(0, item),
            end: part(1, item),
            inclusive: part(2, Type::Bool),
        })
    }

    fn two(&self, op: BinOp, a: ir::Expr, b: ir::Expr, ty: Type) -> ir::Expr {
        let line = a.line;
        self.at(K::Binary(op, Box::new(a), Box::new(b)), ty, line)
    }

    /// `if r.inclusive { with } else { without }`.
    fn by_end(&self, ends: &Ends, with: ir::Expr, without: ir::Expr) -> ir::Expr {
        let (ty, line) = (with.ty, with.line);
        match ends.inclusive.kind {
            K::Bool(true) => with,
            K::Bool(false) => without,
            _ => {
                let inclusive = Box::new(ends.inclusive.clone());
                self.at(K::If(inclusive, block(with), block(without)), ty, line)
            }
        }
    }

    /// Whether `x` is before the range's end: `x <= end` or `x < end`.
    fn before_end(&self, ends: &Ends, x: ir::Expr) -> ir::Expr {
        let with = self.two(BinOp::Le, x.clone(), ends.end.clone(), Type::Bool);
        let without = self.two(BinOp::Lt, x, ends.end.clone(), Type::Bool);
        self.by_end(ends, with, without)
    }

    /// The last number of a range that has one.
    fn last_number(&self, ends: &Ends) -> ir::Expr {
        let end = &ends.end;
        let one = self.at(K::Int(1), end.ty, end.line);
        let before = self.two(BinOp::Sub, end.clone(), one, end.ty);
        self.by_end(ends, end.clone(), before)
    }

    /// How many numbers a range that has one holds: the last less the
    /// first, taken as a `UInt64` with a wrapping subtract, and 1 more. A
    /// panic when an `Int` can't count them.
    fn range_count(&mut self, ends: &Ends, line: u32) -> Block {
        let convert = |me: &Self, e, ty| me.at(K::Convert(Box::new(e), false), ty, line);
        let last = convert(self, self.last_number(ends), Type::I64);
        let first = convert(self, ends.start.clone(), Type::I64);
        let gap = self.at(K::Rt(RtOp::WrappingSub, vec![last, first]), Type::I64, line);
        let held = self.new_local(Type::I64);
        let gap_read = || self.local_expr(held, line);
        let most = self.at(K::Int(i64::MAX.into()), Type::U64, line);
        let as_unsigned = convert(self, gap_read(), Type::U64);
        let check = Stmt::Check {
            cond: self.two(BinOp::Lt, as_unsigned, most, Type::Bool),
            message: "overflow: a range of more numbers than an `Int` counts".into(),
            line,
        };
        let one = self.at(K::Int(1), Type::I64, line);
        let count = self.two(BinOp::Add, gap_read(), one, Type::I64);
        Block {
            stmts: vec![Stmt::Let(held, gap), check],
            value: Some(Box::new(count)),
        }
    }
}

/// The block that is just `value`.
fn block(value: ir::Expr) -> Block {
    Block {
        stmts: Vec::new(),
        value: Some(Box::new(value)),
    }
}
