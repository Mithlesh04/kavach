// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The type arguments of a generic function's call. The interpreter runs
//! one body for every instance, so where the type matters at run time
//! (`json.decode<T>`, spec 2.12), it uses the arguments of the call that
//! is running: those the checker worked out for it (`Settled::given`),
//! written at the call (`read<Point>(…)`), or found by matching the
//! function's written types with the checker's types at the call. A
//! function value keeps its own, and a value made with type arguments
//! gives them to its methods, its fields' defaults and its invariants.
//! Native code makes one function per instance instead, so both decode,
//! and count, alike.

use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{Arg, Expr, ExprKind, FnDecl, GenericParam, ItemKind, Span, TypeExpr, TypeKind};
use kavach_checker::Ty;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `ty` with the running call's type arguments put in for its
    /// generic parameters.
    pub(crate) fn concrete(&self, ty: &Ty) -> Ty {
        let Some(generics) = self.frames.last().map(|f| &f.generics) else {
            return ty.clone();
        };
        if generics.is_empty() {
            return ty.clone();
        }
        subst(ty, generics)
    }

    /// The checker's type of the value `e` gives: a call whose
    /// `MemoryError` goes unhandled (spec 5.10) is typed with its error.
    pub(crate) fn value_ty(&self, e: &Expr) -> Option<&'a Ty> {
        match self.type_at(&e.type_key())? {
            Ty::Result(ok, _) => Some(ok),
            t => Some(t),
        }
    }

    /// The type arguments `args` of the generic record or union `def`, by
    /// its parameters: `Box<Yes>` puts `Yes` in for `Box`'s `T`.
    pub(crate) fn type_params(&self, def: DefId, args: &[Ty]) -> HashMap<DefId, Ty> {
        let decl = self.records.get(&def).or_else(|| self.unions.get(&def));
        let Some(decl) = decl else {
            return HashMap::new();
        };
        let params = decl.generics.iter();
        let ids = params.filter_map(|g| self.decl.get(&g.name.span.start).copied());
        ids.zip(args.iter().map(|a| self.concrete(a))).collect()
    }

    /// Adds to `out` the type arguments the checker worked out for the
    /// call, or the generic function used as a value, at `span`.
    pub(crate) fn types_at(&self, span: Span, out: &mut HashMap<DefId, Ty>) {
        // A function that checks or makes an `Unknown` of its type needs
        // it whole, limits included (spec 2.23).
        let whole = &self.c.unions.unknown_call_types;
        if !whole.is_empty()
            && let Some(types) = whole.get(&(span.start, span.end))
        {
            for (g, t) in types {
                out.entry(*g).or_insert_with(|| self.concrete(t));
            }
        }
        if !self.tables.given(span) {
            return;
        }
        let found = self.c.numbers.given.get(&(span.start, span.end));
        for (g, t) in found.into_iter().flatten() {
            let t = self.concrete(t);
            if !matches!(t, Ty::Param(_) | Ty::Error | Ty::Never) {
                out.entry(*g).or_insert(t);
            }
        }
    }

    /// The type arguments of the function named at `span` as a value, its
    /// type's own included (`Box.of`).
    pub(crate) fn value_types(&self, span: Span) -> Option<Rc<HashMap<DefId, Ty>>> {
        let mut types = HashMap::new();
        self.types_at(span, &mut types);
        (!types.is_empty()).then(|| Rc::new(types))
    }

    /// Runs `body` in the running function's frame with `params` known
    /// too: what a generic type's declaration says (a field's default, an
    /// `invariant`) is about the types the value is made with.
    pub(crate) fn knowing<T>(
        &mut self,
        params: HashMap<DefId, Ty>,
        body: impl FnOnce(&mut Self) -> T,
    ) -> T {
        if params.is_empty() {
            return body(self);
        }
        let outer = self.frame().generics.clone();
        self.frame().generics.extend(params);
        let result = body(self);
        self.frame().generics = outer;
        result
    }

    /// The type parameters of the record or union `v`, with the types it
    /// was made with.
    pub(crate) fn params_of(&self, v: &Value<'a>) -> HashMap<DefId, Ty> {
        match v {
            Value::Record { def, fields, .. }
            | Value::Variant {
                union: def, fields, ..
            } => (fields.args)
                .as_ref()
                .map_or_else(HashMap::new, |args| self.type_params(*def, args)),
            _ => HashMap::new(),
        }
    }

    /// Before method `f` runs on `receiver` with the type arguments `out`:
    /// those of the receiver's type, when the call doesn't show them, as
    /// one through an interface, or by `print` or `==`.
    pub(crate) fn receiver_types(
        &self,
        f: &'a FnDecl,
        receiver: &Value<'a>,
        out: &mut HashMap<DefId, Ty>,
    ) {
        if let Value::Record { def, fields, .. }
        | Value::Variant {
            union: def, fields, ..
        } = receiver
            && let Some(args) = &fields.args
        {
            self.owner_generics(f, *def, args, out);
        }
    }

    /// The type arguments of the call `e` of generic function `f`.
    pub(crate) fn type_args(&self, f: &FnDecl, e: &Expr, args: &[Arg]) -> HashMap<DefId, Ty> {
        let mut out = HashMap::new();
        // Number parameters: the checker settled them (spec 2.9).
        if let Some(nums) = self.c.numbers.calls.get(&(e.span.start, e.span.end)) {
            for (g, t) in nums {
                out.insert(*g, self.concrete(t));
            }
        }
        self.types_at(e.span, &mut out);
        let known = |g: &GenericParam| {
            (self.decl.get(&g.name.span.start)).is_some_and(|d| out.contains_key(d))
        };
        if f.generics.iter().all(known) {
            return out;
        }
        let types = &self.c.expr_types;
        if let ExprKind::Call { generics, .. } = &e.kind {
            for (g, written) in f.generics.iter().zip(generics) {
                let found = self.ty_of(written).map(|t| self.concrete(&t));
                if let (Some(&def), Some(t)) = (self.decl.get(&g.name.span.start), found) {
                    out.entry(def).or_insert(t);
                }
            }
        }
        let result = types.get(&(e.span.start, e.span.end)).map(|t| match t {
            Ty::Result(ok, _) => (**ok).clone(),
            t => t.clone(),
        });
        if let (Some(written), Some(t)) = (&f.ret, result) {
            self.bind(written, &self.concrete(&t), &mut out);
        }
        // A method's `self` has no written type and no argument.
        for (p, a) in f.params.iter().filter(|p| p.ty.is_some()).zip(args) {
            if let (Some(written), Some(t)) = (&p.ty, types.get(&a.value.type_key())) {
                self.bind(written, &self.concrete(t), &mut out);
            }
        }
        out
    }

    /// Before calling method `f` at `call`: its type arguments, written or
    /// inferred, and those of the generic type it belongs to, from the
    /// receiver's type (`Box<Shout>`'s `I` is `Shout`), for the call to
    /// run with.
    pub(crate) fn method_generics(&mut self, f: &'a FnDecl, call: &'a Expr) {
        let ExprKind::Call { callee, args, .. } = &call.kind else {
            return;
        };
        let mut out = match f.generics.is_empty() {
            true => HashMap::new(),
            false => self.type_args(f, call, args),
        };
        self.types_at(call.span, &mut out);
        if let ExprKind::Field { base, .. } = &callee.kind
            && let Some(t) = self.value_ty(base)
            && let Ty::Adt(def, ts) = self.concrete(t)
            && !ts.is_empty()
        {
            self.owner_generics(f, def, &ts, &mut out);
        } else if let ExprKind::Field { base, .. } = &callee.kind
            && let ExprKind::Name(id) = &base.kind
            && let Some(owner) = self.use_at(id.span.start)
            && let Some(Ty::Adt(def, ts)) =
                (self.type_at(&call.type_key())).map(|t| self.concrete(t))
            && def == owner
            && !ts.is_empty()
        {
            // `Mat4.identity()`: a generic type's own function, its type
            // arguments those of the value it gives.
            self.owner_generics(f, def, &ts, &mut out);
        }
        if !f.generics.is_empty() || !out.is_empty() {
            self.next_generics = Some(out);
        }
    }

    /// The parameters of generic type `def`, given `ts`, as method `f`
    /// names them: the type's own in its body, or an `extend<S> T<S>`
    /// block's (spec 2.5).
    pub(crate) fn owner_generics(
        &self,
        f: &FnDecl,
        def: DefId,
        ts: &[Ty],
        out: &mut HashMap<DefId, Ty>,
    ) {
        // The checker told them all for this call (`types_at`).
        if out.len() >= ts.len() + f.generics.len() {
            return;
        }
        let has = |items: &[kavach_ast::Item]| {
            items
                .iter()
                .any(|m| matches!(&m.kind, ItemKind::Fn(g) if std::ptr::eq(g, f)))
        };
        if let Some(t) = self.records.get(&def)
            && let kavach_ast::TypeBody::Record(r) = &t.body
            && has(&r.methods)
        {
            for (g, ty) in t.generics.iter().zip(ts) {
                if let Some(&d) = self.decl.get(&g.name.span.start) {
                    out.entry(d).or_insert_with(|| ty.clone());
                }
            }
            return;
        }
        let extend = self.c.file.items.iter().find_map(|item| match &item.kind {
            ItemKind::Extend(x) if has(&x.methods) => Some(x),
            _ => None,
        });
        if let Some(x) = extend {
            self.bind(&x.target, &Ty::Adt(def, ts.to_vec()), out);
        }
    }

    /// Matches written type `w` with `actual`, recording the generic
    /// parameters found.
    fn bind(&self, w: &TypeExpr, actual: &Ty, out: &mut HashMap<DefId, Ty>) {
        let both = |out: &mut HashMap<DefId, Ty>, ws: &[TypeExpr], ts: &[Ty]| {
            for (w, t) in ws.iter().zip(ts) {
                self.bind(w, t, out);
            }
        };
        match (&w.kind, actual) {
            // `[T]<max: 2>`: the numbers are settled by the checker.
            (TypeKind::WithNums(base, _), t) => self.bind(base, t, out),
            (TypeKind::Named { path, args }, t) => {
                let res = &self.c.resolution;
                let Some(&def) = res.uses.get(&path.segments[0].span.start) else {
                    return;
                };
                if res.defs[def].kind == DefKind::GenericParam {
                    if !matches!(t, Ty::Param(_) | Ty::Error | Ty::Never) {
                        out.entry(def).or_insert_with(|| t.clone());
                    }
                    return;
                }
                match t {
                    Ty::Adt(_, ts) | Ty::Builtin(_, ts) => both(out, args, ts),
                    Ty::List(t) | Ty::Set(t) => both(out, args, std::slice::from_ref(t)),
                    Ty::Map(k, v) => both(out, args, &[(**k).clone(), (**v).clone()]),
                    _ => {}
                }
            }
            (TypeKind::List(w), Ty::List(t)) | (TypeKind::Optional(w), Ty::Optional(t)) => {
                self.bind(w, t, out)
            }
            (TypeKind::Map(wk, wv), Ty::Map(k, v)) => {
                self.bind(wk, k, out);
                self.bind(wv, v, out);
            }
            (TypeKind::Tuple(ws), Ty::Tuple(ts)) => both(out, ws, ts),
            // `wrap(show)`: a function type's parameters, result and error.
            (
                TypeKind::Fn {
                    params,
                    ret,
                    errors,
                    ..
                },
                Ty::Fn(ps, r, _),
            ) => {
                both(out, params, ps);
                let (ok, err) = match &**r {
                    Ty::Result(ok, err) => (&**ok, Some(&**err)),
                    r => (r, None),
                };
                if let Some(w) = ret {
                    self.bind(w, ok, out);
                }
                if let (Some(w), Some(e)) = (errors, err) {
                    self.bind(w, e, out);
                }
            }
            _ => {}
        }
    }
}

