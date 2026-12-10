// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call's result and error kept by value (`by_value.rs`): `value,
//! error = call`, and the locals that hold an error.

use super::{Rewriter, layout, leaf_count, local, take};
use crate::{Block, Expr, ExprKind, Local, Stmt, Type};
use std::collections::HashSet;

impl Rewriter<'_, '_> {
    /// `value, error = call`, the error kept by value: the call gives 1
    /// as its error when it fails, with the error's leaves in the slots
    /// after the value's.
    pub(super) fn let_result(
        &mut self,
        value: Local,
        error: Local,
        call: &Expr,
        out: &mut Vec<Stmt>,
    ) {
        if let ExprKind::Rt(crate::RtOp::TaskWait, args) = &call.kind {
            return self.task_wait(value, error, &args[0], out);
        }
        let ExprKind::Call(f, args) = &call.kind else {
            let call = self.scalar(call);
            out.push(Stmt::LetResult { value, error, call });
            return;
        };
        let mut args = self.args(args, out);
        self.out_args(*f, &mut args, out, call.line);
        let result = self.results[*f as usize].clone();
        let first = match &result {
            Some(r) => r.first().copied().unwrap_or(Type::Unit),
            None => call.ty,
        };
        let line = call.line;
        let call = Expr {
            kind: ExprKind::Call(*f, args),
            ty: first,
            line,
        };
        let values = self
            .split
            .get(&value)
            .cloned()
            .unwrap_or_else(|| vec![value]);
        let errors = self.split.get(&error).cloned();
        let word = match errors {
            Some(_) => self.new_local(Type::I64),
            None => error,
        };
        let given = values.first().copied().unwrap_or(value);
        out.push(Stmt::LetResult {
            value: given,
            error: word,
            call,
        });
        for (k, l) in values.iter().enumerate().skip(1) {
            let t = self.locals[*l as usize];
            out.push(Stmt::Let(*l, take(k - 1, t, line)));
        }
        self.keep_held(value, out);
        let Some(errors) = errors else { return };
        let failed = Expr {
            kind: ExprKind::Binary(
                crate::BinOp::Ne,
                Box::new(local(word, Type::I64, line)),
                Box::new(layout::zero(Type::I64, line)),
            ),
            ty: Type::Bool,
            line,
        };
        out.push(Stmt::Let(errors[0], failed));
        let from = leaf_count(&result, first).saturating_sub(1);
        for (k, l) in errors.iter().enumerate().skip(1) {
            let t = self.locals[*l as usize];
            out.push(Stmt::Let(*l, take(from + k - 1, t, line)));
        }
    }
}

/// The locals a `LetResult` sets as its error, at any depth.
pub(super) fn error_locals(body: &Block) -> HashSet<Local> {
    fn block(b: &Block, out: &mut HashSet<Local>) {
        for s in &b.stmts {
            let mut exprs: Vec<&Expr> = Vec::new();
            match s {
                Stmt::LetResult { error, call, .. } => {
                    out.insert(*error);
                    exprs.push(call);
                }
                Stmt::Let(_, e) | Stmt::Expr(e) | Stmt::Return(Some(e)) => exprs.push(e),
                Stmt::Check { cond, .. } => exprs.push(cond),
                Stmt::While { cond, body } => {
                    exprs.push(cond);
                    block(body, out);
                }
                Stmt::ForRange {
                    start, end, body, ..
                } => {
                    exprs.extend([start, end]);
                    block(body, out);
                }
                Stmt::ForEach { body, .. } => block(body, out),
                Stmt::Print(parts) => exprs.extend(parts.iter().filter_map(|p| match p {
                    crate::PrintPart::Value(e) => Some(e),
                    crate::PrintPart::Text(_) => None,
                })),
                Stmt::Return(None) | Stmt::Break | Stmt::Continue => {}
            }
            for e in exprs {
                expr(e, out);
            }
        }
        if let Some(v) = &b.value {
            expr(v, out);
        }
    }
    fn expr(e: &Expr, out: &mut HashSet<Local>) {
        let (exprs, blocks) = crate::walk::kids(e);
        for x in exprs {
            expr(x, out);
        }
        for b in blocks {
            block(b, out);
        }
    }
    let mut out = HashSet::new();
    block(body, &mut out);
    out
}
