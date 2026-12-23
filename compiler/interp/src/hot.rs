// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach run --hot` (spec 10.5): functions swapped while the program
//! runs, keeping its values. Each change checked is a new *generation* of
//! the program. The interpreter knows things by where they are written,
//! and a change moves them, so each function body and each lambda runs
//! with the generation it was written in: a call switches to its
//! function's, and back when it returns. Calls find the newest version of
//! a function by its definition, which stays the same while only bodies
//! and record types' fields change (`hot_fields.rs`); a change of
//! anything else restarts the program.

use crate::interp::Interp;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{FnDecl, ItemKind, Span, TypeBody};
use kavach_driver::Compiled;
use kavach_driver::hot_changes::reshaped;
use kavach_resolver::DefId;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// What `kavach run --hot` gives the interpreter: a flag set when a file
/// changed, how to check the program again, and where the interpreter
/// says why, when the change needs the program run again from its start.
pub struct Reloader {
    pub changed: Arc<AtomicBool>,
    pub load: Box<dyn FnMut() -> Reload + Send>,
    pub restart: Arc<Mutex<Option<String>>>,
}

/// What a change gives, as `Reloader::load` finds it.
pub enum Reload {
    /// The program checked again, and the files that changed, as shown.
    Checked(&'static Compiled, String),
    /// Run again from the start, for this reason: a file the program read
    /// while it ran changed (spec 10.5).
    Restart(String),
    /// The program has errors, which the loader showed: it goes on.
    Keep,
}

/// The generations of a program running hot.
pub(crate) struct Hot<'a> {
    /// Each generation, with its map from where a name is defined to its
    /// definition; the running one's map is the interpreter's own.
    gens: Vec<(&'a Compiled, Option<crate::fast_map::FastMap<u32, DefId>>)>,
    /// Each generation's facts in fast maps (`tables.rs`).
    tables: Vec<std::rc::Rc<crate::tables::Tables<'a>>>,
    /// Each function's generation, by its declaration's address.
    owners: HashMap<*const FnDecl, usize>,
    pub(crate) running: usize,
    reloader: Reloader,
    /// The record types whose fields changed (`hot_fields.rs`).
    pub(crate) fields: crate::hot_fields::Fields<'a>,
}

impl<'a> Hot<'a> {
    pub(crate) fn new(first: &'a Compiled, reloader: Reloader) -> Self {
        let mut hot = Hot {
            gens: vec![(first, None)],
            tables: vec![std::rc::Rc::new(crate::tables::Tables::of(first))],
            owners: HashMap::new(),
            running: 0,
            reloader,
            fields: Default::default(),
        };
        hot.own(first, 0);
        hot
    }

    /// Ends the program to run it again from its start, saying `why`.
    pub(crate) fn restart<'v>(&self, why: String) -> Flow<'v> {
        *self
            .reloader
            .restart
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(why);
        Flow::Exit(0)
    }

    /// The newest generation.
    pub(crate) fn newest(&self) -> usize {
        self.gens.len() - 1
    }

    /// Notes every function of `c`, methods too, as generation `g`'s.
    fn own(&mut self, c: &'a Compiled, g: usize) {
        for item in &c.file.items {
            let methods = match &item.kind {
                ItemKind::Fn(f) => {
                    self.owners.insert(f as *const FnDecl, g);
                    continue;
                }
                ItemKind::Type(t) => match &t.body {
                    TypeBody::Record(r) => &r.methods,
                    _ => continue,
                },
                ItemKind::Extend(e) => &e.methods,
                ItemKind::Capability(c) => &c.methods,
                _ => continue,
            };
            for m in methods {
                if let ItemKind::Fn(f) = &m.kind {
                    self.owners.insert(f as *const FnDecl, g);
                }
            }
        }
    }
}

impl<'a> Interp<'a> {
    /// Makes generation `g` the running one, giving the one before.
    fn switch(&mut self, g: usize) -> usize {
        let Some(hot) = self.hot.as_mut() else {
            return 0;
        };
        let before = hot.running;
        if g != before {
            let running = std::mem::take(&mut self.decl);
            hot.gens[before].1 = Some(running);
            self.decl = hot.gens[g].1.take().unwrap_or_default();
            self.c = hot.gens[g].0;
            self.tables = hot.tables[g].clone();
            hot.running = g;
        }
        before
    }

