// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Pattern matching: the names a pattern binds, `match`, and ending
//! those names with their block (spec 6.1).

use crate::interp::Interp;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::cmp::Ordering;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// The bindings `p` makes when it matches `v`, or `None` if it doesn't.
    pub(crate) fn matches(
        &mut self,
        p: &'a Pattern,
        v: &Value<'a>,
    ) -> Result<Option<Vec<(DefId, Value<'a>)>>, Flow<'a>> {
        let mut out = Vec::new();
        let ok = self.match_into(p, v, &mut out)?;
        Ok(ok.then_some(out))
    }

    pub(crate) fn match_into(
        &mut self,
        p: &'a Pattern,
        v: &Value<'a>,
        out: &mut Vec<(DefId, Value<'a>)>,
    ) -> Result<bool, Flow<'a>> {
        Ok(match (&p.kind, v) {
            (PatternKind::Wildcard, _) => true,
            (PatternKind::Binding(id), _) => {
                if let Some(&def) = self.decl.get(&id.span.start) {
                    out.push((def, v.clone()));
                }
                true
            }
            (PatternKind::Literal(e), _) => self.eval(e)? == *v,
            // Every number type and `Char`: what `<=` and `<` say of the
            // value (spec 4.3). A `NaN` is in no range.
            (PatternKind::Range { lo, hi, inclusive }, _) => {
                let above = crate::ops::compare(&self.eval(lo)?, v);
                let below = crate::ops::compare(v, &self.eval(hi)?);
                above.is_some_and(Ordering::is_le)
                    && below.is_some_and(|o| o.is_lt() || (*inclusive && o.is_eq()))
            }
            (PatternKind::Tuple(ps), Value::Tuple(items)) if ps.len() == items.len() => {
                for (p, item) in ps.iter().zip(items) {
                    if !self.match_into(p, item, out)? {
                        return Ok(false);
                    }
                }
                true
            }
            // Destructuring (spec 1.12): lists by position, maps by key,
            // records by field (`destructure.rs`).
            (PatternKind::List { items, rest }, Value::List(xs)) => {
                for (i, it) in items.iter().enumerate() {
                    self.take_part(&it.pattern, xs.get(i).cloned(), it.default.as_ref(), out)?;
                }
                if let Some(def) = rest.as_ref().and_then(|r| self.decl.get(&r.span.start)) {
                    let left = xs.iter().skip(items.len()).cloned().collect();
                    out.push((*def, Value::List(Rc::new(left))));
                }
                true
            }
            (PatternKind::List { items, .. }, Value::Map(m)) => {
                for it in items {
                    let Some(key) = self.map_key(it)? else {
                        continue;
                    };
                    self.take_part(&it.pattern, m.get(&key).cloned(), it.default.as_ref(), out)?;
                }
                true
            }
            (PatternKind::Record(fields), Value::Record { fields: values, .. }) => {
                for f in fields {
                    let part = values
                        .iter()
                        .find(|x| *x.name == *f.field.name)
                        .map(|x| x.value.clone());
                    self.take_part(&f.pattern, part, f.default.as_ref(), out)?;
                }
                true
            }
            (PatternKind::None, Value::None) => true,
            (PatternKind::Typed(id, _), v) => self.match_typed(p, id, v, out),
            (PatternKind::Ok(inner), Value::Ok(x)) => self.match_into(inner, x, out)?,
            // A name holds the error with its context (spec 5.7).
            (PatternKind::Err(inner), Value::Err(x)) => match &inner.kind {
                PatternKind::Binding(_) => self.match_into(inner, x, out)?,
                _ => self.match_into(inner, crate::error_values::bare(x), out)?,
            },
            // An `Error` with `context` added still matches the error it
            // holds (spec 5.5, 5.7), and one that was an inline union's
            // member matches as that member.
            (PatternKind::Variant { .. }, Value::Context(_, inner)) => {
                self.match_into(p, inner, out)?
            }
            (PatternKind::Variant { .. }, Value::Member(_, inner)) => {
                self.match_into(p, inner, out)?
            }
            (
                PatternKind::Variant { path, fields },
                Value::Variant {
                    union,
                    name,
                    fields: values,
                    ..
                },
            ) => {
                let last = path.segments.last().expect("a name");
                let res = &self.c.resolution;
                let kind = self.use_at(last.span.start).map(|d| res.defs[d].kind);
                // An ambiguous bare name was settled by the checker from the
                // value's type, so its name is enough here.
                let is_variant = matches!(kind, Some(DefKind::Variant { .. }))
                    || res.ambiguous.contains_key(&last.span.start);
                // A name with its type (`FsError.Denied`) matches only that
                // type: an `Error` can hold another one's `Denied`.
                let other_type = path.segments.len() > 1
                    && matches!(kind, Some(DefKind::Variant { of }) if of != *union);
                if !is_variant || other_type || **name != *last.name {
                    return Ok(false);
                }
                self.match_fields(fields.as_deref(), values, out)?
            }
            // A record pattern (spec 4.3): every value of its type fits,
            // so only the patterns inside its fields can fail.
            (
                PatternKind::Variant { path, fields },
                Value::Record {
                    def,
                    fields: values,
                    ..
                },
            ) => {
                let last = path.segments.last().expect("a name");
                if self.use_at(last.span.start).as_ref() != Some(def) {
                    return Ok(false);
                }
                self.match_fields(fields.as_deref(), values, out)?
            }
            (PatternKind::AnyOf(all), _) => {
                let from = out.len();
                for p in all {
                    if self.match_into(p, v, out)? {
                        return Ok(true);
                    }
                    out.truncate(from);
                }
                false
            }
            _ => false,
        })
    }

    pub(crate) fn match_expr(
        &mut self,
        scrutinee: &'a Expr,
        arms: &'a [MatchArm],
        span: Span,
    ) -> Eval<'a> {
        let can_fail = arms.iter().any(MatchArm::takes_result);
        // `ok` and `err` take a failed read too, as `catch` does (2.22).
        let given = match can_fail {
            true => self.in_read_place(span, |me| me.eval(scrutinee)),
            false => self.eval(scrutinee),
        };
        let value = match given {
            Ok(v) if can_fail => Value::Ok(Box::new(v)),
            Err(Flow::Fail(e)) if can_fail => Value::Err(Box::new(e)),
            other => other?,
        };
        for arm in arms {
            // The arm's names end with the arm (spec 6.1).
            let Some(bound) = self.bind_all(&arm.pattern, &value)? else {
                continue;
            };
            let guarded = match &arm.guard {
                Some(g) => self.eval(g).map(|ok| ok == Value::Bool(true)),
                None => Ok(true),
            };
            let ran = match guarded {
                Ok(true) => Some(self.holding(|me| me.eval(&arm.body))),
                Ok(false) => None,
                Err(stop) => Some(Err(stop)),
            };
            self.unbind(&bound);
            if let Some(ran) = ran {
                return ran;
            }
        }
        Err(self.panic("no `match` arm matched", span))
    }

    /// Whether the fields of a variant or record match their patterns: a
    /// bare name takes the field it names, else the one at its place.
    fn match_fields(
        &mut self,
        fields: Option<&'a [FieldPattern]>,
        values: &[Field<'a>],
        out: &mut Vec<(DefId, Value<'a>)>,
    ) -> Result<bool, Flow<'a>> {
        for (i, fp) in fields.unwrap_or_default().iter().enumerate() {
            let field_name = match (&fp.name, &fp.pattern.kind) {
                (Some(n), _) => Some(n.name.as_str()),
                (None, PatternKind::Binding(b)) if values.iter().any(|f| *f.name == *b.name) => {
                    Some(b.name.as_str())
                }
                _ => None,
            };
            let value = match field_name {
                Some(n) => values.iter().find(|f| *f.name == *n),
                None => values.get(i),
            };
            match value {
                Some(f) if self.match_into(&fp.pattern, &f.value, out)? => {}
                _ => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Binds what `pattern` takes from `v`, if it matches: the names
    /// bound, to end with their block (`unbind`).
    pub(crate) fn bind_all(
        &mut self,
        pattern: &'a Pattern,
        v: &Value<'a>,
    ) -> Result<Option<Vec<DefId>>, Flow<'a>> {
        let Some(bindings) = self.matches(pattern, v)? else {
            return Ok(None);
        };
        let mut bound = Vec::with_capacity(bindings.len());
        for (def, v) in bindings {
            self.frame().vars.insert(def, v);
            bound.push(def);
        }
        Ok(Some(bound))
    }

    /// Ends names `bound` made, the last made first (spec 6.1).
    pub(crate) fn unbind(&mut self, bound: &[DefId]) {
        for def in bound.iter().rev() {
            self.frame().vars.remove(def);
        }
    }
}
