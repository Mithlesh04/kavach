// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The error a `catch` or a `match` names (spec 5.3, 5.7). `context`
//! puts a wrapper around an error's object, which code that works with
//! the error's own type (a number, text, a list, a record) can't read.
//! So such a name holds the error itself, and the wrapped one is kept
//! beside it: `print(e)`, `{e}` in text and `fail e` read that, with its
//! context. A union's and an `Error`'s readers look past the wrapper, so
//! those names hold it as it is. An error that joins an inline union (5.2)
//! is made its member first, and gets its context back around that.

use crate::lower::{Lowered, Lowerer};
use crate::lower_errors::Outcome;
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Local, Shape, Stmt, Type};
use kavach_resolver::DefId;

/// Set in a name's definition to look up the error it was given as it
/// came, in `local_ids`: a lambda that uses the name gets both.
const AS_IT_CAME: DefId = 1 << (DefId::BITS - 1);

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

impl<'a> Lowerer<'a> {
    /// Whether an error of type `ty` may be read with its context around
    /// it: a union's variant and an `Error`'s type are found past it.
    fn keeps_context(&self, ty: Type) -> bool {
        matches!(
            self.shapes.shape(ty),
            Some(Shape::Union { .. } | Shape::Error)
        )
    }

    /// The error in local `error` without its context. A program with no
    /// `context` has none to take off.
    fn without_context(&self, error: Local, line: u32) -> ir::Expr {
        let e = self.local_expr(error, line);
        match self.c.unions.contexts {
            true => at(K::Rt(RtOp::ErrorBare, vec![e.clone()]), e.ty, line),
            false => e,
        }
    }

    /// `error`, what the error in local `from` became, with the context
    /// that one has.
    fn with_context_of(&self, from: Local, error: ir::Expr, line: u32) -> ir::Expr {
        if !self.c.unions.contexts {
            return error;
        }
        let ty = error.ty;
        let args = vec![self.local_expr(from, line), error];
        at(K::Rt(RtOp::ErrorContextOf, args), ty, line)
    }

    /// The error in local `error` as a value of its own type; `plain` is
    /// that type when the error travels boxed (`held_error`).
    fn own_error(&self, error: Local, plain: Option<Type>, line: u32) -> ir::Expr {
        let bare = self.without_context(error, line);
        match plain {
            Some(ty) => at(K::Unwrap(Box::new(bare)), ty, line),
            None => bare,
        }
    }

    /// Names the error in local `error` `name` (`catch e`, `err(e)`).
    pub(crate) fn name_error(
        &mut self,
        name: &ast::Ident,
        error: Local,
        plain: Option<Type>,
        out: &mut Vec<Stmt>,
        line: u32,
    ) {
        if name.name == "_" {
            return;
        }
        let held = self.locals[error as usize];
        let value = match plain.is_none() && self.keeps_context(held) {
            true => self.local_expr(error, line),
            false => self.own_error(error, plain, line),
        };
        let bound = self.new_local(value.ty);
        self.bind(name, bound);
        out.push(Stmt::Let(bound, value));
        if let (true, Some(&def)) = (self.c.unions.contexts, self.decl.get(&name.span.start)) {
            self.local_ids.insert(def | AS_IT_CAME, error);
        }
    }

    /// The error a failed `o` left, for the patterns inside `err(…)`: a
    /// local they read it from.
    pub(crate) fn matched_error(&mut self, o: &Outcome, stmts: &mut Vec<Stmt>, line: u32) -> Local {
        if !self.c.unions.contexts || o.plain.is_none() && self.keeps_context(o.err) {
            return o.error;
        }
        let local = self.new_local(o.err);
        stmts.push(Stmt::Let(local, self.without_context(o.error, line)));
        local
    }

    /// The names in `defs` that hold an error, each also as it came: what
    /// a lambda that uses them captures besides.
    pub(crate) fn errors_as_they_came(&self, defs: &[DefId]) -> Vec<DefId> {
        (defs.iter().map(|d| d | AS_IT_CAME))
            .filter(|d| self.local_ids.contains_key(d))
            .collect()
    }

