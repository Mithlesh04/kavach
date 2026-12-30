// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Values put into an `Unknown` whose type is found only while the
//! program runs (spec 2.23): an interface value, and one whose type has
//! a type parameter, inside a generic function. Each such place gets the
//! tags of every type it may have (`UnionFacts::unknown_finds`), so
//! native code's union for `Unknown` has them all: an interface's types,
//! and for a type parameter, what each call of the function puts in for
//! it, through calls from other generic functions too. A
//! `reflect.type_of` of such a value is found the same way (spec 14.32).

use crate::checker::Checker;
use crate::ty::Ty;
use crate::type_of::TypeOf;
use kavach_resolver::DefKind;
use std::collections::HashMap;

/// How many types a type parameter's places may learn before the search
/// stops: a guard against calls that keep making bigger types.
const MOST: usize = 4096;

impl Checker<'_> {
    /// Whether `ty` is an interface value's type.
    pub(crate) fn is_interface(&self, ty: &Ty) -> bool {
        matches!(ty, Ty::Adt(d, _) if self.res.defs[*d].kind == DefKind::Interface)
    }

    /// The tags a value of type `ty`, with no type parameter, may go into
    /// an `Unknown` with, each noted: an inline union's members, the
    /// types that implement an interface, none for an `Unknown`, which is
    /// passed as it is, or `ty`'s own.
    pub(crate) fn unknown_tags(&mut self, ty: &Ty) -> Vec<u32> {
        let types = match ty {
            t if t.is_unknown() => Vec::new(),
            Ty::Union(members) => members.clone(),
            Ty::Adt(d, _) if self.is_interface(ty) => self.implementers(*d),
            t => vec![t.clone()],
        };
        let tags: Vec<u32> = types.into_iter().map(|t| self.tag_for(t)).collect();
        tags.iter().for_each(|t| self.note_unknown(*t));
        tags
    }

    /// Fills in the tags of each place where a value whose type has a
    /// type parameter goes into an `Unknown`, from the calls of the
    /// function it is in.
    pub(crate) fn find_generic_unknowns(&mut self) {
        self.find_iface_types();
        let mut work = std::mem::take(&mut self.unions.generic_unknowns);
        let mut seen: Vec<(Option<kavach_resolver::DefId>, Ty, (u32, u32))> = work.clone();
        let calls = std::mem::take(&mut self.unions.unknown_calls);
        while let Some((f, ty, at)) = work.pop() {
            for (caller, callee, args, _) in &calls {
                if f != Some(*callee) {
                    continue;
                }
                let map: HashMap<_, _> = args.iter().cloned().collect();
                let t = self.inf.subst(&ty, &map);
                let t = self.settled(&t);
                if !self.inf.params(&t).is_empty() {
                    // Inside another generic function: its callers decide.
                    let next = (*caller, t, at);
                    if !seen.contains(&next) && seen.len() < MOST {
                        seen.push(next.clone());
                        work.push(next);
                    }
                    continue;
                }
                if let Some(TypeOf::Generic(_, cases)) = self.unions.facts.type_ofs.get(&at) {
                    if !cases.iter().any(|(c, _)| *c == t) {
                        let answer = self.type_of_answer(&t);
                        if let Some(TypeOf::Generic(_, cases)) =
                            self.unions.facts.type_ofs.get_mut(&at)
                        {
                            cases.push((t, answer));
                        }
                    }
                    continue;
                }
                let tags = self.unknown_tags(&t);
                if let Some((_, found)) = self.unions.facts.unknown_finds.get_mut(&at) {
                    for tag in tags {
                        if !found.contains(&tag) {
                            found.push(tag);
                        }
                    }
                }
            }
        }
        // The calls of the functions found, with their whole types, so
        // native code gives each its own copy.
        let fns: Vec<_> = seen.iter().filter_map(|(f, ..)| *f).collect();
        for (_, callee, args, span) in &calls {
            if !fns.contains(callee) {
                continue;
            }
            let mut args: Vec<_> = args.iter().map(|(g, t)| (*g, self.settled(t))).collect();
            args.sort_by_key(|(g, _)| *g);
            let at = (span.start, span.end);
            self.unions.facts.unknown_call_types.insert(at, args);
        }
    }
}
