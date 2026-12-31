// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list's items, and the most it may hold when it was made with
//! `List.capacity(n)` (spec 2.2). Read as a slice: the limit is checked
//! where items are added.

use crate::calls::Args;
use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Eval, Flow, Value};
use kavach_ast::Span;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[derive(Debug, Default)]
pub struct Items<'a> {
    /// The items, after the first `dropped`.
    items: Vec<Value<'a>>,
    /// How many items at the start of `items` a full ring has dropped:
    /// each is `Unit` now, and they go once they are as many as the items
    /// kept, so a push onto a full ring costs O(1) on average.
    dropped: usize,
    /// At most this many items (spec 2.2), or no limit.
    pub limit: Option<usize>,
    /// A ring (`Ring<T>`): when full, a push drops the oldest item.
    pub ring: bool,
}

#[cfg(test)]
thread_local! {
    /// How many items this thread's lists have copied, for tests of what
    /// changes in place.
    pub(crate) static COPIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Clone for Items<'_> {
    fn clone(&self) -> Self {
        #[cfg(test)]
        COPIED.set(COPIED.get() + self.len());
        Items {
            items: self.items.clone(),
            ..*self
        }
    }
}

impl<'a> Items<'a> {
    /// A list with no limit.
    pub fn new(items: Vec<Value<'a>>) -> Self {
        Items {
            items,
            dropped: 0,
            limit: None,
            ring: false,
        }
    }

    /// Whether the list holds as many items as its limit allows.
    pub fn is_full(&self) -> bool {
        self.limit.is_some_and(|n| self.items.len() >= n)
    }

    /// The items, the limit left behind.
    pub fn into_vec(mut self) -> Vec<Value<'a>> {
        self.items.drain(..self.dropped);
        self.items
    }

    /// Adds `item` last, whatever the limit.
    pub fn push(&mut self, item: Value<'a>) {
        self.items.push(item);
    }

    /// Takes the last item away, if there is one.
    pub fn pop(&mut self) -> Option<Value<'a>> {
        if self.is_empty() {
            return None;
        }
        self.items.pop()
    }

    /// Puts `item` before position `at`, which is in the list or its end.
    pub fn insert(&mut self, at: usize, item: Value<'a>) {
        self.items.insert(self.dropped + at, item);
    }

    /// Takes out the item at `at`, which is in the list.
    pub fn remove(&mut self, at: usize) -> Value<'a> {
        self.items.remove(self.dropped + at)
    }

    /// Lets go of the items `taken` is true for, in one pass.
    pub fn drop_taken(&mut self, taken: &[bool]) {
        let mut taken = taken.iter();
        self.items.drain(..std::mem::take(&mut self.dropped));
        self.items
            .retain(|_| !taken.next().copied().unwrap_or(false));
    }

    /// Drops the first item, which is let go of now.
    fn drop_first(&mut self) {
        self.items[self.dropped] = Value::Unit;
        self.dropped += 1;
        if self.dropped >= self.items.len() - self.dropped {
            self.items.drain(..self.dropped);
            self.dropped = 0;
        }
    }
}

impl<'a> Deref for Items<'a> {
    type Target = [Value<'a>];
    fn deref(&self) -> &[Value<'a>] {
        &self.items[self.dropped..]
    }
}

impl<'a> DerefMut for Items<'a> {
    fn deref_mut(&mut self) -> &mut [Value<'a>] {
        &mut self.items[self.dropped..]
    }
}

impl<'a> Extend<Value<'a>> for Items<'a> {
    fn extend<I: IntoIterator<Item = Value<'a>>>(&mut self, iter: I) {
        self.items.extend(iter);
    }
}

impl<'a> FromIterator<Value<'a>> for Items<'a> {
    fn from_iter<I: IntoIterator<Item = Value<'a>>>(iter: I) -> Self {
        Items::new(iter.into_iter().collect())
    }
}

impl<'a> From<Vec<Value<'a>>> for Items<'a> {
    fn from(items: Vec<Value<'a>>) -> Self {
        Items::new(items)
    }
}

/// Lists are equal when their items are (spec 1.8): the limit is not part
/// of what a list holds.
impl PartialEq for Items<'_> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

pub use kavach_runtime_core::full_panic as full;

/// Adds `item` to the list, or the panic message when it is full. A
/// full ring drops its oldest item instead (spec 2.2).
pub fn push<'a>(items: &mut Rc<Items<'a>>, item: Value<'a>) -> Result<(), String> {
    if let Some(n) = items.limit.filter(|n| items.len() >= *n) {
        if !items.ring {
            return Err(full("list", n));
        }
        if n == 0 {
            return Ok(());
        }
        Rc::make_mut(items).drop_first();
    }
    Rc::make_mut(items).push(item);
    Ok(())
}

