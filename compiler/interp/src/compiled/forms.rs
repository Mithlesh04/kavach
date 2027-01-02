// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! More expressions compiled, each as `eval_other` works it out: items
//! read by index, tuples and their parts, lists, maps, text with values
//! in it, `-x` and `not x`,
//! `match` and `if let`.

use super::{Code, leaf, plain, walked};
use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::Value;
use kavach_ast::*;
use kavach_resolver::DefId;
use kavach_runtime_core::list_index_panic;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `base[index]`; `xs[#k]` and slices are the tree walk's.
    pub(super) fn index_code(&self, e: &'a Expr, base: &'a Expr, index: &'a Expr) -> Code<'a> {
        if matches!(index.kind, ExprKind::FromEnd(_) | ExprKind::Part { .. }) {
            return walked(e);
        }
        // `xs[k]`, `xs` a variable and `k` changing none: read in place.
        let local = match &base.kind {
            ExprKind::Name(id) if !self.tables.noted(base.span) && changes_nothing(index) => {
                self.local_def(id)
            }
            _ => None,
        };
        let (base, index, span) = (self.expr_code(base), self.expr_code(index), e.span);
        plain(e, move |i| {
            if let Some(def) = local
                && let Some(Value::List(_)) = i.frames.last().and_then(|f| f.vars.get(&def))
            {
                let k = index(i)?;
                let frame = i.frames.last().expect("a frame");
                if let (Some(Value::List(items)), Value::Int(k, _)) = (frame.vars.get(&def), &k) {
                    return match usize::try_from(*k).ok().and_then(|at| items.get(at)) {
                        Some(v) => Ok(v.copied()),
                        None => Err(i.panic(list_index_panic(*k, items.len()), span)),
                    };
                }
                let b = frame.vars.get(&def).cloned().unwrap_or(Value::Unit);
                return i.index(b, k, span);
            }
            let b = base(i)?;
            let k = index(i)?;
            if let Value::Variant { union, .. } = &b
                && crate::json::is_json(*union)
            {
                return i.json_index(b, k, span);
            }
            i.index(b, k, span)
        })
    }

    /// `base.0`: read in place when `base` is a variable.
    pub(super) fn tuple_field_code(&self, e: &'a Expr, base: &'a Expr, index: u64) -> Code<'a> {
        let local = match &base.kind {
            ExprKind::Name(id) if !self.tables.noted(base.span) => self.local_def(id),
            _ => None,
        };
        let (base, span, at) = (self.expr_code(base), e.span, index as usize);
        let base = plain(e, move |i| match base(i)? {
            Value::Tuple(items) => Ok(items.get(at).cloned().unwrap_or(Value::Unit)),
            _ => Err(i.panic("not a tuple", span)),
        });
        let Some(def) = local else {
            return base;
        };
        // Read in place, no value is walked over.
        leaf(e, move |i| {
            if let Some(Value::Tuple(items)) = i.frames.last().and_then(|f| f.vars.get(&def)) {
                return Ok(items.get(at).map_or(Value::Unit, Value::copied));
            }
            base(i)
        })
    }

    /// `(a, b)` and `[a, b]`.
    pub(super) fn items_code(&self, e: &'a Expr, items: &'a [Expr], list: bool) -> Code<'a> {
        let codes: Vec<Code<'a>> = items.iter().map(|x| self.expr_code(x)).collect();
        let span = e.span;
        plain(e, move |i| {
            // A tuple's list comes from the spare ones, where a tuple
            // bound to names leaves its list (`let_code`), if it is not
            // much longer than the tuple: a tuple may be kept long.
            let n = codes.len();
            let spare = i.spare_values.last().map_or(0, Vec::capacity);
            let mut values = match !list && spare >= n && spare <= 2 * n {
                true => i.spare_values.pop().unwrap_or_default(),
                false => Vec::with_capacity(n),
            };
            for code in &codes {
                values.push(code(i)?);
            }
            match list {
                true => i.limited(span, Value::List(Rc::new(values.into()))),
                false => Ok(Value::Tuple(values)),
            }
        })
    }

    /// `-x`, `not x`, `~x`, as `unary_expr` works them out.
    pub(super) fn unary_code(&self, e: &'a Expr, op: UnaryOp, x: &'a Expr) -> Code<'a> {
        let int = matches!(x.kind, ExprKind::Int(_));
        let (code, span) = (self.expr_code(x), e.span);
        plain(e, move |i| match (op, int, code(i)?) {
            (UnaryOp::Neg, true, Value::Int(n, p)) => Ok(Value::Int(-n, p)),
            (_, _, v) => i.unary(op, v, span),
        })
    }

    /// `match`, as `match_expr` works it out; one with `ok` and `err`
    /// arms, which take a failed read too, is the tree walk's. `given` is
    /// the variable matched when it takes the result (`rebuilds_itself`).
    pub(super) fn match_code(
        &self,
        e: &'a Expr,
        scrutinee: &'a Expr,
        arms: &'a [MatchArm],
        given: Option<DefId>,
    ) -> Code<'a> {
        if arms.iter().any(MatchArm::takes_result) {
            return walked(e);
        }
        if given.is_some() {
            self.note_last_reads(arms);
        }
        let scrutinee = self.expr_code(scrutinee);
        let arms: Vec<_> = (arms.iter())
            .map(|a| {
                let guard = a.guard.as_ref().map(|g| self.expr_code(g));
                let body = self.expr_code(&a.body);
                (&a.pattern, self.pat(&a.pattern), guard, body)
            })
            .collect();
        let span = e.span;
        plain(e, move |i| {
            let value = match given.and_then(|def| i.frame().vars.remove(&def)) {
                Some(value) => value,
                None => scrutinee(i)?,
            };
            let mut value = Some(value);
            for (pattern, pat, guard, body) in &arms {
                // The arm's names end with the arm (spec 6.1).
                let Some(whole) = &value else {
                    break;
                };
                let mut bound = match pat {
                    Some(p) if !p.test(whole) => continue,
                    Some(p) => {
                        let mut bound = i.spare_lets.pop().unwrap_or_default();
                        i.bind_pat(p, whole, &mut bound);
                        bound
                    }
                    None => match i.bind_all(pattern, whole)? {
                        Some(bound) => bound,
                        None => continue,
                    },
                };
                let guarded = match guard {
                    Some(g) => g(i).map(|ok| ok == Value::Bool(true)),
                    None => Ok(true),
                };
                let ran = match guarded {
                    Ok(true) => {
                        // The arm's names alone hold its parts.
                        if given.is_some() {
                            value = None;
                        }
                        Some(i.holding(|i| body(i)))
                    }
                    Ok(false) => None,
                    Err(stop) => Some(Err(stop)),
                };
                i.unbind(&bound);
                if bound.capacity() > 0 && i.spare_lets.len() < 64 {
                    bound.clear();
                    i.spare_lets.push(bound);
                }
                if let Some(ran) = ran {
                    return ran;
                }
            }
            Err(i.panic("no `match` arm matched", span))
        })
    }

    /// Notes each arm's names that its body reads once: that read takes
    /// the value, so a list it holds grows where it is (spec 6.1).
    fn note_last_reads(&self, arms: &'a [MatchArm]) {
        for arm in arms {
            let own = arm.pattern.span.start..arm.pattern.span.end;
            let mut reads = self.tables.last_reads.borrow_mut();
            for (_, at) in kavach_checker::read_once(&arm.body) {
                let def = self.use_at(at).map(|d| &self.c.resolution.defs[d]);
                if (def.and_then(|d| d.span)).is_some_and(|s| own.contains(&s.start)) {
                    reads.insert(at);
                }
            }
        }
    }

    /// `if let name = value { … } else …`.
    pub(super) fn if_let_code(
        &self,
        e: &'a Expr,
        (name, value): (&'a Ident, &'a Expr),
        then: &'a Block,
        otherwise: Option<&'a Expr>,
    ) -> Code<'a> {
        let def: Option<DefId> = self.decl.get(&name.span.start).copied();
        let (value, then) = (self.expr_code(value), self.block_code(then));
        let otherwise = otherwise.map(|o| self.expr_code(o));
        plain(e, move |i| match value(i)? {
            Value::None => match &otherwise {
                Some(o) => i.holding(|i| o(i)),
                None => Ok(Value::Unit),
            },
            v => {
                if let Some(def) = def {
                    i.frame().vars.insert(def, v);
                }
                let result = i.holding(|i| then(i));
                // The bound value ends with its block (spec 6.1).
                if let Some(def) = def {
                    i.frame().vars.remove(&def);
                }
                result
            }
        })
    }

    /// Text with values in it, `` `{a} and {b}` ``.
    pub(super) fn text_code(&self, e: &'a Expr, parts: &'a [StrPart]) -> Code<'a> {
        enum Part<'a> {
            Text(&'a str),
            /// A name, which may be an error with a context to show.
            Name(&'a Expr),
            Value(Code<'a>),
        }
        let parts: Vec<Part<'a>> = (parts.iter())
            .map(|p| match p {
                StrPart::Text(t) => Part::Text(t),
                StrPart::Expr(x) if matches!(x.kind, ExprKind::Name(_)) => Part::Name(x),
                StrPart::Expr(x) => Part::Value(self.expr_code(x)),
            })
            .collect();
        let span = e.span;
        plain(e, move |i| {
            let mut text = String::new();
            for part in &parts {
                let v = match part {
                    Part::Text(t) => {
                        text.push_str(t);
                        continue;
                    }
                    Part::Name(x) => i.eval_shown(x)?,
                    Part::Value(code) => code(i)?,
                };
                match &v {
                    Value::Str(s) => text.push_str(s),
                    v => text.push_str(&i.shown(v, true, span)?),
                }
            }
            Ok(Value::Str(Rc::from(text)))
        })
    }

    /// `{"a": 1, [k]: v}`, its entries in the order written.
    pub(super) fn map_code(&self, e: &'a Expr, entries: &'a [(Expr, Expr)]) -> Code<'a> {
        let codes: Vec<(Code<'a>, Code<'a>)> = (entries.iter())
            .map(|(k, v)| (self.expr_code(k), self.expr_code(v)))
            .collect();
        let span = e.span;
        plain(e, move |i| {
            let mut map = MapValue::default();
            for (k, v) in &codes {
                let (k, v) = (k(i)?, v(i)?);
                map.insert(k, v);
            }
            i.limited(span, Value::Map(Rc::new(map)))
        })
    }
}

/// Whether working out `e` changes no variable: names, number literals
/// and arithmetic on them, as an index mostly is.
fn changes_nothing(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Name(_) | ExprKind::Int(_) => true,
        ExprKind::Binary(_, l, r) => changes_nothing(l) && changes_nothing(r),
        _ => false,
    }
}
