// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The code `kavach fix file:line --option N` writes (spec 11.10), and
//! where: a contract line, an early `return`, a default.

use super::fix_spot::Spot;
use crate::interp::Interp;
use kavach_ast::{Expr, ExprKind, FnDecl, Span};
use kavach_checker::{Prim, Ty};
use kavach_resolver::DefKind;

impl<'a> Interp<'a> {
    /// `require condition` after the function's other `require`s, before
    /// its `ensure`s and `example`s.
    pub(super) fn contract_line(&self, f: &FnDecl, condition: &str) -> Option<(Span, String)> {
        let src = &self.c.src;
        let line = |at: u32| src[..at as usize].rfind('\n').map_or(0, |i| i + 1);
        let indent = |from: usize| {
            let rest = &src[from..];
            &rest[..rest.len() - rest.trim_start_matches([' ', '\t']).len()]
        };
        let body = f.body.as_ref()?.span.start;
        let own = indent(line(f.name.span.start));
        if let Some(last) = f.requires.last() {
            let at = last.span.end as usize;
            return Some((Span::new(at, at), format!("\n{own}    require {condition}")));
        }
        let brace = line(body);
        let first = (f.ensures.iter().map(|e| e.span))
            .chain(f.examples.iter().map(|e| e.expr.span))
            .map(|s| line(s.start))
            .min();
        // `{` on a line of its own has contracts before it already.
        if let Some(at) = first.filter(|at| *at <= brace) {
            return Some((Span::new(at, at), format!("{own}    require {condition}\n")));
        }
        let head = src[..body as usize].trim_end().len();
        Some((
            Span::new(head, body as usize),
            format!("\n{own}    require {condition}\n{own}"),
        ))
    }

    pub(super) fn guard_line(
        &self,
        f: &FnDecl,
        spot: &Spot,
        bad: &str,
        then: &str,
    ) -> Option<(Span, String)> {
        let src = &self.c.src;
        let at = spot.stmt.start as usize;
        let line = src[..at].rfind('\n').map_or(0, |i| i + 1);
        let indent = &src[line..at];
        if indent.trim().is_empty() {
            let guard = format!("if {bad} {{\n{indent}    {then}\n{indent}}}\n{indent}");
            return Some((Span::new(at, at), guard));
        }
        // `fn half(n: Int) -> Int { 10 / n }`, all on one line.
        let body = f.body.as_ref()?.span;
        let inside = &src[body.start as usize + 1..body.end as usize - 1];
        if inside.contains('\n') || src[line..body.start as usize].trim_start().starts_with('{') {
            return None;
        }
        let own = &src[line..];
        let own = &own[..own.len() - own.trim_start().len()];
        let inside = inside.trim();
        let text = format!(
            "{{\n{own}    if {bad} {{\n{own}        {then}\n{own}    }}\n{own}    {inside}\n{own}}}"
        );
        Some((body, text))
    }

    /// Whether `e` means the same worked out at `at`, before the code it
    /// is in, and working it out twice does nothing: names known there,
    /// and no call but the plain ones.
    pub(super) fn known_before(&self, e: &Expr, at: u32, f: &FnDecl) -> bool {
        let res = &self.c.resolution;
        super::fix_spot::is_quiet(e)
            && super::fix_spot::names(e).iter().all(|(name, text)| {
                if text == "self" {
                    return f.params.iter().any(|p| p.ty.is_none());
                }
                let Some(def) = res.uses.get(&name.start) else {
                    return false;
                };
                let d = &res.defs[*def];
                match d.kind {
                    DefKind::Param => {
                        let own = f.params.iter().find(|p| Some(p.name.span) == d.span);
                        own.is_some_and(|p| !p.is_inout)
                    }
                    DefKind::Local { .. } => {
                        let at_start = at == f.name.span.start;
                        res.module_consts.contains(def)
                            || !at_start && d.span.is_some_and(|s| s.start < at)
                    }
                    _ => true,
                }
            })
    }

    /// `e`'s code, in parentheses where an operator beside it would take
    /// a part of it.
    pub(super) fn whole(&self, e: &Expr) -> String {
        let text = self.text(e.span);
        let whole = matches!(
            e.kind,
            ExprKind::Name(_)
                | ExprKind::SelfValue
                | ExprKind::Int(_)
                | ExprKind::Float(_)
                | ExprKind::Str(_)
                | ExprKind::Bool(_)
                | ExprKind::None
                | ExprKind::List(_)
                | ExprKind::Field { .. }
                | ExprKind::TupleField { .. }
                | ExprKind::Index { .. }
                | ExprKind::Call { .. }
        );
        match whole || text.starts_with('(') && text.ends_with(')') {
            true => text.to_string(),
            false => format!("({text})"),
        }
    }

    /// `code` in place of the expression at `at`: in parentheses, unless
    /// what is around it can't take a part of it.
    pub(super) fn fitted(&self, at: Span, code: &str) -> String {
        let src = &self.c.src;
        let before = src[..at.start as usize].trim_end_matches([' ', '\t']);
        let after = src[at.end as usize..].trim_start_matches([' ', '\t']);
        let opens = before.ends_with(['(', '[', ',', '{', '\n'])
            || before.ends_with("return")
            || before.ends_with('=') && !before.ends_with("==");
        let closes = after.is_empty() || after.starts_with([')', ']', ',', '}', '\n', '\r']);
        match opens && closes {
            true => code.to_string(),
            false => format!("({code})"),
        }
    }
}

/// The value a missing `ty` could be, written as code.
pub(super) fn default_of(ty: &Ty) -> Option<&'static str> {
    Some(match ty {
        Ty::Prim(Prim::Float | Prim::Float32) => "0.0",
        Ty::Prim(Prim::String) => "\"\"",
        Ty::Prim(Prim::Bool) => "false",
        Ty::Prim(Prim::Char | Prim::Bytes | Prim::Ranged(..)) => return None,
        Ty::Prim(_) => "0",
        Ty::List(_) => "[]",
        Ty::Map(..) => "{:}",
        _ => return None,
    })
}

/// As [`default_of`], for a result's type as it is written: `""` for a
/// function that gives nothing.
pub(super) fn default_for(ret: &str) -> Option<&'static str> {
    Some(match ret {
        "()" => "",
        "Int" | "Int8" | "Int16" | "Int32" | "UInt8" | "UInt16" | "UInt32" | "UInt64"
        | "BigInt" | "Decimal" => "0",
        "Float" | "Float32" => "0.0",
        "String" => "\"\"",
        "Bool" => "false",
        _ if ret.ends_with('?') => "none",
        _ if ret.starts_with('[') && ret.ends_with(']') => "[]",
        _ if ret.starts_with('{') && ret.ends_with('}') => "{:}",
        _ => return None,
    })
}
