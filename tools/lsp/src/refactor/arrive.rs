// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What a declaration needs where it goes, and leaves where it was (spec
//! 13.13).

use super::adders::{adders, makes_known, taught_by};
use super::brought::{Brought, brought, remove, uses_of};
use super::item_text::{after_docs, after_dot, named, qualifier, word_at};
use super::own_files::refuse;
use super::relocate::Relocation;
use super::shifted::Edit;
use super::{Refused, declared, place, same_file};
use kavach_ast::Span;
use kavach_driver::Compiled;
use std::collections::BTreeSet;

impl Relocation {
    /// Takes away the `use`s of its old module that only it needed.
    pub(super) fn leave(&mut self, c: &Compiled) -> Result<(), Refused> {
        let held = self.held(c);
        let all = brought(c, Self::module_bytes(c, &self.from));
        let only_it = |b: &&Brought| {
            let uses = uses_of(c, b);
            b.public.is_empty()
                && !uses.is_empty()
                && uses.iter().all(|at| held.contains(&(*at as usize)))
        };
        let gone: Vec<&Brought> = all.iter().filter(only_it).collect();
        let bytes = Self::module_bytes(c, &self.from);
        let mut needed = adders(c, |at| {
            bytes.contains(&(at as usize)) && !held.contains(&(at as usize))
        });
        let module = c.resolution.module_at(bytes.start as u32);
        needed.remove(&module);
        needed.extend(taught_by(c, module));
        self.take_away(
            c,
            &all.iter().collect::<Vec<_>>(),
            gone,
            &needed,
            &self.from.clone(),
        );
        Ok(())
    }

    /// Whether `b`, in a module's tests, is what the module itself gets a
    /// `use` of now: two would be one name twice.
    pub(super) fn module_has(&self, c: &Compiled, b: &Brought) -> bool {
        let at = b.whole.start;
        let module = &c.resolution.modules[c.resolution.module_at(at as u32)];
        let path = |at: usize| place(c, Span::new(at, at)).0;
        let itself = path(module.start as usize);
        let mut added = self.added.iter();
        itself != path(at)
            && added.any(|(p, lines)| lines.contains(&b.line()) && same_file(p, &itself))
    }

    /// Takes the `use`s `gone` of a module away, but for one that makes
    /// the methods of a module of `needed` known; `all` are those it has of
    /// other things than the declaration.
    pub(super) fn take_away(
        &mut self,
        c: &Compiled,
        all: &[&Brought],
        mut gone: Vec<&Brought>,
        needed: &BTreeSet<usize>,
        path: &str,
    ) {
        let keeps = |b: &Brought| needed.iter().any(|m| makes_known(c, b, *m));
        gone.retain(|b| !(b.is_module && keeps(b)) || self.module_has(c, b));
        for m in needed {
            let mut left = all
                .iter()
                .filter(|b| !gone.iter().any(|g| std::ptr::eq(*g, **b)));
            if !left.any(|b| makes_known(c, b, *m)) {
                self.add(path, format!("use {}", c.resolution.modules[*m].name));
            }
        }
        remove(c, &gone, &mut self.edits);
    }

