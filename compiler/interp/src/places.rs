// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The place an assignment stores into: a variable's field, item,
//! slice or tuple element, reached step by step.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{AssignOp, Expr, ExprKind, Span};
use kavach_resolver::DefId;
use std::rc::Rc;

/// One step from a variable to the part being assigned: `.field`, `[i]`, `.0`.
/// The variable a place rooted at `self` names: an `inout self` method's
/// `self`, kept in its frame (spec 2.5).
pub(crate) const SELF: DefId = DefId::MAX;

#[derive(Clone)]
pub(crate) enum Step<'a> {
    Field(&'a str),
    Index(Value<'a>),
    /// `[#k]` and `[a:b:step]` (spec 2.19).
    FromEnd(i64),
    Slice(kavach_runtime_core::slices::Part),
    Tuple(usize),
}

/// Follows `steps` inside `slot` and stores `value` there.
pub(crate) fn set<'a>(
    slot: &mut Value<'a>,
    steps: &[Step<'a>],
    value: Value<'a>,
) -> Result<(), String> {
    let Some((step, rest)) = steps.split_first() else {
        *slot = value;
        return Ok(());
    };
    let at;
    let step = match (step, &*slot) {
        (Step::Slice(part), _) if rest.is_empty() => {
            return crate::slicing::set_slice(slot, part, value);
        }
        (Step::FromEnd(k), v) => {
            let n = crate::slicing::positions(v).unwrap_or(0);
            at = Step::Index(Value::Int(
                kavach_runtime_core::slices::from_end(n, *k),
                kavach_checker::Prim::Int,
            ));
            &at
        }
        _ => step,
    };
    let next = match (step, slot) {
        (Step::Field(name), Value::Record { fields, .. }) => {
            let fields = Rc::make_mut(fields);
            let field = fields.list.iter_mut().find(|f| *f.name == **name);
            let Some(field) = field else {
                return Err("can't assign here".to_string());
            };
            set(&mut field.value, rest, value)?;
            // Changed in place: the same value, unless a copy shares it.
            crate::drops::renew(&mut fields.life, &fields.list, false);
            return Ok(());
        }
        (Step::Index(Value::Int(i, _)), Value::List(items)) => {
            let items = Rc::make_mut(items);
            let len = items.len();
            let item = usize::try_from(*i).ok().and_then(|i| items.get_mut(i));
            if item.is_none() {
                return Err(kavach_runtime_core::list_index_panic(*i, len));
            }
            item
        }
        (Step::Index(key), Value::Map(m)) => {
            m.room_for(key, "map")?;
            Some(Rc::make_mut(m).slot(key.clone()))
        }
        (Step::Tuple(i), Value::Tuple(items)) => items.get_mut(*i),
        _ => None,
    };
    match next {
        Some(next) => set(next, rest, value),
        None => Err("can't assign here".to_string()),
    }
}

/// The value `steps` lead to inside `slot`, if there is one: a record's
/// field, a list's item (`#k` too), a dict's value or a tuple's part.
pub(crate) fn get<'v, 'a>(slot: &'v Value<'a>, steps: &[Step<'a>]) -> Option<&'v Value<'a>> {
    let Some((step, rest)) = steps.split_first() else {
        return Some(slot);
    };
    let next = match (step, slot) {
        (Step::Field(name), Value::Record { fields, .. }) => {
            fields.iter().find(|f| *f.name == **name).map(|f| &f.value)
        }
        (Step::Index(Value::Int(i, _)), Value::List(items)) => {
            usize::try_from(*i).ok().and_then(|i| items.get(i))
        }
        (Step::FromEnd(k), Value::List(items)) => {
            let at = kavach_runtime_core::slices::from_end(items.len(), *k);
            usize::try_from(at).ok().and_then(|i| items.get(i))
        }
        (Step::Index(key), Value::Map(m)) => m.get(key),
        (Step::Tuple(i), Value::Tuple(items)) => items.get(*i),
        _ => None,
    }?;
    get(next, rest)
}

/// A place worked out: its variable, and the steps into it, with every key
/// already worked out, so each is worked out once (spec 3.10).
pub(crate) struct Place<'a> {
    def: Option<DefId>,
    steps: Vec<Step<'a>>,
}

impl<'a> Place<'a> {
    /// Variable `def`, and `steps` into it, worked out already.
    pub(crate) fn new(def: Option<DefId>, steps: Vec<Step<'a>>) -> Self {
        Place { def, steps }
    }

    /// The key of the place's last step, `k` in `d[k]`.
    fn last_key(&self) -> Option<&Value<'a>> {
        match self.steps.last() {
            Some(Step::Index(key)) => Some(key),
            _ => None,
        }
    }
}

