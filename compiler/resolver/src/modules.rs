// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Modules (spec 10.1, 10.2): one file is one module. Each module has its
//! own top-level scope; `use` brings names in from other modules, and only
//! `pub` names can be used from outside.
//!
//! All files of a project are parsed together, so each module is a range
//! of the source (and of the file's items).

use crate::resolver::Resolver;
use crate::{DefId, DefKind, Resolution};
use kavach_ast::{Code, File, Ident, Item, ItemKind, Path, TypeBody};
use std::collections::{HashMap, HashSet};

/// One module: its name (`billing.invoice`), where its source is, and
/// its package: empty for the program's own modules, else the name of the
/// dependency it comes from (spec 10.12).
#[derive(Clone, Debug, Default)]
pub struct Module {
    pub name: String,
    pub start: u32,
    pub end: u32,
    pub package: String,
    /// Its package is a library (`src/lib.kav`, a dependency, or the
    /// standard library), so it may offer names with `pub(out)`
    /// (spec 10.1).
    pub library: bool,
}

/// What a module is, at the end of the error for one that isn't there:
/// the driver, which sees the files, says it better for a file in no
/// project (`missing_modules`).
pub const MODULES_ARE: &str = "modules are the `.kav` files in `src/` (spec 10.1)";

/// What resolving needs to know about the modules.
#[derive(Default)]
pub(crate) struct Modules {
    pub(crate) names: Vec<String>,
    /// Each module's own top-level names (not what it imports).
    pub(crate) own: Vec<HashMap<String, DefId>>,
    /// Names other modules may use.
    pub(crate) public: HashSet<DefId>,
    /// Names other packages may use: `pub(out)` (spec 10.1).
    pub(crate) out: HashSet<DefId>,
    /// What each module offers other packages, by name: its own
    /// `pub(out)` names and those its `pub(out) use` re-exports.
    pub(crate) offered: HashSet<(usize, String)>,
    /// What each module's `use`s brought in, by name (spec 1.15).
    pub(crate) brought: HashMap<(usize, String), DefId>,
    /// C functions named like a built-in one (`free`), by the module that
    /// declares them, with its name (spec 1.15).
    pub(crate) two_meanings: HashMap<(usize, String), String>,
    /// The module whose items are being resolved.
    pub(crate) current: usize,
    /// A standard type name a module may not use alone, with the standard
    /// modules that have it (spec 14.1).
    pub(crate) ambiguous_types: HashMap<(usize, String), Vec<String>>,
}

/// The name an item declares, if any.
pub(crate) fn item_name(item: &Item) -> Option<&Ident> {
    match &item.kind {
        ItemKind::Fn(f) => Some(&f.name),
        ItemKind::Type(t) => Some(&t.name),
        ItemKind::Interface(i) => Some(&i.name),
        ItemKind::Capability(c) => Some(&c.name),
        ItemKind::Agent(a) => Some(&a.name),
        ItemKind::Literal(l) => Some(&l.name),
        // `pub const width = 640`, a module constant (spec 1.13).
        ItemKind::Stmt(s) => crate::decls::module_const(s),
        _ => None,
    }
}

