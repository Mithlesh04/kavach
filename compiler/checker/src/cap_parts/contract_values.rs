// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which values a failed contract shows (spec 7.4): of its names, fields
//! and lengths, those with an order (1.8) or of a union of names alone,
//! which are short. A list is left out, as it may be long, and so is
//! everything in a contract about a secret (8.7).

use crate::checker::{Checker, Shape};
use crate::secret_flow::made_of;
use crate::ty::{Prim, Ty};
use kavach_ast::{Expr, ExprKind, contract_parts, contract_root};
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// Checks the contract `e`, and notes the values its failure shows.
    pub(crate) fn contract(&mut self, e: &Expr) {
        self.check_expect(e, &Ty::Prim(Prim::Bool));
        let (now, from) = made_of(&self.secrets_in(e));
        if now || !from.is_empty() {
            let at = (e.span.start, e.span.end);
            self.secret_flow.sides.push((at, now, from));
        }
        let mut parts = Vec::new();
        contract_parts(e, &mut parts);
        let shown = parts.into_iter().filter(|p| self.shows(p));
        let spans: Vec<_> = shown.map(|p| (p.span.start, p.span.end)).collect();
        self.made.facts.contract_values.extend(spans);
    }

    fn shows(&self, part: &Expr) -> bool {
        let Some(root) = contract_root(part) else {
            return false;
        };
        // `n != none and n > 0`: past the test, `n` is read as the number
        // it may not hold.
        if let Some(id) = root {
            let Some(&def) = self.res.uses.get(&id.span.start) else {
                return false;
            };
            let holds = matches!(
                self.res.defs[def].kind,
                DefKind::Param | DefKind::Local { .. } | DefKind::Field | DefKind::Result
            );
            let narrowed = self.locals.get(&def).is_some_and(|declared| {
                (self.type_at(id.span))
                    .is_some_and(|t| self.inf.resolve(&t) != self.inf.resolve(declared))
            });
            if !holds || narrowed {
                return false;
            }
        }
        // A `len` the program writes may panic, or have contracts itself.
        if let ExprKind::Call { callee, .. } = &part.kind
            && let ExprKind::Field { base, .. } = &callee.kind
            && !matches!(
                self.type_at(base.span).map(|t| self.inf.shallow(&t)),
                Some(Ty::Prim(_) | Ty::List(_) | Ty::Map(..) | Ty::Set(_))
            )
        {
            return false;
        }
        self.type_at(part.span).is_some_and(|t| self.is_short(&t))
    }

    fn is_short(&self, t: &Ty) -> bool {
        match self.inf.resolve(t) {
            Ty::Optional(inner) | Ty::Sized(inner, ..) => self.is_short(&inner),
            Ty::Adt(def, _)
                if let Some(Shape::Union(vs)) = self.types.get(&def).map(|i| &i.shape) =>
            {
                vs.iter().all(|v| v.fields.is_empty())
            }
            Ty::List(_) | Ty::Tuple(_) | Ty::Frozen(..) | Ty::Builtin(..) => false,
            Ty::Prim(Prim::Bytes) => false,
            t => self.ordered(&t) == Some(true),
        }
    }
}