impl<'a> Interp<'a> {
    /// Works out `target`'s keys, left to right as written: the base's
    /// before the outer ones, as `xs[i][j]` works out `i`, then `j`.
    pub(crate) fn place(&mut self, target: &'a Expr, span: Span) -> Result<Place<'a>, Flow<'a>> {
        let mut chain = Vec::new();
        let mut root = target;
        while let ExprKind::Field { base, .. }
        | ExprKind::Index { base, .. }
        | ExprKind::TupleField { base, .. } = &root.kind
        {
            chain.push(root);
            root = base;
        }
        let def = match &root.kind {
            ExprKind::Name(id) => self.use_at(id.span.start),
            ExprKind::SelfValue => Some(SELF),
            _ => return Err(self.panic("can't assign here", span)),
        };
        let mut steps = Vec::new();
        for part in chain.into_iter().rev() {
            // A distinct type's `value` is the value itself (spec 2.21).
            if let ExprKind::Field { base, .. } = &part.kind
                && self.distinct_expr(base)
            {
                continue;
            }
            steps.push(match &part.kind {
                ExprKind::Field { name, .. } => Step::Field(name.name.as_str()),
                ExprKind::Index { index, .. } => match &index.kind {
                    ExprKind::FromEnd(k) => Step::FromEnd(self.int_of(k)?),
                    ExprKind::Part { .. } => Step::Slice(self.part(index)?),
                    _ => Step::Index(self.eval(index)?),
                },
                ExprKind::TupleField { index, .. } => Step::Tuple(*index as usize),
                _ => unreachable!("a step"),
            });
        }
        Ok(Place { def, steps })
    }

    /// `target = value` and `target op= value`: the place's keys first,
    /// each once, then the value, as written (spec 3.10). Kept out of
    /// `stmt`, so a call's stack stays small (spec 3.8).
    #[inline(never)]
    pub(crate) fn assign_stmt(
        &mut self,
        target: &'a Expr,
        op: AssignOp,
        value: &'a Expr,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        self.assign_with(target, op, (value, &|i| i.eval(value)), span)
    }

