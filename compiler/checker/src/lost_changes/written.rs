// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Code as a message shows it, with the program's own names.

use crate::always_panics::help::code;
use crate::checker::Checker;
use kavach_ast::*;

/// The longest code a message shows in full.
const LONGEST: usize = 60;

/// `e` as code, when it is short: what `help::code` writes, and
/// comparisons, `and`, `or`, `not`, `true`, characters, lists, dicts and
/// a lambda of one parameter.
pub(crate) fn written(e: &Expr) -> Option<String> {
    whole(e).filter(|t| t.chars().count() <= LONGEST)
}

/// `e` as code, with `…` for what is too long to show: `find(…)`.
pub(crate) fn shown(e: &Expr) -> String {
    let short = match &e.kind {
        ExprKind::Call { callee, .. } => written(callee).map(|c| format!("{c}(…)")),
        _ => None,
    };
    (written(e).or(short)).unwrap_or_else(|| "…".to_string())
}

pub(crate) fn whole(e: &Expr) -> Option<String> {
    Some(match &e.kind {
        ExprKind::Bool(b) => b.to_string(),
        ExprKind::None => "none".to_string(),
        ExprKind::Char(c) if !c.is_control() && *c != '\'' && *c != '\\' => format!("'{c}'"),
        ExprKind::List(items) => {
            let items: Option<Vec<String>> = items.iter().map(whole).collect();
            format!("[{}]", items?.join(", "))
        }
        ExprKind::Map(entries) if entries.is_empty() => "{:}".to_string(),
        ExprKind::Map(entries) => {
            let entry = |(k, v): &(Expr, Expr)| Some(format!("{}: {}", whole(k)?, whole(v)?));
            let entries: Option<Vec<String>> = entries.iter().map(entry).collect();
            format!("{{{}}}", entries?.join(", "))
        }
        ExprKind::FromEnd(k) => format!("#{}", whole(k)?),
        ExprKind::Unary(UnaryOp::Not, x) => format!("not {}", piece(x)?),
        ExprKind::Binary(op, l, r) if code(e).is_none() => {
            format!("{} {} {}", piece(l)?, op.as_str(), piece(r)?)
        }
        ExprKind::Lambda { params, body } => match params.as_slice() {
            [p] if p.ty.is_none() && !matches!(body.kind, ExprKind::Block(_)) => {
                format!("{} => {}", p.name.name, whole(body)?)
            }
            _ => return None,
        },
        _ => return code(e),
    })
}

/// `e` beside an operator: in brackets unless it is one piece.
pub(crate) fn piece(e: &Expr) -> Option<String> {
    match e.kind {
        ExprKind::Binary(..) | ExprKind::Lambda { .. } | ExprKind::Unary(UnaryOp::Not, _) => {
            Some(format!("({})", whole(e)?))
        }
        _ => whole(e),
    }
}

/// Place `e` as code, with `at` for the name it starts at: `t.tags` with
/// `todos[0]` is `todos[0].tags`.
pub(crate) fn place(e: &Expr, at: &str) -> Option<String> {
    Some(match &e.kind {
        ExprKind::Name(_) => at.to_string(),
        ExprKind::Field { base, name, .. } => format!("{}.{}", place(base, at)?, name.name),
        ExprKind::TupleField { base, index } => format!("{}.{index}", place(base, at)?),
        ExprKind::Index { base, index } => {
            format!("{}[{}]", place(base, at)?, whole(index)?)
        }
        _ => return None,
    })
}

impl Checker<'_> {
    /// `shown`, the text of `e`, with the module its first name was written
    /// with: `random.shuffle(xs)`, where the program's tree keeps
    /// `shuffle` alone.
    pub(crate) fn with_module(&self, e: &Expr, shown: String) -> String {
        let mut first = e;
        while let ExprKind::Call { callee: x, .. }
        | ExprKind::Field { base: x, .. }
        | ExprKind::Index { base: x, .. } = &first.kind
        {
            first = x;
        }
        let module = match &first.kind {
            ExprKind::Name(id) if first.span.start < id.span.start => self
                .res
                .def_at(id.span.start)
                .and_then(|d| d.span)
                .map(|s| &self.res.modules[self.res.module_at(s.start)].name),
            _ => None,
        };
        match module.and_then(|m| m.rsplit('.').next()) {
            Some(m) if !m.is_empty() => format!("{m}.{shown}"),
            _ => shown,
        }
    }
}
