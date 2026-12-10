// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Indexing and slicing in a `gpu fn` (spec 15.4): a slice is an error
//! that says why, and `v[k]` on a program's own type with `Index` (2.16)
//! calls its `index` method when that method fits a `gpu fn` itself.

use crate::checker::Checker;
use crate::gpu_fit::Fits;
use crate::gpu_walk::Walk;
use crate::ty::Ty;
use kavach_ast::*;
use std::collections::HashMap;

/// Why a `gpu fn` can't slice (spec 15.4).
const SLICE: &str = "a `gpu fn` can't slice (`x[a:b:step]`): it holds no lists, and a `Slice` method takes a `Part`, whose ends are `Int?`s, which a `gpu fn` can't hold either. Slice the list before the `map` (`xs[a:b].map(f)`), or read the fields you need (spec 15.4)";

/// Whether `index` is a slice, or a key of many dimensions with one.
fn is_slice(index: &Expr) -> bool {
    match &index.kind {
        ExprKind::Part { .. } => true,
        ExprKind::Tuple(keys) | ExprKind::Dims(keys) => keys.iter().any(is_slice),
        _ => false,
    }
}

impl Walk<'_> {
    /// Whether `e` is a slice, which a `gpu fn` can't make: said once.
    pub(crate) fn slicing(&mut self, e: &Expr) -> bool {
        let ExprKind::Index { index, .. } = &e.kind else {
            return false;
        };
        if is_slice(index) {
            self.errors.push((e.span, SLICE.to_string()));
        }
        is_slice(index)
    }

    /// `base[index]` on a program's own type: whether it is one, its
    /// `index` method checked to fit a `gpu fn`, and its key walked.
    pub(crate) fn own_index(
        &mut self,
        c: &Checker<'_>,
        e: &Expr,
        base: &Expr,
        index: &Expr,
    ) -> bool {
        let note = c.user_index.get(&crate::user_index::at(base, index));
        let Some(Ty::Adt(def, _)) = self.types.get(&(base.span.start, base.span.end)) else {
            return false;
        };
        let method = (c.methods.get(def))
            .and_then(|m| m.get("index"))
            .and_then(|sig| sig.def);
        let name = &c.res.defs[*def].name;
        let why = match (note.copied(), method.and_then(|m| self.fits.get(&m))) {
            (Some("index"), Some(None)) => None,
            (Some("index"), Some(Some(reason))) => Some(format!(
                "`{name}[k]` here: it calls `{name}.index`, which doesn't fit a `gpu fn`, since {reason}"
            )),
            (Some("index"), None) => Some(format!(
                "`{name}[k]` here: its `index` method is written outside the type, and only one inside it is checked to fit"
            )),
            (Some("index#"), _) => Some(
                "`x[#k]`: it calls `len`, which gives an `Int`; count from the start instead"
                    .to_string(),
            ),
            (Some(_), _) => {
                Some("`x[k]` of a type with more than one `Index`: give it one".to_string())
            }
            (None, _) => return false,
        };
        match why {
            Some(why) => self
                .errors
                .push((e.span, format!("a `gpu fn` can't use {why} (spec 15.4)"))),
            None => {
                self.expr(c, base);
                self.expr(c, index);
            }
        }
        true
    }
}

impl Checker<'_> {
    /// Whether each record type's own `index` method fits a `gpu fn`
    /// (spec 15.4), into `fits` by the method's definition.
    pub(crate) fn gpu_index_fits(
        &self,
        file: &File,
        types: &HashMap<(u32, u32), Ty>,
        fits: &mut Fits,
    ) {
        let none = Fits::new();
        for item in &file.items {
            let ItemKind::Type(t) = &item.kind else {
                continue;
            };
            let (TypeBody::Record(r), Some(ty)) = (&t.body, self.decl.get(&t.name.span.start))
            else {
                continue;
            };
            let sig = self.methods.get(ty).and_then(|m| m.get("index"));
            for m in &r.methods {
                let ItemKind::Fn(f) = &m.kind else {
                    continue;
                };
                let Some(&def) = self
                    .decl
                    .get(&f.name.span.start)
                    .filter(|_| f.name.name == "index")
                else {
                    continue;
                };
                let misfit = match t.generics.is_empty() {
                    true => self.gpu_misfit(f, sig, types, &none),
                    false => Some("its type is generic".into()),
                };
                fits.insert(def, misfit);
            }
        }
    }
}
