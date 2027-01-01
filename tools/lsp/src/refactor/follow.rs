// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What uses a declaration that moves to another module (spec 13.13):
//! each place names it there, and brings that module in.

use super::adders::{adders, taught_by};
use super::brought::{Brought, brought, uses_of};
use super::item_text::{has_word, qualifier};
use super::own_files::refuse;
use super::relocate::Relocation;
use super::shifted::Edit;
use super::{Refused, place};
use kavach_ast::Span;
use kavach_driver::Compiled;

impl Relocation {
    /// Makes every place in `c` that names the declaration name it in its
    /// new module.
    pub(super) fn users(&mut self, c: &Compiled) -> Result<(), Refused> {
        let res = &c.resolution;
        let Some(base) = Self::start(c, &self.from) else {
            return Ok(());
        };
        let home = res.module_at(base as u32);
        let held = self.held(c);
        let span = (base + self.named) as u32;
        let defs = res.defs.iter();
        let Some(def) = defs
            .clone()
            .position(|d| d.span.is_some_and(|s| s.start == span))
        else {
            return refuse(format!("`{}` can't be found again", self.name));
        };
        let module = self.module_in(c);
        let target = res.modules.iter().position(|m| m.name == module);
        let own = res.modules.iter().enumerate();
        for (here, m) in own.filter(|(_, m)| c.is_own(m.start)) {
            let range = m.start as usize..m.end as usize;
            let inside = |at: &u32| range.contains(&(*at as usize));
            let path_of = |at: usize| place(c, Span::new(at, at)).0;
            let is_target = Some(here) == target;
            let all = brought(c, range.clone());
            let mut bare = false;
            let mut through: Vec<(&Brought, u32)> = Vec::new();
            let mut ats: Vec<u32> = (res.uses.iter())
                .filter(|(at, d)| **d == def && inside(at) && !held.contains(&(**at as usize)))
                .map(|(at, _)| *at)
                .collect();
            ats.sort_unstable();
            // Where a new `use` goes: the module's file, or its tests' when
            // only they use the declaration.
            let path = path_of(ats.first().map_or(range.start, |at| *at as usize));
            for at in ats {
                if all.iter().any(|b| b.whole.contains(&(at as usize))) {
                    continue;
                }
                match qualifier(c, range.clone(), at) {
                    Some(q) => {
                        let by = all.iter().find(|b| b.is_module && b.local == q.1);
                        let Some(by) = by else {
                            return refuse(format!(
                                "`{}.{}` in {path} can't be followed",
                                q.1, self.name
                            ));
                        };
                        through.push((by, q.0));
                        let (from, to) = (q.0 as usize, at as usize + self.name.len());
                        let text = match is_target {
                            true => self.name.clone(),
                            false => format!(
                                "{}.{}",
                                self.local_module(c, &all, here, &path, &module)?,
                                self.name
                            ),
                        };
                        let kept = text.len() - self.name.len();
                        Edit::add(
                            &mut self.edits,
                            c,
                            from..to,
                            text,
                            Some((at as usize, kept)),
                        );
                    }
                    None => bare = true,
                }
            }
            // `use orders.{total}`, and `use orders.total as sum`.
            let mut named = false;
            let mut gone: Vec<&Brought> = Vec::new();
            for b in all.iter().filter(|b| !b.is_module && b.def == Some(def)) {
                named = true;
                if is_target {
                    if b.local != self.name {
                        return refuse(format!(
                            "{} names it `{}`: rename it there first",
                            path_of(b.whole.start),
                            b.local
                        ));
                    }
                    gone.push(b);
                    continue;
                }
                let alias = (b.local != self.name).then_some(&b.local);
                if b.alone {
                    b.name_module(c, &module, &mut self.edits);
                } else {
                    gone.push(b);
                    let public = b.public.as_str();
                    let line = match alias {
                        Some(a) => format!("{public}use {module}.{} as {a}", self.name),
                        None => format!("{public}use {module}.{{{}}}", self.name),
                    };
                    self.add(&path_of(b.whole.start), line);
                }
            }
            if bare && !named && !is_target && here == home {
                self.add(&path, format!("use {module}.{{{}}}", self.name));
                named = true;
            }
            self.needs_pub |= !is_target && (named || !through.is_empty());
            // A `use orders` that nothing else needs goes.
            gone.extend(all.iter().filter(|b| {
                let by_it = through.iter().filter(|(by, _)| std::ptr::eq(*by, *b));
                let count = by_it.count();
                count > 0 && count == uses_of(c, b).len()
            }));
            // What the module itself has now, its tests have too.
            gone.extend(all.iter().filter(|b| self.module_has(c, b)));
            // What it calls where it goes counts too.
            let mut needed = adders(c, |at| match held.contains(&(at as usize)) {
                true => is_target,
                false => inside(&at),
            });
            needed.remove(&here);
            needed.extend(taught_by(c, here));
            let stays = |b: &&Brought| b.is_module || b.def != Some(def);
            let others: Vec<&Brought> = all.iter().filter(stays).collect();
            self.take_away(c, &others, gone, &needed, &path);
        }
        Ok(())
    }

    /// The name the new module has in the file at `path`, brought in there
    /// when it isn't yet.
    fn local_module(
        &mut self,
        c: &Compiled,
        all: &[Brought],
        here: usize,
        path: &str,
        module: &str,
    ) -> Result<String, Refused> {
        let of = |b: &Brought| place(c, Span::new(b.whole.start, b.whole.start)).0;
        let itself = {
            let start = c.resolution.modules[here].start as usize;
            place(c, Span::new(start, start)).0 == path
        };
        let mut known = all.iter().filter(|b| b.is_module && b.module == module);
        // A module doesn't see what its tests bring in: that `use` is the
        // module's from now on (`module_has`).
        if let Some(b) = known.clone().find(|b| !itself || of(b) == path) {
            return Ok(b.local.clone());
        }
        if let Some(b) = known.next() {
            self.add(path, b.line());
            return Ok(b.local.clone());
        }
        let last = module.rsplit('.').next().unwrap_or(module);
        let text = &c.src[Self::module_bytes(c, path)];
        let taken = |word: &str| has_word(text, word);
        let long = module.replace('.', "_");
        let (local, line) = match (taken(last), taken(&long)) {
            (false, _) => (last.to_string(), format!("use {module}")),
            (true, false) if long != last => (long.clone(), format!("use {module} as {long}")),
            _ => {
                return refuse(format!(
                    "{path} uses the name `{last}` for something else: write `use {module} as …` there first"
                ));
            }
        };
        self.add(path, line);
        Ok(local)
    }
}
