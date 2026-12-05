// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hooks (spec 3.11): a hook takes its id as one more parameter, after
//! the written ones, which every call passes and `site_id()` reads. A
//! call with a key (`key: k`, its last argument) passes the id joined
//! with the key: the XXH64 of the id's 8 bytes and the key's bytes.

use crate::lower::{Lowered, Lowerer};
use crate::lower_agents::{int, rt};
use kavach_ast as ast;
use kavach_checker::SITE_STEP;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};

/// A call's arguments without its key, and the key: the last argument,
/// named `key`, of a call of a hook (which has no parameter of that name).
pub(crate) fn split_key<'x>(
    f: &ast::FnDecl,
    args: &'x [ast::Arg],
) -> (&'x [ast::Arg], Option<&'x ast::Expr>) {
    match args.split_last() {
        Some((last, rest)) if f.is_hook && last.name.as_ref().is_some_and(|n| n.name == "key") => {
            (rest, Some(&last.value))
        }
        _ => (args, None),
    }
}

impl<'a> Lowerer<'a> {
    /// The id a call of `f` at `span` passes, when `f` is a hook: the
    /// call's number, combined with the calling hook's id, then joined
    /// with `key`, the call's key, worked out after its other arguments.
    pub(crate) fn site_arg(
        &mut self,
        f: &ast::FnDecl,
        span: ast::Span,
        key: Option<&'a ast::Expr>,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        if !f.is_hook {
            return Ok(None);
        }
        let own = self.c.hook_sites.get(&(span.start, span.end)).copied();
        let own = ir::Expr {
            kind: K::Int(own.unwrap_or(0).into()),
            ty: Type::I64,
            line,
        };
        let id = match self.hook_site {
            Some(outer) => {
                let step = int(SITE_STEP as usize, line);
                let scaled = rt(
                    RtOp::WrappingMul,
                    vec![self.local_expr(outer, line), step],
                    Type::I64,
                    line,
                );
                rt(RtOp::WrappingAdd, vec![scaled, own], Type::I64, line)
            }
            None => own,
        };
        let Some(key) = key else {
            return Ok(Some(id));
        };
        let key = self.expr(key)?;
        let bytes = self.shapes.intern(Shape::Bytes);
        let of_int = |n: ir::Expr| {
            let little = ir::Expr {
                kind: K::Bool(false),
                ty: Type::Bool,
                line,
            };
            rt(
                RtOp::BytesOfNumber,
                vec![n, little, int(8, line)],
                bytes,
                line,
            )
        };
        let key = match self.shapes.shape(key.ty) {
            Some(Shape::Str) => rt(RtOp::StrBytes, vec![key], bytes, line),
            _ => of_int(key),
        };
        let joined = rt(RtOp::BytesConcat, vec![of_int(id), key], bytes, line);
        Ok(Some(rt(RtOp::BytesXxhash64, vec![joined], Type::I64, line)))
    }

    /// `site_id()`: the hook's id parameter.
    pub(crate) fn site_id(&self, line: u32) -> ir::Expr {
        match self.hook_site {
            Some(site) => self.local_expr(site, line),
            None => int(0, line),
        }
    }
}
