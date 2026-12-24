// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A call's variables, by their definition. The resolver numbers a
//! function's parameters and variables one after another, so those of
//! one call lie close together: each is kept in a slot at its distance
//! from the first, and reading or writing one is an index, not a hash.
//! A variable too far from the others to have a slot, as a program's
//! top-level code can make, waits in a map beside them. Either way a
//! variable is found by its definition alone, as before: which slot it
//! has changes no answer.

use crate::fast_map::FastMap;
use crate::value::Value;
use kavach_resolver::DefId;

/// The most slots a call's variables take: a variable further than this
/// from the first goes in the map.
const WINDOW: usize = 128;

#[derive(Clone, Debug, Default)]
pub(crate) struct Vars<'a> {
    /// The definition of slot 0.
    base: DefId,
    slots: Vec<Option<Value<'a>>>,
    /// The variables with no slot. Never one whose definition has a slot.
    far: Option<Box<FastMap<DefId, Value<'a>>>>,
}

impl<'a> Vars<'a> {
    /// The value of variable `def`.
    #[inline]
    pub(crate) fn get(&self, def: &DefId) -> Option<&Value<'a>> {
        match self.slots.get(def.wrapping_sub(self.base)) {
            Some(slot) => slot.as_ref(),
            None => self.far.as_ref()?.get(def),
        }
    }

    /// Gives variable `def` the value `v`; the value it had before.
    #[inline]
    pub(crate) fn insert(&mut self, def: DefId, v: Value<'a>) -> Option<Value<'a>> {
        let at = def.wrapping_sub(self.base);
        if let Some(slot) = self.slots.get_mut(at) {
            return slot.replace(v);
        }
        // The next slot, as a call's variables are mostly made in order.
        if at == self.slots.len() && at > 0 && at < WINDOW && self.far.is_none() {
            self.slots.push(Some(v));
            return None;
        }
        self.insert_new(def, v)
    }

    /// Takes variable `def` out.
    #[inline]
    pub(crate) fn remove(&mut self, def: &DefId) -> Option<Value<'a>> {
        match self.slots.get_mut(def.wrapping_sub(self.base)) {
            Some(slot) => slot.take(),
            None => self.far.as_mut()?.remove(def),
        }
    }

    /// Lets go of every variable, slot by slot, as dropping it would,
    /// and keeps the slots' room for another call's variables.
    pub(crate) fn clear(&mut self) {
        self.slots.clear();
        self.far = None;
    }

    /// Whether it holds no variable.
    pub(crate) fn is_empty(&self) -> bool {
        self.slots.iter().all(Option::is_none) && self.far.as_ref().is_none_or(|f| f.is_empty())
    }

    /// The values, in no order.
    pub(crate) fn values_mut(&mut self) -> impl Iterator<Item = &mut Value<'a>> {
        let far = self.far.iter_mut().flat_map(|f| f.values_mut());
        self.slots.iter_mut().flatten().chain(far)
    }

    /// The values taken out, in no order.
    pub(crate) fn into_values(self) -> impl Iterator<Item = Value<'a>> {
        let far = self.far.into_iter().flat_map(|f| f.into_values());
        self.slots.into_iter().flatten().chain(far)
    }

    /// The variables taken out, the last made first: by their definitions,
    /// the highest first.
    pub(crate) fn take_last_made_first(&mut self) -> Vec<(DefId, Value<'a>)> {
        let base = self.base;
        let slots = std::mem::take(&mut self.slots).into_iter().enumerate();
        let mut all: Vec<_> = slots
            .rev()
            .filter_map(|(i, v)| Some((base + i, v?)))
            .collect();
        if let Some(far) = self.far.take() {
            all.extend(*far);
            all.sort_unstable_by_key(|(def, _)| std::cmp::Reverse(*def));
        }
        all
    }

    /// `insert` for a variable with no slot yet: the slots grow to take
    /// it when it is near enough, or it goes in the map.
    #[cold]
    fn insert_new(&mut self, def: DefId, v: Value<'a>) -> Option<Value<'a>> {
        if self.slots.is_empty() {
            self.base = def;
        }
        let (base, len) = (self.base, self.slots.len());
        if def >= base && def - base < WINDOW {
            self.slots.resize_with(def - base + 1, || None);
        } else if def < base && base - def + len <= WINDOW {
            let more = base - def;
            self.slots
                .splice(0..0, std::iter::repeat_with(|| None).take(more));
            self.base = def;
        } else {
            return self.far.get_or_insert_default().insert(def, v);
        }
        // The variables in the map that now have a slot move to it.
        if let Some(far) = self.far.as_mut() {
            let (base, end) = (self.base, self.base + self.slots.len());
            let near: Vec<DefId> = far
                .keys()
                .copied()
                .filter(|d| (base..end).contains(d))
                .collect();
            for d in near {
                self.slots[d - base] = far.remove(&d);
            }
        }
        self.slots[def - self.base].replace(v)
    }
}

impl<'a> FromIterator<(DefId, Value<'a>)> for Vars<'a> {
    fn from_iter<I: IntoIterator<Item = (DefId, Value<'a>)>>(iter: I) -> Self {
        let mut vars = Vars::default();
        vars.extend(iter);
        vars
    }
}

impl<'a> Extend<(DefId, Value<'a>)> for Vars<'a> {
    fn extend<I: IntoIterator<Item = (DefId, Value<'a>)>>(&mut self, iter: I) {
        for (def, v) in iter {
            self.insert(def, v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Vars, WINDOW};
    use crate::value::Value;
    use kavach_checker::Prim;
    use std::collections::BTreeMap;

    fn int(v: Option<&Value<'_>>) -> Option<i128> {
        match v {
            Some(Value::Int(n, _)) => Some(*n),
            _ => None,
        }
    }

    /// Whatever slots the variables get, they answer as a map does: many
    /// rounds of inserts and removes, of definitions near each other and
    /// far apart, as programs have, drawn from a fixed seed.
    #[test]
    fn variables_answer_as_a_map_does() {
        let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
        let mut next = move |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        for _ in 0..300 {
            let (mut vars, mut map) = (Vars::default(), BTreeMap::new());
            for _ in 0..next(200) {
                let def = match next(3) {
                    0 => next(40),
                    1 => next(4 * WINDOW),
                    _ => 1_000 + next(10),
                };
                match next(3) {
                    0 => assert_eq!(int(vars.remove(&def).as_ref()), map.remove(&def)),
                    _ => {
                        let n = next(1_000) as i128;
                        let old = vars.insert(def, Value::Int(n, Prim::Int));
                        assert_eq!(int(old.as_ref()), map.insert(def, n));
                    }
                }
                for d in [0, 5, 39, WINDOW, 3 * WINDOW, 1_005] {
                    assert_eq!(int(vars.get(&d)), map.get(&d).copied());
                }
            }
            assert_eq!(vars.is_empty(), map.is_empty());
            assert_eq!(vars.clone().into_values().count(), map.len());
            let order: Vec<_> = vars
                .take_last_made_first()
                .into_iter()
                .map(|(d, _)| d)
                .collect();
            assert_eq!(order, map.keys().rev().copied().collect::<Vec<_>>());
        }
    }
}
