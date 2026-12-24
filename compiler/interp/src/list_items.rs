// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `if` and `for` items in a list literal (spec 2.2): the items in order,
//! each `for` running as a loop whose rounds each add their body's last
//! expression, each `if` adding its branch's.

use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::{Block, Expr, ExprKind, Ident, StmtKind};

/// A list's `for` has no label: `break` can't leave it.
static NO_LABEL: Option<Ident> = None;

/// A `for` loop's body: run, run as its compiled code (`compiled/`), or
/// giving an item each round.
pub(crate) enum LoopBody<'a, 'o> {
    Run(&'a Block),
    Code(&'a Block, &'o crate::compiled::Code<'a>),
    Items(&'a Block, &'o mut Vec<Value<'a>>),
}

impl<'a> LoopBody<'a, '_> {
    pub(crate) fn block(&self) -> &'a Block {
        match self {
            LoopBody::Run(b) | LoopBody::Code(b, _) | LoopBody::Items(b, _) => b,
        }
    }
}

impl<'a> Interp<'a> {
    /// The items of `[…]` with `if` or `for` items.
    pub(crate) fn list_of(&mut self, items: &'a [Expr]) -> Result<Vec<Value<'a>>, Flow<'a>> {
        let mut out = Vec::new();
        for x in items {
            self.items(x, &mut out)?;
        }
        Ok(out)
    }

    /// Adds the items `e` gives to `out`.
    fn items(&mut self, e: &'a Expr, out: &mut Vec<Value<'a>>) -> Result<(), Flow<'a>> {
        match &e.kind {
            ExprKind::ItemsFor {
                pattern,
                iter,
                body,
            } => {
                let body = LoopBody::Items(body, out);
                self.for_loop(&NO_LABEL, None, pattern, iter, body, e.span)?;
            }
            ExprKind::If {
                cond,
                then,
                otherwise,
            } => {
                if self.eval(cond)? == Value::Bool(true) {
                    self.block_items(then, out)?;
                } else if let Some(o) = otherwise {
                    self.else_items(o, out)?;
                }
            }
            ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            } => match self.eval(value)? {
                Value::None => {
                    if let Some(o) = otherwise {
                        self.else_items(o, out)?;
                    }
                }
                v => {
                    let def = self.decl.get(&name.span.start).copied();
                    if let Some(def) = def {
                        self.frame().vars.insert(def, v);
                    }
                    let added = self.block_items(then, out);
                    // The bound value ends with its block (spec 6.1).
                    if let Some(def) = def {
                        self.frame().vars.remove(&def);
                    }
                    added?;
                }
            },
            ExprKind::NoItem => {}
            ExprKind::Content(parts) => self.content_items(e, parts, out)?,
            _ => out.push(self.eval(e)?),
        }
        Ok(())
    }

    fn else_items(&mut self, o: &'a Expr, out: &mut Vec<Value<'a>>) -> Result<(), Flow<'a>> {
        match &o.kind {
            ExprKind::Block(b) => self.block_items(b, out),
            _ => self.items(o, out),
        }
    }

    /// Runs block `b`, whose last expression gives items.
    pub(crate) fn block_items(
        &mut self,
        b: &'a Block,
        out: &mut Vec<Value<'a>>,
    ) -> Result<(), Flow<'a>> {
        self.block_lets.push(Vec::new());
        let ran = self.item_statements(b, out).map(|()| Value::Unit);
        self.end_block(b, ran).map(|_| ())
    }

    fn item_statements(&mut self, b: &'a Block, out: &mut Vec<Value<'a>>) -> Result<(), Flow<'a>> {
        let Some((last, init)) = b.stmts.split_last() else {
            return Ok(());
        };
        for s in init {
            self.run_drops(s.span)?;
            self.stmt(s)?;
            self.run_drops(s.span)?;
        }
        self.run_drops(last.span)?;
        match &last.kind {
            StmtKind::Expr(e) => self.items(e, out)?,
            _ => {
                self.stmt(last)?;
            }
        }
        self.run_drops(last.span)
    }
}
