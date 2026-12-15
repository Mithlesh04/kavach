// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which names a program may reuse (spec 1.15, decision 0288). No file
//! declares a built-in function, a basic type or a capability again, so
//! `panic(…)`, `String` and `Fs` mean the same everywhere; a module may
//! offer a function of its own under such a name with `pub use` (`log.print`).
//! Another built-in type's name (`Task`) is the file's own when it declares
//! one. And a `use` never replaces a name the file has already.

use crate::prelude::{CAPABILITIES, FIXED_TYPES, FUNCTIONS, TYPES};
use crate::resolver::Resolver;
use crate::{DefId, DefKind};
use kavach_ast::{Code, Ident, Item, ItemKind, Path, Pattern, PatternKind};
use std::collections::HashMap;

/// Another name for a program's own function, for the message.
fn other_name(name: &str) -> String {
    let known = match name {
        "print" => "print_line",
        "debug" => "debug_line",
        "ask" => "ask_user",
        "panic" => "stop_with",
        "env" => "read_env",
        "embed" | "embed_text" | "embed_dir" => "load_file",
        "site_id" => "place_id",
        "reveal" => "show_secret",
        "alloc" => "take_memory",
        "free" => "give_back",
        _ => return format!("My{name}"),
    };
    known.to_string()
}

/// A type or capability no program may declare again.
fn fixed_type(name: &str) -> bool {
    FIXED_TYPES.contains(&name) || CAPABILITIES.contains(&name)
}

impl Resolver {
    /// After every `use` is resolved: refuses each declaration and `use`
    /// that takes a name no program may reuse, and notes the program's own
    /// types that have another built-in type's name.
    pub(crate) fn keep_builtin_names(
        &mut self,
        ranges: &[&[Item]],
        scopes: &mut [HashMap<String, DefId>],
    ) {
        for (m, items) in ranges.iter().enumerate() {
            self.modules.current = m;
            for item in items.iter() {
                if let ItemKind::Use(u) = &item.kind {
                    let bound: Vec<&Ident> = match (&u.alias, u.names.is_empty()) {
                        (Some(a), _) => vec![a],
                        (None, true) => u.path.segments.last().into_iter().collect(),
                        (None, false) => u.names.iter().collect(),
                    };
                    for name in bound {
                        self.keep_from_use(&mut scopes[m], name, item.is_pub);
                    }
                    continue;
                }
                let Some(name) = crate::modules::item_name(item) else {
                    continue;
                };
                match &item.kind {
                    ItemKind::Fn(_) | ItemKind::Literal(_)
                        if FUNCTIONS.contains(&name.name.as_str()) =>
                    {
                        self.keep_function(&mut scopes[m], m, item, name);
                    }
                    ItemKind::Type(_)
                    | ItemKind::Interface(_)
                    | ItemKind::Capability(_)
                    | ItemKind::Agent(_) => self.keep_type(m, name),
                    _ => {}
                }
            }
        }
    }

    /// A function or tag named like a built-in function. Only the standard
    /// library's `log.debug` and a C function, whose name is C's, may be
    /// declared, each reached through its module.
    fn keep_function(
        &mut self,
        scope: &mut HashMap<String, DefId>,
        m: usize,
        item: &Item,
        name: &Ident,
    ) {
        let through_module = item.is_pub && self.is_used_by_name(m);
        let module = self.modules.names[m].clone();
        let c_function = matches!(&item.kind, ItemKind::Fn(f) if f.c_library.is_some());
        if through_module && (c_function || module.starts_with("std.")) {
            scope.remove(&name.name);
            if c_function {
                self.modules
                    .two_meanings
                    .insert((m, name.name.clone()), module);
            }
            return;
        }
        let other = other_name(&name.name);
        let way = if c_function {
            "declare the C function in a module of its own with `pub`, and call it through the module".to_string()
        } else if through_module {
            let last = module.rsplit('.').next().unwrap_or(&module);
            let out = if item.is_out { "pub(out)" } else { "pub" };
            format!(
                "name it `{other}`, and to offer it as `{last}.{0}`, write `{out} use {module}.{other} as {0}`",
                name.name
            )
        } else {
            format!("choose another name, such as `{other}`")
        };
        self.error(
            name.span,
            Code::Duplicate,
            format!(
                "`{}` is built into Kavach, so your program can't define its own: {way} (spec 1.15)",
                name.name
            ),
        );
    }

