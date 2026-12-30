// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Written numbers in generic code (spec 2.9): in `fn over<T: Number>(a:
//! T) -> Bool { a > 300 }` the 300 is a `T`. A generic function is
//! compiled once for each type it is called with, so each of them must
//! hold its numbers, and have its `**`. A function that gives its own
//! type parameter on needs what the one it calls needs. The error is at
//! the call. What a generic type's method needs is asked where the
//! method is called, so a `Tensor<Decimal>` is fine as long as nothing
//! takes its power.

use crate::checker::Checker;
use crate::constants::{const_int, fits, holds_text};
use crate::generic_json::GenericCall;
use crate::ty::{Prim, Ty};
use crate::written_numbers::{misfit, one_number};
use kavach_ast::{Code, Expr, ExprKind, Span, UnaryOp};
use kavach_resolver::DefId;
use std::collections::{BTreeSet, HashMap, HashSet};

/// What generic code asks of a type parameter's type.
#[derive(Clone, Debug)]
pub(crate) enum Need {
    /// To hold this constant, and whether it is beside an operator.
    Number(Expr, bool),
    /// To have `**`.
    Power,
}

/// A need of a type parameter: a function's own (`None`), or a type's,
/// in the method that has the need. `None` for a type's parameter is
/// what every value of the type needs: a field's default asks for it, or
/// a method nothing calls by name (`implicit`).
type Slot = (DefId, Option<DefId>);

/// A type given for a type parameter: the function or type it is a
/// parameter of, the parameter, the type, the function this is in, and
/// where.
struct Given {
    callee: DefId,
    slot: Slot,
    ty: Ty,
    caller: Option<DefId>,
    span: Span,
}

/// Methods a type has for the language to call, not for code to name.
const IMPLICIT: [&str; 7] = [
    "display",
    "drop",
    "compare",
    "index",
    "index_set",
    "slice",
    "len",
];

impl Checker<'_> {
    /// Notes that method `name` of type `owner` runs for an operator at
    /// `span`, or through a bound: `a ** b` calls `a.pow(b)`.
    pub(crate) fn note_operator_use(
        &mut self,
        owner: DefId,
        name: &str,
        subst: &HashMap<DefId, Ty>,
        span: Span,
    ) {
        if !subst.is_empty()
            && let Some(def) = (self.methods.get(&owner))
                .and_then(|m| m.get(name))
                .and_then(|sig| sig.def)
        {
            let args = subst.iter().map(|(p, t)| (*p, t.clone())).collect();
            (self.sizes.written.calls).push((self.current_fn, def, args, span));
        }
    }

    /// The methods of generic types that run with no call that names
    /// them: for an interface the type implements, when it prints, is
    /// compared, indexed or dropped.
    fn implicit_methods(&self) -> HashSet<DefId> {
        let mut found = HashSet::new();
        for (owner, methods) in &self.methods {
            let interfaces = self.implements.get(owner).into_iter().flatten();
            let named: Vec<_> = interfaces.filter_map(|i| self.methods.get(i)).collect();
            for (name, sig) in methods {
                if IMPLICIT.contains(&name.as_str()) || named.iter().any(|m| m.contains_key(name)) {
                    found.extend(sig.def);
                }
            }
        }
        found
    }

    /// Checks each type given for a type parameter against what its
    /// generic code asks of it: `needs`, with the type parameter and the
    /// function it is in. `calls` are the generic functions used as
    /// values and the methods operators call.
    pub(crate) fn check_generic_numbers(
        &mut self,
        needs: Vec<(DefId, Option<DefId>, Need)>,
        calls: Vec<GenericCall>,
    ) {
        if needs.is_empty() {
            return;
        }
        let implicit = self.implicit_methods();
        let of_types: HashSet<DefId> = (self.types.values())
            .flat_map(|t| t.generics.iter().copied())
            .collect();
        let slot = |p: DefId, f: Option<DefId>| match of_types.contains(&p) {
            true => (p, f.filter(|f| !implicit.contains(f))),
            false => (p, None),
        };
        let mut asked: HashMap<Slot, BTreeSet<usize>> = HashMap::new();
        for (i, (p, f, _)) in needs.iter().enumerate() {
            asked.entry(slot(*p, *f)).or_default().insert(i);
        }
        // A literal nothing else gave a type has its own (spec 1.7).
        let own = |t: &Ty| match self.inf.resolve(t) {
            Ty::Var(v) => self.inf.kind(v).own().map_or(Ty::Error, Ty::Prim),
            t => t,
        };
        let mut given = Vec::new();
        for (caller, callee, args, span) in self.unions.unknown_calls.iter().chain(&calls) {
            given.extend(args.iter().map(|(p, t)| Given {
                callee: *callee,
                slot: slot(*p, Some(*callee)),
                ty: own(t),
                caller: *caller,
                span: *span,
            }));
        }
        for (def, args, span, _) in &self.types_given {
            given.extend(args.iter().map(|(p, t)| Given {
                callee: *def,
                slot: (*p, None),
                ty: own(t),
                caller: None,
                span: *span,
            }));
        }
        // Until no function learns of another thing it asks for.
        loop {
            let mut grew = false;
            for g in &given {
                if let (Ty::Param(q), Some(more)) = (&g.ty, asked.get(&g.slot).cloned()) {
                    let mine = asked.entry(slot(*q, g.caller)).or_default();
                    let before = mine.len();
                    mine.extend(more);
                    grew |= mine.len() > before;
                }
            }
            if !grew {
                break;
            }
        }
        given.sort_by_key(|g| g.span.start);
        let mut known: HashMap<(Slot, Prim), Option<Lack>> = HashMap::new();
        let mut told = HashSet::new();
        for g in given {
            let (Ty::Prim(prim), Some(ids)) = (g.ty, asked.get(&g.slot)) else {
                continue;
            };
            let why = known
                .entry((g.slot, prim))
                .or_insert_with(|| ids.iter().find_map(|i| lacks(&needs[*i].2, prim)));
            // What every value of a type needs is one mistake, wherever
            // the type is given its arguments.
            let of_type = of_types.contains(&g.slot.0) && g.slot.1.is_none();
            let place = match of_type {
                true => (Some((g.slot.0, prim)), 0),
                false => (None, g.span.start),
            };
            if let Some((uses, why)) = why
                && told.insert(place)
            {
                // A method written more than once is named `pow#2` inside.
                let f = self
                    .def_name(g.callee)
                    .split('#')
                    .next()
                    .unwrap_or_default();
                let name = self.def_name(g.slot.0);
                let message = format!(
                    "`{f}` uses {uses} a `{name}`, and here that is `{}`, {why} (spec 2.9)",
                    prim.name()
                );
                self.error(g.span, Code::TypeMismatch, message);
            }
        }
    }
}

