// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Before checking bodies: collect the signature of every function, type
//! and method. Written types become checker types in `written.rs`.

use crate::checker::{Checker, FieldInfo, FnSig, ParamInfo, Shape, TypeInfo, VariantInfo};
use crate::ty::{Prim, Ty, builtin_name};
use kavach_ast::*;

impl Checker<'_> {
    pub(crate) fn sig_of(&mut self, f: &FnDecl, self_ty: Option<&Ty>) -> FnSig {
        let mut generics = Vec::new();
        for g in &f.generics {
            let Some(&def) = self.decl.get(&g.name.span.start) else {
                continue;
            };
            self.note_number_bound(g, def);
            let bounds: Vec<_> = g
                .bounds
                .iter()
                .filter_map(|b| match self.lower(b, self_ty) {
                    Ty::Adt(d, _) => Some(d),
                    _ => None,
                })
                .collect();
            self.bounds.insert(def, bounds.clone());
            generics.push((def, bounds));
        }
        // `fn f(p: Pair)` without `Pair`'s type arguments (spec 2.9).
        let written = f.params.iter().filter_map(|p| p.ty.as_ref());
        (written.chain(&f.ret).chain(&f.errors)).for_each(|t| self.bare_generics(t));
        let params = f
            .params
            .iter()
            .filter(|p| p.name.name != "self")
            .map(|p| ParamInfo {
                name: p.name.name.clone(),
                ty: p.ty.as_ref().map_or(Ty::Error, |t| self.lower(t, self_ty)),
                has_default: p.default.is_some(),
                secret: p.is_secret,
                inout: p.is_inout,
            })
            .collect();
        FnSig {
            generics,
            params,
            ret: f.ret.as_ref().map_or(Ty::Unit, |t| self.lower(t, self_ty)),
            ret_secret: f.ret_secret,
            errors: f.errors.as_ref().map(|t| self.error_type(t, self_ty)),
            uses: f
                .uses
                .iter()
                .map(|p| {
                    p.segments
                        .iter()
                        .map(|s| s.name.as_str())
                        .collect::<Vec<_>>()
                        .join(".")
                })
                .collect(),
            has_self: f.params.iter().any(|p| p.name.name == "self"),
            self_inout: f.self_inout(),
            def: self.decl.get(&f.name.span.start).copied(),
        }
    }

    /// Notes the methods among `methods` that aren't `pub` (spec 10.1).
    fn note_private(&mut self, methods: &[Item]) {
        for m in methods.iter().filter(|m| !m.is_pub) {
            if let ItemKind::Fn(f) = &m.kind
                && let Some(&def) = self.decl.get(&f.name.span.start)
            {
                self.private_methods.insert(def);
            }
        }
    }

    fn method_sigs(&mut self, methods: &[Item], self_ty: Option<&Ty>) -> Vec<(String, FnSig)> {
        methods
            .iter()
            .filter_map(|m| match &m.kind {
                ItemKind::Fn(f) => {
                    self.note_wheres(f, self_ty);
                    self.only_c_takes_more(f);
                    let sig = self.sig_of(f, self_ty);
                    self.note_loaded(f, &sig);
                    Some((f.name.name.clone(), sig))
                }
                _ => None,
            })
            .collect()
    }

    pub(crate) fn collect(&mut self, file: &File) {
        self.collect_numbers(file);
        self.note_made_records(file);
        // Aliases first, so a signature below can use one (spec 2.14).
        for item in &file.items {
            if let ItemKind::Type(t) = &item.kind
                && let TypeBody::Alias(ty) = &t.body
                && let Some(&def) = self.decl.get(&t.name.span.start)
            {
                self.unions.aliases.push(def);
                let lowered = self.lower(ty, None);
                self.unions.aliases.pop();
                self.aliases.insert(def, lowered);
            }
        }
        let mut extends = Vec::new();
        for item in &file.items {
            match &item.kind {
                ItemKind::Type(t) => self.collect_type(t),
                ItemKind::Literal(l) => self.collect_literal(l),
                ItemKind::Interface(i) => {
                    let Some(&def) = self.decl.get(&i.name.span.start) else {
                        continue;
                    };
                    for m in &i.methods {
                        if let ItemKind::Fn(f) = &m.kind {
                            self.refuse_inout_self_in_interface(f, &i.name.name);
                        }
                    }
                    let sigs = self.method_sigs(&i.methods, Some(&Ty::Param(def)));
                    self.methods.entry(def).or_default().extend(sigs);
                    let generics = i
                        .generics
                        .iter()
                        .filter_map(|g| self.decl.get(&g.name.span.start).copied())
                        .collect();
                    self.iface_generics.insert(def, generics);
                }
                ItemKind::Capability(c) => {
                    let Some(&def) = self.decl.get(&c.name.span.start) else {
                        continue;
                    };
                    if c.has_bodies() {
                        self.caps.with_bodies.insert(def);
                    }
                    let mut sigs = self.method_sigs(&c.methods, None);
                    for (_, sig) in &mut sigs {
                        sig.uses = vec![c.name.name.clone()];
                    }
                    self.methods.entry(def).or_default().extend(sigs);
                }
                ItemKind::Agent(a) => {
                    let Some(&def) = self.decl.get(&a.name.span.start) else {
                        continue;
                    };
                    self.collect_agent(def, &a.members);
                    // `bot.wait()`: until the events `start` went on with
                    // after a restart have ended (8.5, decision 0318); and
                    // `bot.pause()`, `resume()` and `stop()` (8.11).
                    let own = FnSig {
                        generics: Vec::new(),
                        params: Vec::new(),
                        ret: Ty::Unit,
                        ret_secret: false,
                        errors: None,
                        uses: Vec::new(),
                        has_self: true,
                        self_inout: false,
                        def: None,
                    };
                    for name in crate::agents::OWN_METHODS {
                        (self.methods.entry(def).or_default()).insert(name.into(), own.clone());
                    }
                    for member in &a.members {
                        if let AgentMember::On(f) = member {
                            let mut sig = self.sig_of(f, None);
                            sig.has_self = true; // handlers are called on a running agent
                            // A send can always fail: the handler's own
                            // error, a refused call, or its panic (8.8,
                            // decision 0076).
                            sig.errors = Some(Ty::Builtin("Error", Vec::new()));
                            self.methods
                                .entry(def)
                                .or_default()
                                .insert(f.name.name.clone(), sig);
                        }
                    }
                }
                ItemKind::Extend(e) => {
                    let target = self.lower(&e.target, None);
                    extends.push((target.clone(), crate::extend_names::names_of(&e.methods)));
                    let sigs = self.method_sigs(&e.methods, Some(&target));
                    self.extended_methods
                        .extend(sigs.iter().filter_map(|(_, s)| s.def));
                    self.note_private(&e.methods);
                    let owner = match &target {
                        Ty::Adt(def, _) => Some(*def),
                        _ => None,
                    };
                    self.columns_in_extend(&e.implements);
                    let mut interfaces = Vec::new();
                    for t in &e.implements {
                        if let Some(def) =
                            owner.filter(|_| self.res.builtin_named(t) == Some("Display"))
                        {
                            self.display_types.insert(def);
                        }
                        if !self.note_operator(owner, t, &target) {
                            interfaces.push(self.lower(t, None));
                        }
                    }
                    match target {
                        Ty::Adt(def, _) => {
                            self.methods.entry(def).or_default().extend(sigs);
                            for i in interfaces {
                                if let Ty::Adt(i, args) = i {
                                    self.implements.entry(def).or_default().insert(i);
                                    let key = crate::checker::impl_key_adt(def);
                                    self.impl_args.insert((key, i), args);
                                }
                            }
                        }
                        Ty::Prim(p) => {
                            let name = p.name().to_string();
                            self.ext_methods
                                .entry(name.clone())
                                .or_default()
                                .extend(sigs);
                            for i in interfaces {
                                if let Ty::Adt(i, args) = i {
                                    self.ext_implements
                                        .entry(name.clone())
                                        .or_default()
                                        .insert(i);
                                    self.impl_args.insert((name.clone(), i), args);
                                }
                            }
                        }
                        t => self.collect_collection_ext(&t, sigs, &e.methods),
                    }
                }
                ItemKind::Fn(f) => {
                    if let Some(&def) = self.decl.get(&f.name.span.start) {
                        let sig = self.sig_of(f, None);
                        if f.c_variable {
                            self.check_c_variable(f, &sig);
                            self.c_vars.insert(def);
                        } else if f.c_library.is_some() {
                            self.check_c_signature(f, &sig);
                            let own = f.c_variadic.then_some(f.params.len());
                            self.c_fns.insert(def, own);
                        }
                        self.only_c_takes_more(f);
                        // Only a method has `where` (spec 2.9).
                        self.note_wheres(f, None);
                        self.fns.insert(def, sig);
                    }
                }
                ItemKind::Use(_) | ItemKind::Test(_) | ItemKind::Stmt(_) => {}
            }
        }
        self.refuse_taken_names(file, extends);
    }

    fn collect_type(&mut self, t: &TypeDecl) {
        let Some(&def) = self.decl.get(&t.name.span.start) else {
            return;
        };
        if let TypeBody::Record(r) = &t.body
            && !r.invariants.is_empty()
        {
            self.invariant_records.insert(def);
            if r.invariants.iter().any(crate::costly_invariants::walks) {
                self.costly_invariants.insert(def);
            }
        }
        let generics: Vec<_> = t
            .generics
            .iter()
            .filter_map(|g| self.decl.get(&g.name.span.start).copied())
            .collect();
        for (g, p) in t.generics.iter().zip(&generics) {
            self.note_number_bound(g, *p);
            self.note_type_bounds(g, *p);
        }
        let self_ty = Ty::Adt(def, generics.iter().map(|g| Ty::Param(*g)).collect());
        // Register the generics first, so fields can be lowered.
        self.types.insert(
            def,
            TypeInfo {
                generics: generics.clone(),
                shape: Shape::Other,
            },
        );
        for i in &t.implements {
            // `Add`, `Comparable` and the others (spec 2.16).
            if self.note_operator(Some(def), i, &self_ty) {
                continue;
            }
            // `Drop` is built in (spec 6.1).
            if self.res.builtin_named(i) == Some("Drop") {
                self.drop_types.insert(def);
                continue;
            }
            if self.res.builtin_named(i) == Some("Display") {
                self.display_types.insert(def);
            }
            if let Ty::Adt(i, args) = self.lower(i, Some(&self_ty)) {
                self.implements.entry(def).or_default().insert(i);
                let key = crate::checker::impl_key_adt(def);
                self.impl_args.insert((key, i), args);
            }
        }
        let shape = match &t.body {
            TypeBody::Record(r) => {
                let fields = self.field_infos(&r.fields, &self_ty);
                if r.distinct
                    && let Some(f) = fields.first()
                {
                    self.note_distinct(def, t, &f.ty.clone());
                }
                if r.c_union {
                    self.c_unions.insert(def);
                }
                let sigs = self.method_sigs(&r.methods, Some(&self_ty));
                self.note_private(&r.methods);
                self.methods.entry(def).or_default().extend(sigs);
                Shape::Record(fields)
            }
            TypeBody::Alias(_) => Shape::Other,
            TypeBody::Union(variants) => Shape::Union(
                variants
                    .iter()
                    .map(|v| VariantInfo {
                        name: v.name.name.clone(),
                        def: self
                            .decl
                            .get(&v.name.span.start)
                            .copied()
                            .unwrap_or(usize::MAX),
                        fields: self.field_infos(&v.fields, &self_ty),
                        value: v.value.clone(),
                    })
                    .collect(),
            ),
        };
        if let Shape::Union(vs) = &shape {
            self.check_enum_values(t, &vs.clone());
        }
        self.check_columns(t, &shape);
        self.types.insert(def, TypeInfo { generics, shape });
    }

    pub(crate) fn field_infos(&mut self, fields: &[Field], self_ty: &Ty) -> Vec<FieldInfo> {
        fields
            .iter()
            .map(|f| FieldInfo {
                name: f.name.name.clone(),
                ty: self.lower(&f.ty, Some(self_ty)),
                has_default: f.default.is_some(),
                secret: f.is_secret,
                is_pub: f.is_pub,
                read_only: f.is_read,
                json: f.json.iter().map(|j| j.name.clone()).collect(),
            })
            .collect()
    }
}

pub(crate) fn builtin_type(name: &str, args: Vec<Ty>, self_ty: Option<&Ty>) -> Ty {
    if let Some(p) = Prim::from_name(name) {
        return Ty::Prim(p);
    }
    let mut args = args.into_iter();
    let mut next = || Box::new(args.next().unwrap_or(Ty::Error));
    match name {
        "List" => Ty::List(next()),
        "Set" => Ty::Set(next()),
        "Dict" => {
            let k = next();
            Ty::Map(k, next())
        }
        "Self" => self_ty.cloned().unwrap_or(Ty::Error),
        // `Frozen<T>`, or `Frozen<T, K>` sealed with a key (spec 2.20).
        "Frozen" => {
            let t = next();
            Ty::Frozen(t, true, args.next().map(Box::new))
        }
        other => Ty::Builtin(builtin_name(other), args.collect()),
    }
}
