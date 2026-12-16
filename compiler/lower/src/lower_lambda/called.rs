// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lambdas and functions called, not inlined: a named function given
//! where a lambda goes, a lambda with a `return` of its own, which must
//! end only its own call (spec 3.3), not the function it is in, and one
//! that spawns, whose tasks are its own call's (9.6).

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, ExprKind};
use kavach_kir::ir::{self, ExprKind as K, Stmt};
use kavach_resolver::DefKind;

/// Whether a lambda with `body` must be called, not inlined: it has a
/// `return` of its own, which must end only its own call (spec 3.3), or
/// a `spawn` of its own, whose task is the lambda's and is cancelled
/// when its call returns (9.2, 9.6). Lambdas written inside it don't
/// count.
pub(super) fn must_call(body: &ast::Expr) -> bool {
    struct Find(bool);
    impl kavach_ast::visit::VisitMut for Find {
        fn expr(&mut self, e: &mut ast::Expr) {
            match &e.kind {
                ExprKind::Return(_) | ExprKind::Spawn(..) => self.0 = true,
                ExprKind::Lambda { .. } | ExprKind::DotLambda(_) => {}
                _ => kavach_ast::visit::walk_expr(self, e),
            }
        }
    }
    let mut find = Find(false);
    kavach_ast::visit::VisitMut::expr(&mut find, &mut body.clone());
    find.0
}

impl<'a> Lowerer<'a> {
    /// The function `f` names, when calling it with `n` values needs
    /// nothing a plain call doesn't: not generic, not from C, no errors,
    /// no `inout` and no defaults left out.
    pub(super) fn plain_fn(&self, f: &ast::Expr, n: usize) -> Option<ir::FuncId> {
        let ExprKind::Name(id) = &f.kind else {
            return None;
        };
        let res = &self.c.resolution;
        let def = *res.uses.get(&id.span.start)?;
        if !matches!(res.defs[def].kind, DefKind::Fn) || self.generic_fns.contains_key(&def) {
            return None;
        }
        let fid = *self.fn_ids.get(&def)?;
        let decl = self.decl_of(fid);
        let plain = decl.c_library.is_none()
            && decl.errors.is_none()
            && decl.params.len() == n
            && decl.params.iter().all(|p| !p.is_inout);
        plain.then_some(fid)
    }

    /// `f` given `args` in each round of a loop, as `inline_lambda`. A
    /// function that has to be worked out (`adder(n)`) is worked out once,
    /// as any argument is: in a local, set in `before`, which goes before
    /// the loop.
    pub(crate) fn each_round(
        &mut self,
        f: &'a ast::Expr,
        args: Vec<ir::Expr>,
        line: u32,
        before: &mut Vec<Stmt>,
    ) -> Lowered<ir::Expr> {
        let written = matches!(f.kind, ExprKind::Lambda { .. } | ExprKind::DotLambda(_))
            || self.plain_fn(f, args.len()).is_some();
        if written {
            return self.inline_lambda(f, args, line);
        }
        let value = self.expr(f)?;
        if reads_only(&value) {
            return self.call_value(value, args, f.span);
        }
        let held = self.new_local(value.ty);
        before.push(Stmt::Let(held, value));
        self.call_value(self.local_expr(held, line), args, f.span)
    }

    /// The lambda `f` made into a closure and called with `args`.
    pub(super) fn called_lambda(
        &mut self,
        f: &'a ast::Expr,
        args: Vec<ir::Expr>,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let closure = self.expr(f)?;
        let (params, ret) = self.fn_parts(closure.ty, f.span)?;
        let args = (args.into_iter().zip(params))
            .map(|(a, t)| self.coerce(a, t))
            .collect::<Lowered<Vec<_>>>()?;
        Ok(ir::Expr {
            kind: K::CallValue(Box::new(closure), args),
            ty: ret,
            line,
        })
    }
}

/// Whether `e` is a variable, or a field of one.
fn reads_only(e: &ir::Expr) -> bool {
    match &e.kind {
        K::Local(_) => true,
        K::GetField(base, _) => reads_only(base),
        _ => false,
    }
}
