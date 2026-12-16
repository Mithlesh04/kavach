// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a message about two number types can say only once the whole file
//! is checked (decision 0268): whether a `Decimal` is in the same
//! expression, as then nothing in it is told to become a float, and
//! whether a function divides whole numbers inside, as then converting
//! what it gives comes too late.

use crate::checker::Checker;
use crate::number_advice::{divided_inside, division};
use crate::number_mismatch::{Beside, Kind, kind};
use crate::ty::Ty;
use kavach_ast::visit::{VisitMut, walk_expr, walk_file};
use kavach_ast::*;
use std::collections::HashSet;

impl Checker<'_> {
    /// Notes `e`, an operator's result, given where a `Decimal` goes.
    pub(crate) fn note_decimal_place(&mut self, e: &Expr, expected: Option<&Ty>) {
        if !matches!(e.kind, ExprKind::Binary(..)) {
            return;
        }
        let want = match expected.map(|t| self.inf.resolve(t)) {
            Some(Ty::Optional(inner)) => *inner,
            Some(t) => t,
            None => return,
        };
        if matches!(want, Ty::Prim(p) if p.is_decimal()) {
            let at = (e.span.start, e.span.end);
            self.sizes.decimal_places.insert(at);
        }
    }

    /// Notes that the message at `at` may say to convert what a function
    /// gives, which may divide whole numbers inside.
    pub(crate) fn note_call(&mut self, at: Span, e: &Expr, beside: Option<Beside>) {
        let left = match beside {
            Some(Beside::Operator(l, _) | Beside::Link(l, _)) => Some(l),
            _ => None,
        };
        for x in [Some(e), left].into_iter().flatten() {
            let ExprKind::Call { callee, .. } = &x.kind else {
                continue;
            };
            let found = match &callee.kind {
                ExprKind::Name(f) => (self.res.uses.get(&f.span.start), &f.name),
                ExprKind::Field { name, .. } => {
                    (self.method_calls.get(&name.span.start), &name.name)
                }
                _ => continue,
            };
            let whole = self
                .type_at(x.type_span())
                .and_then(|t| self.number_type(&t));
            if let (Some(&def), name) = found
                && whole.map(kind) == Some(Kind::Whole)
            {
                let call = (at, def, name.clone());
                self.sizes.call_advice.push(call);
            }
        }
    }

    /// The messages that say to convert a call of a function whose result
    /// is a division of whole numbers: the fraction is lost inside it.
    fn advise_calls(&mut self, file: &File) {
        let calls = std::mem::take(&mut self.sizes.call_advice);
        if calls.is_empty() {
            return;
        }
        let fns = functions(file);
        for (at, def, name) in calls {
            let body = (fns.iter())
                .find(|f| self.decl.get(&f.name.span.start) == Some(&def))
                .and_then(|f| f.body.as_ref());
            let results = body.map_or(Vec::new(), crate::always_panics::results);
            let Some(value) = results.iter().find_map(division) else {
                continue;
            };
            let Some(e) = self.errors.iter_mut().find(|e| e.span == at) else {
                continue;
            };
            let Some((found, _)) = e.message.split_once(": a value keeps") else {
                continue;
            };
            let to = match e.message.contains("`Decimal(") || e.message.contains(" Decimal(") {
                true => "Decimal",
                false => "Float",
            };
            e.message = format!("{found}: {} (spec 2.1)", divided_inside(&name, value, to));
        }
    }

    /// The messages that advise a float where a `Decimal` is in the same
    /// expression, now every type is known: they keep to `Decimal`s.
    pub(crate) fn advise_later(&mut self, file: &File) {
        self.keep_to_decimals(file);
        self.advise_calls(file);
    }

    fn keep_to_decimals(&mut self, file: &File) {
        let advice = std::mem::take(&mut self.sizes.float_advice);
        if advice.is_empty() {
            return;
        }
        let mut find = Expressions {
            types: (self.expr_types.iter())
                .filter(|(_, t)| matches!(self.inf.resolve(t), Ty::Prim(p) if p.is_decimal()))
                .map(|(s, _)| (s.start, s.end))
                .chain(self.sizes.decimal_places.iter().copied())
                .collect(),
            exact: HashSet::new(),
        };
        walk_file(&mut find, &mut file.clone());
        for (span, message, decimal) in advice {
            if !find.exact.contains(&(span.start, span.end)) {
                continue;
            }
            let told =
                |e: &&mut kavach_resolver::Diagnostic| e.span == span && e.message == message;
            if let Some(e) = self.errors.iter_mut().find(told) {
                e.message = decimal;
            }
        }
    }
}

/// Every function and method of `file`.
fn functions(file: &File) -> Vec<&FnDecl> {
    fn of(items: &[Item]) -> impl Iterator<Item = &FnDecl> {
        items.iter().filter_map(|i| match &i.kind {
            ItemKind::Fn(f) => Some(f),
            _ => None,
        })
    }
    let mut fns: Vec<&FnDecl> = of(&file.items).collect();
    for item in &file.items {
        match &item.kind {
            ItemKind::Extend(e) => fns.extend(of(&e.methods)),
            ItemKind::Capability(c) => fns.extend(of(&c.methods)),
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body {
                    fns.extend(of(&r.methods));
                }
            }
            _ => {}
        }
    }
    fns
}

/// Finds the operands of the expressions with a `Decimal` in them: a
/// chain of operators, down to what isn't one.
struct Expressions {
    /// The spans whose type is `Decimal`, or that go where one does.
    types: HashSet<(u32, u32)>,
    /// Every part of a chain with one of those.
    exact: HashSet<(u32, u32)>,
}

impl VisitMut for Expressions {
    fn expr(&mut self, e: &mut Expr) {
        let at = |e: &Expr| (e.span.start, e.span.end);
        // A chain's parts are visited again on their own, which adds
        // nothing the whole chain didn't.
        let (mut parts, mut open) = (Vec::new(), vec![&*e]);
        while let Some(x) = open.pop() {
            parts.push(at(x));
            match &x.kind {
                ExprKind::Binary(_, l, r) => open.extend([&**l, &**r]),
                ExprKind::Unary(_, x) => open.push(x),
                ExprKind::Compare(first, links) => {
                    open.push(first);
                    open.extend(links.iter().map(|(_, x)| x));
                }
                _ => {}
            }
        }
        if parts.iter().any(|p| self.types.contains(p)) {
            self.exact.extend(parts);
        }
        walk_expr(self, e);
    }
}