    /// The local with the error `e` names as it came, if `e` is such a
    /// name.
    fn as_it_came(&self, e: &ast::Expr) -> Option<Local> {
        let ast::ExprKind::Name(id) = &e.kind else {
            return None;
        };
        let def = self.c.resolution.uses.get(&id.span.start)?;
        self.local_ids.get(&(def | AS_IT_CAME)).copied()
    }

    /// `e` to be printed or put in text: an error with its context.
    pub(crate) fn shown_expr(&mut self, e: &'a ast::Expr) -> Lowered<ir::Expr> {
        match self.as_it_came(e) {
            // Its object knows its type, as an `Error` does.
            Some(error) => {
                let ty = self.error_type();
                Ok(ir::Expr {
                    ty,
                    ..self.local_expr(error, self.line(e.span))
                })
            }
            None => self.expr(e),
        }
    }

    /// The value `fail` gives (spec 5.1), as the function's errors travel.
    pub(crate) fn failed_value(&mut self, value: &'a ast::Expr) -> Lowered<ir::Expr> {
        let came = self.as_it_came(value);
        let error = self.expr(value)?;
        let line = error.line;
        let want = self.joined_type(value.span)?;
        let Some(from) = came else {
            return match want {
                // Just made: it has no context yet.
                Some(want) if matches!(error.kind, K::Record { .. }) || !error.ty.is_ref() => {
                    self.coerce(error, want)
                }
                Some(want) if error.ty != want => {
                    let from = self.new_local(error.ty);
                    let joined = self.as_member(from, None, want, line)?;
                    let block = Block {
                        stmts: vec![Stmt::Let(from, error)],
                        value: Some(Box::new(joined)),
                    };
                    Ok(at(K::Block(block), want, line))
                }
                _ => Ok(self.boxed_error(error)),
            };
        };
        // Its context goes around the member it may become.
        let error = match error.ty.is_ref() {
            true => at(K::Rt(RtOp::ErrorBare, vec![error.clone()]), error.ty, line),
            false => error,
        };
        let error = match want {
            Some(want) => self.coerce(error, want)?,
            None => self.boxed_error(error),
        };
        Ok(self.with_context_of(from, error, line))
    }

    /// `error` as an object, if it is a plain number (`held_error`).
    fn boxed_error(&mut self, error: ir::Expr) -> ir::Expr {
        if error.ty.is_ref() {
            return error;
        }
        let (held, line) = (self.held_error(error.ty), error.line);
        at(K::Some(Box::new(error)), held, line)
    }

    /// The inline union of errors that what `fail` or `try` takes at `at`
    /// joins (spec 5.2), if the function fails with one.
    fn joined_type(&mut self, at: ast::Span) -> Lowered<Option<Type>> {
        match self.c.unions.errors.get(&(at.start, at.end)).cloned() {
            Some((own, _)) => Ok(Some(self.kir_type(&own, at)?)),
            None => Ok(None),
        }
    }

    /// The error in local `error` as inline union `want`, its context
    /// around the member it is.
    fn as_member(
        &mut self,
        error: Local,
        plain: Option<Type>,
        want: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let own = self.own_error(error, plain, line);
        let made = self.coerce(own, want)?;
        Ok(self.with_context_of(error, made, line))
    }

    /// The error in local `error`, of the call at `at` that `try` takes,
    /// as the member it is where the function fails with an inline union
    /// (spec 5.2). `plain` is its own type when it travels boxed.
    pub(crate) fn error_joins(
        &mut self,
        error: Local,
        plain: Option<Type>,
        at: ast::Span,
        line: u32,
    ) -> Lowered<ir::Expr> {
        match self.joined_type(at)? {
            Some(want) if plain.is_some() || self.locals[error as usize] != want => {
                self.as_member(error, plain, want, line)
            }
            _ => Ok(self.local_expr(error, line)),
        }
    }
}