impl Resolver {
    pub(crate) fn run_modules(mut self, file: &File, modules: &[Module]) -> Resolution {
        // Each module's items: a range of `file.items`.
        let ranges: Vec<&[Item]> = modules
            .iter()
            .map(|m| {
                let a = file.items.partition_point(|i| i.span.start < m.start);
                let b = file.items.partition_point(|i| i.span.start < m.end);
                &file.items[a..b]
            })
            .collect();
        self.modules.names = modules.iter().map(|m| m.name.clone()).collect();
        self.res.modules = modules.to_vec();
        self.res.refusals = file.refusals.clone();
        self.plain_strings = file.plain_strings.clone();
        self.tag_names = file.tag_names.clone();
        self.floor_divisions = file.floor_divisions.clone();
        // 1. Every module's own names, so any module can use any other.
        let mut scopes = Vec::new();
        for items in &ranges {
            self.reset_scopes();
            self.collect(items);
            scopes.push(self.take_module_scope());
            for item in items.iter().filter(|i| i.is_pub) {
                let Some(def) = item_name(item).and_then(|n| {
                    scopes
                        .last()
                        .and_then(|s: &HashMap<String, DefId>| s.get(&n.name).copied())
                }) else {
                    continue;
                };
                self.modules.public.insert(def);
                if item.is_out {
                    self.modules.out.insert(def);
                    let name = item_name(item).map(|n| n.name.clone()).unwrap_or_default();
                    self.modules.offered.insert((scopes.len() - 1, name));
                }
                // A public union's variants are public too.
                if let (ItemKind::Type(t), Some(vs)) = (&item.kind, self.union_variants.get(&def))
                    && matches!(t.body, TypeBody::Union(_))
                {
                    self.modules.public.extend(vs.values().copied());
                    if item.is_out {
                        self.modules.out.extend(vs.values().copied());
                    }
                }
            }
        }
        self.modules.own = scopes.clone();
        self.no_out_in_applications(&ranges);
        let used = self.used_std(&ranges);
        self.share_builtin_types(&mut scopes, &used, &crate::std_names::shown_again(&ranges));
        // Re-exports (`pub use client.{Client}`, spec 10.2): their names
        // join their module's own, until nothing changes, as one may
        // re-export another. Mistakes are reported by the step below.
        self.re_exports(&ranges, &mut scopes);
        // 2. `use` of other modules. `use std.math` names the standard
        // library module written in Kavach, when there is one.
        for (m, items) in ranges.iter().enumerate() {
            self.modules.current = m;
            for item in items.iter() {
                let ItemKind::Use(u) = &item.kind else {
                    continue;
                };
                if item.is_pub
                    && u.names.is_empty()
                    && self.module_named(&u.path.segments).is_some()
                {
                    self.error(
                        u.path.span,
                        Code::WrongPlace, "`pub use` re-exports names, not a whole module: write `pub use module.{Name, …}` (spec 10.2)",
                    );
                }
                let segs = &u.path.segments;
                let used = (self.module_named(segs))
                    .or_else(|| self.module_named(&segs[..segs.len().saturating_sub(1)]));
                self.res.uses_module.extend(used.map(|to| (m, to)));
                if u.path.segments.first().is_some_and(|s| s.name != "std") {
                    self.import(&mut scopes[m], &u.path, &u.names, u.alias.as_ref());
                } else if !u.names.is_empty() {
                    self.std_names(&mut scopes[m], &u.path.segments, &u.names);
                } else if let (Some(std), true) =
                    (self.module_named(&u.path.segments), u.names.is_empty())
                {
                    let bound = u.alias.as_ref().or(u.path.segments.last());
                    if let Some(def) = bound.and_then(|b| scopes[m].get(&b.name)) {
                        self.res.module_defs.insert(*def, std);
                    }
                } else if let [module @ .., name] = segs.as_slice()
                    && module.len() > 1
                {
                    // `use std.time.Date`: one name, as `use orders.total`.
                    self.std_names(&mut scopes[m], module, std::slice::from_ref(name));
                    if let (Some(alias), Some(&def)) =
                        (&u.alias, self.res.uses.get(&name.span.start))
                    {
                        scopes[m].insert(alias.name.clone(), def);
                    }
                }
            }
        }
        self.keep_builtin_names(&ranges, &mut scopes);
        // The entry file's top-level `let`s, and the names its top-level
        // code takes apart, named when a function reads one.
        for item in ranges.first().copied().unwrap_or_default() {
            if let ItemKind::Stmt(s) = &item.kind
                && let kavach_ast::StmtKind::Let {
                    mutable, pattern, ..
                } = &s.kind
            {
                match &pattern.kind {
                    kavach_ast::PatternKind::Binding(id) if *mutable => {
                        self.top_lets.insert(id.name.clone());
                    }
                    kavach_ast::PatternKind::Binding(_) => {}
                    _ => {
                        let mut names = Vec::new();
                        crate::patterns::binding_names(pattern, &mut names);
                        self.top_parts.extend(names);
                    }
                }
            }
        }
        // 3. Every item, in its own module's scope.
        for (m, items) in ranges.iter().enumerate() {
            self.modules.current = m;
            self.reset_scopes();
            self.set_module_scope(scopes[m].clone());
            for item in items
                .iter()
                .filter(|i| !matches!(i.kind, ItemKind::Stmt(_)))
            {
                self.item(item);
            }
            let stmts: Vec<_> = items
                .iter()
                .filter_map(|i| match &i.kind {
                    ItemKind::Stmt(s) => Some(s.clone()),
                    _ => None,
                })
                .collect();
            let main = items.iter().find_map(|i| match &i.kind {
                ItemKind::Fn(f) if f.name.name == "main" => Some(f),
                _ => None,
            });
            let has_main = main.is_some();
            if let Some(f) = main.filter(|f| m == 0 && !f.params.is_empty()) {
                self.error(f.name.span, Code::Arguments, "`main` takes no parameters (spec 1.3): read the program's arguments with `cli.args()` (14.6)");
            }
            if m == 0 && has_main {
                // With `fn main`, a statement outside it would never run (1.3).
                let (consts, others): (Vec<_>, Vec<_>) = stmts.into_iter().partition(is_const);
                self.stmts(&consts);
                if let Some(s) = others.first() {
                    self.error(s.span, Code::WrongPlace, "this statement is outside `main`, so it would never run: this file has `fn main` (spec 1.3). Move it into `main`, or make it a `const`");
                }
            } else if m == 0 {
                self.stmts(&stmts);
            } else {
                // Other files have module constants (1.13), not statements.
                let (consts, others): (Vec<_>, Vec<_>) = stmts.into_iter().partition(is_const);
                self.stmts(&consts);
                if let Some(s) = others.first() {
                    self.error(s.span, Code::WrongPlace, "only the entry file (`src/main.kav`) can have statements outside functions (spec 1.3); other files can have module constants, `const name = …` (1.13)");
                }
            }
            if m > 0 {
                for item in items.iter() {
                    if let ItemKind::Fn(f) = &item.kind
                        && f.name.name == "main"
                    {
                        self.error(
                            f.name.span,
                            Code::WrongPlace,
                            "only the entry file (`src/main.kav`) can have `main` (spec 10.3)",
                        );
                    }
                }
            }
        }
        self.warn_unused_params(file);
        self.warn_unused();
        self.find_unused_methods(file);
        self.res.public = self.modules.public.clone();
        self.finish()
    }