    /// The `use`s the declaration needs in its new module, and the names
    /// there that it needs no `use` for any more.
    pub(super) fn arrive(&mut self, c: &Compiled) -> Result<(), Refused> {
        let res = &c.resolution;
        let base = Self::start(c, &self.from).unwrap_or(0);
        let held = self.held(c);
        let file = Self::module_bytes(c, &self.from);
        let home = res.module_at(base as u32);
        let old = res.modules[home].name.clone();
        let here = brought(c, file.clone());
        // What the module itself has: its tests see that, but not the other
        // way round.
        let of_tests = brought(c, Self::module_bytes(c, &self.to));
        let itself = Self::bytes(c, &self.to).unwrap_or(0..0);
        let (there, of_tests): (Vec<Brought>, Vec<Brought>) =
            (of_tests.into_iter()).partition(|b| itself.contains(&b.whole.start));
        let to_text = std::fs::read_to_string(&self.to).unwrap_or_default();
        let mut ats: Vec<(u32, usize)> = (res.uses.iter().chain(&res.variant_uses))
            .filter(|(at, _)| held.contains(&(**at as usize)))
            .map(|(at, d)| (*at, *d))
            .collect();
        ats.sort_unstable();
        ats.dedup();
        let mut wanted: Vec<(String, String)> = Vec::new();
        for (at, def) in ats {
            if let Some((_, _)) = qualifier(c, file.clone(), at) {
                continue;
            }
            let word = word_at(&c.src, at as usize);
            let span = res.defs[def].span;
            if span.is_some_and(|s| held.contains(&(s.start as usize))) {
                continue;
            }
            if let Some(b) = here.iter().find(|b| {
                let bound = span.is_some_and(|s| b.whole.contains(&(s.start as usize)));
                b.local == word && (b.def == Some(def) || bound)
            }) {
                // Its new module needs no `use` of itself.
                if b.module == self.module {
                    // What it uses there is above it.
                    self.top = false;
                    let (from, to) = match b.is_module {
                        true => (at as usize, after_dot(&c.src, at as usize + word.len())),
                        false => (at as usize, at as usize + word.len()),
                    };
                    let text = if b.is_module { "" } else { &b.name };
                    self.inside(c, from..to, text);
                    continue;
                }
                if !there.iter().any(|t| t.same(b)) {
                    wanted.push((word.to_string(), b.line()));
                }
                continue;
            }
            let Some(span) = span else { continue };
            // A standard type a `use std.time` lets a file write bare.
            let of = &res.modules[res.module_at(span.start)];
            if of.name.starts_with("std.") {
                if let Some(b) = here.iter().find(|b| b.is_module && b.module == of.name)
                    && !there.iter().any(|t| t.same(b))
                {
                    wanted.push((b.local.clone(), b.line()));
                }
                continue;
            }
            let Some(item) = c
                .own_items()
                .iter()
                .find(|i| named(i).is_some_and(|n| n.start == span.start))
            else {
                continue;
            };
            if res.module_at(span.start) != home {
                continue;
            }
            if !item.is_pub {
                let code = after_docs(&c.src, item.span.start as usize);
                Edit::add(&mut self.edits, c, code..code, "pub ".to_string(), None);
                self.made_pub.push(format!("{old}.{word}"));
            }
            let has = there.iter().any(|t| t.def == Some(def) && t.local == word);
            if !has {
                wanted.push((word.to_string(), format!("use {old}.{{{word}}}")));
            }
        }
        // The methods it calls that another module adds (spec 2.5).
        for m in adders(c, |at| held.contains(&(at as usize))) {
            let module = &res.modules[m].name;
            if *module == self.module || there.iter().any(|b| makes_known(c, b, m)) {
                continue;
            }
            match here.iter().find(|b| b.is_module && makes_known(c, b, m)) {
                Some(b) => wanted.push((b.local.clone(), b.line())),
                None => {
                    let last = module.rsplit('.').next().unwrap_or(module);
                    wanted.push((last.to_string(), format!("use {module}")));
                }
            }
        }
        wanted.sort();
        wanted.dedup();
        for (word, line) in wanted {
            let other = |t: &Brought| t.local == word && t.line() != line;
            let taken = there.iter().any(|t| t.local == word)
                || of_tests.iter().any(other)
                || declared::declared_in(&kavach_parser::parse(&to_text).file.items, "")
                    .iter()
                    .any(|d| d.full == format!(".{word}"));
            if taken {
                return refuse(format!(
                    "`{}` uses `{word}`, which is something else in {}",
                    self.name, self.to
                ));
            }
            self.add(&self.to.clone(), line);
        }
        Ok(())
    }

    /// Makes the declaration `pub` when another module uses it now.
    pub(super) fn make_pub(&mut self, c: &Compiled) {
        let base = Self::start(c, &self.from).unwrap_or(0);
        if self.needs_pub && !self.is_pub {
            let code = after_docs(&c.src, base + self.at.0);
            self.inside(c, code..code, "pub ");
            self.made_pub.push(format!("{}.{}", self.module, self.name));
        }
    }

    /// An edit of the declaration's own text.
    fn inside(&mut self, c: &Compiled, at: std::ops::Range<usize>, text: &str) {
        let base = Self::start(c, &self.from).unwrap_or(0) + self.at.0;
        self.inner.push(Edit {
            from: at.start - base,
            to: at.end - base,
            text: text.to_string(),
            name: text.is_empty().then_some((usize::MAX, 0)),
        });
        Edit::in_order(&mut self.inner);
    }
}
