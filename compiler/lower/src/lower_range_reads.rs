// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a range answers from its ends, with no list made (spec 2.2):
//! `(1..=12).contains(month)`, `r.len()`, `r.last()`; and the loop that
//! counts through a range, written or held. The interpreter's
//! twin is `compiler/interp/src/range_reads.rs`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, Stmt, Type, UnOp};

/// A range's ends, each worked out once, and whether it is inclusive.
pub(crate) struct Ends {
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
            [_] => matches!(name, "contains" | "index_of" | "get"),
            _ => false,
        };
        if !known || !self.is_range(base) || self.wide_bytes(base).is_some() {
            return None;
        }
        Some(self.range_answer(base, name, args, ty, line))
    }

    /// Whether `base`, which a list method reads, is a range: written
    /// there, or held in a value.
    pub(crate) fn is_range(&self, base: &ast::Expr) -> bool {
        let written = matches!(
            base.kind,
            ast::ExprKind::Binary(ast::BinaryOp::Range | ast::BinaryOp::RangeInclusive, ..)
        );
        let held = || (self.c.range_lists).contains(&(base.span.start, base.span.end));
        written || held()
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
        let mut ends = self.range_ends(base, &mut stmts, line)?;
        let item = ends.start.ty;
        let value = match (name, args) {
            (_, [x]) => {
                // `x` may change a variable the range was written with.
                for end in [&mut ends.start, &mut ends.end] {
                    let held = self.new_local(item);
                    let now = self.local_expr(held, line);
                    stmts.push(Stmt::Let(held, std::mem::replace(end, now)));
                }
                let given = if name == "get" { Type::I64 } else { item };
                let x = self.expr(&x.value)?;
                let x = self.coerce(x, given)?;
                let held = self.new_local(given);
                stmts.push(Stmt::Let(held, x));
                let x = self.local_expr(held, line);
                match name {
                    "get" => self.number_at(&ends, x, ty),
                    "index_of" => self.place_of(&ends, x, ty),
                    _ => self.in_range(&ends, x),
                }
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

    /// `r.contains(x)`.
    fn in_range(&self, ends: &Ends, x: ir::Expr) -> ir::Expr {
        let line = x.line;
        let from = self.two(BinOp::Ge, x.clone(), ends.start.clone(), Type::Bool);
        let to = self.before_end(ends, x);
        self.at(K::And(Box::new(from), Box::new(to)), Type::Bool, line)
    }

    /// `r.index_of(x)`: how far `x` is from the start, when `r` has it.
    fn place_of(&mut self, ends: &Ends, x: ir::Expr, ty: Type) -> ir::Expr {
        let line = x.line;
        let gap = self.gap(ends, x.clone());
        let held = self.new_local(Type::I64);
        let place = self.local_expr(held, line);
        let zero = self.at(K::Int(0), Type::I64, line);
        let check = Stmt::Check {
            cond: self.two(BinOp::Ge, place.clone(), zero, Type::Bool),
            message: "overflow: a place in a range past what an `Int` counts".into(),
            line,
        };
        let found = Block {
            stmts: vec![Stmt::Let(held, gap), check],
            value: Some(Box::new(self.at(K::Some(Box::new(place)), ty, line))),
        };
        let none = block(self.at(K::None, ty, line));
        let has = Box::new(self.in_range(ends, x));
        self.at(K::If(has, found, none), ty, line)
    }

    /// `r.get(i)`: the start and `i` more, when `r` has that many.
    fn number_at(&self, ends: &Ends, i: ir::Expr, ty: Type) -> ir::Expr {
        let (line, item) = (i.line, ends.start.ty);
        let convert = |e, ty| self.at(K::Convert(Box::new(e), false), ty, line);
        let zero = self.at(K::Int(0), Type::I64, line);
        let counted = self.two(BinOp::Ge, i.clone(), zero, Type::Bool);
        // Asked only of a range that has a last number.
        let gap = convert(self.gap(ends, self.last_number(ends)), Type::U64);
        let within = self.two(BinOp::Le, convert(i.clone(), Type::U64), gap, Type::Bool);
        let any = self.before_end(ends, ends.start.clone());
        let and = |a, b| self.at(K::And(Box::new(a), Box::new(b)), Type::Bool, line);
        let has = and(and(any, counted), within);
        let start = convert(ends.start.clone(), Type::I64);
        let number = self.at(K::Rt(RtOp::WrappingAdd, vec![start, i]), Type::I64, line);
        let some = self.at(K::Some(Box::new(convert(number, item))), ty, line);
        let none = block(self.at(K::None, ty, line));
        self.at(K::If(Box::new(has), block(some), none), ty, line)
    }

    /// `x` less the range's start, for an `x` at or after it: as 64 bits
    /// that may be past an `Int`'s largest, and then read as below 0.
    fn gap(&self, ends: &Ends, x: ir::Expr) -> ir::Expr {
        let line = x.line;
        let convert = |e| self.at(K::Convert(Box::new(e), false), Type::I64, line);
        let both = vec![convert(x), convert(ends.start.clone())];
        self.at(K::Rt(RtOp::WrappingSub, both), Type::I64, line)
    }

    /// The ends of `base`, a range written there or held in a value, each
    /// worked out once.
    pub(crate) fn range_ends(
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
            // A range inside its ends sets no error of this one's.
            let error = self.range_error.take();
            let ends = self.expr(lo).and_then(|lo| Ok((lo, self.expr(hi)?)));
            self.range_error = error;
            let (start, end) = ends?;
            let (start, end) = (self.coerce(start, item)?, self.coerce(end, item)?);
            let (start, end) = self.held_ends(start, end, stmts);
            let inclusive = *op == ast::BinaryOp::RangeInclusive;
            let inclusive = self.at(K::Bool(inclusive), Type::Bool, line);
            return Ok(Ends {
                start,
                end,
                inclusive,
            });
        }
        let range_ty = self.range_type(item);
        let range = self.expr_as(base, range_ty)?;
        Ok(self.held_range(range, item, stmts))
    }

    /// The ends of `range`, a range value of numbers of type `item`.
    pub(crate) fn held_range(
        &mut self,
        range: ir::Expr,
        item: Type,
        stmts: &mut Vec<Stmt>,
    ) -> Ends {
        let (line, held) = (range.line, self.new_local(range.ty));
        stmts.push(Stmt::Let(held, range));
        let part = |i, ty| {
            let whole = Box::new(self.local_expr(held, line));
            self.at(K::GetField(whole, i), ty, line)
        };
        Ends {
            start: part(0, item),
            end: part(1, item),
            inclusive: part(2, Type::Bool),
        }
    }

    /// The loop that runs `body` for each number of a range, in `var`: no
    /// list is made. A range held in a value says as it runs whether it
    /// is inclusive, so it counts up to its last number, if it has one.
    pub(crate) fn count_through(&mut self, ends: Ends, var: ir::Local, body: Block) -> Stmt {
        let line = ends.start.line;
        let count = |start, end, inclusive| Stmt::ForRange {
            var,
            start,
            end,
            inclusive,
            body,
        };
        if let K::Bool(inclusive) = ends.inclusive.kind {
            return count(ends.start, ends.end, inclusive);
        }
        let any = self.before_end(&ends, ends.start.clone());
        let last = self.last_number(&ends);
        let counted = Block {
            stmts: vec![count(ends.start, last, true)],
            value: None,
        };
        let counted = K::If(Box::new(any), counted, Block::default());
        Stmt::Expr(self.at(counted, Type::Unit, line))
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
        let gap = self.gap(ends, self.last_number(ends));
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
