// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Generic code under generated tests (spec 11.2): built-in types put in
//! for its type parameters, the first two that meet each one's bounds.

use super::values::Gen;
use crate::interp::Interp;
use kavach_ast::{FnDecl, GenericParam, ItemKind, TypeExpr, TypeKind};
use kavach_checker::{Prim, Ty};
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

/// The built-in types tried for a type parameter, in this order.
const TYPES: [Prim; 7] = [
    Prim::Int,
    Prim::String,
    Prim::Float,
    Prim::Float32,
    Prim::Bool,
    Prim::Decimal,
    Prim::Char,
];

/// The order for a parameter with an arithmetic bound: floats first, so
/// whole-number overflow, which comes with the type put in, isn't taken
/// for the code's bug (spec 11.2).
const FLOATS_FIRST: [Prim; 7] = [
    Prim::Float,
    Prim::Float32,
    Prim::Int,
    Prim::String,
    Prim::Bool,
    Prim::Decimal,
    Prim::Char,
];

/// The bounds that allow arithmetic (spec 2.9, 2.16).
const ARITHMETIC: [&str; 7] = ["Number", "Add", "Sub", "Mul", "Div", "Rem", "Neg"];

/// One way to fill a function's type parameters: the types written after
/// its type's name and after its own (`<Int>`, or empty), and the type
/// put in for each parameter.
pub(super) struct Filling {
    pub(super) of_type: String,
    pub(super) of_fn: String,
    pub(super) types: HashMap<DefId, Ty>,
}

/// The generator for a built-in type put in for a type parameter.
pub(super) fn gen_for(t: &Ty) -> Option<Gen> {
    Some(match t {
        Ty::Prim(Prim::String) => Gen::Str,
        Ty::Prim(Prim::Float) => Gen::Float,
        Ty::Prim(Prim::Float32) => Gen::Float32,
        Ty::Prim(p @ (Prim::Decimal | Prim::Places(..))) => Gen::Decimal(*p),
        Ty::Prim(Prim::Bool) => Gen::Bool,
        Ty::Prim(Prim::Char) => Gen::Char,
        Ty::Prim(p) => Gen::Int(*p),
        _ => return None,
    })
}

/// `<Int, String>`, or nothing for no types.
fn written(types: &[Prim]) -> String {
    match types {
        [] => String::new(),
        _ => format!(
            "<{}>",
            types
                .iter()
                .map(|p| p.name())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

impl<'a> Interp<'a> {
    /// The fillings of `f`'s type parameters and of its `owner` type's:
    /// one with no types when neither is generic. `Err` says why there
    /// is none.
    pub(super) fn fillings(
        &self,
        f: &FnDecl,
        owner: Option<DefId>,
    ) -> Result<Vec<Filling>, String> {
        let decl = owner.and_then(|d| self.records.get(&d).or_else(|| self.unions.get(&d)));
        let own: &[GenericParam] = decl.map_or(&[], |d| &d.generics);
        if own.iter().chain(&f.generics).any(|g| g.is_number()) {
            return Err("generic, with a number parameter (2.9)".to_string());
        }
        // Each parameter's types: the type's own, with the method's
        // `where` bounds, then the function's.
        let mut choices: Vec<Vec<Prim>> = Vec::new();
        for (n, g) in own.iter().chain(&f.generics).enumerate() {
            let mut bounds: Vec<&TypeExpr> = g.bounds.iter().collect();
            if n < own.len() {
                let wheres = f.where_bounds.iter().filter(|w| w.name.name == g.name.name);
                bounds.extend(wheres.flat_map(|w| &w.bounds));
            }
            let arithmetic = bounds.iter().any(|b| {
                self.builtin_bound(b)
                    .is_some_and(|n| ARITHMETIC.contains(&n))
            });
            let order = if arithmetic { FLOATS_FIRST } else { TYPES };
            let fit = order
                .into_iter()
                .filter(|p| bounds.iter().all(|b| self.meets(*p, b)));
            let fit: Vec<Prim> = fit.take(2).collect();
            if fit.is_empty() {
                return Err(format!(
                    "generic, and no built-in type meets the bounds of its `{}`",
                    g.name.name
                ));
            }
            choices.push(fit);
        }
        let rounds = choices.iter().map(Vec::len).max().unwrap_or(1);
        let mut out = Vec::new();
        for k in 0..rounds {
            let picked: Vec<Prim> = choices.iter().map(|c| c[k.min(c.len() - 1)]).collect();
            let (of_type, of_fn) = picked.split_at(own.len());
            let mut types = HashMap::new();
            for (g, p) in f.generics.iter().zip(of_fn) {
                if let Some(&d) = self.decl.get(&g.name.span.start) {
                    types.insert(d, Ty::Prim(*p));
                }
            }
            if let Some(def) = owner.filter(|_| !own.is_empty()) {
                let ts: Vec<Ty> = of_type.iter().map(|p| Ty::Prim(*p)).collect();
                // The type's parameters as its fields name them, and as
                // the method does (an `extend<S>` block's, spec 2.5).
                types.extend(self.type_params(def, &ts));
                self.owner_generics(f, def, &ts, &mut types);
            }
            out.push(Filling {
                of_type: written(of_type),
                of_fn: written(of_fn),
                types,
            });
        }
        Ok(out)
    }

    /// Whether built-in type `p` meets `bound`: a built-in bound as spec
    /// 2.9 and 2.16 say, or an interface the program extends `p` with.
    fn meets(&self, p: Prim, bound: &TypeExpr) -> bool {
        let number = matches!(p, Prim::Int | Prim::Float | Prim::Float32 | Prim::Decimal);
        if let Some(name) = self.builtin_bound(bound) {
            return match name {
                n if ARITHMETIC.contains(&n) => number,
                "Floating" => matches!(p, Prim::Float | Prim::Float32),
                "Comparable" => number || p == Prim::String,
                "BitAnd" | "BitOr" | "BitNot" => matches!(p, Prim::Int | Prim::Bool),
                _ => false,
            };
        }
        // `extend Int: Describe` (spec 2.8).
        let def = self.def_of(bound);
        self.c.file.items.iter().any(|item| match &item.kind {
            ItemKind::Extend(x) => {
                matches!(&x.target.kind, TypeKind::Named { path, args }
                    if args.is_empty() && path.segments.len() == 1 && path.segments[0].name == p.name())
                    && x.implements.iter().any(|i| self.def_of(i) == def)
            }
            _ => false,
        })
    }

    /// The name of a built-in bound, as `Number`; `None` for an interface
    /// of the program's own. A `where` bound is found by its name (2.9).
    fn builtin_bound<'t>(&self, bound: &'t TypeExpr) -> Option<&'t str> {
        let TypeKind::Named { path, .. } = &bound.kind else {
            return None;
        };
        let def = self.def_of(bound);
        let res = &self.c.resolution;
        (def.is_none_or(|d| res.defs[d].kind == DefKind::Builtin))
            .then(|| path.segments.last().map_or("", |s| s.name.as_str()))
    }

    /// What a written named type refers to.
    fn def_of(&self, t: &TypeExpr) -> Option<DefId> {
        let TypeKind::Named { path, .. } = &t.kind else {
            return None;
        };
        let uses = &self.c.resolution.uses;
        let last = path.segments.last()?;
        (uses.get(&last.span.start))
            .or_else(|| uses.get(&path.segments[0].span.start))
            .copied()
    }
}
