// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Fields named in patterns (spec 1.12, 4.3), for a rename. In `const {
//! amount } = order` and `Shape.Rect(width)` the field's name also names
//! the variable, which keeps its name: `{ total: amount }`.

use crate::names::owner;
use kavach_ast::visit::{self, VisitMut};
use kavach_ast::{Expr, Ident, ItemKind, MapKey, Pattern, PatternKind, Stmt, StmtKind, TypeBody};
use kavach_checker::Ty;
use kavach_driver::Compiled;
use std::collections::{HashMap, HashSet};

/// Where patterns name the fields of `members` (the owner and the field's
/// name, to its rename): each as the rename and the byte it starts at.
pub(crate) struct Named<'c> {
    c: &'c Compiled,
    members: &'c HashMap<(usize, String), usize>,
    /// `width: w`: only the field's name.
    pub(crate) fields: Vec<(usize, u32)>,
    /// `width`: the field and the variable in one.
    pub(crate) both: Vec<(usize, u32)>,
}

impl<'c> Named<'c> {
    pub(crate) fn new(c: &'c Compiled, members: &'c HashMap<(usize, String), usize>) -> Self {
        Named {
            c,
            members,
            fields: Vec::new(),
            both: Vec::new(),
        }
    }

    fn found(&mut self, owner: usize, field: &Ident, pattern: Option<&Pattern>) {
        let Some(&g) = self.members.get(&(owner, field.name.clone())) else {
            return;
        };
        let at = field.span.start;
        let one = pattern
            .is_none_or(|p| matches!(&p.kind, PatternKind::Binding(b) if b.span.start == at));
        match one {
            true => self.both.push((g, at)),
            false => self.fields.push((g, at)),
        }
    }

    /// `{ name, home: { city } }` taking apart a value of type `t`.
    fn record(&mut self, p: &Pattern, t: Option<&Ty>) {
        let (PatternKind::Record(fields), Some(owner)) = (&p.kind, owner(t)) else {
            return;
        };
        for f in fields {
            self.found(owner, &f.field, Some(&f.pattern));
        }
    }
}

impl VisitMut for Named<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        let of = |e: &Expr| self.c.expr_types.get(&e.type_key());
        match &s.kind {
            StmtKind::Let { pattern, value, .. } => {
                let t = of(value).cloned();
                self.record(pattern, t.as_ref());
            }
            StmtKind::For { pattern, iter, .. } => {
                let t = of(iter).cloned();
                if let Some(Ty::List(item) | Ty::Set(item)) = t {
                    self.record(pattern, Some(&item));
                }
            }
            _ => {}
        }
        visit::walk_stmt(self, s);
    }

    fn pattern(&mut self, p: &mut Pattern) {
        if let PatternKind::Variant {
            path,
            fields: Some(fields),
        } = &p.kind
            && let Some(last) = path.segments.last()
            && let Some(&variant) = self.c.resolution.uses.get(&last.span.start)
        {
            for f in fields {
                match (&f.name, &f.pattern.kind) {
                    (Some(name), _) => self.found(variant, name, Some(&f.pattern)),
                    (None, PatternKind::Binding(b)) => self.found(variant, b, None),
                    _ => {}
                }
            }
        }
        visit::walk_pattern(self, p);
    }
}

/// Where a variable's name also says which field or key it takes: `amount`
/// in `{ amount }` and in `Circle(amount)`. A rename of the variable writes
/// `amount: new` there.
pub(crate) fn taking_by_name(c: &Compiled) -> HashSet<u32> {
    let mut variants = HashMap::new();
    for item in &c.file.items {
        if let ItemKind::Type(t) = &item.kind
            && let TypeBody::Union(all) = &t.body
        {
            for v in all {
                let fields: Vec<&str> = v.fields.iter().map(|f| f.name.name.as_str()).collect();
                variants.insert(v.name.span.start, fields);
            }
        }
    }
    let mut found = ByName {
        c,
        variants,
        at: HashSet::new(),
    };
    visit::walk_file(&mut found, &mut c.file.clone());
    found.at
}

struct ByName<'c> {
    c: &'c Compiled,
    /// The fields of each variant, by where its name is declared.
    variants: HashMap<u32, Vec<&'c str>>,
    at: HashSet<u32>,
}

impl VisitMut for ByName<'_> {
    fn pattern(&mut self, p: &mut Pattern) {
        let binds = |p: &Pattern, name: &Ident| matches!(&p.kind, PatternKind::Binding(b) if b.span.start == name.span.start);
        match &p.kind {
            PatternKind::Record(fields) => {
                let bare = fields.iter().filter(|f| binds(&f.pattern, &f.field));
                self.at.extend(bare.map(|f| f.field.span.start));
            }
            PatternKind::List { items, .. } => {
                for item in items {
                    if let Some(MapKey::Name(key)) = &item.key
                        && binds(&item.pattern, key)
                    {
                        self.at.insert(key.span.start);
                    }
                }
            }
            PatternKind::Variant {
                path,
                fields: Some(fields),
            } => {
                let last = path.segments.last().map(|s| s.span.start);
                let def = last.and_then(|at| self.c.resolution.uses.get(&at));
                let declared = def.and_then(|d| self.c.resolution.defs[*d].span);
                let names = declared.and_then(|s| self.variants.get(&s.start));
                for f in fields {
                    if let (None, PatternKind::Binding(b)) = (&f.name, &f.pattern.kind)
                        && names.is_some_and(|all| all.contains(&b.name.as_str()))
                    {
                        self.at.insert(b.span.start);
                    }
                }
            }
            _ => {}
        }
        visit::walk_pattern(self, p);
    }
}
