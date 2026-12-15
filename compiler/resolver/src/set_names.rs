// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x = 5` for an `x` that doesn't exist yet, as Python makes a variable
//! (spec 1.4): one message says to write `let`.

use crate::DefKind;
use crate::resolver::Resolver;
use kavach_ast::{Code, Expr, ExprKind, StrPart};

impl Resolver {
    /// Whether `target = value` sets a name nothing declares. It is
    /// reported here, and the name then exists, so its later uses give no
    /// message of their own.
    pub(crate) fn set_without_let(&mut self, target: &Expr, value: &Expr) -> bool {
        let ExprKind::Name(ident) = &target.kind else {
            return false;
        };
        let name = &ident.name;
        // Known further on, or in another place: `unknown` says which.
        let known = self.lookup(name).is_some()
            || self.variants.contains_key(name)
            || self.later.iter().any(|names| names.contains(name))
            || self.top_lets.contains(name)
            || self.top_parts.contains(name);
        if known || !name.starts_with(char::is_lowercase) {
            return false;
        }
        self.expr(value);
        let make = format!("write `let {name} = {}` (spec 1.4)", shown(value));
        // A name of one or two letters is close to many.
        let close = self.suggest(name).filter(|_| name.len() > 2);
        let message = match close {
            Some(s) => {
                format!("`{name}` is not defined; did you mean `{s}`? To make a variable, {make}")
            }
            None => format!("`{name}` is not defined: to make a variable, {make}"),
        };
        self.error(ident.span, Code::UnknownName, message);
        self.define_quiet(name, DefKind::Local { mutable: true });
        true
    }
}

/// A short value as written; `…` for others.
fn shown(e: &Expr) -> String {
    match &e.kind {
        ExprKind::Int(n) => n.to_string(),
        ExprKind::Float(text) => text.clone(),
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::Name(id) => id.name.clone(),
        ExprKind::Block(b) if b.stmts.is_empty() => "{:}".to_string(),
        ExprKind::Map(entries) if entries.is_empty() => "{:}".to_string(),
        ExprKind::List(items) if items.is_empty() => "[]".to_string(),
        ExprKind::Str(parts) => match parts.as_slice() {
            [] => "\"\"".to_string(),
            [StrPart::Text(t)] if t.len() <= 40 && !t.contains(['"', '\n']) => {
                format!("\"{t}\"")
            }
            _ => "…".to_string(),
        },
        _ => "…".to_string(),
    }
}