    /// `assign_stmt`, with `value_of` working out `value` (`compiled/`).
    pub(crate) fn assign_with(
        &mut self,
        target: &'a Expr,
        op: AssignOp,
        (value, value_of): (&'a Expr, &dyn Fn(&mut Self) -> Eval<'a>),
        span: Span,
    ) -> Result<(), Flow<'a>> {
        // `(a, b) = (b, a)`: the whole right side first (spec 1.14).
        if matches!(target.kind, ExprKind::Tuple(_)) {
            let v = value_of(self)?;
            return self.assign_parts(target, v, span);
        }
        let place = self.place(target, span)?;
        let Some(bin) = op.binary() else {
            self.hold_receiver(target, value, &place)?;
            let made = value_of(self);
            self.held_receiver = None;
            return self.store(&place, made?, span);
        };
        let current = self.read_place(&place, target)?;
        let v = value_of(self)?;
        self.assign_op(target, value, (&place, bin), (current, v), span)
    }

    /// `target op= value` past working out its place, `current` the value
    /// there and `v` the value's: `assign_with`'s rest (`compiled/`).
    pub(crate) fn assign_op(
        &mut self,
        target: &'a Expr,
        value: &'a Expr,
        (place, bin): (&Place<'a>, kavach_ast::BinaryOp),
        (current, v): (Value<'a>, Value<'a>),
        span: Span,
    ) -> Result<(), Flow<'a>> {
        // `m[k] += v` on a dict's entry of a program's own type (spec 2.2).
        let own = self.c.chain_ops.get(&(target.span.start, value.span.end));
        if let Some(f) = own.and_then(|m| self.operator_of(&current, m)) {
            let v = self.call_fn(f, Some(current), vec![(None, v)], span)?;
            return self.store(place, v, span);
        }
        // `xs += ys`, `s += part` and `data += piece`: the place lets go of
        // its list, text or bytes first, so it grows in place, not in a
        // copy (spec 2.2, 6.1).
        if matches!(current, Value::List(_) | Value::Str(_) | Value::Bytes(_)) {
            // No invariant sees the empty place (spec 7.3).
            self.emptying = true;
            let emptied = self.store(place, Value::Unit, span);
            self.emptying = false;
            emptied?;
        }
        let v = match (current, v) {
            // A list with a limit keeps it, and fills up to it (spec 2.2).
            (Value::List(mut xs), Value::List(ys)) if xs.limit.is_some() => {
                for y in ys.iter() {
                    crate::items::push(&mut xs, y.clone()).map_err(|m| self.panic(m, span))?;
                }
                Value::List(xs)
            }
            // `x += y` in a `Decimal<digits: …, places: …>` (spec 2.1).
            (current, v) => match self.places_of(&current, target.span) {
                Some(p) => self.places_arith(bin, current, v, p, span)?,
                None => self.arith(bin, current, v, span)?,
            },
        };
        let v = self.appended_text(v, target.span, span)?;
        self.store(place, v, span)
    }

    /// Stores `value` into a variable, field, index or tuple element.
    pub(crate) fn assign(
        &mut self,
        target: &'a Expr,
        value: Value<'a>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let place = self.place(target, span)?;
        self.store(&place, value, span)
    }

    /// Stores `value` into a place already worked out.
    pub(crate) fn store(
        &mut self,
        place: &Place<'a>,
        value: Value<'a>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let Some(def) = place.def else {
            return Ok(());
        };
        // `out[i] = v` in an `on threads` round not given `out` (4.9).
        if let Some((k, i)) = self.lent_slot(def, &place.steps) {
            return self.keep_slot(k, i, value, span);
        }
        let steps = &place.steps;
        let mut slot = self.take_var(def).unwrap_or(Value::Unit);
        let spare = self.reshaping().then(|| value.clone());
        let mut result = set(&mut slot, steps, value);
        // A field a value made before its type's fields changed doesn't
        // have, running hot (spec 10.5).
        if let (Err(_), Some(value)) = (&result, spare) {
            if let Some(flow) = self.reshape_place(&mut slot, steps) {
                self.put_var(def, slot);
                return Err(flow);
            }
            result = set(&mut slot, steps, value);
        }
        // Each record on the path holds the changed value: its invariants
        // are checked, the innermost first (spec 7.3).
        let mut checked = Ok(());
        if result.is_ok() {
            for k in (0..steps.len().max(1)).rev() {
                if let Some(inner) = get(&slot, &steps[..k])
                    && let Err(e) = self.check_invariants(inner, span)
                {
                    checked = Err(e);
                    break;
                }
            }
        }
        self.put_var(def, slot);
        result.map_err(|m| self.panic(m, span))?;
        checked
    }

    /// The value at a place already worked out, `target` the place as
    /// written: a dict's missing key is a panic that names it (2.2).
    pub(crate) fn read_place(&mut self, place: &Place<'a>, target: &'a Expr) -> Eval<'a> {
        let found = place.def.and_then(|d| {
            let slot = self.var(d)?;
            get(slot, &place.steps).cloned()
        });
        let value = match found {
            Some(v) => v,
            None if place.last_key().is_some() && self.keyed_by_dict(target) => Value::None,
            // Not there: a list's item out of range, its key not worked
            // out again; or as the place is read when written alone.
            None => match self.past_a_list(place) {
                Some(why) => return Err(self.panic(why, target.span)),
                None => self.eval(target)?,
            },
        };
        if let (Value::None, Some(key)) = (&value, place.last_key())
            && self.keyed_by_dict(target)
        {
            let key = key.display();
            return Err(self.panic(format!("the dict has no key `{key}`"), target.span));
        }
        Ok(value)
    }

    /// Why `place` isn't there, when a key in it is past its list.
    fn past_a_list(&mut self, place: &Place<'a>) -> Option<String> {
        let slot = self.var(place.def?)?;
        (place.steps.iter().enumerate()).find_map(|(k, step)| {
            let (Step::Index(Value::Int(i, _)), Some(Value::List(items))) =
                (step, get(slot, &place.steps[..k]))
            else {
                return None;
            };
            let there = usize::try_from(*i).is_ok_and(|i| i < items.len());
            (!there).then(|| kavach_runtime_core::list_index_panic(*i, items.len()))
        })
    }

    /// Takes the value out of a place, leaving it empty while the value
    /// changes, so a list changes in place, not in a copy (spec 2.2, 6.1).
    pub(crate) fn take_place(
        &mut self,
        place: &Place<'a>,
        target: &'a Expr,
        span: Span,
    ) -> Eval<'a> {
        if place.steps.is_empty()
            && let Some(v) = place.def.and_then(|d| self.take_var(d))
        {
            return Ok(v);
        }
        let value = self.read_place(place, target)?;
        // No invariant sees the empty place (spec 7.3).
        self.emptying = true;
        let emptied = self.store(place, Value::Unit, span);
        self.emptying = false;
        emptied?;
        Ok(value)
    }

    /// The value variable `def` holds in the running call: `self` for
    /// `SELF`.
    fn var(&mut self, def: DefId) -> Option<&Value<'a>> {
        match def {
            SELF => self.frame().self_value.as_ref(),
            _ => self.frame().vars.get(&def),
        }
    }

    /// Takes variable `def`'s value out, as `var` finds it.
    fn take_var(&mut self, def: DefId) -> Option<Value<'a>> {
        if !self.lent.is_empty() {
            self.let_go_of(def);
        }
        match def {
            SELF => self.frame().self_value.take(),
            _ => self.frame().vars.remove(&def),
        }
    }

    /// Gives variable `def` value `v`, as `var` finds it.
    fn put_var(&mut self, def: DefId, v: Value<'a>) {
        match def {
            SELF => self.frame().self_value = Some(v),
            _ => {
                self.frame().vars.insert(def, v);
            }
        }
    }

    /// Whether `target` is an item of a dict: `d[k]`.
    fn keyed_by_dict(&self, target: &'a Expr) -> bool {
        let ExprKind::Index { base, .. } = &target.kind else {
            return false;
        };
        matches!(
            self.type_at(&base.type_key()),
            Some(kavach_checker::Ty::Map(..))
        )
    }
}
