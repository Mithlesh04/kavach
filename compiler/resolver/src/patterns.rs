// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Patterns: the names they bind and the variants they name.

use crate::DefKind;
use crate::resolver::Resolver;
use kavach_ast::{Code, Path, Pattern, PatternKind};

impl Resolver {
    pub(crate) fn pattern(&mut self, p: &Pattern, mutable: bool) {
        match &p.kind {
            PatternKind::Binding(ident) => {
                // A module constant was defined with its module (1.13).
                if self.const_spans.contains(&ident.span.start) {
                    return;
                }
                self.check_snake(ident, "variables");
                self.define(ident, DefKind::Local { mutable });
            }
            // `s: String` (spec 2.6): `_` names nothing.
            PatternKind::Typed(ident, t) => {
                self.tested_type(t);
                if ident.name != "_" {
                    self.check_snake(ident, "variables");
                    self.define(ident, DefKind::Local { mutable });
                }
            }
            PatternKind::Literal(e) => self.expr(e),
            PatternKind::Range { lo, hi, .. } => {
                self.expr(lo);
                self.expr(hi);
            }
            PatternKind::Tuple(items) => items.iter().for_each(|x| self.pattern(x, mutable)),
            PatternKind::Variant { path, fields } => {
                self.variant(path);
                for f in fields.iter().flatten() {
                    self.pattern(&f.pattern, mutable);
                }
            }
            PatternKind::Ok(inner) | PatternKind::Err(inner) => self.pattern(inner, mutable),
            PatternKind::List { items, rest } => {
                // Defaults are read before the names exist.
                for item in items {
                    if let Some(kavach_ast::MapKey::Literal(k)) = &item.key {
                        self.expr(k);
                    }
                    if let Some(d) = &item.default {
                        self.expr(d);
                    }
                    self.pattern(&item.pattern, mutable);
                }
                if let Some(r) = rest {
                    self.check_snake(r, "variables");
                    self.define(r, DefKind::Local { mutable });
                }
            }
            PatternKind::Record(fields) => {
                for f in fields {
                    if let Some(d) = &f.default {
                        self.expr(d);
                    }
                    self.pattern(&f.pattern, mutable);
                }
            }
            PatternKind::Wildcard | PatternKind::None => {}
        }
    }

    /// `Paid`, or `Shape.Circle` when the bare name is ambiguous.
    fn variant(&mut self, path: &Path) {
        let first = &path.segments[0];
        if let [_, name, ..] = path.segments.as_slice() {
            // `fs.NotFound`: a variant of a union in another module.
            if let Some(m) = self.lookup(&first.name).and_then(|d| {
                self.res.uses.insert(first.span.start, d);
                self.res.module_defs.get(&d).copied()
            }) {
                // `netcode.Event.Joined`: a variant of a union of that module.
                if let [_, union, variant] = path.segments.as_slice() {
                    let def = self.type_member(m, union);
                    let id =
                        def.and_then(|u| self.union_variants.get(&u)?.get(&variant.name).copied());
                    match (id, def) {
                        (Some(id), _) => {
                            self.res.uses.insert(variant.span.start, id);
                        }
                        (None, Some(u)) => {
                            let why = self.res.refusal_note(u);
                            self.error(
                                variant.span,
                                Code::UnknownName,
                                format!(
                                    "`{}.{}` has no variant `{}`{why}",
                                    first.name, union.name, variant.name
                                ),
                            );
                        }
                        _ => {}
                    }
                    return;
                }
                let found = self.modules.own[m]
                    .values()
                    .find_map(|u| self.union_variants.get(u)?.get(&name.name).copied());
                // `orders.Customer(name)`: a record type of that module (spec 4.3).
                let a_type = (self.modules.own[m].get(&name.name))
                    .is_some_and(|d| self.res.defs[*d].kind == DefKind::Type);
                match found {
                    Some(id) => {
                        self.res.uses.insert(name.span.start, id);
                    }
                    None if a_type => {
                        self.member(m, name);
                    }
                    None => self.error(
                        name.span,
                        Code::UnknownName,
                        format!("module `{}` has no variant `{}`", first.name, name.name),
                    ),
                }
                return;
            }
            // `E.Syntax.v`: a variant's field.
            if let [_, _, part, ..] = path.segments.as_slice() {
                let message = format!(
                    "a pattern ends at the variant: name its fields in parentheses, as in `{}.{}({})` (spec 4.3)",
                    first.name, name.name, part.name
                );
                self.error(part.span, Code::Variant, message);
            }
            self.use_type(first);
            let union = self.res.uses.get(&first.span.start).copied();
            match union.and_then(|u| self.union_variants.get(&u)?.get(&name.name).copied()) {
                Some(id) => {
                    self.res.uses.insert(name.span.start, id);
                    // Past the field refused above, it covers its variant.
                    if let Some(last) = path.segments.last() {
                        self.res.uses.insert(last.span.start, id);
                    }
                }
                None => {
                    if let Some(u) = union {
                        let why = self.res.refusal_note(u);
                        self.error(
                            name.span,
                            Code::UnknownName,
                            format!("`{}` has no variant `{}`{why}", first.name, name.name),
                        );
                    }
                }
            }
        } else if self.variants.contains_key(&first.name) {
            self.use_name(first);
        } else if matches!(
            self.lookup(&first.name).map(|id| self.res.defs[id].kind),
            Some(DefKind::Type | DefKind::Builtin | DefKind::Import)
        ) {
            // A union of other types: `type ProfileError = FileError | ParseError` (spec 5.2).
            self.use_name(first);
        } else if !first.name.chars().any(char::is_lowercase) && self.suggest(&first.name).is_none()
        {
            // `const COUNT = 10`, other languages' constant style: a capital
            // letter makes a name in a pattern a variant (spec 1.5).
            let name = &first.name;
            let value = name.to_lowercase();
            self.error(
                first.span,
                Code::Style, format!("`{name}` is not a variant of any type: a name with a capital letter here is read as a variant; a value's name is snake_case, as `{value}` (spec 1.5)"),
            );
        } else {
            self.unknown(first, "is not a variant of any type");
        }
    }
}

pub(crate) fn binding_names(p: &Pattern, out: &mut Vec<String>) {
    match &p.kind {
        PatternKind::Binding(ident) | PatternKind::Typed(ident, _) => out.push(ident.name.clone()),
        PatternKind::Tuple(items) => items.iter().for_each(|x| binding_names(x, out)),
        PatternKind::List { items, rest } => {
            items.iter().for_each(|x| binding_names(&x.pattern, out));
            out.extend(rest.iter().map(|r| r.name.clone()));
        }
        PatternKind::Record(fields) => fields.iter().for_each(|f| binding_names(&f.pattern, out)),
        _ => {}
    }
}
