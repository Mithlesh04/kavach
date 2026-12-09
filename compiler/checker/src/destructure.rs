// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Destructuring in `const` and `let` (spec 1.12, decision 0037): lists
//! by position, maps by key, records by field name, patterns nested in
//! each other. A part that may be missing (a list item past the end, a
//! map value, a `T?` field) makes every name in it optional, unless the
//! name has a default; a list literal shows how many items it has.

use crate::checker::{Checker, Shape};
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    /// Gives the names of list or record pattern `p` their types, `ty`
    /// being the type of `value`. False when `p` is neither.
    pub(crate) fn destructure(&mut self, p: &Pattern, ty: &Ty, value: &Expr) -> bool {
        if !matches!(p.kind, PatternKind::List { .. } | PatternKind::Record(_)) {
            return false;
        }
        // A list literal, or a `const` set to one, shows its items.
        let known = match &value.kind {
            ExprKind::List(xs) => xs.len(),
            ExprKind::Name(id) => self
                .res
                .uses
                .get(&id.span.start)
                .and_then(|d| self.sizes.lists.get(d))
                .copied()
                .unwrap_or(0),
            _ => 0,
        };
        self.take_apart(p, ty, false, known);
        true
    }

    /// Binds `const`, `let` or `for` pattern `p` to a value of type
    /// `ty`. It must match every value: a variant, a literal, a range,
    /// `none` or `ok(…)` may not, so it is refused (`unsure`).
    pub(crate) fn bind_sure(&mut self, p: &Pattern, ty: &Ty) {
        self.sure_pattern = true;
        self.bind(p, ty);
        self.sure_pattern = false;
    }

    /// Refuses pattern `p`, which may not match, when it is bound by
    /// `bind_sure`: once for the whole pattern. True when it refused it.
    pub(crate) fn unsure(&mut self, p: &Pattern) -> bool {
        if !self.sure_pattern {
            return false;
        }
        self.sure_pattern = false;
        self.error(
            p.span,
            Code::WrongPlace,
            "this pattern may not match, so it can't go in `const`, `let` or `for`: use `match` (spec 1.12)",
        );
        true
    }

    /// Takes a value of type `ty` apart with list or record pattern `p`;
    /// `missing` says the value itself may not be there.
    fn take_apart(&mut self, p: &Pattern, ty: &Ty, missing: bool, known: usize) {
        match &p.kind {
            PatternKind::List { items, rest } => match self.inf.resolve(ty) {
                Ty::Map(k, v) => {
                    // `[port]`, a list's pattern, on a dict (spec 1.12).
                    if items.iter().all(|i| i.key.is_none()) {
                        self.dict_in_brackets(p);
                    }
                    self.map_pattern(items, rest.as_ref(), &k, &v, missing)
                }
                _ => self.list_pattern(p, items, rest.as_ref(), ty, missing, known),
            },
            // `{host: h}` on a dict: its text keys (spec 1.12).
            PatternKind::Record(fields) => match self.inf.resolve(ty) {
                Ty::Map(k, v) => self.record_as_dict(p, fields, &k, &v),
                _ => self.record_pattern(p, fields, ty, missing),
            },
            _ => {}
        }
    }

    /// One part, of type `ty`, for sub-pattern `pat` (a name, `_`, or a
    /// nested pattern), with its default if it has one. `missing`: the
    /// part may not be there.
    fn take_part(
        &mut self,
        pat: &Pattern,
        ty: &Ty,
        default: Option<&Expr>,
        missing: bool,
        secret: bool,
    ) {
        let nested = matches!(pat.kind, PatternKind::List { .. } | PatternKind::Record(_));
        // A `T?` part with a default or a nested pattern: its `T`, which
        // may be missing.
        let (ty, missing) = match self.inf.resolve(ty) {
            Ty::Optional(inner) if default.is_some() || nested => (*inner, true),
            t => (t, missing),
        };
        if let Some(d) = default {
            self.check_expect(d, &ty);
        }
        match &pat.kind {
            PatternKind::Binding(id) => {
                let t = if missing && default.is_none() {
                    optional(ty)
                } else {
                    ty
                };
                if let Some(&def) = self.decl.get(&id.span.start) {
                    let t = self.frozen_bound(t);
                    self.locals.insert(def, t);
                    // Taken from a secret field, it is a secret (spec 8.7).
                    if secret {
                        self.secret_defs.insert(def);
                    }
                }
            }
            PatternKind::Wildcard => {}
            // A default gives the whole part, so then nothing inside is missing.
            _ if nested => self.take_apart(pat, &ty, missing && default.is_none(), 0),
            _ => self.error(
                pat.span,
                Code::Check,
                "a part is taken by a name, `_`, or a list, dict or record pattern (spec 1.12)",
            ),
        }
    }

    fn list_pattern(
        &mut self,
        p: &Pattern,
        items: &[ListItem],
        rest: Option<&Ident>,
        ty: &Ty,
        missing: bool,
        known: usize,
    ) {
        let item = self.fresh();
        if !self.inf.unify(ty, &Ty::List(Box::new(item.clone()))) {
            let shown = self.show(ty);
            self.error(
                p.span,
                Code::Arguments,
                format!("a list pattern takes a list apart, and this is `{shown}`"),
            );
        }
        for (i, it) in items.iter().enumerate() {
            if let Some(k) = &it.key {
                let at = match k {
                    MapKey::Name(n) => n.span,
                    MapKey::Literal(e) => e.span,
                };
                self.error(
                    at,
                    Code::TypeMismatch,
                    "a key goes in a dict pattern, and this is a list",
                );
            }
            self.take_part(
                &it.pattern,
                &item,
                it.default.as_ref(),
                missing || i >= known,
                false,
            );
        }
        if let Some(r) = rest
            && let Some(&def) = self.decl.get(&r.span.start)
        {
            let rest = self.frozen_bound(Ty::List(Box::new(item)));
            self.locals.insert(def, rest);
        }
    }

    /// `const {"asha": a, port = 8080} = m` on a map from `k` to `v`: a
    /// key may be missing, so a name is a `v?`, or a `v` with a default.
    /// A bare name is a text key.
    pub(crate) fn map_pattern(
        &mut self,
        items: &[ListItem],
        rest: Option<&Ident>,
        k: &Ty,
        v: &Ty,
        missing: bool,
    ) {
        if let Some(r) = rest {
            self.error(
                r.span,
                Code::TypeMismatch,
                "a dict pattern has no `...rest` (spec 1.12)",
            );
        }
        let _ = missing; // Every value of a map may be missing anyway.
        for it in items {
            match &it.key {
                Some(MapKey::Literal(e)) => {
                    self.check_expect(e, k);
                }
                // `host:` or a bare `port`: a text key.
                Some(MapKey::Name(id)) => self.text_key(k, id.span),
                None if matches!(it.pattern.kind, PatternKind::Binding(_)) => {
                    self.text_key(k, it.pattern.span)
                }
                None => {
                    self.error(
                        it.pattern.span,
                        Code::TypeMismatch,
                        "this part of a dict pattern needs its key: `\"home\": [city]` (spec 1.12)",
                    );
                    continue;
                }
            }
            self.take_part(&it.pattern, v, it.default.as_ref(), true, false);
        }
    }

    /// A name used as a key is text, so the map's keys must be `String`.
    fn text_key(&mut self, k: &Ty, span: Span) {
        if !self.inf.unify(k, &Ty::Prim(crate::ty::Prim::String)) {
            let shown = self.show(k);
            self.error(span, Code::Check, format!("a name as a key is text, and this dict's keys are `{shown}`: write the key, `7: name` (spec 1.12)"));
        }
    }

    fn record_pattern(
        &mut self,
        p: &Pattern,
        fields: &[RecordFieldPattern],
        ty: &Ty,
        missing: bool,
    ) {
        let ty = self.inf.resolve(ty);
        // Each field's type, and whether it is secret, by name.
        let declared: Vec<(String, Ty, bool)> = match &ty {
            Ty::Adt(def, args) => match self.types.get(def).map(|t| t.shape.clone()) {
                Some(Shape::Record(fs)) => {
                    let subst = self.subst_of(*def, args);
                    for f in fields {
                        if let Some(info) = fs.iter().find(|x| x.name == f.field.name) {
                            self.check_field_access(*def, info, &f.field);
                        }
                    }
                    fs.iter()
                        .map(|f| (f.name.clone(), self.inf.subst(&f.ty, &subst), f.secret))
                        .collect()
                }
                _ => return self.not_a_record(p, &ty),
            },
            Ty::Anon(fs, _) => fs
                .iter()
                .map(|(n, t)| (n.clone(), t.clone(), false))
                .collect(),
            Ty::Error => Vec::new(),
            _ => return self.not_a_record(p, &ty),
        };
        for f in fields {
            let Some((_, field_ty, secret)) = declared.iter().find(|(n, ..)| *n == f.field.name)
            else {
                if ty != Ty::Error {
                    let shown = self.show(&ty);
                    self.error(
                        f.field.span,
                        Code::NoField,
                        format!("`{shown}` has no field `{}`", f.field.name),
                    );
                }
                continue;
            };
            let optional_field = matches!(self.inf.resolve(field_ty), Ty::Optional(_));
            if f.default.is_some() && !optional_field && !missing {
                self.error(
                    f.field.span,
                    Code::TypeMismatch,
                    format!("`{}` is never `none`, so it needs no default", f.field.name),
                );
            }
            self.take_part(&f.pattern, field_ty, f.default.as_ref(), missing, *secret);
        }
    }

    fn not_a_record(&mut self, p: &Pattern, ty: &Ty) {
        let shown = self.show(ty);
        self.error(
            p.span,
            Code::Arguments,
            format!("a record pattern takes a record apart, and this is `{shown}`"),
        );
    }
}

/// `t?`, or `t` when it already is optional.
fn optional(t: Ty) -> Ty {
    match t {
        Ty::Optional(_) => t,
        t => Ty::Optional(Box::new(t)),
    }
}
