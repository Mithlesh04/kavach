// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Inline unions while running (spec 2.6): a value made a member where
//! the checker said, with its member's tag (`Value::Member`); `s:
//! String` in a `match`; and `x is T` (spec 2.15), whose narrowed uses
//! read the member out. An `Unknown` (spec 2.23) is held the same way.

use crate::error_values::bare;
use crate::interp::Interp;
use crate::json::problems::{
    collected, problems_noted, set_unknown, start_collecting, take_back_problems, unknown,
};
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, ExprKind, Ident, Pattern, Span};
use kavach_checker::{Prim, Ty, TypeTest};
use kavach_resolver::DefId;
use kavach_runtime_core::json::Tree;
use kavach_runtime_core::json::names::{Unknown, met_mistake};
use std::borrow::Cow;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `e`'s value, made the member the checker chose for it, or read out
    /// of its inline union where `is` narrowed the name.
    pub(crate) fn eval_member(&mut self, e: &'a Expr) -> Eval<'a> {
        // What is noted at a dot lambda's span is its body's.
        if matches!(e.kind, ExprKind::DotLambda(_)) {
            return self.eval_plain(e);
        }
        let at = (e.span.start, e.span.end);
        // `Order` compared with a `Type` (spec 14.32).
        if let Some(t) = self.c.unions.type_names.get(&at) {
            return self.type_value(&t.kind, &t.name, e.span);
        }
        let mut v = self.eval_plain(e)?;
        if self.c.unions.unwraps.contains(&at)
            && let Value::Member(_, inner) = bare(&v)
        {
            v = (**inner).clone();
        }
        // A value put into an `Unknown`, even `none` (spec 2.23); one
        // that is a member already stays as it is, but an optional inline
        // union's value goes in whole.
        if let Some(&tag) = self.c.unions.unknown_wraps.get(&at)
            && (!matches!(v, Value::Member(..)) || self.whole_optional(tag))
        {
            return Ok(Value::Member(tag, Rc::new(v)));
        }
        if let Some((ty, tags)) = self.c.unions.unknown_finds.get(&at) {
            return self.find_in_unknown(v, ty, tags, e.span);
        }
        match self.c.unions.wraps.get(&at) {
            // A present optional is its value, so `none` stays `none`.
            Some(&tag) if !matches!(v, Value::Member(..) | Value::None) => {
                Ok(Value::Member(tag, Rc::new(v)))
            }
            _ => Ok(v),
        }
    }

    /// Whether the member with `tag` is an optional inline union, whose
    /// value, a member itself, goes into an `Unknown` whole (spec 2.23).
    fn whole_optional(&self, tag: u32) -> bool {
        matches!(&self.c.unions.members[tag as usize], Ty::Optional(t) if matches!(**t, Ty::Union(_)))
    }

    /// `v`, of type `ty` here, put into an `Unknown` with the tag, one of
    /// `tags`, of the type found now (spec 2.23): the type the running
    /// call gives a type parameter, or the type an interface value holds.
    fn find_in_unknown(&self, v: Value<'a>, ty: &Ty, tags: &[u32], span: Span) -> Eval<'a> {
        let ty = self.concrete(ty);
        let members = &self.c.unions.members;
        let exact = tags.iter().find(|t| members[**t as usize] == ty);
        let tag = match (exact, &v) {
            (Some(t), _) => Some(*t),
            // An inline union's member or an `Unknown`, as it is.
            (None, Value::Member(..)) => return Ok(v),
            (None, _) => (tags.iter().copied()).find(|t| {
                let m = &members[*t as usize];
                holds(&v, m) && self.args_fit(&v, m)
            }),
        };
        match tag {
            Some(t) => Ok(Value::Member(t, Rc::new(v))),
            None => Err(self.panic("found no type for this value in an `Unknown`", span)),
        }
    }

    /// `s: String` in a `match`: whether `v` holds that member, binding
    /// it to `s`. `v: Int | String` binds the value as it is, a member of
    /// the smaller union, and `c: Circle` an interface value's (spec 2.6,
    /// 2.15).
    pub(crate) fn match_typed(
        &mut self,
        p: &Pattern,
        id: &Ident,
        v: &Value<'a>,
        out: &mut Vec<(DefId, Value<'a>)>,
    ) -> bool {
        let at = (p.span.start, p.span.end);
        let test = self.c.unions.tests.get(&at).map(|t| self.running_test(t));
        let bound = match (test.as_deref(), bare(v)) {
            (Some(TypeTest::Member(tag)), Value::Member(t, inner)) if t == tag => (**inner).clone(),
            (Some(TypeTest::Members(tags)), Value::Member(t, _)) if tags.contains(t) => v.clone(),
            (Some(TypeTest::Type(ty)), _) => {
                let ty = self.concrete(ty);
                if !(holds(v, &ty) && self.args_fit(v, &ty)) {
                    return false;
                }
                v.clone()
            }
            _ => return false,
        };
        if let Some(&def) = self.decl.get(&id.span.start) {
            out.push((def, bound));
        }
        true
    }

    /// `json.decode` into an inline union (spec 2.6): the first member,
    /// in the order written, that the JSON fits with no field left over,
    /// or else the first it fits with the others skipped (decision 0296),
    /// unless a member would fit but for a field's own name in place of
    /// its JSON name (decision 0306); a `Json` member takes what the
    /// others don't, wherever it is written.
    pub(crate) fn decode_member(&mut self, t: &Tree, members: &[Ty], path: &str) -> Eval<'a> {
        // Every problem of a member is wanted, to tell why it doesn't fit.
        if !start_collecting() {
            return self.choose_member(t, members, path);
        }
        let chosen = self.choose_member(t, members, path);
        match collected().into_iter().next() {
            Some((at, want)) => self.no_field_at(&at, &want),
            None => chosen,
        }
    }

    /// The same, with the problems collected: those of the member given,
    /// when it fits but for them.
    fn choose_member(&mut self, t: &Tree, members: &[Ty], path: &str) -> Eval<'a> {
        let json = |m: &&Ty| matches!(m, Ty::Adt(d, _) if crate::json::is_json(*d));
        let plain = || members.iter().filter(|m| !json(m));
        let noted = problems_noted();
        let whole = |now| now == noted;
        // With fields to skip, first as if they were refused.
        if unknown() != Unknown::Refuse {
            let before = set_unknown(Unknown::Refuse);
            let met = met_mistake(false);
            let found = self.first_member(t, plain(), path, whole);
            let suspect = met_mistake(met);
            set_unknown(before);
            if let Some(v) = found? {
                return Ok(v);
            }
            // Then one that fits but for a field's own name in place of
            // its JSON name: no other is taken in its place in silence.
            if suspect && before == Unknown::CheckNames {
                let but_for_names =
                    |now: (usize, usize)| now != noted && now.0 - noted.0 == now.1 - noted.1;
                if let Some(v) = self.first_member(t, plain(), path, but_for_names)? {
                    return Ok(v);
                }
            }
        }
        let all = plain().chain(members.iter().filter(json));
        if let Some(v) = self.first_member(t, all, path, whole)? {
            return Ok(v);
        }
        let names: Vec<&str> = (members.iter())
            .filter_map(|m| self.c.unions.union_tag(m))
            .map(|tag| self.c.unions.names[tag as usize].as_str())
            .collect();
        self.problem(path, &one_of(&names))
    }

    /// `t` as the first of `members` whose problems, beside those already
    /// noted, `fits` takes; the problems of the others are taken back.
    fn first_member<'m>(
        &mut self,
        t: &Tree,
        members: impl Iterator<Item = &'m Ty>,
        path: &str,
        fits: impl Fn((usize, usize)) -> bool,
    ) -> Result<Option<Value<'a>>, Flow<'a>> {
        let noted = problems_noted();
        let waiting = self.drops.len();
        for m in members {
            match self.decode(t, m, path) {
                Ok(v) if fits(problems_noted()) => {
                    let tag = self.c.unions.union_tag(m).unwrap_or(0);
                    return Ok(Some(Value::Member(tag, Rc::new(v))));
                }
                Ok(_) | Err(Flow::Fail(_)) => take_back_problems(noted),
                Err(other) => return Err(other),
            }
            self.drops.forget(waiting);
        }
        Ok(None)
    }

    /// `test` as the running call makes it: one with a type parameter
    /// checks for the type the call gives it (spec 2.23).
    fn running_test<'t>(&self, test: &'t TypeTest) -> Cow<'t, TypeTest> {
        match test {
            TypeTest::Generic(ty) => Cow::Owned(self.c.unions.generic_test(&self.concrete(ty))),
            t => Cow::Borrowed(t),
        }
    }

    /// `x is T` (spec 2.15).
    pub(crate) fn is_check(&mut self, x: &'a Expr, span: Span) -> Eval<'a> {
        let v = self.eval(x)?;
        let Some(test) = self.c.unions.tests.get(&(span.start, span.end)) else {
            return Err(self.panic("this type check has a compile error", span));
        };
        let v = bare(&v);
        Ok(Value::Bool(match &*self.running_test(test) {
            TypeTest::Member(tag) => matches!(v, Value::Member(t, _) if t == tag),
            TypeTest::Members(tags) => matches!(v, Value::Member(t, _) if tags.contains(t)),
            TypeTest::Type(ty) => {
                // `s is Slot<T>` in a generic function: the call's `T`.
                let ty = self.concrete(ty);
                holds(v, &ty) && self.args_fit(v, &ty)
            }
            TypeTest::Variant(name) => {
                matches!(v, Value::Variant { name: n, .. } if **n == **name)
            }
            TypeTest::Always(b) => *b,
            TypeTest::Generic(_) => false,
        }))
    }
}

