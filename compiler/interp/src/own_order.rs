// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The order of a program's own types with `Comparable` (spec 1.8,
//! 2.16): `sort`, `min` and `max` of a list of them, and the keys of
//! `sort_by`, `min_by` and `max_by`, call the type's `compare`, as `<`
//! does. Native code does the same (`lower/src/lower_own_order.rs`).

use crate::interp::Interp;
use crate::value::{Flow, Value};
use kavach_ast::{BinaryOp, FnDecl, Span};
use std::cmp::Ordering;

impl<'a> Interp<'a> {
    /// The `compare` method of `v`'s type, when it has one.
    fn compare_of(&self, v: &Value<'a>) -> Option<&'a FnDecl> {
        self.operator_of(v, "compare")
    }

    /// Method `name` of the program's own type `v` is of.
    pub(crate) fn operator_of(&self, v: &Value<'a>, name: &str) -> Option<&'a FnDecl> {
        let def = match v.unsealed() {
            Value::Record { def, .. } => def,
            Value::Variant { union, .. } => union,
            _ => return None,
        };
        self.methods.get(def)?.get(name).copied()
    }

    /// Whether `a op b` holds in a chain, `op` calling `method` on a
    /// program's own type (spec 1.8, 2.16). A `T: Comparable` may be a
    /// number here, whose `compare` is its order, 0 for a `NaN`.
    pub(crate) fn own_compared(
        &mut self,
        op: BinaryOp,
        method: &str,
        a: &Value<'a>,
        b: &Value<'a>,
        span: Span,
    ) -> Result<bool, Flow<'a>> {
        let (a, b) = (a.unsealed(), b.unsealed());
        let n = match self.operator_of(a, method) {
            Some(f) => match self.call_fn(f, Some(a.clone()), vec![(None, b.clone())], span)? {
                Value::Bool(holds) => return Ok(holds),
                Value::Int(n, _) => n.cmp(&0),
                _ => Ordering::Equal,
            },
            None => crate::ops::compare(a, b).unwrap_or(Ordering::Equal),
        };
        Ok(match op {
            BinaryOp::Lt => n.is_lt(),
            BinaryOp::Le => n.is_le(),
            BinaryOp::Gt => n.is_gt(),
            _ => n.is_ge(),
        })
    }

    /// Whether `keys` are values of a type with `Comparable`.
    pub(crate) fn own_order(&self, keys: &[Value<'a>]) -> bool {
        keys.first().is_some_and(|v| self.compare_of(v).is_some())
    }

    /// `a` against `b`, by their type's `compare`.
    fn order_of(&mut self, a: &Value<'a>, b: &Value<'a>, span: Span) -> Result<Ordering, Flow<'a>> {
        // A sealed value orders as its value (decision 0169).
        let (a, b) = (a.unsealed(), b.unsealed());
        let Some(f) = self.compare_of(a) else {
            return Ok(crate::ops::list_order(a, b));
        };
        let n = self.call_fn(f, Some(a.clone()), vec![(None, b.clone())], span)?;
        Ok(match n {
            Value::Int(n, _) => n.cmp(&0),
            _ => Ordering::Equal,
        })
    }

    /// The positions of `keys`, in a stable order of the keys: a merge
    /// sort, which ends whatever `compare` gives.
    pub(crate) fn sorted_positions(
        &mut self,
        keys: &[Value<'a>],
        span: Span,
    ) -> Result<Vec<usize>, Flow<'a>> {
        let n = keys.len();
        let mut src: Vec<usize> = (0..n).collect();
        let mut width = 1;
        while width < n {
            let mut dst = Vec::with_capacity(n);
            let mut lo = 0;
            while lo < n {
                let (mid, hi) = ((lo + width).min(n), (lo + 2 * width).min(n));
                let (mut i, mut j) = (lo, mid);
                while i < mid || j < hi {
                    let right = j < hi
                        && (i >= mid || self.order_of(&keys[src[j]], &keys[src[i]], span)?.is_lt());
                    if right {
                        dst.push(src[j]);
                        j += 1;
                    } else {
                        dst.push(src[i]);
                        i += 1;
                    }
                }
                lo = hi;
            }
            src = dst;
            width *= 2;
        }
        Ok(src)
    }

    /// The position of the first smallest key, or of the first largest.
    pub(crate) fn best_position(
        &mut self,
        keys: &[Value<'a>],
        largest: bool,
        span: Span,
    ) -> Result<Option<usize>, Flow<'a>> {
        let mut best = None;
        for k in 0..keys.len() {
            let better = match best {
                None => true,
                Some(b) => {
                    let o = self.order_of(&keys[k], &keys[b], span)?;
                    if largest { o.is_gt() } else { o.is_lt() }
                }
            };
            if better {
                best = Some(k);
            }
        }
        Ok(best)
    }
}
