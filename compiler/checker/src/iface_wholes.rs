// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The whole types of the generic values put into interface values:
//! `Box<Int>` and `Box<String>`, not `Box`. An interface value that goes
//! into an `Unknown` (spec 2.23), or is given to `reflect.type_of`
//! (14.32), is one of the types that implement the interface, and a
//! generic type is only told apart with its type arguments. Every value
//! that goes into an interface is noted where it fits, so the types are
//! known once everything is checked. One noted in generic code gets its
//! arguments from the calls, and from the types already found: a method
//! called through the interface has those of the value it is called on.

use crate::checker::Checker;
use crate::ty::Ty;
use crate::type_of::TypeOf;
use kavach_resolver::DefId;
use std::collections::HashMap;

/// How many types are found before the search stops: a guard against
/// calls that keep making bigger types.
const MOST: usize = 1024;

impl Checker<'_> {
    /// Finds the whole types, and gives them to each place that puts an
    /// interface value into an `Unknown` or asks for its type.
    pub(crate) fn find_iface_types(&mut self) {
        self.find_iface_wholes();
        let waiting: Vec<_> = (self.unions.facts.unknown_finds.iter())
            .filter(|(_, (ty, _))| self.is_interface(ty))
            .map(|(at, (ty, _))| (*at, ty.clone()))
            .collect();
        for (at, ty) in waiting {
            let tags = self.unknown_tags(&ty);
            self.unions.facts.unknown_finds.insert(at, (ty, tags));
        }
        let mut answers = std::mem::take(&mut self.unions.facts.type_ofs);
        for answer in answers.values_mut() {
            let TypeOf::Held(held) = answer else {
                continue;
            };
            *held = (held.iter())
                .flat_map(|t| match &t.ty {
                    Ty::Adt(d, args) if args.is_empty() => (self.whole_types(*d).iter())
                        .map(|t| self.type_name(t))
                        .collect(),
                    _ => vec![t.clone()],
                })
                .collect();
        }
        self.unions.facts.type_ofs = answers;
    }

    /// The types declared type `d` is in an interface value: itself, or,
    /// when it is generic, each whole type found. None found means no
    /// value of it goes into an interface. Bare while still checking.
    pub(crate) fn whole_types(&self, d: DefId) -> Vec<Ty> {
        let generic = |d| self.types.get(d).is_some_and(|t| !t.generics.is_empty());
        let Some(wholes) = self.unions.iface_wholes.as_ref().filter(|_| generic(&d)) else {
            return vec![Ty::Adt(d, Vec::new())];
        };
        (wholes.iter())
            .filter(|t| matches!(t, Ty::Adt(of, _) if *of == d))
            .cloned()
            .collect()
    }

    /// Fills `iface_wholes` with each whole type once.
    fn find_iface_wholes(&mut self) {
        let noted = std::mem::take(&mut self.unions.iface_types);
        self.unions.iface_wholes = Some(Vec::new());
        let facts = &self.unions.facts;
        if noted.is_empty() || facts.unknown_finds.is_empty() && facts.type_ofs.is_empty() {
            return;
        }
        let mut found: Vec<Ty> = Vec::new();
        for t in noted {
            let t = self.settled(&t);
            if !found.contains(&t) {
                found.push(t);
            }
        }
        // What each call gives the type parameters it is about.
        let mut given: Vec<HashMap<DefId, Ty>> = Vec::new();
        for (_, args) in self.unions.given.clone() {
            let args = args.iter().map(|(p, t)| (*p, self.settled(t)));
            given.push(args.collect());
        }
        // Until no call and no type found gives another type.
        let mut from = 0;
        let mut before = 0;
        while found.len() > before && found.len() < MOST {
            let own: Vec<_> = (found[from..].iter())
                .filter(|t| self.inf.params(t).is_empty())
                .filter_map(|t| self.own_args(t))
                .collect();
            given.extend(own);
            from = found.len();
            before = found.len();
            for i in 0..before {
                let params = self.inf.params(&found[i]);
                for map in &given {
                    if params.iter().any(|p| map.contains_key(p)) {
                        let more = self.inf.subst(&found[i], map);
                        if !found.contains(&more) {
                            found.push(more);
                        }
                    }
                }
            }
        }
        found.retain(|t| self.inf.params(t).is_empty());
        self.unions.iface_wholes = Some(found);
    }

    /// What whole type `t`, `Box<Int>`, gives its own type parameters.
    fn own_args(&self, t: &Ty) -> Option<HashMap<DefId, Ty>> {
        let Ty::Adt(d, args) = t else {
            return None;
        };
        let own = self.types.get(d)?.generics.iter().copied();
        Some(own.zip(args.iter().cloned()).collect())
    }
}
