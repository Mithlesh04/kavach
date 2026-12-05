// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Field access, indexing and `with`, plus the arena rule (spec 6.3);
//! secrets are in `secrets.rs`.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;

impl Checker<'_> {
    pub(crate) fn field(&mut self, e: &Expr, base: &Expr, name: &Ident, optional: bool) -> Ty {
        // `Door.Open`: a variant named through its union (spec 2.6).
        if let ExprKind::Name(id) = &base.kind
            && let Some(&def) = self.res.uses.get(&id.span.start)
        {
            // `math.pi`: a constant of a standard module (spec 14.5).
            if self.std_modules.contains_key(&def) {
                return match self.std_constant(def, &name.name) {
                    Some(t) => t,
                    None => {
                        self.error(
                            name.span,
                            Code::TypeMismatch,
                            format!("`{}` has no constant `{}`", id.name, name.name),
                        );
                        Ty::Error
                    }
                };
            }
            if let Some(Shape::Union(vs)) = self.types.get(&def).map(|t| &t.shape)
                && vs.iter().any(|v| v.name == name.name)
            {
                return self.instance(def).0;
            }
            // `Int.max`: a number type has no constants (spec 2.1).
            if crate::ty::Prim::from_name(&id.name).is_some() {
                let range = matches!(
                    name.name.as_str(),
                    "max" | "min" | "MAX" | "MIN" | "max_value" | "min_value"
                );
                let (code, message) = if range {
                    (
                        Code::NotKavach,
                        format!(
                            "`{}.{}` isn't Kavach: a number type has no constants. To add without overflow, `a.checked_add(b)` gives `none` instead (spec 5.6)",
                            id.name, name.name
                        ),
                    )
                } else {
                    (
                        Code::NoField,
                        format!(
                            "`{}` has no `{}`: a number type has no constants or fields (spec 2.1)",
                            id.name, name.name
                        ),
                    )
                };
                self.error(name.span, code, message);
                return Ty::Error;
            }
        }
        let t = self.value(base, None);
        let resolved = self.inf.resolve(&t);
        let literal = matches!(self.inf.shallow(&resolved), Ty::Var(v)
            if matches!(self.inf.kind(v), crate::infer::VarKind::IntLiteral));
        let whole = literal || resolved == Ty::Prim(crate::Prim::Int);
        if whole && !optional {
            // `5.seconds`: a whole number with a unit is a `Duration`; it
            // has no other fields, so `2.months` is an error (spec 14.4).
            if !crate::DURATION_UNITS.iter().any(|(u, _)| *u == name.name) {
                self.not_a_unit(base, name);
                return Ty::Error;
            }
            self.inf.unify(&t, &Ty::Prim(crate::Prim::Int));
            let duration = self.builtin_ty("Duration");
            if duration == Ty::Error {
                self.error(
                    name.span,
                    Code::Check,
                    format!(
                        "a number of `{}` is a `Duration`, from `std.time`: add `use std.time`",
                        name.name
                    ),
                );
            }
            return duration;
        }
        let (inner, wrap) = match self.inf.resolve(&t) {
            Ty::Optional(inner) if optional => (*inner, true),
            Ty::Optional(_) => {
                self.error(
                    e.span,
                    Code::TypeMismatch,
                    format!(
                        "`{}` might be `none`: use `?.{}` or `if let`",
                        self.show(&t),
                        name.name
                    ),
                );
                return Ty::Error;
            }
            other => (other, false),
        };
        let found = match &inner {
            Ty::Adt(def, args) => match self.types.get(def).map(|t| t.shape.clone()) {
                Some(Shape::Record(fields)) => {
                    let found = fields.iter().find(|f| f.name == name.name).cloned();
                    if let Some(f) = &found {
                        self.check_field_access(*def, f, name);
                        self.c_union_read(*def, name);
                    }
                    found.map(|f| {
                        let subst = self.subst_of(*def, args);
                        (self.inf.subst(&f.ty, &subst), f.secret)
                    })
                }
                _ => None,
            },
            Ty::Anon(fs) => fs
                .iter()
                .find(|(n, _)| *n == name.name)
                .map(|(_, ty)| (ty.clone(), false)),
            Ty::Error | Ty::Var(_) => return Ty::Error,
            _ => None,
        };
        match found {
            Some((ty, secret)) => {
                if secret {
                    self.secret.insert((e.span.start, e.span.end));
                }
                // Optionals don't nest (2.7): `e?.time` of a `time: Int?`
                // is an `Int?`.
                match self.inf.shallow(&ty) {
                    Ty::Optional(_) => ty,
                    _ if wrap => Ty::Optional(Box::new(ty)),
                    _ => ty,
                }
            }
            None => {
                let shown = self.show(&inner);
                let numpy = self.numpy_name(&inner, &name.name);
                let message = match crate::methods::kavach_name(&inner, &name.name).or(numpy) {
                    Some(k) => format!(
                        "`{shown}` has no field `{}`: Kavach's is the method `{k}`",
                        name.name
                    ),
                    None => format!("`{shown}` has no field `{}`", name.name),
                };
                let then = format!("$.{}", name.name);
                let message = message + &self.unknown_help(&inner, base, "T", &then);
                self.error(name.span, Code::NoField, message);
                Ty::Error
            }
        }
    }

    pub(crate) fn index(&mut self, base: &Expr, index: &Expr) -> Ty {
        // `(1..infinity)[:n]` (spec 1.8).
        if let Some(ty) = self.endless_slice(base, index) {
            return ty;
        }
        let t = self.value(base, None);
        // `x[#k]`, `x[a:b:step]`, `x[i, j]` (spec 2.19).
        if let Some(ty) = self.sliced(base, &t, index) {
            return ty;
        }
        match self.inf.resolve(&t) {
            // A text's characters, counted as `len` counts (spec 2.19).
            Ty::Prim(Prim::String) | Ty::Builtin("StrView", _) => {
                self.check_expect(index, &Ty::Prim(Prim::Int));
                Ty::Prim(Prim::Char)
            }
            Ty::List(item) => {
                self.check_expect(index, &Ty::Prim(Prim::Int));
                *item
            }
            Ty::Prim(Prim::Bytes) => {
                self.check_expect(index, &Ty::Prim(Prim::Int));
                Ty::Prim(Prim::UInt8)
            }
            Ty::Builtin("Ptr", args) => self.ptr_item(&args, index, base.span),
            Ty::Map(k, v) => {
                self.check_expect(index, &k);
                Ty::Optional(v)
            }
            // `j["key"]` and `j[i]`: `Null` when there is nothing there
            // (spec 2.12).
            json if json == self.builtin_ty("Json") => {
                let it = self.value(index, None);
                match self.inf.resolve(&it) {
                    Ty::Prim(Prim::String) | Ty::Error => {}
                    _ if self.inf.unify(&it, &Ty::Prim(Prim::Int)) => {}
                    other => {
                        let shown = self.show(&other);
                        self.error(
                            index.span,
                            Code::Check,
                            format!("a `Json` is indexed with text or an `Int`, not `{shown}`"),
                        );
                    }
                }
                json
            }
            Ty::Error | Ty::Var(_) => Ty::Error,
            other => {
                let shown = self.show(&other);
                let help = self.unknown_help(&other, base, "[Int]", "$[…]");
                self.error(
                    base.span,
                    Code::TypeMismatch,
                    format!("`{shown}` can't be indexed with `[…]`{help}"),
                );
                Ty::Error
            }
        }
    }

    pub(crate) fn with(&mut self, span: Span, base: &Expr, fields: &[(Ident, Expr)]) -> Ty {
        let t = self.value(base, None);
        if let Ty::Anon(shape) = self.inf.resolve(&t) {
            return self.with_anon(&t, shape, fields);
        }
        let Ty::Adt(def, args) = self.inf.resolve(&t) else {
            if !matches!(self.inf.resolve(&t), Ty::Error | Ty::Var(_)) {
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
    fn with_anon(&mut self, t: &Ty, shape: Vec<(String, Ty)>, fields: &[(Ident, Expr)]) -> Ty {
        for (name, value) in fields {
            match shape.iter().find(|(n, _)| *n == name.name) {
                Some((_, ft)) => {
                    self.check_expect(value, ft);
                }
                None => {
                    let shown = self.show(&Ty::Anon(shape.clone()));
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
            Ty::Frozen(..) => Ty::Anon(shape),
            _ => t.clone(),
        }
    }

    /// The value type of map `m` when `target` is `m[k]`: what an
    /// assignment there stores, where reading `m[k]` gives an optional.
    pub(crate) fn map_slot(&self, target: &Expr) -> Option<Ty> {
        let ExprKind::Index { base, .. } = &target.kind else {
            return None;
        };
        let (_, recorded) = self
            .expr_types
            .iter()
            .rev()
            .find(|(sp, _)| *sp == base.span)?;
        match self.inf.resolve(recorded) {
            Ty::Map(_, v) => Some(*v),
            _ => None,
        }
    }

    /// `data[0] = 72`: a byte of `Bytes` can't be set, even in a `let`;
    /// `data.write<UInt8>(0, 72)` writes one (spec 2.1, 2.13).
    pub(crate) fn check_bytes_unchanged(&mut self, target: &Expr) {
        let ExprKind::Index { base, .. } = &target.kind else {
            return;
        };
        let recorded = (self.expr_types.iter().rev()).find(|(sp, _)| *sp == base.span);
        if let Some((_, t)) = recorded
            && self.inf.resolve(t) == Ty::Prim(crate::ty::Prim::Bytes)
        {
            self.error(
                target.span,
                Code::CannotChange, "a byte of `Bytes` can't be set: write it with `b.write<UInt8>(i, x)` on a `let`, or make new bytes with `slice` and `+` (spec 2.1, 2.13)",
            );
        }
    }
}

impl Checker<'_> {
    /// `2.months`: a whole number takes only the units of a `Duration`.
    fn not_a_unit(&mut self, base: &Expr, name: &Ident) {
        let units: Vec<String> = crate::DURATION_UNITS
            .iter()
            .map(|(u, _)| format!("`{u}`"))
            .collect();
        let why = match name.name.as_str() {
            "month" | "months" | "year" | "years" => {
                " Months and years have no fixed length: count days instead."
            }
            "week" | "weeks" => " For weeks, write `(7 * n).days`.",
            _ => "",
        };
        let what = match &base.kind {
            ExprKind::Int(n) => format!("`{n}` has"),
            ExprKind::Name(id) => format!("`{}` is an `Int`, which has", id.name),
            _ => "an `Int` has".to_string(),
        };
        self.error(
            name.span,
            Code::NoField,
            format!(
                "{what} no field `{}`. The units that make a `Duration` are {}.{why}",
                name.name,
                units.join(", ")
            ),
        );
    }

    /// Whether code at `at` is in an `extend` of type `def` inside the
    /// type's own package, which may use its private fields (spec 10.1).
    pub(crate) fn extends_own(&self, def: kavach_resolver::DefId, at: kavach_ast::Span) -> bool {
        let Some(decl) = self.res.defs[def].span else {
            return false;
        };
        let package = |offset: u32| {
            let m = self.res.module_at(offset);
            self.res.modules.get(m).map(|m| m.package.clone())
        };
        self.extending == Some(def) && package(decl.start) == package(at.start)
    }

    /// A field that isn't `pub` can be used only inside the module that
    /// declares its type (spec 10.1), or an `extend` of it in its package.
    pub(crate) fn check_field_access(
        &mut self,
        def: kavach_resolver::DefId,
        f: &crate::checker::FieldInfo,
        name: &Ident,
    ) {
        let Some(decl) = self.res.defs[def].span else {
            return;
        };
        if self.res.module_at(decl.start) == self.res.module_at(name.span.start)
            || self.extends_own(def, name.span)
        {
            return;
        }
        if f.is_pub {
            if f.read_only {
                self.read_only_uses.insert(name.span.start);
            }
            return;
        }
        let module = &self.res.modules[self.res.module_at(decl.start)].name;
        self.error(
            name.span,
            Code::Private, format!(
                "the field `{}` of `{}` is private to module `{module}`: mark it `pub` there to use it here (spec 10.1)",
                f.name,
                self.def_name(def)
            ),
        );
    }

    /// A method that isn't `pub` can be called only inside its package
    /// (spec 10.1); the standard library is a package of its own. A
    /// method an interface asks for is as public as the interface.
    pub(crate) fn check_method_access(
        &mut self,
        owner: kavach_resolver::DefId,
        sig: &crate::checker::FnSig,
        name: &Ident,
    ) {
        let Some(method) = sig.def.filter(|m| self.private_methods.contains(m)) else {
            return;
        };
        let Some(decl) = self.res.defs[method].span else {
            return;
        };
        let asked = self.implements.get(&owner).is_some_and(|is| {
            is.iter().any(|i| {
                self.methods
                    .get(i)
                    .is_some_and(|ms| ms.contains_key(&name.name))
            })
        });
        let package = |offset: u32| {
            let m = &self.res.modules[self.res.module_at(offset)];
            match m.name.starts_with("std.") {
                true => "std".to_string(),
                false => m.package.clone(),
            }
        };
        let home = package(decl.start);
        if asked || home == package(name.span.start) {
            return;
        }
        let home = if home.is_empty() {
            "the program".to_string()
        } else {
            format!("package `{home}`")
        };
        self.error(
            name.span,
            Code::Private, format!(
                "the method `{}` of `{}` is private to {home}: mark it `pub` there to call it here (spec 10.1)",
                name.name,
                self.def_name(owner)
            ),
        );
    }

    /// A record with private fields can be created only in its own module;
    /// others call a `pub fn` there that makes one (spec 10.1).
    pub(crate) fn check_construct_access(
        &mut self,
        def: kavach_resolver::DefId,
        fields: &[crate::checker::FieldInfo],
        span: kavach_ast::Span,
        name: &str,
    ) {
        let Some(decl) = self.res.defs[def].span else {
            return;
        };
        let Some(private) = fields.iter().find(|f| !f.is_pub || f.read_only) else {
            return;
        };
        if self.res.module_at(decl.start) == self.res.module_at(span.start)
            || self.extends_own(def, span)
        {
            return;
        }
        let module = &self.res.modules[self.res.module_at(decl.start)].name;
        self.error(
            span,
            Code::Private, format!(
                "`{name}` has a {} field (`{}`), so only module `{module}` can create one: add a `pub fn` there that makes it (spec 10.1)",
                if private.is_pub { "`pub(read)`" } else { "private" },
                private.name
            ),
        );
    }
}

/// What to write instead of a field a standard type no longer has.
pub(crate) fn gone_field(owner: &str, field: &str) -> Option<&'static str> {
    match (owner.trim_matches('`'), field) {
        ("Model", "temperature") => Some(
            "`Model` has no `temperature`: current models take only their own, and newer API versions refuse it. Use `effort` (`Low` to `Max`) to trade quality against tokens (spec 8.4)",
        ),
        _ => None,
    }
}
