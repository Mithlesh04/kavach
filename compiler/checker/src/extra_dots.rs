// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `?.` on a value that is never missing (spec 2.7, decision 0285):
//! `?.` covers the rest of its chain, so in `a?.trim()?.upper()` the
//! second one reads a plain `String`. One error for a chain, at its first
//! extra `?.`, with the chain to write. A `?.` with more after its name is
//! an `if let` the parser wrote (`optional_calls.rs`); a last field's is
//! still a field.

use crate::checker::Checker;
use crate::lost_changes::{piece, whole};
use crate::ty::Ty;
use kavach_ast::*;
use std::collections::HashSet;

/// The longest chain a message shows.
const LONGEST: usize = 80;

/// The `?.` chains around what is being checked.
#[derive(Default)]
pub(crate) struct Chains {
    /// What each `?.` reads, as code, with a `?` after it when it may be
    /// missing; `None` when it is too long to show.
    held: Vec<Option<String>>,
    /// Where each extra `?.` of the chain is, by its name's start.
    extra: HashSet<u32>,
    /// How many extra ones are around what is checked.
    depth: u32,
}

/// Whether `if let name = …` is a `?.`, and not one the program wrote.
pub(crate) fn is_chain(name: &Ident, otherwise: Option<&Expr>) -> bool {
    name.name == "?" && otherwise.is_some_and(|o| o.span == name.span)
}

impl Checker<'_> {
    /// Before the rest of `value?.…`, whose `?` is at `dot`. `plain`:
    /// `value` is never missing.
    pub(crate) fn chain_opens(&mut self, dot: Span, value: &Expr, plain: bool) {
        if plain {
            self.unions.chains.extra.insert(dot.start);
            self.unions.chains.depth += 1;
        }
        let question = if plain { "" } else { "?" };
        let held = self.unions.chains.link(value);
        (self.unions.chains.held).push(held.map(|h| h + question));
    }

    /// After the rest of `e`, a `value?.…` that `chain_opens` opened, with
    /// `value`'s type when it is never missing.
    pub(crate) fn chain_closes(&mut self, e: &Expr, dot: Span, plain: Option<&Ty>) {
        self.unions.chains.held.pop();
        let Some(t) = plain else { return };
        self.unions.chains.depth -= 1;
        self.extra_dot(e, dot.start, t);
    }

    /// `base?.name` with a `base` of type `t`, never missing.
    pub(crate) fn extra_field_dot(&mut self, e: &Expr, base: &Expr, name: &Ident, t: &Ty) {
        self.unions.chains.extra.insert(name.span.start);
        self.extra_dot(e, base.span.end, t);
    }

    fn extra_dot(&mut self, e: &Expr, at: u32, t: &Ty) {
        // An extra one around this one says it for the whole chain.
        if self.unions.chains.depth > 0 {
            return;
        }
        let write = match self.unions.chains.link(e) {
            Some(chain) if chain.chars().count() <= LONGEST => format!("`{chain}`"),
            _ => "`.` in its place".to_string(),
        };
        self.unions.chains.extra.clear();
        let shown = self.show(t);
        self.error(
            Span::new(at as usize, at as usize + 2),
            Code::TypeMismatch,
            format!("`?.` reads a value that may be missing, and this `{shown}` is never `none`: write {write} (spec 2.7)"),
        );
    }
}

impl Chains {
    /// `e` as code, a part of a chain, without its extra `?`s.
    fn link(&self, e: &Expr) -> Option<String> {
        self.linked(e, self.held.last().and_then(|h| h.as_deref()))
    }

    fn linked(&self, e: &Expr, held: Option<&str>) -> Option<String> {
        Some(match &e.kind {
            ExprKind::IfLet {
                name,
                value,
                then,
                otherwise,
            } if is_chain(name, otherwise.as_deref()) => {
                let mut value = self.linked(value, held)?;
                if !self.extra.contains(&name.span.start) {
                    value.push('?');
                }
                match then.stmts.last().map(|s| &s.kind) {
                    Some(StmtKind::Expr(rest)) => self.linked(rest, Some(&value))?,
                    _ => return None,
                }
            }
            ExprKind::Name(n) if n.name == "?" => held?.to_string(),
            ExprKind::Field {
                base,
                name,
                optional,
            } => {
                let missing = *optional && !self.extra.contains(&name.span.start);
                let dot = if missing { "?." } else { "." };
                format!("{}{dot}{}", self.linked(base, held)?, name.name)
            }
            ExprKind::TupleField { base, index } => {
                format!("{}.{index}", self.linked(base, held)?)
            }
            ExprKind::Index { base, index } => {
                format!("{}[{}]", self.linked(base, held)?, whole(index)?)
            }
            ExprKind::Call {
                callee,
                generics,
                args,
            } if generics.is_empty() => {
                let arg = |a: &Arg| {
                    let value = whole(&a.value)?;
                    Some(match &a.name {
                        Some(n) => format!("{}: {value}", n.name),
                        None => value,
                    })
                };
                let args: Option<Vec<String>> = args.iter().map(arg).collect();
                format!("{}({})", self.linked(callee, held)?, args?.join(", "))
            }
            ExprKind::Call { .. } => return None,
            _ => piece(e)?,
        })
    }
}
