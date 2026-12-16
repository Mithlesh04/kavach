// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x.text(places:, thousands:)` on a number (spec 14.2): its text with
//! the places asked for, then its thousands parted.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};

impl<'a> Lowerer<'a> {
    /// Whether values of type `t` are numbers.
    pub(crate) fn is_number(&self, t: Type) -> bool {
        t.is_int()
            || t.is_float()
            || matches!(self.shapes.shape(t), Some(Shape::Decimal | Shape::BigInt))
    }

    /// `x.text(args)`, with `x` the number `x`.
    pub(crate) fn number_text(
        &mut self,
        x: ir::Expr,
        args: &'a [ast::Arg],
        line: u32,
    ) -> Lowered<ir::Expr> {
        let text = self.str_type();
        // Worked out in the order written, after `x` (spec 3.10).
        let held = self.new_local(x.ty);
        let mut stmts = vec![ir::Stmt::Let(held, x)];
        let (mut places, mut mark) = (None, None);
        for (i, a) in args.iter().enumerate() {
            let value = self.expr(&a.value)?;
            let local = self.new_local(value.ty);
            stmts.push(ir::Stmt::Let(local, value));
            match (a.name.as_ref().map(|n| n.name.as_str()), i) {
                (Some("places"), _) | (None, 0) => places = Some(local),
                _ => mark = Some(local),
            }
        }
        let x = self.local_expr(held, line);
        let float = x.ty.is_float();
        let shown = |me: &Self, x| me.at(K::Format(vec![x]), text, line);
        let placed = match places {
            None => shown(self, x),
            Some(p) => {
                let (op, x) = if float {
                    let wide = self.at(K::Convert(Box::new(x), false), Type::F64, line);
                    (RtOp::FloatPlaces, wide)
                } else {
                    (RtOp::DecPlaces, shown(self, x))
                };
                let p = self.local_expr(p, line);
                self.at(K::Rt(op, vec![x, p]), text, line)
            }
        };
        let mark = match mark {
            Some(m) => self.local_expr(m, line),
            None => self.at(K::Str(String::new()), text, line),
        };
        // With places the text has no `-0` left to take the sign off.
        let done = match places {
            Some(_) if matches!(&mark.kind, K::Str(_)) => placed,
            _ => self.at(K::Rt(RtOp::DecThousands, vec![placed, mark]), text, line),
        };
        Ok(self.at(
            K::Block(ir::Block {
                stmts,
                value: Some(Box::new(done)),
            }),
            text,
            line,
        ))
    }
}