/// What JSON decoding wanted for an inline union: `one of String, Int`.
/// Native code writes the same (`rt_json_members.rs`).
pub(crate) fn one_of(names: &[&str]) -> String {
    format!("one of {}", names.join(", "))
}

/// Whether `v`, an interface value's concrete value, is a `ty`.
pub(crate) fn holds(v: &Value<'_>, ty: &Ty) -> bool {
    match (v, ty) {
        (Value::Record { def, .. }, Ty::Adt(d, _)) => def == d,
        (Value::Variant { union, .. }, Ty::Adt(d, _)) => union == d,
        (Value::Int(_, p) | Value::Wide(_, p), Ty::Prim(q)) => p == q,
        (Value::Float(_), Ty::Prim(p)) => *p == Prim::Float,
        (Value::Float32(_), Ty::Prim(p)) => *p == Prim::Float32,
        (Value::Decimal(_) | Value::BigDecimal(_), Ty::Prim(p)) => p.is_decimal(),
        (Value::BigInt(_), Ty::Prim(p)) => *p == Prim::BigInt,
        (Value::Bool(_), Ty::Prim(p)) => *p == Prim::Bool,
        (Value::Char(_), Ty::Prim(p)) => *p == Prim::Char,
        (Value::Str(_), Ty::Prim(p)) => *p == Prim::String,
        (Value::Bytes(_), Ty::Prim(p)) => *p == Prim::Bytes,
        _ => false,
    }
}
