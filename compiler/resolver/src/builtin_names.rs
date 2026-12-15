// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which names a program may reuse (spec 1.15, decision 0288): a built-in
//! function, type or capability can't be declared again, so `panic(…)`
//! and `String` mean the same in every file. A module's `pub fn` may have
//! a built-in function's name, as it is reached through the module
//! (`log.print`); the bare name stays Kavach's, in the module's own file
//! too. And a `use` never replaces a name the file has already.

use crate::prelude::{CAPABILITIES, FUNCTIONS, TYPES};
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

fn builtin_type(name: &str) -> bool {
    TYPES.contains(&name) || CAPABILITIES.contains(&name)
}

impl Resolver {
    /// After every `use` is resolved: refuses each declaration and `use`
    /// that takes a built-in name, and leaves a module's own `pub fn
    /// print` out of its file's bare names.
    pub(crate) fn keep_builtin_names(
        &mut self,
        ranges: &[&[Item]],
        scopes: &mut [HashMap<String, DefId>],
    ) {
        for (m, items) in ranges.iter().enumerate() {
            let through_module = self.is_used_by_name(m);
            for item in items.iter() {
                if let ItemKind::Use(u) = &item.kind {
                    let bound: Vec<&Ident> = match (&u.alias, u.names.is_empty()) {
                        (Some(a), _) => vec![a],
                        (None, true) => u.path.segments.last().into_iter().collect(),
                        (None, false) => u.names.iter().collect(),
                    };
                    for name in bound {
                        self.keep_from_use(&mut scopes[m], name, u.alias.is_some(), item.is_pub);
                    }
                    continue;
                }
                let Some(name) = crate::modules::item_name(item) else {
                    continue;
                };
                let callable = matches!(item.kind, ItemKind::Fn(_) | ItemKind::Literal(_));
                let taken = match callable {
                    true => FUNCTIONS.contains(&name.name.as_str()),
                    false => builtin_type(&name.name),
                };
                if !taken {
                    continue;
                }
                if callable && item.is_pub && through_module {
                    scopes[m].remove(&name.name);
                    continue;
                }
                let c_function = matches!(&item.kind, ItemKind::Fn(f) if f.c_library.is_some());
                let way = match c_function {
                    true => "declare the C function in a module of its own with `pub`, and call it through the module".to_string(),
                    false => format!("choose another name, such as `{}`", other_name(&name.name)),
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
        }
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
    /// name on, so the bare name stays Kavach's.
    fn keep_from_use(
        &mut self,
        scope: &mut HashMap<String, DefId>,
        name: &Ident,
        renamed: bool,
        is_pub: bool,
    ) {
        let Some(&def) = scope.get(&name.name) else {
            return;
        };
        let kind = self.res.defs[def].kind;
        let function = matches!(kind, DefKind::Fn | DefKind::Literal)
            && FUNCTIONS.contains(&name.name.as_str());
        if function && is_pub {
            scope.remove(&name.name);
        } else if function || (renamed && builtin_type(&name.name)) {
            self.error(
                name.span,
                Code::Duplicate,
                format!(
                    "`{}` is built into Kavach, so a `use` can't give that name another meaning: use it through its module, or bring it in with `as` and another name (spec 1.15)",
                    name.name
                ),
            );
        }
    }

    /// `fn f<String>(…)`: inside it, `String` would no longer be text.
    pub(crate) fn keep_builtin_from_param(&mut self, name: &Ident) {
        if builtin_type(&name.name) {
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