    /// `pub use client.{Client}` (spec 10.2, decision 0101): each name a
    /// module re-exports joins its own names, so `pg.Client` finds it,
    /// repeated until nothing changes. Only public names are taken; a
    /// wrong one is reported when the `use` itself is resolved.
    fn re_exports(&mut self, ranges: &[&[Item]], scopes: &mut [HashMap<String, DefId>]) {
        loop {
            let mut changed = false;
            for (m, items) in ranges.iter().enumerate() {
                self.modules.current = m;
                for item in items.iter().filter(|i| i.is_pub) {
                    let ItemKind::Use(u) = &item.kind else {
                        continue;
                    };
                    let segs = &u.path.segments;
                    // `pub use a.{X, Y}`, or `pub use a.X` (as `alias`).
                    let wanted: Vec<(&Ident, &Ident, usize)> = match self.module_named(segs) {
                        Some(from) => u.names.iter().map(|n| (n, n, from)).collect(),
                        None => match (
                            self.module_named(&segs[..segs.len().saturating_sub(1)]),
                            segs.last(),
                        ) {
                            (Some(from), Some(last)) => {
                                vec![(last, u.alias.as_ref().unwrap_or(last), from)]
                            }
                            _ => Vec::new(),
                        },
                    };
                    for (name, shown, from) in wanted {
                        let Some(&def) = self.modules.own[from].get(&name.name) else {
                            continue;
                        };
                        // `pub(out) use` offers a `pub(out)` name on.
                        if item.is_out && self.modules.out.contains(&def) {
                            self.modules.offered.insert((m, shown.name.clone()));
                        }
                        // A name the module has already (its own, or
                        // re-exported before) stays; the placeholder its
                        // `use` made gives way.
                        let placeholder = |d: &DefId| self.res.defs[*d].kind == DefKind::Import;
                        if !self.modules.public.contains(&def)
                            || self.modules.own[m]
                                .get(&shown.name)
                                .is_some_and(|d| !placeholder(d))
                        {
                            continue;
                        }
                        self.modules.own[m].insert(shown.name.clone(), def);
                        scopes[m].entry(shown.name.clone()).or_insert(def);
                        changed = true;
                    }
                }
            }
            if !changed {
                return;
            }
        }
    }

    /// The module named by `path`, if there is one. Inside a dependency,
    /// its own modules come first: in package `geometry`, `shapes` is
    /// `geometry.shapes` (spec 10.12).
    pub(crate) fn module_named(&self, path: &[Ident]) -> Option<usize> {
        let name: Vec<&str> = path.iter().map(|s| s.name.as_str()).collect();
        let name = name.join(".");
        let package = self
            .res
            .modules
            .get(self.modules.current)
            .map_or("", |m| m.package.as_str());
        let own = format!("{package}.{name}");
        let names = &self.modules.names;
        (!package.is_empty())
            .then(|| names.iter().position(|n| *n == own))
            .flatten()
            .or_else(|| names.iter().position(|n| *n == name))
            .or_else(|| self.own_package_module(path))
    }

