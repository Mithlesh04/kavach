// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Generic functions (spec 2.9), compiled once per set of type arguments
//! (monomorphization): `first([3, 4])` and `first(["a"])` call two
//! functions, one for `Int` and one for `String`. Each copy is as fast as
//! a function written for that type.

use crate::lower::{Lowered, Lowerer, Owner};
use kavach_ast::{self as ast, TypeKind};
use kavach_kir::ir::{self, ExprKind as K, FuncId, Shape, Type};
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

impl<'a> Lowerer<'a> {
    /// The call `e` of generic function `def`, whose result has type `ty`.
    pub(crate) fn generic_call(
        &mut self,
        def: DefId,
        e: &'a ast::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let span = e.span;
        let f = self.generic_fns[&def];
        let (args, key) = crate::lower_hooks::split_key(f, args);
        let wholes = self.call_wholes(f, args, e, None);
        // The type arguments written at the call (`read<Point>(…)`), then
        // the ones the argument and result types show.
        let mut subst = HashMap::new();
        if let ast::ExprKind::Call { generics, .. } = &e.kind {
            for (g, written) in f.generics.iter().zip(generics) {
                if matches!(written.kind, TypeKind::Num { .. }) {
                    continue;
                }
                if let Some(&p) = self.decl.get(&g.name.span.start) {
                    subst.insert(p, self.written_type(written)?);
                }
            }
        }
        self.call_numbers(span, &mut subst)?;
        // What the given arguments and the result show, for the defaults.
        let mut known = subst.clone();
        for (i, p) in f.params.iter().filter(|p| p.ty.is_some()).enumerate() {
            let given = (args.iter())
                .find(|a| a.name.as_ref().is_some_and(|n| n.name == p.name.name))
                .or_else(|| args.get(i).filter(|a| a.name.is_none()));
            if let (Some(a), Some(written)) = (given, &p.ty)
                && let Ok(t) = self.ty_of(&a.value)
            {
                self.infer_args(written, t, &mut known);
            }
        }
        if let Some(ret) = &f.ret {
            self.infer_args(ret, ty, &mut known);
        }
        let values = self.argument_values(f, args, span, &known)?;
        let params = f.params.iter().filter_map(|p| p.ty.as_ref());
        for (value, written) in values.iter().zip(params.clone()) {
            self.infer_args(written, value.ty, &mut subst);
        }
        if let Some(ret) = &f.ret {
            self.infer_args(ret, ty, &mut subst);
        }
        let mut type_args = Vec::new();
        let mut stand_ins = Vec::new();
        for g in &f.generics {
            let p = self.decl.get(&g.name.span.start).copied();
            match p.and_then(|p| subst.get(&p)) {
                Some(t) => type_args.push(*t),
                // `! E` where no function given here can fail (spec 3.4):
                // the error is never made, so any type stands in for it,
                // and code that uses one never runs.
                None if p.is_some() && self.names_an_error(f, &g.name.name) => {
                    subst.insert(p.expect("checked above"), Type::I64);
                    type_args.push(Type::I64);
                    stand_ins.extend(p);
                }
                None => return Err(self.unsupported("this generic call", span)),
            }
        }
        // The parameter types of this instance, to convert the arguments.
        let outer = std::mem::replace(&mut self.subst, subst.clone());
        let wants = params
            .map(|t| self.written_type(t))
            .collect::<Lowered<Vec<_>>>();
        self.subst = outer;
        let mut values = values
            .into_iter()
            .zip(wants?)
            .map(|(v, want)| self.coerce(v, want))
            .collect::<Lowered<Vec<_>>>()?;
        values.extend(self.site_arg(f, span, key, line)?);
        let params: Vec<DefId> = (f.generics.iter())
            .filter_map(|g| self.decl.get(&g.name.span.start).copied())
            .collect();
        type_args.extend(self.whole_key(&params, &wholes));
        let types = self.call_types(span);
        let fid = self.typed_instance(def, f, type_args, subst, None, types);
        if !wholes.is_empty() {
            self.fn_wholes.insert(fid, wholes);
        }
        if !stand_ins.is_empty() {
            self.fn_stand_ins.insert(fid, stand_ins);
        }
        let call = ir::Expr {
            kind: K::Call(fid, values),
            ty,
            line,
        };
        let call = self.write_back(fid, call, args, 0, ty)?;
        // An instance that can't fail here still returns an error.
        if f.errors.is_some() && !self.can_fail(e) {
            // Its error is the stand-in above.
            let err = self.held_error(Type::I64);
            return self.never_fails(f, call, err, ty);
        }
        Ok(call)
    }

