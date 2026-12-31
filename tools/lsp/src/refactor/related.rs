// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Uses the resolver's table of names doesn't hold (spec 13.5): a type's
//! method that answers an interface's or a capability's, a capability's
//! method in a `can`, a `limit` or a `uses`, its parameters in an agent's
//! rules, a capability given to `start`, and a field in an `invariant`.

use kavach_ast::visit::{self, VisitMut};
use kavach_ast::{
    AgentMember, Expr, ExprKind, Ident, Item, ItemKind, Path, Pattern, PatternKind, Span, TypeBody,
    TypeExpr, TypeKind,
};
use kavach_driver::Compiled;
use kavach_resolver::{DefId, DefKind};

/// What a rename of the declaration at `at`, named `old`, also renames.
#[derive(Default)]
pub(super) struct Related {
    /// Declarations that must keep the same name, each with uses of its own.
    pub(super) declared: Vec<Span>,
    /// Other places the name is written.
    pub(super) places: Vec<u32>,
}

pub(super) fn related(c: &Compiled, at: u32, old: &str) -> Related {
    let mut out = Related::default();
    let is = |name: &Ident| name.span.start == at;
    for item in &c.file.items {
        match &item.kind {
            ItemKind::Interface(i) if method(&i.methods, at).is_some() => {
                answers(c, def_of(c, &i.name), old, &mut out.declared);
            }
            ItemKind::Capability(k) => {
                let Some(cap) = def_of(c, &k.name) else {
                    continue;
                };
                let (mut find, whole) = (Finder::new(c, cap, old), is(&k.name));
                if whole {
                    find.given = true;
                } else if method(&k.methods, at).is_some() {
                    answers(c, Some(cap), old, &mut out.declared);
                    find.method = Some(old.to_string());
                } else if let Some(m) = k.methods.iter().find(|m| parameter(m, at)) {
                    find.parameter_of = name_of(m).map(|n| n.name.clone());
                } else {
                    continue;
                }
                visit::walk_file(&mut find, &mut c.file.clone());
                find.items(&c.file.items);
                out.places.append(&mut find.found);
            }
            ItemKind::Type(t) => {
                if let TypeBody::Record(r) = &t.body
                    && r.fields.iter().any(|f| is(&f.name))
                {
                    let mut names = FieldNames {
                        c,
                        old,
                        found: Vec::new(),
                    };
                    for i in &r.invariants {
                        names.expr(&mut i.clone());
                    }
                    out.places.append(&mut names.found);
                }
            }
            _ => {}
        }
    }
    out
}

fn name_of(item: &Item) -> Option<&Ident> {
    match &item.kind {
        ItemKind::Fn(f) => Some(&f.name),
        _ => None,
    }
}

/// The method of `methods` whose name starts at `at`.
fn method(methods: &[Item], at: u32) -> Option<&Item> {
    (methods.iter()).find(|m| name_of(m).is_some_and(|n| n.span.start == at))
}

/// Whether the parameter whose name starts at `at` is the function's.
fn parameter(item: &Item, at: u32) -> bool {
    matches!(&item.kind, ItemKind::Fn(f) if f.params.iter().any(|p| p.name.span.start == at))
}

fn def_of(c: &Compiled, name: &Ident) -> Option<DefId> {
    (c.resolution.defs.iter()).position(|d| d.span == Some(name.span))
}

/// Each method named `name` of a type that says it is a `def`: an
/// interface or a capability.
fn answers(c: &Compiled, def: Option<DefId>, name: &str, out: &mut Vec<Span>) {
    let says = |t: &TypeExpr| match &t.kind {
        TypeKind::Named { path, .. } => {
            let last = path.segments.last();
            let used = last.and_then(|s| c.resolution.uses.get(&s.span.start));
            used.copied().is_some_and(|d| Some(d) == def)
        }
        _ => false,
    };
    for item in &c.file.items {
        let methods = match &item.kind {
            ItemKind::Type(t) if t.implements.iter().any(says) => match &t.body {
                TypeBody::Record(r) => &r.methods,
                _ => continue,
            },
            ItemKind::Extend(e) if e.implements.iter().any(says) => &e.methods,
            _ => continue,
        };
        let named = methods.iter().filter_map(name_of);
        out.extend(named.filter(|n| n.name == name).map(|n| n.span));
    }
}

/// Finds where a capability, one of its methods, or a parameter of one is
/// written outside the names the resolver holds.
struct Finder<'c> {
    c: &'c Compiled,
    cap: DefId,
    old: &'c str,
    /// The capability itself is renamed: `start(Payments: …)`.
    given: bool,
    /// The method that is renamed.
    method: Option<String>,
    /// The method whose parameter is renamed.
    parameter_of: Option<String>,
    found: Vec<u32>,
}

impl<'c> Finder<'c> {
    fn new(c: &'c Compiled, cap: DefId, old: &'c str) -> Self {
        Finder {
            c,
            cap,
            old,
            given: false,
            method: None,
            parameter_of: None,
            found: Vec::new(),
        }
    }

