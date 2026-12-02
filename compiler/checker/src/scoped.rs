// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Blocks given to a call (spec 4.8): `log.span(name) { … }` and
//! `random.seeded(seed) { … }`. The call is checked here; the block is a
//! plain block, whose value is the expression's.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Block, Code, Expr, ExprKind, Span};

/// A parameter: its name, type, and whether it has a default.
type Param = (&'static str, Prim, bool);

/// The standard library functions that take a block: module, name and
/// parameters.
const TAKES_A_BLOCK: &[(&str, &str, &[Param])] = &[
    (
        "log",
        "span",
        &[("name", Prim::String, false), ("from", Prim::String, true)],
    ),
    ("random", "seeded", &[("seed", Prim::Int, false)]),
    // The device is a `GpuDevice`, checked apart (spec 15.6).
    ("gpu", "on", &[("device", Prim::Int, false)]),
];

impl Checker<'_> {
    /// `call { body }`: the call must be one of `TAKES_A_BLOCK`.
    pub(crate) fn scoped(&mut self, call: &Expr, body: &Block, expected: Option<&Ty>) -> Ty {
        self.check_scoped_call(call);
        self.block_value(body, expected)
    }

    /// `call { body }` as a statement: its type is `()`, which lowering
    /// reads as for any expression.
    pub(crate) fn scoped_stmt(&mut self, span: Span, call: &Expr, body: &Block) {
        self.check_scoped_call(call);
        self.block_stmt(body, None);
        self.expr_types.push((span, Ty::Unit));
    }

    /// The call a block is given to, and its argument.
    fn check_scoped_call(&mut self, call: &Expr) {
        match self.scoped_call(call) {
            Some(("gpu", "on", _)) => match &call.kind {
                ExprKind::Call { args, .. } if args.len() == 1 && args[0].name.is_none() => {
                    self.check_gpu_device(&args[0].value, "`gpu.on`");
                }
                _ => self.error(
                    call.span,
                    Code::Gpu, "`gpu.on` takes one device: `gpu.on(gpu.devices()[0]) { … }` (spec 15.6)",
                ),
            },
            Some((module, name, given)) => {
                if let ExprKind::Call { args, .. } = &call.kind {
                    let params: Vec<_> = (given.iter())
                        .map(|(n, p, default)| (n.to_string(), Ty::Prim(*p), *default))
                        .collect();
                    let owner = format!("`{module}.{name}`");
                    self.args(args, &params, call.span, &owner, "argument");
                }
            }
            None => self.error(
                call.span,
                Code::Check, "only `log.span(name)`, `random.seeded(seed)` and `gpu.on(device)` take a block after them (spec 4.8)",
            ),
        }
    }

    /// Which standard library function `call` calls, if it takes a block.
    fn scoped_call(&self, call: &Expr) -> Option<(&'static str, &'static str, &'static [Param])> {
        let ExprKind::Call { callee, .. } = &call.kind else {
            return None;
        };
        let ExprKind::Field { base, name, .. } = &callee.kind else {
            return None;
        };
        let ExprKind::Name(id) = &base.kind else {
            return None;
        };
        let def = *self.res.uses.get(&id.span.start)?;
        let module = self.std_modules.get(&def)?;
        TAKES_A_BLOCK
            .iter()
            .find(|(m, n, ..)| m == module && *n == name.name)
            .copied()
    }

    /// `log.span(name)` with no block after it: says how to give one.
    pub(crate) fn needs_a_block(&mut self, module: &str, name: &str, span: Span) -> bool {
        let Some((m, n, params)) = TAKES_A_BLOCK
            .iter()
            .find(|(m, n, ..)| *m == module && *n == name)
        else {
            return false;
        };
        let param = params[0].0;
        self.error(
            span,
            Code::WrongPlace, format!("`{m}.{n}` runs a block: write it after the call, `{m}.{n}({param}) {{ … }}` (spec 4.8)"),
        );
        true
    }
}
