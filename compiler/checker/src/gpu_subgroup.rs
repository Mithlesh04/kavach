// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A kernel's subgroup operations (spec 15.8): `gpu.subgroup_add(x)` and
//! its kin, in a `gpu kernel fn`'s own body, on an `Int32` or `UInt32`,
//! or for `subgroup_all` and `subgroup_any` a `Bool`.

use crate::checker::Checker;
use crate::gpu_walk::{Walk, is_module};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_kir::RtOp;

/// Whether `name` is a subgroup call of `std.gpu`.
pub(crate) fn is_subgroup(name: &str) -> bool {
    RtOp::SUBGROUP_CALLS.contains(&name)
}

impl Checker<'_> {
    /// `gpu.subgroup_add(x)` and its kin: in a `gpu kernel fn`, giving a
    /// value of `x`'s type.
    pub(crate) fn subgroup_call(&mut self, name: &str, args: &[Arg], span: Span) -> Ty {
        let vote = matches!(name, "subgroup_all" | "subgroup_any");
        let x = match args.first() {
            Some(a) if vote => self.check_expect(&a.value, &Ty::Prim(Prim::Bool)),
            Some(a) => self.value(&a.value, None),
            None => Ty::Error,
        };
        let x = self.inf.resolve(&x);
        for a in args.iter().skip(1) {
            self.value(&a.value, None);
        }
        let given = if vote { "b" } else { "x" };
        let form = format!("`gpu.{name}({given})`");
        let kernel =
            (self.current_fn).is_some_and(|d| self.gpu_stages.get(&d) == Some(&GpuStage::Kernel));
        let why = if !kernel {
            Some(format!(
                "{form} works only in a `gpu kernel fn`'s own body, where the GPU runs its numbers in subgroups (spec 15.8)"
            ))
        } else if args.len() != 1 || args[0].name.is_some() {
            Some(format!("{form} takes one value (spec 15.8)"))
        } else if !vote && !self.int32_like(&x) {
            let shown = crate::op_impls::a_shown(&self.show(&x));
            Some(format!(
                "{form} works on `Int32`s and `UInt32`s, and this is {shown} (spec 15.8)"
            ))
        } else {
            None
        };
        if let Some(why) = why {
            self.error(span, Code::Gpu, why);
        }
        x
    }

    /// Whether `x` is an `Int32` or a `UInt32`, or a number literal, which
    /// is an `Int32` in a `gpu fn` (spec 15.1).
    fn int32_like(&self, x: &Ty) -> bool {
        match x {
            Ty::Prim(Prim::Int32 | Prim::UInt32) | Ty::Error => true,
            Ty::Var(v) => self.inf.kind(*v) == crate::infer::VarKind::IntLiteral,
            _ => false,
        }
    }
}

impl Walk<'_> {
    /// In a `gpu fn`: `gpu.subgroup_add(x)` and its kin, whose value is
    /// walked as any other; `false` for any other call. Where they may be
    /// is the checker's (`subgroup_call`).
    pub(crate) fn kernel_subgroup(&mut self, c: &Checker<'_>, callee: &Expr, args: &[Arg]) -> bool {
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return false;
        };
        if !is_module(c, base, "gpu") || !is_subgroup(&name.name) {
            return false;
        }
        for a in args {
            self.expr(c, &a.value);
        }
        true
    }
}