    /// The segment of `path` that names a method of the capability.
    fn method_in<'p>(&self, path: &'p Path) -> Option<&'p Ident> {
        let (cap, i) = self.c.resolution.cap_in_path(&path.segments)?;
        (cap == self.cap)
            .then(|| path.segments.get(i + 1))
            .flatten()
    }

    fn path(&mut self, path: &Path) {
        if let Some(m) = self.method_in(path)
            && Some(&m.name) == self.method.as_ref()
        {
            self.found.push(m.span.start);
        }
    }

    /// The rules of an agent for `target`: `amount <= 100`.
    fn rules(&mut self, target: &Path, rules: &[&Expr]) {
        self.path(target);
        let of = self.method_in(target).map(|m| &m.name);
        if self.parameter_of.is_some() && of == self.parameter_of.as_ref() {
            let mut names = Names {
                old: self.old,
                found: Vec::new(),
            };
            for r in rules {
                names.expr(&mut (*r).clone());
            }
            self.found.append(&mut names.found);
        }
    }

    /// The paths `visit` doesn't walk.
    fn items(&mut self, items: &[Item]) {
        for item in items {
            match &item.kind {
                ItemKind::Fn(f) => f.uses.iter().for_each(|p| self.path(p)),
                ItemKind::Type(t) => {
                    if let TypeBody::Record(r) = &t.body {
                        self.items(&r.methods);
                    }
                }
                ItemKind::Interface(i) => self.items(&i.methods),
                ItemKind::Extend(e) => self.items(&e.methods),
                ItemKind::Capability(k) => self.items(&k.methods),
                ItemKind::Test(t) => t.uses.iter().for_each(|p| self.path(p)),
                ItemKind::Agent(a) => {
                    for m in &a.members {
                        match m {
                            AgentMember::Can(paths) => paths.iter().for_each(|p| self.path(p)),
                            AgentMember::Limit { target, rules } => {
                                let rules: Vec<&Expr> = rules.iter().map(|r| &r.expr).collect();
                                self.rules(target, &rules);
                            }
                            AgentMember::Approve { target, when, .. } => {
                                self.rules(target, &[when]);
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

impl VisitMut for Finder<'_> {
    fn expr(&mut self, e: &mut Expr) {
        let used = |id: &Ident| self.c.resolution.uses.get(&id.span.start).copied();
        match &e.kind {
            // `Payments.refund(…)`: the method after the capability.
            ExprKind::Field { base, name, .. } if Some(&name.name) == self.method.as_ref() => {
                let cap = match &base.kind {
                    ExprKind::Name(id) => used(id),
                    ExprKind::Field { name, .. } => used(name),
                    _ => None,
                };
                if cap == Some(self.cap) {
                    self.found.push(name.span.start);
                }
            }
            // `Refunds.start(Payments: …)`.
            ExprKind::Call { callee, args, .. } if self.given => {
                if let ExprKind::Field { base, name, .. } = &callee.kind
                    && name.name == "start"
                    && let ExprKind::Name(agent) | ExprKind::Field { name: agent, .. } = &base.kind
                    && used(agent).is_some_and(|d| self.c.resolution.defs[d].kind == DefKind::Agent)
                {
                    let named = args.iter().filter_map(|a| a.name.as_ref());
                    self.found
                        .extend(named.filter(|n| n.name == self.old).map(|n| n.span.start));
                }
            }
            _ => {}
        }
        visit::walk_expr(self, e);
    }

    fn type_expr(&mut self, t: &mut TypeExpr) {
        if let TypeKind::Fn {
            uses: Some(uses), ..
        } = &t.kind
        {
            uses.iter().for_each(|p| self.path(p));
        }
        visit::walk_type(self, t);
    }
}

/// Every use of a plain name in an agent's rule.
struct Names<'c> {
    old: &'c str,
    found: Vec<u32>,
}

impl VisitMut for Names<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Name(id) = &e.kind
            && id.name == self.old
        {
            self.found.push(id.span.start);
        }
        visit::walk_expr(self, e);
    }
}

/// A record's field named alone in its `invariant` (spec 7.3), not a
/// lambda's parameter of the same name.
struct FieldNames<'c> {
    c: &'c Compiled,
    old: &'c str,
    found: Vec<u32>,
}

impl VisitMut for FieldNames<'_> {
    fn expr(&mut self, e: &mut Expr) {
        if let ExprKind::Name(id) = &e.kind
            && id.name == self.old
            && (self.c.resolution.def_at(id.span.start)).is_some_and(|d| d.kind == DefKind::Field)
        {
            self.found.push(id.span.start);
        }
        visit::walk_expr(self, e);
    }
}

/// Whether naming the variant's field at `at` `new` would change what a
/// pattern takes: in `Shape.Rect(w, _)`, `w` is the first field, until one
/// is named `w` (spec 4.3).
pub(crate) fn captured(c: &Compiled, at: u32, new: &str) -> bool {
    let variant = c.file.items.iter().find_map(|item| match &item.kind {
        ItemKind::Type(t) => match &t.body {
            TypeBody::Union(vs) => {
                (vs.iter()).find(|v| v.fields.iter().any(|f| f.name.span.start == at))
            }
            _ => None,
        },
        _ => None,
    });
    let Some(def) = variant.and_then(|v| def_of(c, &v.name)) else {
        return false;
    };
    let mut bare = Bare {
        c,
        def,
        new,
        found: false,
    };
    visit::walk_file(&mut bare, &mut c.file.clone());
    bare.found
}

struct Bare<'c> {
    c: &'c Compiled,
    def: DefId,
    new: &'c str,
    found: bool,
}

impl VisitMut for Bare<'_> {
    fn pattern(&mut self, p: &mut Pattern) {
        if let PatternKind::Variant {
            path,
            fields: Some(fields),
        } = &p.kind
            && let Some(last) = path.segments.last()
            && self.c.resolution.uses.get(&last.span.start) == Some(&self.def)
        {
            self.found |= fields.iter().any(|f| {
                let bound =
                    matches!(&f.pattern.kind, PatternKind::Binding(b) if b.name == self.new);
                f.name.is_none() && bound
            });
        }
        visit::walk_pattern(self, p);
    }
}