    /// When a file changed: checks the program again, and with only its
    /// bodies and record types' fields changed, makes the new functions
    /// the ones calls find, and gives the values their types' fields now;
    /// with more changed, asks for a restart and ends the program.
    /// Whether the values' fields changed.
    fn reload(&mut self) -> Result<bool, Flow<'a>> {
        let Some(hot) = self.hot.as_mut() else {
            return Ok(false);
        };
        if !hot.reloader.changed.swap(false, Ordering::AcqRel) {
            return Ok(false);
        }
        let (new, files) = match (hot.reloader.load)() {
            Reload::Checked(new, files) => (new, files),
            Reload::Restart(why) => return Err(hot.restart(why)),
            Reload::Keep => return Ok(false),
        };
        let newest = hot.gens.last().map_or(self.c, |g| g.0);
        let types = match reshaped(newest, new) {
            Ok(types) => types,
            Err(what) => return Err(hot.restart(format!("{files} {what}"))),
        };
        // An embedded file that changed may have made values that are
        // kept, as a module's `const` (spec 10.16): run again.
        if newest.embedded != new.embedded {
            return Err(hot.restart(format!("{files} changed")));
        }
        let g = hot.gens.len();
        let decl = (new.resolution.defs.iter().enumerate())
            .filter_map(|(id, d)| d.span.map(|s| (s.start, id)))
            .collect();
        hot.gens.push((new, Some(decl)));
        (hot.tables).push(std::rc::Rc::new(crate::tables::Tables::of(new)));
        hot.own(new, g);
        // The new generation's functions, types and methods, by the
        // definitions they share with the old.
        let before = self.switch(g);
        self.collect();
        self.collect_std_modules();
        let fields = !types.is_empty();
        let reshaped = match fields {
            true => self.reshape_all(types, &files),
            false => Ok(()),
        };
        self.switch(before);
        reshaped?;
        eprintln!("-- functions swapped: {files} changed");
        Ok(fields)
    }

    /// Calls `f` as `call_fn_plain` does; running hot, after any change
    /// waiting, the newest version of `f`, in its own generation.
    pub(crate) fn call_fn(
        &mut self,
        f: &'a FnDecl,
        self_value: Option<Value<'a>>,
        args: Vec<(Option<&str>, Value<'a>)>,
        span: Span,
    ) -> Eval<'a> {
        if self.hot.is_none() {
            return self.call_fn_plain(f, self_value, args, span);
        }
        let (mut args, mut self_value) = (args, self_value);
        if self.reload()? {
            // The call's own values, held by no variable yet.
            let values = args.iter_mut().map(|(_, v)| v).chain(&mut self_value);
            self.reshape_values(values);
        }
        let f = self.newest(f);
        let g = (self.hot.as_ref()).and_then(|h| h.owners.get(&(f as *const FnDecl)).copied());
        let before = self.switch(g.unwrap_or(0));
        let result = self.call_fn_plain(f, self_value, args, span);
        self.switch(before);
        result
    }

    /// The newest version of `f`: the function now defined where `f` was.
    fn newest(&self, f: &'a FnDecl) -> &'a FnDecl {
        let Some(hot) = self.hot.as_ref() else {
            return f;
        };
        let Some(&g) = hot.owners.get(&(f as *const FnDecl)) else {
            return f;
        };
        let decl = if g == hot.running {
            Some(&self.decl)
        } else {
            hot.gens[g].1.as_ref()
        };
        let Some(&def) = decl.and_then(|d| d.get(&f.name.span.start)) else {
            return f;
        };
        self.fns.get(&def).copied().unwrap_or(f)
    }

    /// Runs `body` in generation `g`, the one a lambda was made in.
    pub(crate) fn in_generation<T>(&mut self, g: usize, body: impl FnOnce(&mut Self) -> T) -> T {
        if self.hot.is_none() {
            return body(self);
        }
        let before = self.switch(g);
        let result = body(self);
        self.switch(before);
        result
    }

    /// The running generation, for a lambda made now.
    pub(crate) fn generation(&self) -> usize {
        self.hot.as_ref().map_or(0, |h| h.running)
    }
}
