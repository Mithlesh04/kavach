// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Hooks (spec 3.11): a hook takes its id as one more parameter, after
//! the written ones, which every call passes and `site_id()` reads.

use crate::lower::Lowerer;
use crate::lower_agents::{int, rt};
use kavach_ast as ast;
use kavach_checker::SITE_STEP;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Type};

impl Lowerer<'_> {
    /// The id a call of `f` at `span` passes, when `f` is a hook: the
    /// call's number, combined with the calling hook's id.
    pub(crate) fn site_arg(&self, f: &ast::FnDecl, span: ast::Span, line: u32) -> Option<ir::Expr> {
        if !f.is_hook {
            return None;
        }
        let own = self.c.hook_sites.get(&(span.start, span.end)).copied();
        let own = ir::Expr {
            kind: K::Int(own.unwrap_or(0).into()),
            ty: Type::I64,
            line,
        };
        Some(match self.hook_site {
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
        })
    }

    /// `site_id()`: the hook's id parameter.
    pub(crate) fn site_id(&self, line: u32) -> ir::Expr {
        match self.hook_site {
            Some(site) => self.local_expr(site, line),
            None => int(0, line),
        }
    }
}