    /// Whether type parameter `name` of `f` is an error type: in its
    /// `! E`, or in a function type's among its parameters. Left unknown
    /// by the arguments, it is in no other place.
    fn names_an_error(&self, f: &ast::FnDecl, name: &str) -> bool {
        let after_bang = |text: &str| {
            text.split('!').skip(1).any(|e| {
                e.split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|w| w == name)
            })
        };
        f.errors
            .as_ref()
            .is_some_and(|t| self.text(t.span).trim() == name)
            || f.params
                .iter()
                .filter_map(|p| p.ty.as_ref())
                .any(|t| after_bang(self.text(t.span)))
    }

    /// Generic function `def` used as a value of function type `ty`
    /// (`const f = first`): the copy for the types `ty` shows.
    pub(crate) fn generic_fn_value(
        &mut self,
        def: DefId,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        self.generic_value(def, self.generic_fns[&def], None, ty, span)
    }

    /// Generic function `f`, `def`'s or a function of type `def` (its
    /// `owner`), used as a value of function type `ty`.
    pub(crate) fn generic_value(
        &mut self,
        def: DefId,
        f: &'a ast::FnDecl,
        owner: Option<Owner>,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::Func(params, ret, _)) = self.shapes.shape(ty).cloned() else {
            return Err(self.unsupported("generic functions as values", span));
        };
        let mut subst = HashMap::new();
        let written = f.params.iter().filter_map(|p| p.ty.as_ref());
        for (w, t) in written.zip(params) {
            self.infer_args(w, t, &mut subst);
        }
        if let Some(r) = &f.ret {
            self.infer_args(r, ret, &mut subst);
        }
        let mut params = match owner {
            Some(_) => self.type_generics(def),
            None => Vec::new(),
        };
        params.extend((f.generics.iter()).filter_map(|g| self.decl.get(&g.name.span.start)));
        let mut type_args = Vec::new();
        for p in params {
            match subst.get(&p) {
                Some(t) => type_args.push(*t),
                None => return Err(self.unsupported("generic functions as values", span)),
            }
        }
        let fid = self.instance(def, f, type_args, subst, owner);
        self.function_value(fid, ty, span)
    }

    /// The generic parameters of a record or union declared in this file.
    pub(crate) fn type_generics(&self, def: DefId) -> Vec<DefId> {
        let span = self.c.resolution.defs[def].span;
        self.c
            .file
            .items
            .iter()
            .find_map(|item| match &item.kind {
                ast::ItemKind::Type(t) if Some(t.name.span) == span => Some(t),
                _ => None,
            })
            .map(|t| {
                t.generics
                    .iter()
                    .filter_map(|g| self.decl.get(&g.name.span.start).copied())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A method `f` of generic type `owner`, called on `receiver` (or
    /// through the type, without one).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn generic_method_call(
        &mut self,
        owner: DefId,
        f: &'a ast::FnDecl,
        receiver: Option<ir::Expr>,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        call: &'a ast::Expr,
    ) -> Lowered<ir::Expr> {
        let span = call.span;
        let (args, key) = crate::lower_hooks::split_key(f, args);
        let wholes = self.call_wholes(f, args, call, Some(owner));
        let type_params = self.type_generics(owner);
        let mut subst = HashMap::new();
        if let Some(r) = &receiver {
            let args_of = self.shapes.args_of(r.ty).unwrap_or_default().to_vec();
            subst.extend(type_params.iter().copied().zip(args_of));
        }
        // The method's own type arguments written at the call (`get<Row>()`).
        if let ast::ExprKind::Call { generics, .. } = &call.kind {
            for (g, written) in f.generics.iter().zip(generics) {
                if matches!(written.kind, TypeKind::Num { .. }) {
                    continue;
                }
                if let Some(&p) = self.decl.get(&g.name.span.start) {
                    subst.insert(p, self.written_type(written)?);
                }
            }
        }
        self.call_numbers(span, &mut subst)?;
        let values = self.argument_values(f, args, span, &subst)?;
        let params = f.params.iter().filter_map(|p| p.ty.as_ref());
        for (value, written) in values.iter().zip(params.clone()) {
            self.infer_args(written, value.ty, &mut subst);
        }
        if let Some(ret) = &f.ret {
            self.infer_args(ret, ty, &mut subst);
        }
        let own = f
            .generics
            .iter()
            .filter_map(|g| self.decl.get(&g.name.span.start).copied());
        let mut type_args = Vec::new();
        let all_params: Vec<DefId> = type_params.iter().copied().chain(own).collect();
        for g in &all_params {
            match subst.get(g) {
                Some(t) => type_args.push(*t),
                None => return Err(self.unsupported("this generic method call", span)),
            }
        }
        type_args.extend(self.whole_key(&all_params, &wholes));
        let outer = std::mem::replace(&mut self.subst, subst.clone());
        let wants = params
            .map(|t| self.written_type(t))
            .collect::<Lowered<Vec<_>>>();
        self.subst = outer;
        let receiver_given = receiver.is_some();
        let mut all: Vec<ir::Expr> = receiver.into_iter().collect();
        for (v, want) in values.into_iter().zip(wants?) {
            all.push(self.coerce(v, want)?);
        }
        let types = self.call_types(span);
        all.extend(self.site_arg(f, span, key, line)?);
        let fid = self.typed_instance(owner, f, type_args, subst, Some(Owner::Adt(owner)), types);
        if !wholes.is_empty() {
            self.fn_wholes.insert(fid, wholes);
        }
        let call = ir::Expr {
            kind: K::Call(fid, all),
            ty,
            line,
        };
        // The receiver, when there is one, comes before the arguments.
        let offset = usize::from(receiver_given);
        self.write_back(fid, call, args, offset, ty)
    }

    /// Method `name` of generic type `def`, made for the type arguments of
    /// `concrete`, for an interface value's box (`lower_iface.rs`). `None`
    /// when the method has type parameters of its own.
    pub(crate) fn generic_method_for(
        &mut self,
        def: DefId,
        concrete: Type,
        name: &str,
    ) -> Option<FuncId> {
        let f = self
            .generic_methods
            .get(&(def, name.to_string()))
            .copied()?;
        if !f.generics.is_empty() {
            return None;
        }
        let params = self.type_generics(def);
        let args = self.shapes.args_of(concrete)?.to_vec();
        if params.len() != args.len() {
            return None;
        }
        let subst = params.iter().copied().zip(args.iter().copied()).collect();
        let owner = Some(Owner::Adt(def));
        Some(self.instance(def, f, args, subst, owner))
    }

    /// The function for `def` with these type arguments, made on first use.
    pub(crate) fn instance(
        &mut self,
        def: DefId,
        f: &'a ast::FnDecl,
        type_args: Vec<Type>,
        subst: HashMap<DefId, Type>,
        owner: Option<Owner>,
    ) -> FuncId {
        self.typed_instance(def, f, type_args, subst, owner, None)
    }

    /// `instance`, a copy of its own for `types`, the whole types of its
    /// type parameters, when they decide what goes into an `Unknown`
    /// (`lower_unknown.rs`).
    pub(crate) fn typed_instance(
        &mut self,
        def: DefId,
        f: &'a ast::FnDecl,
        type_args: Vec<Type>,
        subst: HashMap<DefId, Type>,
        owner: Option<Owner>,
        types: Option<Vec<(DefId, kavach_checker::Ty)>>,
    ) -> FuncId {
        let text = types.as_ref().map(|t| format!("{t:?}")).unwrap_or_default();
        let key = (def, f.name.name.clone(), type_args, text);
        if let Some(fid) = self.instances.get(&key) {
            return *fid;
        }
        let fid = self.fns.len() as FuncId;
        self.fns.push((Some(f), owner));
        self.fn_subst.insert(fid, subst);
        if let Some(types) = types {
            self.fn_types.insert(fid, types.into_iter().collect());
        }
        self.instances.insert(key, fid);
        fid
    }

    /// Matches written type `written` against actual type `ty`, recording
    /// what each generic parameter stands for.
    pub(crate) fn infer_args(
        &self,
        written: &ast::TypeExpr,
        ty: Type,
        out: &mut HashMap<DefId, Type>,
    ) {
        let shape = self.shapes.shape(ty).cloned();
        // `[T]<max: 2>`: the numbers come from the checker (spec 2.9).
        if let TypeKind::WithNums(base, _) = &written.kind {
            return self.infer_args(base, ty, out);
        }
        match (&written.kind, shape) {
            (TypeKind::Named { path, args }, shape) => {
                let first = &path.segments[0];
                let Some(&d) = self.c.resolution.uses.get(&first.span.start) else {
                    return;
                };
                let inner: Vec<Type> = match (self.c.resolution.defs[d].kind, shape) {
                    (DefKind::GenericParam, _) => {
                        out.entry(d).or_insert(ty);
                        return;
                    }
                    // A frozen value is its value, whatever that is; a
                    // sealed one a record of value and key (spec 2.20).
                    (DefKind::Builtin, _) if first.name == "Frozen" && args.len() == 1 => vec![ty],
                    (DefKind::Builtin, Some(Shape::Record { fields, .. })) => {
                        fields.iter().map(|f| f.ty).collect()
                    }
                    (
                        DefKind::Builtin,
                        Some(
                            Shape::List(t)
                            | Shape::Shared(t)
                            | Shape::Task(t)
                            | Shape::Channel(t)
                            | Shape::Reader(t),
                        ),
                    ) => vec![t],
                    (DefKind::Builtin, Some(Shape::Map(k, v))) => vec![k, v],
                    (DefKind::Builtin, Some(Shape::Set(t))) => vec![t],
                    (DefKind::Type, _) | (DefKind::Interface, Some(Shape::Iface { .. })) => {
                        self.shapes.args_of(ty).unwrap_or_default().to_vec()
                    }
                    _ => return,
                };
                for (a, t) in args.iter().zip(inner) {
                    self.infer_args(a, t, out);
                }
            }
            (TypeKind::List(item), Some(Shape::List(t))) => self.infer_args(item, t, out),
            (TypeKind::Optional(inner), Some(Shape::Optional(t))) => self.infer_args(inner, t, out),
            // A `T` passed where `T?` is expected.
            (TypeKind::Optional(inner), _) => self.infer_args(inner, ty, out),
            (TypeKind::Map(k, v), Some(Shape::Map(kt, vt))) => {
                self.infer_args(k, kt, out);
                self.infer_args(v, vt, out);
            }
            (
                TypeKind::Fn {
                    params,
                    ret,
                    errors,
                    ..
                },
                Some(Shape::Func(ps, r, err)),
            ) => {
                for (a, t) in params.iter().zip(ps) {
                    self.infer_args(a, t, out);
                }
                if let (Some(e), Some(t)) = (errors, err) {
                    self.infer_args(e, t, out);
                }
                if let Some(ret) = ret {
                    self.infer_args(ret, r, out);
                }
            }
            (TypeKind::Tuple(items), Some(Shape::Tuple(ts))) => {
                for (a, t) in items.iter().zip(ts) {
                    self.infer_args(a, t, out);
                }
            }
            (TypeKind::AnonRecord(written), Some(Shape::Record { fields, .. })) => {
                for (name, a, _) in written {
                    if let Some(f) = fields.iter().find(|f| f.name == name.name) {
                        self.infer_args(a, f.ty, out);
                    }
                }
            }
            _ => {}
        }
    }
}
