// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --hot` when a record type's fields change (spec 10.5,
//! decision 0212): the values stay. At the change, every value the task
//! holds is given its type's fields now, by name: an added field holds
//! its default, worked out once, and a removed one is gone. A value
//! reached in no other way (kept by a lambda, or a map's key) gives an
//! added field's default when it is read; code still running that uses a
//! removed field runs the program again.

use crate::interp::Interp;
use crate::places::Step;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::{Expr, Span, TypeBody};
use kavach_driver::hot_changes::Reshaped;
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// The record types whose fields changed while running hot.
#[derive(Default)]
pub(crate) struct Fields<'a> {
    /// Each such type's fields now, in order: the name, and whether it is
    /// secret.
    now: HashMap<DefId, Vec<Field<'a>>>,
    /// The value each added field holds in a value made before.
    defaults: HashMap<DefId, HashMap<String, Value<'a>>>,
    /// Each removed field, with why the program runs again when running
    /// code uses it.
    removed: HashMap<DefId, HashMap<String, String>>,
}

impl<'a> Fields<'a> {
    /// Whether `fields`, of a record of type `def`, are not its type's now.
    fn stale(&self, def: DefId, fields: &[Field<'a>]) -> bool {
        self.now.get(&def).is_some_and(|now| {
            now.len() != fields.len() || now.iter().zip(fields).any(|(n, f)| n.name != f.name)
        })
    }

    /// Whether `v`, or a value inside it, is a record with stale fields.
    fn needs(&self, v: &Value<'a>, seen: &mut HashSet<usize>) -> bool {
        let any = |xs: &mut dyn Iterator<Item = &Value<'a>>, seen: &mut HashSet<usize>| {
            for x in xs {
                if self.needs(x, seen) {
                    return true;
                }
            }
            false
        };
        match v {
            Value::Record { def, fields, .. } => {
                self.stale(*def, fields) || any(&mut fields.iter().map(|f| &f.value), seen)
            }
            Value::Variant { fields, .. } => any(&mut fields.iter().map(|f| &f.value), seen),
            Value::Tuple(xs) => any(&mut xs.iter(), seen),
            Value::List(xs) => any(&mut xs.iter(), seen),
            Value::Map(m) => any(&mut m.entries.iter().map(|(_, x)| x), seen),
            Value::Shared(s) => {
                seen.insert(Rc::as_ptr(s) as usize)
                    && s.try_borrow().is_ok_and(|x| self.needs(&x, seen))
            }
            Value::Member(_, x) => self.needs(x, seen),
            Value::Ok(x) | Value::Err(x) => self.needs(x, seen),
            Value::Context(_, x) => self.needs(x, seen),
            _ => false,
        }
    }

    /// Gives `v`, and every value inside it, its type's fields now. A
    /// list or map is copied only when something in it changes.
    pub(crate) fn reshape(&self, v: &mut Value<'a>, seen: &mut HashSet<usize>) {
        if self.now.is_empty() || !self.needs(v, &mut HashSet::new()) {
            return;
        }
        match v {
            Value::Record { def, fields, .. } => {
                let fields = Rc::make_mut(fields);
                for f in fields.iter_mut() {
                    self.reshape(&mut f.value, seen);
                }
                if self.stale(*def, fields) {
                    fields.list = self.refilled(*def, std::mem::take(&mut fields.list));
                    // Every copy shares its identity: the same value, changed.
                    if let Some(life) = &fields.life {
                        *life.fields.borrow_mut() = fields.list.clone();
                    }
                }
            }
            Value::Variant { fields, .. } => {
                for f in Rc::make_mut(fields).iter_mut() {
                    self.reshape(&mut f.value, seen);
                }
            }
            Value::Tuple(xs) => xs.iter_mut().for_each(|x| self.reshape(x, seen)),
            Value::List(xs) => (Rc::make_mut(xs).iter_mut()).for_each(|x| self.reshape(x, seen)),
            Value::Map(m) => {
                let entries = &mut Rc::make_mut(m).entries;
                entries.iter_mut().for_each(|(_, x)| self.reshape(x, seen));
            }
            Value::Shared(s) => {
                if seen.insert(Rc::as_ptr(s) as usize)
                    && let Ok(mut x) = s.try_borrow_mut()
                {
                    self.reshape(&mut x, seen);
                }
            }
            Value::Member(_, x) => self.reshape(Rc::make_mut(x), seen),
            Value::Ok(x) | Value::Err(x) => self.reshape(x, seen),
            Value::Context(_, x) => self.reshape(x, seen),
            _ => {}
        }
    }

    /// A record of type `def`'s fields now, from `old`: each kept field's
    /// value, and each added field's default.
    fn refilled(&self, def: DefId, mut old: Vec<Field<'a>>) -> Vec<Field<'a>> {
        let now = self.now.get(&def).map_or(&[][..], |n| n.as_slice());
        let defaults = self.defaults.get(&def);
        (now.iter())
            .map(|f| {
                let name = &f.name;
                let value = match old.iter().position(|f| f.name == *name) {
                    Some(i) => std::mem::replace(&mut old[i].value, Value::Unit),
                    None => (defaults.and_then(|d| d.get(&**name)).cloned()).unwrap_or(Value::Unit),
                };
                let mut made = f.clone();
                made.value = value;
                made
            })
            .collect()
    }

    /// Why the program runs again, when `steps` into `slot` set a field
    /// the change removed.
    fn removed_on(&self, slot: &Value<'a>, steps: &[Step<'a>]) -> Option<String> {
        let mut at = slot;
        for (i, step) in steps.iter().enumerate() {
            if let (Step::Field(name), Value::Record { def, fields, .. }) = (step, at)
                && !fields.iter().any(|f| *f.name == **name)
            {
                return self.removed.get(def)?.get(*name).cloned();
            }
            at = crate::places::get(at, &steps[i..=i])?;
        }
        None
    }
}