impl<'a> Interp<'a> {
    /// `List.capacity(n, first)`, `Map.capacity(…)`, `Set.capacity(…)`:
    /// at most `n` entries, the first ones maybe given (spec 2.2).
    pub(crate) fn capacity(&mut self, kind: &str, args: Args<'a>, span: Span) -> Eval<'a> {
        let mut args = args.into_iter().map(|(_, v)| v);
        let asked = match args.next() {
            Some(Value::Int(n, _)) => n,
            _ => 0,
        };
        if asked > i128::from(kavach_runtime_core::MAX_CAPACITY) {
            let message = kavach_runtime_core::capacity_panic(kind, asked as i64, 0);
            return Err(self.panic(message, span));
        }
        let n = asked.max(0) as usize;
        let asked = i64::try_from(asked).unwrap_or(0);
        let first = args.next();
        if kind == "Ring" {
            let mut ring = Rc::new(Items::new(Vec::with_capacity(n.min(1 << 20))));
            let ring_mut = Rc::make_mut(&mut ring);
            (ring_mut.limit, ring_mut.ring) = (Some(n), true);
            if let Some(Value::List(xs)) = first {
                for x in xs.iter() {
                    push(&mut ring, x.clone()).map_err(|m| self.panic(m, span))?;
                }
            }
            return Ok(Value::List(ring));
        }
        let (made, len) = match (kind, first) {
            ("Dict", first) => {
                let mut m = match first {
                    Some(Value::Map(m)) => Rc::unwrap_or_clone(m),
                    _ => MapValue::default(),
                };
                m.limit = Some(n);
                let len = m.len();
                (Value::Map(Rc::new(m)), len)
            }
            ("Set", first) => {
                let items = match first {
                    Some(Value::List(xs)) => xs.to_vec(),
                    _ => Vec::new(),
                };
                let Value::Set(set) = self.set_of(items) else {
                    unreachable!("a set")
                };
                let mut set = Rc::unwrap_or_clone(set);
                set.limit = Some(n);
                let len = set.len();
                (Value::Set(Rc::new(set)), len)
            }
            (_, first) => {
                let mut items = Items::new(Vec::with_capacity(n.min(1 << 20)));
                if let Some(Value::List(xs)) = first {
                    items.extend(xs.iter().cloned());
                }
                items.limit = Some(n);
                let len = items.len();
                (Value::List(Rc::new(items)), len)
            }
        };
        if len > n {
            let message = kavach_runtime_core::capacity_panic(kind, asked, len);
            return Err(self.panic(message, span));
        }
        Ok(made)
    }

    /// `xs.insert(at, item)` (spec 2.2): `item` before position `at`, in the
    /// list's own buffer when nothing else holds it. A position out of
    /// range panics as `xs[i]` does, and a full list as for a push.
    pub(crate) fn list_insert(
        &mut self,
        items: &mut Rc<Items<'a>>,
        mut args: impl Iterator<Item = Value<'a>>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let n = items.len();
        let at = self.list_position(args.next(), n, n + 1, span)?;
        let item = args.next().unwrap_or(Value::Unit);
        if let Some(max) = items.limit.filter(|max| n >= *max) {
            return Err(self.panic(full("list", max), span));
        }
        Rc::make_mut(items).insert(at, item);
        Ok(())
    }

    /// `xs.remove(at)` and `xs.remove_many(places)` (spec 2.2): what is
    /// taken out of `items`, which keeps the others. Every position is
    /// checked before any item goes.
    pub(crate) fn take_out(
        &mut self,
        items: &mut Rc<Items<'a>>,
        at: Option<Value<'a>>,
        span: Span,
    ) -> Eval<'a> {
        let n = items.len();
        let at = match at {
            Some(Value::Range(r)) => self.range_list(r.0, r.1, r.2, span)?,
            Some(at) => at,
            None => Value::Unit,
        };
        let Value::List(places) = at else {
            let at = self.list_position(Some(at), n, n, span)?;
            return Ok(Rc::make_mut(items).remove(at));
        };
        let places: Vec<i128> = (places.iter())
            .map(|p| match p {
                Value::Int(i, _) => *i,
                _ => 0,
            })
            .collect();
        let taken = kavach_runtime_core::taken_out(places.iter().copied(), n)
            .map_err(|why| self.panic(why, span))?;
        let out: Vec<Value<'a>> = places.iter().map(|i| items[*i as usize].clone()).collect();
        if !places.is_empty() {
            Rc::make_mut(items).drop_taken(&taken);
        }
        Ok(Value::List(Rc::new(out.into())))
    }

    /// Position `at` of a list of `n` items, or the panic of `xs[at]` when
    /// it is not below `end`.
    pub(crate) fn list_position(
        &mut self,
        at: Option<Value<'a>>,
        n: usize,
        end: usize,
        span: Span,
    ) -> Result<usize, Flow<'a>> {
        let i = match at {
            Some(Value::Int(i, _)) => i,
            _ => 0,
        };
        if i < 0 || i >= end as i128 {
            let message = kavach_runtime_core::list_index_panic(i, n);
            return Err(self.panic(message, span));
        }
        Ok(i as usize)
    }

    /// `xs.swap(i, j)` (spec 2.2): the items at `i` and `j` change places,
    /// in the list's own buffer when nothing else holds it. An index out
    /// of range panics as `xs[i]` does, and nothing changes.
    pub(crate) fn list_swap(
        &mut self,
        items: &mut Rc<Items<'a>>,
        mut args: impl Iterator<Item = Value<'a>>,
        span: Span,
    ) -> Result<(), Flow<'a>> {
        let n = items.len();
        let mut at = [0usize; 2];
        for slot in &mut at {
            *slot = self.list_position(args.next(), n, n, span)?;
        }
        if at[0] != at[1] {
            Rc::make_mut(items).swap(at[0], at[1]);
        }
        Ok(())
    }
}
