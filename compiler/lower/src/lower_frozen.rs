// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x.freeze(key: k)` and `f.unfreeze(key: k)` (spec 2.20). The driver
//! has already turned the rest of frozen values into plain code
//! (`compiler/driver/src/frozen.rs`). A sealed value is the hidden record
//! `Sealed<T, K>`, its `value` and then its `key` (decision 0169), which
//! the runtime prints, compares, hashes and encodes as its value. Here it
//! is made, and its key checked: a wrong key fails with an `Error`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, FieldShape, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The record type of a value of type `value` sealed with a key of
    /// type `key`.
    pub(crate) fn sealed_type(&mut self, value: Type, key: Type) -> Type {
        let field = |name: &str, ty| FieldShape {
            name: name.to_string(),
            ty,
            secret: false,
            json: Vec::new(),
        };
        self.shapes.intern(Shape::Record {
            name: kavach_kir::SEALED.to_string(),
            fields: vec![field("value", value), field("key", key)],
            drop: false,
            columns: false,
        })
    }

    /// `x.freeze(key: k)` (`freeze`) or `f.unfreeze(key: k)`, of type `ty`.
    pub(crate) fn sealed_call(
        &mut self,
        freeze: bool,
        base: &'a ast::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let span = base.span;
        let base = self.expr(base)?;
        let sealed_ty = if freeze { ty } else { base.ty };
        let key_arg = args
            .iter()
            .find(|a| a.name.as_ref().is_some_and(|n| n.name == "key"));
        let (Some(Shape::Record { fields, .. }), Some(arg)) =
            (self.shapes.shape(sealed_ty).cloned(), key_arg)
        else {
            return Err(self.unsupported("this sealed value", span));
        };
        let [value_field, key_field] = fields.as_slice() else {
            return Err(self.unsupported("this sealed value", span));
        };
        let (value_ty, key_ty) = (value_field.ty, key_field.ty);
        let key = self.expr(&arg.value)?;
        let key = self.coerce(key, key_ty)?;
        let at = |kind, ty| ir::Expr { kind, ty, line };
        if freeze {
            let fields = vec![self.coerce(base, value_ty)?, key];
            return Ok(at(K::Record { variant: 0, fields }, ty));
        }
        // `{ let s = f; if s.key != k { error = "…" }; s.value }`: a wrong
        // key fails with an `Error`, which `outcome` reads (spec 2.20).
        let sealed = base;
        let local = self.new_local(sealed_ty);
        let (err_ty, text_ty) = (self.error_type(), self.str_type());
        let error = self.new_local(err_ty);
        let part =
            |i: u32, ty: Type| at(K::GetField(Box::new(at(K::Local(local), sealed_ty)), i), ty);
        let same = at(
            K::Binary(BinOp::Eq, Box::new(part(1, key_ty)), Box::new(key)),
            Type::Bool,
        );
        let text = at(K::Str(kavach_checker::WRONG_KEY.to_string()), text_ty);
        let wrong = Block {
            stmts: vec![Stmt::Expr(at(K::Assign(error, Box::new(text)), Type::Unit))],
            value: None,
        };
        let check = K::If(Box::new(same), Block::default(), wrong);
        let stmts = vec![
            Stmt::Let(local, sealed),
            Stmt::Let(error, at(K::None, err_ty)),
            Stmt::Expr(at(check, Type::Unit)),
        ];
        self.pending_error = Some(error);
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(part(0, value_ty))),
            }),
            ty,
        ))
    }
}