    /// A type named like a built-in one: refused for a basic type or a
    /// capability, and the file's own for any other.
    fn keep_type(&mut self, m: usize, name: &Ident) {
        if fixed_type(&name.name) {
            let other = other_name(&name.name);
            self.error(
                name.span,
                Code::Duplicate,
                format!(
                    "`{}` is built into Kavach, so your program can't define its own: choose another name, such as `{other}` (spec 1.15)",
                    name.name
                ),
            );
        } else if TYPES.contains(&name.name.as_str())
            && !self.modules.names[m].starts_with("std.")
            && let Some(&own) = self.modules.own[m].get(&name.name)
            && let Some(built_in) = self.builtin(&name.name)
        {
            self.res.hides.insert(own, built_in);
            self.res.own_types.insert(name.name.clone());
        }
    }

    /// `free` in the file that declares C's `free`: C's or Kavach's?
    /// Whether it was such a name.
    pub(crate) fn two_meanings(&mut self, ident: &Ident) -> bool {
        let key = (self.modules.current, ident.name.clone());
        let Some(module) = self.modules.two_meanings.get(&key) else {
            return false;
        };
        let builtin = self.lookup(&ident.name) == self.builtin(&ident.name);
        if builtin {
            let last = module.rsplit('.').next().unwrap_or(module);
            let message = format!(
                "`{0}` could be the C function this file declares, or Kavach's built-in one: for C's, write `use {module}` and `{last}.{0}(…)`; call Kavach's from another file (spec 1.15)",
                ident.name
            );
            self.error(ident.span, Code::Duplicate, message);
        }
        builtin
    }

    /// Whether module `m`'s public names are written through it
    /// (`log.print`): not in the program's entry file, which nothing uses.
    fn is_used_by_name(&self, m: usize) -> bool {
        let modules = &self.res.modules;
        let main_elsewhere = || modules.iter().skip(1).any(|o| o.name == "main");
        modules[m].library || (modules[m].name != "main" && (m > 0 || main_elsewhere()))
    }

    /// `use log.{print}` and `use log.write as print` would give the bare
    /// name `print` another meaning: refused. A `pub use` only offers the
    /// name on, so the bare name stays Kavach's. Nor does another
    /// package's type ever take a built-in type's name.
    fn keep_from_use(&mut self, scope: &mut HashMap<String, DefId>, name: &Ident, is_pub: bool) {
        let Some(&def) = scope.get(&name.name) else {
            return;
        };
        let d = &self.res.defs[def];
        let function = matches!(d.kind, DefKind::Fn | DefKind::Literal)
            && FUNCTIONS.contains(&name.name.as_str());
        if function && is_pub {
            scope.remove(&name.name);
            return;
        }
        let from = d.span.map(|s| self.res.module_at(s.start));
        let std = from.is_some_and(|m| self.modules.names[m].starts_with("std."));
        let other = from.is_some_and(|m| self.other_package(m));
        let built_in = TYPES.contains(&name.name.as_str());
        let of_type = !std
            && d.kind != DefKind::Builtin
            && (fixed_type(&name.name) || (built_in && other && !is_pub));
        if function || of_type {
            self.error(
                name.span,
                Code::Duplicate,
                format!(
                    "`{}` is built into Kavach, so a `use` can't give that name another meaning: use it through its module, or bring it in with `as` and another name (spec 1.15)",
                    name.name
                ),
            );
        } else if built_in
            && !std
            && let Some(built_in) = self.builtin(&name.name)
        {
            // `use todo.Item as Task`: the file's own choice.
            self.res.hides.entry(def).or_insert(built_in);
            self.res.own_types.insert(name.name.clone());
        }
    }

