// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `x with { … }` (spec 2.4): a copy of a record, declared or anonymous
//! (2.14), with some fields changed. Split from `fields.rs`.

use crate::checker::{Checker, Shape};
use crate::fields::gone_field;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    pub(crate) fn with(&mut self, span: Span, base: &Expr, fields: &[(Ident, Expr)]) -> Ty {
        // `u with changes`: one field with no name (spec 2.24).
        if let [(name, changes)] = fields
            && name.name.is_empty()
        {
            return self.with_changes(base, changes);
        }
        let t = self.value(base, None);
        if let Ty::Anon(shape, made) = self.inf.resolve(&t) {
            return self.with_anon(&t, shape, made, fields);
        }
        let Ty::Adt(def, args) = self.inf.resolve(&t) else {
            if !matches!(self.inf.resolve(&t), Ty::Error) && !self.inf.is_open(&t) {
                self.error(base.span, Code::TypeMismatch, "`with` needs a record value");
            }
            return Ty::Error;
        };
        let Some(Shape::Record(infos)) = self.types.get(&def).map(|t| t.shape.clone()) else {
            return Ty::Error;
        };
        let subst = self.subst_of(def, &args);
        // Its fields take secrets as the record's literal's do (spec 8.7).
        self.secret_flow.checked.insert((span.start, span.end));
        if self.c_unions.contains(&def) {
            let name = self.def_name(def).to_string();
            self.c_union_changed(base.span, &name);
        }
        for (name, value) in fields {
            match infos.iter().find(|f| f.name == name.name) {
                Some(f) => {
                    self.check_field_access(def, f, name);
                    self.check_read_only_name(name, "set with `with`");
                    let ft = self.inf.subst(&f.ty, &subst);
                    self.check_expect(value, &ft);
                    self.check_with_secret(f.secret, value, &name.name, def);
                }
                None => {
                    let owner = self.def_name(def);
                    let (code, message) = match gone_field(owner, &name.name) {
                        Some(gone) => (Code::AgentSetting, gone.to_string()),
                        None => (
                            Code::NoField,
                            format!("`{owner}` has no field `{}`", name.name),
                        ),
                    };
                    self.error(name.span, code, message);
                    self.value(value, None);
                }
            }
        }
        // A new value, not frozen (spec 2.20).
        match self.inf.shallow_keep(&t) {
            Ty::Frozen(..) => Ty::Adt(def, args),
            _ => t,
        }
    }

    /// `with` on an anonymous record (spec 2.14): a copy of the same type,
    /// each field set to a value of that field's type.
    fn with_anon(
        &mut self,
        t: &Ty,
        shape: Vec<(String, Ty)>,
        made: crate::ty::Made,
        fields: &[(Ident, Expr)],
    ) -> Ty {
        for (name, value) in fields {
            match shape.iter().find(|(n, _)| *n == name.name) {
                // On a `partial` value, `R`'s field type (spec 2.24).
                Some((_, ft)) => {
                    let want = self.partial_want(&made, &name.name, ft);
                    self.check_expect(value, &want);
                }
                None => {
                    let shown = self.show(&Ty::Anon(shape.clone(), made.clone()));
                    self.error(
                        name.span,
                        Code::NoField,
                        format!("`{shown}` has no field `{}`", name.name),
                    );
                    self.value(value, None);
                }
            }
        }
        // A new value, not frozen (spec 2.20).
        match self.inf.shallow_keep(t) {
            Ty::Frozen(..) => Ty::Anon(shape, made),
            _ => t.clone(),
        }
    }
}
