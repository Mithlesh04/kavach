// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which functions generated tests call (spec 11.2), and how to make
//! their arguments; the others are listed as not generated, with why.

use super::values::Gen;
use crate::interp::Interp;
use kavach_ast::FnDecl;
use kavach_checker::Ty;
use kavach_resolver::DefId;
use std::collections::HashMap;

/// A function to test: its name in reports and found cases, and how to
/// generate its arguments (`self` first, for a method).
pub(super) struct Target<'a> {
    pub(super) name: String,
    pub(super) f: &'a FnDecl,
    pub(super) has_self: bool,
    pub(super) params: Vec<Gen>,
    /// Numbers in its `require`s; values next to them are tried (11.3).
    pub(super) near: Vec<i128>,
    /// The built-in types put in for its type parameters (11.2).
    pub(super) filled: HashMap<DefId, Ty>,
    /// Whether it is the `sample` of a type that implements `Sample`: a
    /// value it makes that breaks an invariant is not used (11.3), so
    /// that is no failure.
    pub(super) is_sample: bool,
}

impl<'a> Interp<'a> {
    /// The functions to test, and the others with why they aren't. A
    /// generic one is tested once for each filling of its type
    /// parameters (`fill.rs`). With `module`, only that one's.
    pub(super) fn targets(&mut self, module: Option<usize>) -> (Vec<Target<'a>>, Vec<String>) {
        let (mut targets, mut skipped) = (Vec::new(), Vec::new());
        // Each function, and the type it is a method of.
        let mut todo: Vec<(&'a FnDecl, Option<DefId>)> = Vec::new();
        let mut fns: Vec<&'a FnDecl> = self.fns.values().copied().collect();
        fns.sort_by_key(|f| f.name.span.start);
        // The program's own functions, not the standard library's.
        let own = |i: &Self, f: &FnDecl| {
            let at = f.name.span.start;
            i.c.is_own(at) && i.is_of(module, at)
        };
        let plain = fns.into_iter().filter(|f| f.name.name != "main");
        todo.extend(plain.filter(|f| own(self, f)).map(|f| (f, None)));
        let mut types: Vec<_> = self.methods.iter().collect();
        types.sort_by_key(|(d, _)| **d);
        for (def, methods) in types {
            // A test's fake of a method (11.8) is the test's, not code to
            // test: the driver wrote its type.
            if kavach_ast::is_method_fake(&self.c.resolution.defs[*def].name) {
                continue;
            }
            let mut ms: Vec<&'a FnDecl> = methods.values().copied().collect();
            ms.sort_by_key(|f| f.name.span.start);
            todo.extend(
                ms.into_iter()
                    .filter(|f| own(self, f))
                    .map(|f| (f, Some(*def))),
            );
        }
        for (f, owner) in todo {
            let type_name = owner.map(|d| self.c.resolution.defs[d].name.clone());
            let name = |of_type: &str, of_fn: &str| match &type_name {
                Some(t) => format!("{t}{of_type}.{}{of_fn}", f.name.name),
                None => format!("{}{of_fn}", f.name.name),
            };
            let fills = match self.fillings(f, owner) {
                Ok(fills) => fills,
                Err(why) => {
                    skipped.push(format!("{}: {why}", name("", "")));
                    continue;
                }
            };
            for fill in fills {
                let name = name(&fill.of_type, &fill.of_fn);
                self.filled = fill.types;
                match self.target(f, owner) {
                    Ok(t) => targets.push(Target { name, ..t }),
                    Err(why) => skipped.push(format!("{name}: {why}")),
                }
            }
        }
        self.filled.clear();
        skipped.extend(self.own_bodies());
        (targets, skipped)
    }

    /// `f` as a function to test, its type parameters filled with the
    /// types in `self.filled`, or why it can't be called.
    pub(super) fn target(&self, f: &'a FnDecl, owner: Option<DefId>) -> Result<Target<'a>, String> {
        let has_self = f.params.iter().any(|p| p.ty.is_none());
        let mut params: Vec<Gen> = owner
            .map(Gen::Adt)
            .into_iter()
            .filter(|_| has_self)
            .collect();
        let typed = f.params.iter().filter_map(|p| p.ty.as_ref());
        let gens: Option<Vec<Gen>> = typed.map(|t| self.gen_of(t)).collect();
        // Capabilities are faked (11.5): printing is hidden, declared
        // capabilities and `ask` give generated answers, and the
        // built-in ones have fakes of their own (`faked`).
        let def = self.decl.get(&f.name.span.start);
        let uses = def
            .and_then(|d| self.c.uses.get(d))
            .cloned()
            .unwrap_or_default();
        let written = f.uses.iter().map(|u| self.text(u.span).to_string());
        let real = uses.into_iter().chain(written).find(|c| !self.faked(c));
        let cant = String::from("takes values that can't be generated yet");
        match gens {
            // What it keeps belongs to the place it is called from, so a
            // generated call alone checks nothing (3.11).
            _ if f.is_hook => {
                return Err("a hook, whose meaning depends on where it is called (3.11): its `test` blocks check it".to_string());
            }
            _ if f.c_library.is_some() || f.c_loaded.is_some() => {
                return Err("a C function, which runs only in native code (10.7)".to_string());
            }
            // Never called: it would change or read the real machine.
            _ if real.as_deref().is_some_and(critical) => {
                return Err(format!(
                    "uses {}, which generated tests never call (14.25)",
                    real.unwrap_or_default()
                ));
            }
            _ if real.is_some() => {
                let real = real.unwrap_or_default();
                return Err(format!("uses {real} (no fake for it yet)"));
            }
            Some(g) => params.extend(g),
            None => return Err(cant),
        }
        // A record holding a `Shared`, or a type that holds something
        // open, as the receiver or a parameter.
        if !params.iter().all(|g| self.generable(g, &mut Vec::new())) {
            return Err(match params.iter().find_map(|g| self.open_type(g)) {
                Some(d) => format!(
                    "takes a `{}`, which holds something open (it has a `drop`)",
                    self.c.resolution.defs[d].name
                ),
                None => cant,
            });
        }
        Ok(Target {
            near: numbers_in(f.requires.iter().map(|r| self.text(r.span))),
            name: String::new(),
            f,
            has_self,
            params,
            filled: self.filled.clone(),
            is_sample: (owner.and_then(|d| self.sampler(d)))
                .is_some_and(|s| s.name.span.start == f.name.span.start),
        })
    }

    /// Whether type `def` holds something open (it implements `Drop`: a
    /// window, a frame, a file being written, or a program's own). It is
    /// made only by the functions that open it; a made-up one would name
    /// nothing, and its `drop` would let go of what was never held (11.2).
    /// This holds for a standard library module tested on its own file too.
    pub(super) fn holds_open(&self, def: DefId) -> bool {
        let decl = self.records.get(&def).or_else(|| self.unions.get(&def));
        decl.is_some_and(|d| {
            (d.implements.iter()).any(|t| self.c.resolution.builtin_named(t) == Some("Drop"))
        })
    }

    /// The type in `g` that holds something open and has no `Sample`.
    fn open_type(&self, g: &Gen) -> Option<DefId> {
        match g {
            Gen::List(x) | Gen::Optional(x) => self.open_type(x),
            Gen::Map(k, v) => self.open_type(k).or_else(|| self.open_type(v)),
            Gen::Tuple(xs) => xs.iter().find_map(|x| self.open_type(x)),
            Gen::Adt(d) => (self.sampler(*d).is_none() && self.holds_open(*d)).then_some(*d),
            _ => None,
        }
    }

    /// Whether generated tests have a fake for capability `c` (11.5): the
    /// console (its output is hidden), `Ai`, files, the network, the
    /// clock and the environment (`fakes.rs`), windows and input
    /// (`kavach_runtime_core::fake_window`), the secret store (`World::secrets`), `Random`
    /// and `System`
    /// (nothing to fake: they only read), and the program's own. Never
    /// `System.critical` or its parts (spec 14.25): a generated call would
    /// end real programs, lock the session or change users on the machine
    /// that runs the tests, so such a function is not called at all.
    pub(super) fn faked(&self, c: &str) -> bool {
        let whole = c.split('(').next().unwrap_or(c).trim();
        if critical(whole) {
            return false;
        }
        // `pay.Payments.refund` is a `Payments` (`cap_keys.rs`).
        let name = kavach_resolver::cap_plain(kavach_resolver::cap_whole(whole));
        let name = name.split('.').next().unwrap_or(name);
        matches!(
            name,
            "Console"
                | "Ai"
                | "Fs"
                | "Net"
                | "Clock"
                | "Random"
                | "Clipboard"
                | "Env"
                | "System"
                | "Window"
                | "Input"
                | "Keychain"
        ) || self
            .c
            .resolution
            .defs
            .iter()
            .any(|d| d.name == name && d.kind == kavach_resolver::DefKind::Capability)
    }
}

/// Whether capability `c` is `System.critical` or one of its parts, which
/// no generated test may use (spec 14.25).
pub(crate) fn critical(c: &str) -> bool {
    (kavach_resolver::APART.iter()).any(|a| kavach_resolver::cap_covers(a, c))
}

/// Whole numbers written in `texts` (the `require`s of a function).
pub(super) fn numbers_in<'t>(texts: impl Iterator<Item = &'t str>) -> Vec<i128> {
    let mut out = Vec::new();
    for text in texts {
        for word in text.split(|c: char| !(c.is_ascii_digit() || c == '_')) {
            if let Ok(n) = word.replace('_', "").parse::<i128>() {
                out.push(n);
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// A test's name without the types filled in for a generic function or
/// type: `Box<Int>.get` is `Box.get` (spec 11.2).
pub(super) fn plain_name(name: &str) -> String {
    let mut depth = 0;
    name.chars()
        .filter(|c| {
            match c {
                '<' => depth += 1,
                '>' => depth -= 1,
                _ => return depth == 0,
            }
            false
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::critical;

    /// Generated tests never call what needs `System.critical` (14.25).
    #[test]
    fn critical_capabilities_are_never_faked() {
        for c in [
            "System.critical",
            "System.critical.read",
            "System.critical.write",
        ] {
            assert!(critical(c), "{c}");
        }
        for c in ["System", "Fs.read", "Process(\"git\")", "Net"] {
            assert!(!critical(c), "{c}");
        }
    }
}