    /// `fn f<String>(…)`: inside it, `String` would no longer be text.
    pub(crate) fn keep_builtin_from_param(&mut self, name: &Ident) {
        if fixed_type(&name.name) {
            self.error(
                name.span,
                Code::Duplicate,
                format!(
                    "`{}` is built into Kavach, so a type parameter can't have its name: choose another name, such as `T` (spec 1.15)",
                    name.name
                ),
            );
        }
    }

    /// `let String = 5`, `for Order in orders`: the name of a type, read
    /// as a pattern that gives no variable. Whether it was one.
    pub(crate) fn type_as_variable(&mut self, pattern: &Pattern) -> bool {
        let PatternKind::Variant { path, fields: None } = &pattern.kind else {
            return false;
        };
        let [name] = path.segments.as_slice() else {
            return false;
        };
        let kind = self.lookup(&name.name).map(|d| self.res.defs[d].kind);
        let is_type = matches!(
            kind,
            Some(
                DefKind::Type
                    | DefKind::Interface
                    | DefKind::Capability
                    | DefKind::Agent
                    | DefKind::Builtin
            )
        );
        let refused = is_type && !self.variants.contains_key(&name.name);
        if refused {
            let message = format!(
                "`{}` is a type, so a variable can't have its name: a variable's name is snake_case, as `{}` (spec 1.15)",
                name.name,
                name.name.to_lowercase()
            );
            self.error(name.span, Code::Duplicate, message);
        }
        refused
    }

    /// `fn f(result: Int) -> Int ensure result > 0`: the contract's
    /// `result` is what the function gives back, so the parameter can't
    /// be read there.
    pub(crate) fn no_result_param(&mut self, f: &kavach_ast::FnDecl) {
        let param = f.params.iter().find(|p| p.name.name == "result");
        if let (Some(p), false) = (param, f.ensures.is_empty()) {
            self.error(
                p.name.span,
                Code::Duplicate,
                "`result` in an `ensure` is the value the function returns (spec 7.2), so a parameter of this function can't be named `result`: choose another name (spec 1.15)",
            );
        }
    }

    /// Puts a name a `use` brings in into the module's scope. One the file
    /// has already, for something else, is an error: before, the `use`
    /// won without a word.
    pub(crate) fn bring_in(
        &mut self,
        scope: &mut HashMap<String, DefId>,
        name: &Ident,
        def: DefId,
        path: &Path,
    ) {
        let key = (self.modules.current, name.name.clone());
        let earlier = (self.modules.own[key.0].get(&name.name))
            .or_else(|| self.modules.brought.get(&key))
            .copied();
        let module = |d: DefId| self.res.module_defs.get(&d);
        let same = |e: DefId| e == def || (module(e).is_some() && module(e) == module(def));
        if earlier.is_some_and(|e| !same(e)) {
            let mut parts: Vec<&str> = path.segments.iter().map(|s| s.name.as_str()).collect();
            if parts.last() != Some(&name.name.as_str()) && module(def).is_none() {
                parts.push(&name.name);
            }
            let message = format!(
                "`{}` is already declared in this file: rename one of them, or write `use {} as {}` (spec 1.15)",
                name.name,
                parts.join("."),
                parts.join("_")
            );
            self.error(name.span, Code::Duplicate, message);
        }
        // `use env`: the module `env` hides the built-in function.
        if let (DefKind::Module, Some(b)) = (self.res.defs[def].kind, self.builtin(&name.name)) {
            self.res.hides.insert(def, b);
        }
        self.modules.brought.insert(key, def);
        scope.insert(name.name.clone(), def);
    }
}