/// What `need` asks that a type lacks, and why it does.
type Lack = (String, String);

/// What `need` asks that number type `p` doesn't have.
fn lacks(need: &Need, p: Prim) -> Option<Lack> {
    match need {
        Need::Power if p.is_decimal() => Some((
            "`**` on".into(),
            "which has no `**`: multiply instead".into(),
        )),
        Need::Power => None,
        Need::Number(e, beside) if p.is_int() => {
            let range = matches!(p, Prim::Ranged(..));
            let v = match one_number(e) && *beside && range {
                true => const_int(e).filter(|v| !fits(v, Prim::Int)),
                false => misfit(e, p),
            }?;
            Some((
                format!("the number `{v}` as"),
                format!("which holds {}", holds_text(p)),
            ))
        }
        Need::Number(e, _) if matches!(p, Prim::Float | Prim::Float32) => {
            if let Some(v) = misfit(e, p) {
                return Some((
                    format!("the number `{v}` as"),
                    "which can't hold it exactly".into(),
                ));
            }
            if minus_zero(e) {
                return Some((
                    "the whole number `-0` as".into(),
                    "which has a minus zero: write `0`".into(),
                ));
            }
            let text = past_float32(e).filter(|_| p == Prim::Float32)?;
            Some((
                format!("the number `{text}` as"),
                "whose largest is about 3.4e38".into(),
            ))
        }
        Need::Number(e, _) => {
            let v = crate::written_places::unheld(e, p)?;
            let Prim::Places(digits, places) = p else {
                return None;
            };
            let before = digits - places;
            Some((
                format!("the number `{v}` as"),
                format!("which holds {before} digits before the point and {places} after"),
            ))
        }
    }
}

/// Whether `-0` is in constant `e`, with no point: a whole number has no
/// minus zero, and a float has one (spec 2.1).
fn minus_zero(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Unary(UnaryOp::Neg, x) => matches!(x.kind, ExprKind::Int(0)) || minus_zero(x),
        ExprKind::Binary(_, l, r) => minus_zero(l) || minus_zero(r),
        _ => false,
    }
}

/// A number literal in constant `e` that would be `inf` as a `Float32`.
fn past_float32(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Float(text) => {
            let wide: f64 = text.replace('_', "").parse().ok()?;
            (wide.is_finite() && (wide as f32).is_infinite()).then_some(text)
        }
        ExprKind::Unary(UnaryOp::Neg, x) => past_float32(x),
        ExprKind::Binary(_, l, r) => past_float32(l).or_else(|| past_float32(r)),
        _ => None,
    }
}
