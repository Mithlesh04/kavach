// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Two tensors brought to one shape (spec 14.33.1): two shapes known
//! while compiling must be the same, and `t.broadcast_to(shape)` writes
//! out the repeating. A shape known only while running broadcasts as the
//! operation runs.

use crate::checker::Checker;
use crate::tensor_shapes::Sizes;
use crate::tensor_types::Size;
use crate::ty::Ty;
use kavach_ast::{Code, Span};

/// `sizes` as numbers, when every one is known.
fn known(sizes: &[Size]) -> Option<Vec<i64>> {
    let number = |s: &Size| match s {
        Some(Ty::Num(n)) => Some(*n),
        _ => None,
    };
    sizes.iter().map(number).collect()
}

impl Checker<'_> {
    /// The sizes of `a op b`, item by item. Two shapes that are known and
    /// differ are an error, also when one could be repeated to fit; a
    /// number, or a tensor of no dimensions, goes with any shape.
    pub(crate) fn item_by_item(&mut self, a: Sizes, b: Sizes, op: &str, span: Span) -> Sizes {
        let shapes = (a.as_deref().and_then(known), b.as_deref().and_then(known));
        let before = self.errors.len();
        let out = self.broadcast(a, b, op, span);
        if let (Some(a), Some(b)) = shapes
            && a != b
            && !a.is_empty()
            && !b.is_empty()
            && self.errors.len() == before
        {
            let to = self.shape_shown(out.as_deref().unwrap_or_default());
            self.error(span, Code::TypeMismatch, format!("`{op}` needs tensors of one shape, and these are {a:?} and {b:?}: write `.broadcast_to({to})` after what is to be repeated (spec 14.33)"));
            return None;
        }
        out
    }

    /// An error when a tensor of sizes `own` can't be repeated to the
    /// shape `to`, both known.
    pub(crate) fn stretches(&mut self, own: &Sizes, to: &Sizes, span: Span) {
        let (Some(own), Some(to)) = (
            own.as_deref().and_then(known),
            to.as_deref().and_then(known),
        ) else {
            return;
        };
        let fits = own.len() <= to.len()
            && (own.iter().rev())
                .zip(to.iter().rev())
                .all(|(from, into)| from == into || *from == 1);
        if !fits {
            self.never(span, format!("a tensor of shape {own:?} can't be repeated to {to:?}: from the right, each of its sizes must be 1 or the same (spec 14.33)"));
        }
    }

    /// `a` and `b` brought to one shape (spec 14.33): sizes are matched
    /// from the last one, and a 1 is repeated.
    pub(crate) fn broadcast(&mut self, a: Sizes, b: Sizes, op: &str, span: Span) -> Sizes {
        let (a, b) = (a?, b?);
        let n = a.len().max(b.len());
        let one = || Some(Ty::Num(1));
        let at = |s: &[Size], i: usize| match (i + s.len()).checked_sub(n) {
            Some(k) => s[k].clone(),
            None => one(),
        };
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let (x, y) = (at(&a, i), at(&b, i));
            out.push(match (&x, &y) {
                _ if x == y => x,
                (Some(Ty::Num(1)), _) => y,
                (_, Some(Ty::Num(1))) => x,
                (Some(Ty::Num(p)), Some(Ty::Num(q))) => {
                    let (sa, sb) = (self.shape_shown(&a), self.shape_shown(&b));
                    self.never(span, format!("`{op}` can't broadcast {sa} with {sb}: sizes {p} and {q} don't fit, and neither is 1 (spec 14.33)"));
                    return None;
                }
                // The other is this size or 1, or the operation panics.
                (Some(Ty::Num(_)), _) => x,
                (_, Some(Ty::Num(_))) => y,
                _ => None,
            });
        }
        Some(out)
    }
}
