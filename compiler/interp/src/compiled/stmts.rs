// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Blocks and statements compiled, as `stmts.rs` runs them: a block's
//! variables end with it, and the waiting `drop`s run before and after
//! each statement (spec 6.1). A `for` runs as `for_loop` and an
//! assignment as `assign_with`, their parts compiled; `assert` is the
//! tree walk's.

use super::Code;
use crate::interp::Interp;
use crate::list_items::LoopBody;
use crate::stmts::aimed_at;
use crate::value::{Eval, Flow, Value};
use kavach_ast::*;

/// A block's statements: each one's code, its span, and whether its
/// value is the block's.
type StmtCodes<'a> = Vec<(Code<'a>, Span, bool)>;

impl<'a> Interp<'a> {
    /// The code for block `b`.
    pub(crate) fn block_code(&self, b: &'a Block) -> Code<'a> {
        let n = b.stmts.len();
        let stmts: StmtCodes<'a> = (b.stmts.iter().enumerate())
            .map(|(k, s)| {
                let last = k + 1 == n && matches!(s.kind, StmtKind::Expr(_));
                (self.lent_code(s, self.stmt_code(s)), s.span, last)
            })
            .collect();
        Box::new(move |i| {
            let lets = i.spare_lets.pop().unwrap_or_default();
            i.block_lets.push(lets);
            let result = statements(i, &stmts);
            i.end_block(b, result)
        })
    }

    fn stmt_code(&self, s: &'a Stmt) -> Code<'a> {
        match &s.kind {
            StmtKind::Expr(e) => self.expr_code(e),
            StmtKind::Let { pattern, value, .. } => self.let_code(pattern, value),
            StmtKind::While { label, cond, body } => {
                let (cond, body, span) = (self.expr_code(cond), self.block_code(body), s.span);
                Box::new(move |i| {
                    while cond(i)? == Value::Bool(true) {
                        i.step(span)?;
                        match body(i) {
                            Ok(_) => {}
                            Err(Flow::Continue(l)) if aimed_at(&l, label) => {}
                            Err(Flow::Break(l)) if aimed_at(&l, label) => break,
                            Err(other) => return Err(other),
                        }
                    }
                    Ok(Value::Unit)
                })
            }
            StmtKind::For {
                label,
                place,
                pattern,
                iter,
                body,
            } => {
                let (code, span) = (self.block_code(body), s.span);
                Box::new(move |i| {
                    let body = LoopBody::Code(body, &code);
                    i.for_loop(label, place.as_ref(), pattern, iter, body, span)
                })
            }
            StmtKind::Assign { target, op, value } => self.assign_code(target, *op, value, s.span),
            StmtKind::Assert(_) => Box::new(move |i| i.stmt(s)),
        }
    }
}

impl<'a> Interp<'a> {
    /// `let pattern = value`, as `bind_let` binds it.
    fn let_code(&self, pattern: &'a Pattern, value: &'a Expr) -> Code<'a> {
        let value = self.expr_code(value);
        if let Some(defs) = self.tuple_names(pattern) {
            // `let (x, y) = v`: a tuple's items moved into the names, as
            // `bind_let` binds them, with no copies made.
            return Box::new(move |i| match value(i) {
                Ok(Value::Tuple(mut items)) if items.len() == defs.len() => {
                    for (def, v) in defs.iter().zip(items.drain(..)) {
                        i.frame().vars.insert(*def, v);
                        if let Some(made) = i.block_lets.last_mut() {
                            made.push(*def);
                        }
                    }
                    i.spare_values(items);
                    Ok(Value::Unit)
                }
                Ok(v) => i.bind_let(pattern, v),
                Err(stop) => Err(stop),
            });
        }
        let PatternKind::Binding(id) = &pattern.kind else {
            return Box::new(move |i| match value(i) {
                Ok(v) => i.bind_let(pattern, v),
                Err(stop) => Err(stop),
            });
        };
        // `let x = v`, the common pattern, binds with no lists made.
        let def = self.decl.get(&id.span.start).copied();
        Box::new(move |i| {
            let v = match value(i) {
                Ok(v) => v,
                Err(stop) => return Err(stop),
            };
            if let Some(def) = def {
                i.frame().vars.insert(def, v);
                if let Some(made) = i.block_lets.last_mut() {
                    made.push(def);
                }
            }
            Ok(Value::Unit)
        })
    }
}

impl Interp<'_> {
    /// The names a tuple of names binds, each declared: `(x, y)`.
    fn tuple_names(&self, pattern: &Pattern) -> Option<Vec<kavach_resolver::DefId>> {
        let PatternKind::Tuple(parts) = &pattern.kind else {
            return None;
        };
        (parts.iter())
            .map(|p| match &p.kind {
                PatternKind::Binding(id) => self.decl.get(&id.span.start).copied(),
                _ => None,
            })
            .collect()
    }
}

/// The statements of a block, as `statements` runs them.
fn statements<'a>(i: &mut Interp<'a>, stmts: &StmtCodes<'a>) -> Eval<'a> {
    let mut last = Value::Unit;
    for (code, span, keep) in stmts {
        // Temporaries of the statement before (or of a condition) drop
        // before this one runs.
        if let Err(stop) = i.run_drops(*span) {
            return Err(stop);
        }
        let v = match code(i) {
            Ok(v) => v,
            Err(stop) => return Err(stop),
        };
        if *keep {
            last = v;
        }
        if let Err(stop) = i.run_drops(*span) {
            return Err(stop);
        }
    }
    Ok(last)
}