    /// `use shapes.circle` inside package `shapes` itself, whose root
    /// module is named `shapes`: the module `circle` (spec 10.12).
    fn own_package_module(&self, path: &[Ident]) -> Option<usize> {
        let (first, rest) = path.split_first()?;
        let own = |i: usize| {
            self.res
                .modules
                .get(i)
                .is_some_and(|m| m.package.is_empty())
        };
        let root = self.modules.names.iter().position(|n| *n == first.name)?;
        if rest.is_empty() || !own(root) || !own(self.modules.current) {
            return None;
        }
        let inner: Vec<&str> = rest.iter().map(|s| s.name.as_str()).collect();
        let inner = inner.join(".");
        self.modules
            .names
            .iter()
            .position(|n| *n == inner)
            .filter(|&i| own(i))
    }

    /// `name` in module `m`, if it may be used from the current module.
    pub(crate) fn member(&mut self, m: usize, name: &Ident) -> Option<DefId> {
        let module = self.modules.names[m].clone();
        let Some(&def) = self.modules.own[m].get(&name.name) else {
            // A standard library module written in Kavach has only part of
            // the module: the runtime provides the rest (`math.sqrt`), and
            // the type checker knows those names.
            // `m.members()` (spec 14.32) of a module that declares no
            // `members` of its own: the checker answers it.
            if module.starts_with("std.") || name.name == "members" {
                return None;
            }
            if let Some((code, message)) = self.submodule_named(m, &name.name) {
                self.error(name.span, code, message);
                return None;
            }
            let message = format!("module `{module}` has no `{}`", name.name);
            let message = self.with_suggestion(message, m, &name.name);
            self.error(name.span, Code::UnknownName, message);
            return None;
        };
        let hidden = m != self.modules.current && !self.modules.public.contains(&def);
        // The library's own parts aren't there for a program: `time.time`
        // is a name `std.time` doesn't have.
        if hidden
            && module.starts_with("std.")
            && !self.modules.names[self.modules.current].starts_with("std.")
        {
            return None;
        }
        if hidden {
            self.error(
                name.span,
                Code::Private, format!("`{}` is private to module `{module}`: mark it `pub` there to use it here (spec 10.1)", name.name),
            );
        } else if self.other_package(m) && !self.modules.offered.contains(&(m, name.name.clone())) {
            let message = self.not_offered(m, def, &name.name);
            self.error(name.span, Code::Private, message);
        }
        self.res.uses.insert(name.span.start, def);
        Some(def)
    }

    /// `use orders`, `use billing.invoice.{Invoice, create}`,
    /// `use orders.total as sum`.
    fn import(
        &mut self,
        scope: &mut HashMap<String, DefId>,
        path: &Path,
        names: &[Ident],
        alias: Option<&Ident>,
    ) {
        let segs = &path.segments;
        if let Some(m) = self.module_named(segs) {
            if names.is_empty() {
                // The module itself: `orders.total(…)` (spec 10.2).
                let bound = alias.unwrap_or(&segs[segs.len() - 1]);
                let def = self.add_def(&bound.name, DefKind::Module, Some(bound.span));
                self.res.module_defs.insert(def, m);
                self.bring_in(scope, bound, def, path);
            }
            for n in names {
                if let Some(def) = self.member(m, n) {
                    self.bring_in(scope, n, def, path);
                }
            }
            return;
        }
        // `use orders.total`: one item of a module.
        if let (Some(m), Some(last)) = (
            self.module_named(&segs[..segs.len().saturating_sub(1)]),
            segs.last(),
        ) {
            if let Some(def) = self.member(m, last) {
                self.bring_in(scope, alias.unwrap_or(last), def, path);
            }
            return;
        }
        let shown: Vec<&str> = segs.iter().map(|s| s.name.as_str()).collect();
        let shown = shown.join(".");
        let meant = self.meant_module(&shown);
        self.error(
            path.span,
            Code::UnknownName,
            format!(
                "there is no module `{shown}`: {}",
                meant.as_deref().unwrap_or(MODULES_ARE)
            ),
        );
    }
}

/// Whether `s` is a `const`, whatever its name: one named like a variant
/// (`const COUNT`) is resolved, so it gets its own error (spec 1.5)
/// rather than one about statements.
fn is_const(s: &kavach_ast::Stmt) -> bool {
    use kavach_ast::{PatternKind, StmtKind};
    match &s.kind {
        StmtKind::Let {
            mutable: false,
            pattern,
            ..
        } => matches!(
            pattern.kind,
            PatternKind::Binding(_) | PatternKind::Variant { fields: None, .. }
        ),
        _ => false,
    }
}
