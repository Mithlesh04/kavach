// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `flat_map`'s inner loop and a lambda's body of statements (spec 2.2,
//! 3.3), for `lower_lambda.rs`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `flat_map`: pushes every item of the inner list `value` onto `acc`.
    pub(super) fn flat_push(
        &mut self,
        acc: Local,
        value: ir::Expr,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::List(inner_item)) = self.shapes.shape(value.ty).cloned() else {
            return Err(crate::Unsupported {
                feature: "`flat_map` with a lambda that doesn't give a list".into(),
                line,
            });
        };
        let (inner, var, index) = (
            self.new_local(value.ty),
            self.new_local(inner_item),
            self.new_local(Type::I64),
        );
        let walk = Stmt::ForEach {
            var,
            index,
            list: inner,
            body: self.push_to(acc, self.local_expr(var, line)),
        };
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(inner, value), walk],
                value: None,
            }),
            ty: Type::Unit,
            line,
        })
    }

    /// A lambda's body where it is inlined, after `stmts`. An outside
    /// variable that a call in it sets, as a generic function or a method
    /// with an `inout` parameter does, is a copy for this call (spec 3.3),
    /// as one `stmts` copied already is.
    pub(super) fn inlined_body(
        &mut self,
        body: &'a ast::Expr,
        line: u32,
        stmts: &mut Vec<Stmt>,
    ) -> Lowered<ir::Expr> {
        let copied = |l: &Local| stmts.iter().any(|s| matches!(s, Stmt::Let(c, _) if c == l));
        let outside: Vec<Local> = (self.local_ids.values().copied())
            .filter(|l| !copied(l))
            .collect();
        let value = self.lambda_body(body, line)?;
        let mut set = crate::lower_order::sets(&value);
        set.retain(|l| outside.contains(l));
        set.sort_unstable();
        set.dedup();
        let ty = value.ty;
        let mut block = Block {
            stmts: Vec::new(),
            value: Some(Box::new(value)),
        };
        for l in set {
            let copy = self.new_local(self.locals[l as usize]);
            stmts.push(Stmt::Let(copy, self.local_expr(l, line)));
            kavach_kir::walk::locals_mut(&mut block, &mut |x| {
                if *x == l {
                    *x = copy;
                }
            });
        }
        let kind = match (block.value.take(), block.stmts.is_empty()) {
            (Some(v), true) => v.kind,
            (value, _) => K::Block(Block { value, ..block }),
        };
        Ok(ir::Expr { kind, ty, line })
    }

    /// A lambda's body: a value, or for a body that gives nothing
    /// (`x => print(x)`), its statements, which `print` needs.
    pub(crate) fn lambda_body(&mut self, body: &'a ast::Expr, line: u32) -> Lowered<ir::Expr> {
        let ty = self.c.expr_types.get(&body.type_key());
        if !matches!(ty, Some(kavach_checker::Ty::Unit)) {
            return self.expr(body);
        }
        let mut stmts = Vec::new();
        self.expr_stmt(body, &mut stmts)?;
        Ok(ir::Expr {
            kind: K::Block(Block { stmts, value: None }),
            ty: Type::Unit,
            line,
        })
    }
}