impl<'a> Interp<'a> {
    /// After a change that reshaped `types`, running in the new
    /// generation: notes their fields now, works out each added field's
    /// default, and gives every value the task holds its new fields.
    pub(crate) fn reshape_all(
        &mut self,
        types: Vec<Reshaped>,
        files: &str,
    ) -> Result<(), Flow<'a>> {
        let mut changed = Vec::new();
        for t in types {
            let Some(decl) =
                (self.decl.get(&t.name_at)).and_then(|d| Some((*d, *self.records.get(d)?)))
            else {
                continue;
            };
            let (def, decl) = decl;
            let TypeBody::Record(r) = &decl.body else {
                continue;
            };
            let mut defaults = Vec::new();
            for f in r.fields.iter().filter(|f| t.added.contains(&f.name.name)) {
                if let Some(d) = &f.default {
                    defaults.push((f.name.name.to_string(), self.eval(d)?));
                }
            }
            let now = (r.fields.iter())
                .map(|f| Field::declared(f, Value::Unit))
                .collect();
            let why = |field: &String| {
                let name = &decl.name.name;
                format!("{files} removed the field `{field}` of `{name}`, which running code uses")
            };
            let removed: Vec<_> = t.removed.iter().map(|f| (f.clone(), why(f))).collect();
            changed.push((def, now, defaults, removed));
        }
        let Some(mut hot) = self.hot.take() else {
            return Ok(());
        };
        let fields = &mut hot.fields;
        for (def, now, defaults, removed) in changed {
            fields.now.insert(def, now);
            let (kept, gone) = (
                fields.defaults.entry(def).or_default(),
                fields.removed.entry(def).or_default(),
            );
            for (name, value) in defaults {
                gone.remove(&name);
                kept.insert(name, value);
            }
            for (name, why) in removed {
                kept.remove(&name);
                gone.insert(name, why);
            }
        }
        let mut seen = HashSet::new();
        let fields = &hot.fields;
        for frame in &mut self.frames {
            let values = (frame.vars.values_mut())
                .chain(&mut frame.self_value)
                .chain(&mut frame.its);
            values.for_each(|v| fields.reshape(v, &mut seen));
        }
        let values = (self.consts.values_mut()).chain(self.provided.iter_mut().map(|(_, v)| v));
        values
            .chain(&mut self.result)
            .for_each(|v| fields.reshape(v, &mut seen));
        self.hot = Some(hot);
        Ok(())
    }

    /// Whether running hot has changed a record type's fields.
    pub(crate) fn reshaping(&self) -> bool {
        self.hot.as_ref().is_some_and(|h| !h.fields.now.is_empty())
    }

    /// Gives `values` their types' fields now, after a change.
    pub(crate) fn reshape_values<'v>(&self, values: impl Iterator<Item = &'v mut Value<'a>>)
    where
        'a: 'v,
    {
        if let Some(hot) = &self.hot {
            let mut seen = HashSet::new();
            values.for_each(|v| hot.fields.reshape(v, &mut seen));
        }
    }

    /// A field `v` doesn't have: an added field's default, for a value
    /// made before the change; a removed field, which code still running
    /// uses, runs the program again; otherwise a panic.
    pub(crate) fn missing_field(&self, v: &Value<'a>, name: &str, span: Span) -> Eval<'a> {
        if let (Some(hot), Value::Record { def, .. }) = (&self.hot, v) {
            let fields = &hot.fields;
            if let Some(x) = fields.defaults.get(def).and_then(|d| d.get(name)) {
                return Ok(x.clone());
            }
            if let Some(why) = fields.removed.get(def).and_then(|r| r.get(name)) {
                return Err(hot.restart(why.clone()));
            }
        }
        Err(self.panic(format!("no field `{name}`"), span))
    }

    /// A place set through a field `slot` doesn't have: `slot` given its
    /// types' fields now, or why the program runs again, when the field
    /// was removed.
    pub(crate) fn reshape_place(
        &self,
        slot: &mut Value<'a>,
        steps: &[Step<'a>],
    ) -> Option<Flow<'a>> {
        let hot = self.hot.as_ref()?;
        hot.fields.reshape(slot, &mut HashSet::new());
        let why = hot.fields.removed_on(slot, steps)?;
        Some(hot.restart(why))
    }

    /// A field's default, `d`, worked out in the newest code, which its
    /// declaration is from.
    pub(crate) fn eval_default(&mut self, d: &'a Expr) -> Eval<'a> {
        match self.hot.as_ref().map(|h| h.newest()) {
            Some(g) => self.in_generation(g, |s| s.eval(d)),
            None => self.eval(d),
        }
    }
}
