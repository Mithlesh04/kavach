// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list's items, and the most it may hold when it was made with
//! `List.capacity(n)` (spec 2.2). Read as a slice: the limit is checked
//! where items are added.

use crate::calls::Args;
use crate::interp::Interp;
use crate::map::MapValue;
use crate::value::{Eval, Value};
use kavach_ast::Span;
use std::ops::{Deref, DerefMut};
use std::rc::Rc;

#[derive(Clone, Debug, Default)]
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
            let message = kavach_runtime_core::capacity_panic(kind, n as i64, len);
            return Err(self.panic(message, span));
        }
        Ok(made)
    }

    /// `xs.swap(i, j)` (spec 2.2): the items at `i` and `j` change places,
    /// in the list's own buffer when nothing else holds it. An index out
    /// of range panics as `xs[i]` does, and nothing changes.
    pub(crate) fn list_swap(
        &mut self,
        mut items: Rc<Items<'a>>,
        mut args: impl Iterator<Item = Value<'a>>,
        span: Span,
    ) -> Eval<'a> {
        let n = items.len();
        let mut at = [0usize; 2];
        for slot in &mut at {
            let i = match args.next() {
                Some(Value::Int(i, _)) => i,
                _ => 0,
            };
            if i < 0 || i >= n as i128 {
                let message = kavach_runtime_core::list_index_panic(i, n);
                return Err(self.panic(message, span));
            }
            *slot = i as usize;
        }
        if at[0] != at[1] {
            Rc::make_mut(&mut items).swap(at[0], at[1]);
        }
        Ok(Value::List(items))
    }
}