/// `ty` with `generics` put in for its generic parameters.
pub(crate) fn subst(ty: &Ty, generics: &HashMap<DefId, Ty>) -> Ty {
    let all = |ts: &[Ty]| ts.iter().map(|t| subst(t, generics)).collect();
    let one = |t: &Ty| Box::new(subst(t, generics));
    match ty {
        Ty::Param(d) => generics.get(d).cloned().unwrap_or(Ty::Param(*d)),
        Ty::List(t) => Ty::List(one(t)),
        Ty::Set(t) => Ty::Set(one(t)),
        Ty::Optional(t) => Ty::Optional(one(t)),
        Ty::Range(t) => Ty::Range(one(t)),
        Ty::Map(k, v) => Ty::Map(one(k), one(v)),
        Ty::Tuple(ts) => Ty::Tuple(all(ts)),
        Ty::Fn(ps, r, u) => Ty::Fn(all(ps), one(r), u.clone()),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
        Ty::Result(ok, err) => Ty::Result(one(ok), one(err)),
        Ty::Sized(t, kind, n) => Ty::Sized(one(t), *kind, one(n)),
        Ty::Anon(fs, made) => {
            let fs = fs.iter().map(|(n, t)| (n.clone(), subst(t, generics)));
            Ty::Anon(fs.collect(), made.clone())
        }
        t => t.clone(),
    }
}
