// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Before checking bodies: turn written types into checker types, and
//! collect the signature of every function, type and method.

use crate::checker::{Checker, FieldInfo, FnSig, ParamInfo, Shape, TypeInfo, VariantInfo};
use crate::ty::{Prim, Ty, builtin_name};
use kavach_ast::*;
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// A written type as a checker type. `self_ty` is what `Self` means.
    pub(crate) fn lower(&mut self, t: &TypeExpr, self_ty: Option<&Ty>) -> Ty {
        let boxed = |c: &mut Self, t: &TypeExpr| Box::new(c.lower(t, self_ty));
        match &t.kind {
            TypeKind::Named {
                path,
                args: written,
            } => {
                // `regex.Regex`, `fs.FsError`: the type is the last name.
                let named = path.segments.last().unwrap_or(&path.segments[0]);
                let Some(&def) = self.res.uses.get(&named.span.start) else {
                    return Ty::Error;
                };
                if let Some(t) = self.aliases.get(&def) {
                    return t.clone();
                }
                let kind = self.res.defs[def].kind;
                if matches!(kind, DefKind::Type) {
                    let args = self.adt_args(def, written, self_ty, t.span, false);
                    self.written_bounds.push((def, args.clone(), t.span));
                    return Ty::Adt(def, args);
                }
                // Numbers come after the types (spec 2.9).
                let nums: Vec<&TypeExpr> = (written.iter())
                    .filter(|a| matches!(a.kind, TypeKind::Num { .. }))
                    .collect();
                let args: Vec<Ty> = (written.iter())
                    .filter(|a| !matches!(a.kind, TypeKind::Num { .. }))
                    .map(|a| self.lower(a, self_ty))
                    .collect();
                let d = &self.res.defs[def];
                match d.kind {
                    DefKind::Interface | DefKind::Capability | DefKind::Agent => Ty::Adt(def, args),
                    DefKind::GenericParam if self.is_num_param(def) => {
                        self.error(t.span, format!("`{}` is a number, not a type: it goes in `<…>` with a name, as `[Float]<len: {0}>` (spec 2.9)", d.name));
                        Ty::Error
                    }
                    DefKind::GenericParam => Ty::Param(def),
                    // `Int<bits: 24>`, `Int<range: 1..=65535>` (spec 2.1).
                    DefKind::Builtin
                        if matches!(d.name.as_str(), "Int" | "UInt") && !nums.is_empty() =>
                    {
                        let name = d.name.clone();
                        self.int_type(&name, &nums, t.span)
                    }
                    DefKind::Builtin if d.name == "UInt" => self.bare_uint(t.span),
                    DefKind::Builtin if !nums.is_empty() => {
                        let name = d.name.clone();
                        // `List<max: 2>`: the item types are inferred.
                        let args = match (args.is_empty(), name.as_str()) {
                            (true, "Dict") => vec![self.fresh(), self.fresh()],
                            (true, _) => vec![self.fresh()],
                            (false, _) => args,
                        };
                        let base = builtin_type(&name, args, self_ty);
                        self.sized_type(&name, base, &nums)
                    }
                    DefKind::Builtin => {
                        self.frozen.used |= d.name == "Frozen";
                        let t = builtin_type(&d.name, args, self_ty);
                        if let Ty::Builtin("Ptr", pointee) = &t
                            && let Some(p) = pointee.first()
                        {
                            self.ptr_checks.push((p.clone(), named.span));
                        }
                        t
                    }
                    _ => Ty::Error,
                }
            }
            TypeKind::List(t) => Ty::List(boxed(self, t)),
            TypeKind::Map(k, v) => Ty::Map(boxed(self, k), boxed(self, v)),
            TypeKind::Optional(t) => Ty::Optional(boxed(self, t)),
            TypeKind::Tuple(ts) => Ty::Tuple(ts.iter().map(|t| self.lower(t, self_ty)).collect()),
            TypeKind::AnonRecord(fields) => {
                let mut fs: Vec<(String, Ty)> = Vec::new();
                for (name, ft) in fields {
                    let ty = self.lower(ft, self_ty);
                    if fs.iter().any(|(n, _)| *n == name.name) {
                        self.error(
                            name.span,
                            format!("the field `{}` is written twice", name.name),
                        );
                        continue;
                    }
                    fs.push((name.name.clone(), ty));
                }
                fs.sort_by(|a, b| a.0.cmp(&b.0));
                Ty::Anon(fs)
            }
            // A function that can fail returns a `Result` (spec 3.4).
            TypeKind::Fn {
                params,
                ret,
                errors,
                uses,
            } => {
                let r = ret.as_ref().map_or(Ty::Unit, |r| self.lower(r, self_ty));
                let r = match errors {
                    Some(e) => Ty::Result(Box::new(r), Box::new(self.lower(e, self_ty))),
                    None => r,
                };
                let limit = uses.as_ref().map(|paths| {
                    paths
                        .iter()
                        .map(|p| {
                            let names: Vec<&str> =
                                p.segments.iter().map(|s| s.name.as_str()).collect();
                            names.join(".")
                        })
                        .collect()
                });
                Ty::Fn(
                    params.iter().map(|t| self.lower(t, self_ty)).collect(),
                    Box::new(r),
                    limit,
                )
            }
            // `[Int]<max: 2>`, `{K: V}<max: 100>` (spec 2.2).
            TypeKind::WithNums(base, nums) => {
                let what = match base.kind {
                    TypeKind::Map(..) => "Dict",
                    _ => "List",
                };
                let lowered = self.lower(base, self_ty);
                let nums: Vec<&TypeExpr> = nums.iter().collect();
                for n in &nums {
                    if !matches!(n.kind, TypeKind::Num { .. }) {
                        self.error(n.span, format!("a type in `<…>` after a {} type: write the item type inside it (spec 2.2)", if what == "Dict" { "dict's" } else { "list's" }));
                    }
                }
                self.sized_type(what, lowered, &nums)
            }
            // A number alone where a type goes.
            TypeKind::Num { .. } => {
                self.error(t.span, "a number goes in `<…>` after the types (spec 2.9)");
                Ty::Error
            }
            TypeKind::Error => Ty::Error,
        }
    }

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
            errors: f.errors.as_ref().map(|t| self.lower(t, self_ty)),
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
        // Aliases first, so a signature below can use one (spec 2.14).
        for item in &file.items {
            if let ItemKind::Type(t) = &item.kind
                && let TypeBody::Alias(ty) = &t.body
                && let Some(&def) = self.decl.get(&t.name.span.start)
            {
                let lowered = self.lower(ty, None);
                self.aliases.insert(def, lowered);
            }
        }
        for item in &file.items {
            match &item.kind {
                ItemKind::Type(t) => self.collect_type(t),
                ItemKind::Literal(l) => self.collect_literal(l),
                ItemKind::Interface(i) => {
                    let Some(&def) = self.decl.get(&i.name.span.start) else {
                        continue;
                    };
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
                    let sigs = self.method_sigs(&e.methods, Some(&target));
                    self.extended_methods
                        .extend(sigs.iter().filter_map(|(_, s)| s.def));
                    self.note_private(&e.methods);
                    let owner = match &target {
                        Ty::Adt(def, _) => Some(*def),
                        _ => None,
                    };
                    let mut interfaces = Vec::new();
                    for t in &e.implements {
                        if let Some(def) = owner.filter(|_| is_display(t)) {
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
                        if f.c_library.is_some() {
                            self.check_c_signature(f, &sig);
                            let own = f.c_variadic.then_some(f.params.len());
                            self.c_fns.insert(def, own);
                        }
                        self.only_c_takes_more(f);
                        self.fns.insert(def, sig);
                    }
                }
                ItemKind::Use(_) | ItemKind::Test(_) | ItemKind::Stmt(_) => {}
            }
        }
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
            if matches!(&i.kind, kavach_ast::TypeKind::Named { path, .. }
                if path.segments.len() == 1 && path.segments[0].name == "Drop")
            {
                self.drop_types.insert(def);
                continue;
            }
            if is_display(i) {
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
                let fields = self.fields(&r.fields, &self_ty);
                if r.distinct
                    && let Some(f) = fields.first()
                {
                    self.note_distinct(def, t, &f.ty.clone());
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
                        fields: self.fields(&v.fields, &self_ty),
                        value: v.value.clone(),
                    })
                    .collect(),
            ),
        };
        if let Shape::Union(vs) = &shape {
            self.check_enum_values(t, &vs.clone());
        }
        self.types.insert(def, TypeInfo { generics, shape });
    }

    fn fields(&mut self, fields: &[Field], self_ty: &Ty) -> Vec<FieldInfo> {
        fields
            .iter()
            .map(|f| FieldInfo {
                name: f.name.name.clone(),
                ty: self.lower(&f.ty, Some(self_ty)),
                has_default: f.default.is_some(),
                secret: f.is_secret,
                is_pub: f.is_pub,
                read_only: f.is_read,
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

/// Whether `t` names the prelude's `Display` interface (spec 1.11).
fn is_display(t: &kavach_ast::TypeExpr) -> bool {
    matches!(&t.kind, kavach_ast::TypeKind::Named { path, .. }
        if path.segments.len() == 1 && path.segments[0].name == "Display")
}
