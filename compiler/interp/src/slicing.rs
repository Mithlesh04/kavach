// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Indexing and slicing (spec 2.19): `x[#k]`, `x[start:end:step]`,
//! a text's characters, and setting a slice. The rules themselves are in
//! `kavach_runtime_core::slices`, shared with native code.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, ExprKind, Span};
use kavach_checker::{Prim, Ty, is_stream};
use kavach_runtime_core::slices::{self, Part};
use std::rc::Rc;

/// How many positions `v` has: items, characters or bytes.
pub(crate) fn positions(v: &Value<'_>) -> Option<usize> {
    Some(match v {
        Value::List(items) => items.len(),
        Value::Str(s) => s.chars().count(),
        Value::Bytes(b) => b.len(),
        _ => return None,
    })
}

/// `xs[part] = value` on the list in `slot`: as many items as the slice
/// has, each set in place (spec 2.19).
pub(crate) fn set_slice<'a>(
    slot: &mut Value<'a>,
    part: &Part,
    value: Value<'a>,
) -> Result<(), String> {
    let (Value::List(items), Value::List(given)) = (slot, value) else {
        return Err("can't assign here".to_string());
    };
    let at = part.set_positions(items.len(), given.len())?;
    let items = Rc::make_mut(items);
    for (i, v) in at.into_iter().zip(given.iter()) {
        items[i] = v.clone();
    }
    Ok(())
}

/// `(a..infinity)[k:n:step]` (spec 1.8): the numbers at positions `k`
/// up to `n`, counted from the start, as if the range were the list
/// `[a, a + 1, …]`. The checker made sure `n` is written and nothing
/// counts from the end.
fn endless_slice<'a>(a: i128, part: &Part) -> Result<Value<'a>, String> {
    let step = part.step.unwrap_or(1);
    if step < 1 {
        return Err("the step of a slice of a range that never ends must be 1 or more".to_string());
    }
    let end = part.end.unwrap_or(0);
    let mut at = part.start.unwrap_or(0).max(0);
    let mut items = Vec::new();
    while at < end {
        let n = a + i128::from(at);
        if n > i128::from(i64::MAX) {
            return Err(format!("integer overflow: {a} + {at} doesn't fit in Int"));
        }
        items.push(Value::Int(n, Prim::Int));
        // `end - at` is positive here, so it never overflows.
        at = if end - at <= step { end } else { at + step };
    }
    Ok(Value::List(Rc::new(items.into())))
}

impl<'a> Interp<'a> {
    /// `base[index]` for a plain index: an item, a value or a character.
    pub(crate) fn index(&self, base: Value<'a>, index: Value<'a>, span: Span) -> Eval<'a> {
        match (base, index) {
            (Value::List(items), Value::Int(i, _)) => {
                match usize::try_from(i).ok().and_then(|i| items.get(i)) {
                    Some(v) => Ok(v.clone()),
                    None => {
                        Err(self.panic(kavach_runtime_core::list_index_panic(i, items.len()), span))
                    }
                }
            }
            (Value::Map(m), key) => Ok(m.get(&key).cloned().unwrap_or(Value::None)),
            (Value::Bytes(b), Value::Int(i, _)) => self.byte_at(&b, i, span),
            // A text's characters (spec 2.19).
            (Value::Str(s), Value::Int(i, _)) => kavach_runtime_core::slices::char_at(&s, i)
                .map(Value::Char)
                .map_err(|m| self.panic(m, span)),
            _ => Err(self.panic("this can't be indexed", span)),
        }
    }

    /// `base[index]` when `index` is `#k` or a slice; `None` otherwise.
    pub(crate) fn index_form(
        &mut self,
        base: &'a Expr,
        index: &'a Expr,
        span: Span,
    ) -> Option<Eval<'a>> {
        match &index.kind {
            ExprKind::FromEnd(k) => Some(self.counted_from_end(base, k, span)),
            ExprKind::Part { .. } => Some(self.slice(base, index, span)),
            _ => None,
        }
    }

    fn counted_from_end(&mut self, base: &'a Expr, k: &'a Expr, span: Span) -> Eval<'a> {
        let b = self.eval(base)?;
        let k = self.int_of(k)?;
        let n = positions(&b).unwrap_or(0);
        self.index(b, Value::Int(slices::from_end(n, k), Prim::Int), span)
    }

    fn slice(&mut self, base: &'a Expr, index: &'a Expr, span: Span) -> Eval<'a> {
        // A chain's slice, with no list built before it (spec 6.1).
        if let Some(cut) = self.quiet_slice(base, index, span) {
            return cut;
        }
        let b = self.eval(base)?;
        let part = self.part(index)?;
        let stream = match self.type_at(&base.type_key()) {
            Some(Ty::Result(ok, _)) => is_stream(ok),
            Some(t) => is_stream(t),
            None => false,
        };
        if stream {
            return self.stream_slice(b, &part, span);
        }
        let cut = match &b {
            Value::List(items) => {
                slices::pick(items, &part).map(|v| Value::List(Rc::new(v.into())))
            }
            Value::Str(s) => slices::text(s, &part).map(|t| Value::Str(Rc::new(t))),
            Value::Bytes(bytes) => slices::pick(bytes, &part).map(|v| Value::Bytes(v.into())),
            // `(a..infinity)[k:n]` (spec 1.8).
            Value::Range(r) if r.1 == crate::ops::ENDLESS => {
                return endless_slice(r.0, &part).map_err(|m| self.panic(m, span));
            }
            _ => return Err(self.panic("this can't be sliced", span)),
        };
        cut.map_err(|m| self.panic(m, span))
    }

    /// The numbers of a slice as written.
    pub(crate) fn part(&mut self, index: &'a Expr) -> Result<Part, Flow<'a>> {
        let ExprKind::Part { start, end, step } = &index.kind else {
            return Ok(Part::default());
        };
        let mut part = Part::default();
        if let Some(x) = start {
            let (v, from_end) = self.bound(x)?;
            part.start = Some(v);
            part.start_from_end = from_end;
        }
        if let Some(x) = end {
            let (v, from_end) = self.bound(x)?;
            part.end = Some(v);
            part.end_from_end = from_end;
        }
        if let Some(x) = step {
            part.step = Some(self.int_of(x)?);
        }
        Ok(part)
    }

    /// An end of a slice: its number, and whether it was written `#k`.
    fn bound(&mut self, x: &'a Expr) -> Result<(i64, bool), Flow<'a>> {
        match &x.kind {
            ExprKind::FromEnd(k) => Ok((self.int_of(k)?, true)),
            _ => Ok((self.int_of(x)?, false)),
        }
    }

    pub(crate) fn int_of(&mut self, x: &'a Expr) -> Result<i64, Flow<'a>> {
        match self.eval(x)? {
            Value::Int(n, _) => Ok(n.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64),
            _ => Err(self.panic("a position must be a whole number", x.span)),
        }
    }
}
