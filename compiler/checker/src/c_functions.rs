// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C functions (`extern c`, spec 10.7): the types their signatures may
//! use, and the Kavach functions C may call back.

use crate::checker::{Checker, FnSig, Shape};
use crate::frozen::Callee;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, ExprKind};
use kavach_resolver::{DefId, DefKind};

impl Checker<'_> {
    /// A C function (spec 10.7) takes and gives what C passes the same
    /// way (numbers, booleans, pointers; text and callbacks going in), and
    /// has no clauses Kavach can't keep.
    pub(crate) fn check_c_signature(&mut self, f: &kavach_ast::FnDecl, sig: &FnSig) {
        // A `Ptr` to what C doesn't lay out has its own message, where the
        // `Ptr` is written (`check_pointees`): one mistake, one message.
        let pointer = |t: &Ty| matches!(t, Ty::Builtin("Ptr", _));
        for (p, info) in f.params.iter().zip(&sig.params) {
            if !self.c_param(&info.ty) && !pointer(&info.ty) {
                let shown = self.show(&info.ty);
                self.error(
                    p.name.span,
                    Code::Arguments, format!("a C function takes numbers, booleans, `Ptr`s, records of those, `String`s, `Bytes`, `Shared`s and callbacks (for now), not `{shown}` (spec 10.7)"),
                );
            }
        }
        if !self.c_result(&sig.ret) && !pointer(&sig.ret) {
            let shown = self.show(&sig.ret);
            self.error(
                f.name.span,
                Code::TypeMismatch, format!("a C function gives a number, a boolean, a `Ptr`, a record of those, a `Shared` it was given (as `Shared<T>?`) or nothing (for now), not `{shown}` (spec 10.7)"),
            );
        }
        if f.errors.is_some() || !f.uses.is_empty() || !f.generics.is_empty() {
            self.error(
                f.name.span,
                Code::Capability, "a C function has no `!`, `uses` or type parameters: C has none of them (spec 10.7)",
            );
        }
    }

    /// `const name: Ptr<T>` in `extern c` (spec 10.7): the C variable's
    /// address, so its type is a `Ptr`.
    pub(crate) fn check_c_variable(&mut self, f: &kavach_ast::FnDecl, sig: &FnSig) {
        if !matches!(sig.ret, Ty::Builtin("Ptr", _) | Ty::Error) {
            let shown = self.show(&sig.ret);
            self.error(
                f.name.span,
                Code::Check, format!("a C variable's name is its address: write a `Ptr` to its type, as in `const {}: Ptr<Int32>`, not `{shown}` (spec 10.7)", f.name.name),
            );
        }
    }

    /// `name(…)` for a C variable `name`: it is no function (spec 10.7).
    pub(crate) fn c_variable_called(&mut self, id: &kavach_ast::Ident, args: &[Arg]) -> Ty {
        self.error(
            id.span,
            Code::Check,
            format!(
                "`{}` is a C variable, not a function: `{}` is its address, a `Ptr` (spec 10.7)",
                id.name, id.name
            ),
        );
        for a in args {
            self.value(&a.value, None);
        }
        Ty::Error
    }

    /// A C variable's address is used inside `unsafe`, as C is (spec
    /// 10.7).
    pub(crate) fn c_variable_needs_unsafe(&mut self, name: &str, span: kavach_ast::Span) {
        if self.in_unsafe == 0 {
            self.error(
                span,
                Code::Unsafe, format!("`{name}` is a C variable: use it inside `unsafe {{ … }}`, in a safe function around it (spec 10.7)"),
            );
        }
    }

    /// A call of a C function, or of `open` or a function of a library
    /// loaded while running, is made inside `unsafe` (spec 10.7).
    pub(crate) fn c_needs_unsafe(&mut self, sig: &FnSig, span: kavach_ast::Span, name: &str) {
        if self.in_unsafe == 0 && sig.def.is_some_and(|d| self.c_fns.contains_key(&d)) {
            self.error(
                span,
                Code::Unsafe, format!("`{name}` is a C function: call it inside `unsafe {{ … }}`, in a safe function around it (spec 10.7)"),
            );
        }
    }

    /// A function of `extern c library` (spec 10.7): its C types are
    /// checked as any C function's, and it is called inside `unsafe`.
    pub(crate) fn note_loaded(&mut self, f: &kavach_ast::FnDecl, sig: &FnSig) {
        let Some(loaded) = f.c_loaded else {
            return;
        };
        if loaded != kavach_ast::CLoaded::Open {
            // Its `self` is the library, not one of C's parameters.
            let mut own = f.clone();
            own.params.retain(|p| p.name.name != "self");
            self.check_c_signature(&own, sig);
        }
        if let Some(&def) = self.decl.get(&f.name.span.start) {
            self.c_fns.insert(def, None);
        }
    }

    /// `...` is C's alone: a Kavach function takes a list (spec 3.1), and
    /// C needs a parameter before it (spec 10.7).
    pub(crate) fn only_c_takes_more(&mut self, f: &kavach_ast::FnDecl) {
        if f.c_variadic && f.c_library.is_none() {
            self.error(
                f.name.span,
                Code::Arguments, "only a C function takes `...`: a Kavach function takes more values in a list (spec 3.1)",
            );
        } else if f.c_variadic && f.params.is_empty() {
            self.error(
                f.name.span,
                Code::Arguments, "C needs a parameter before `...`, as in `fn printf(format: String, ...)` (spec 10.7)",
            );
        }
    }

    /// A C function's arguments checked as C takes them: callbacks, and
    /// those after its own parameters (`...`), each a number, a `Ptr` or a
    /// `String` (spec 10.7). The arguments for its own
    /// parameters, to check against its signature.
    pub(crate) fn c_arguments<'x>(&mut self, c_fn: DefId, args: &'x [Arg]) -> &'x [Arg] {
        self.check_callbacks(c_fn, args);
        let Some(&Some(own)) = self.c_fns.get(&c_fn) else {
            return args;
        };
        for a in args.iter().skip(own) {
            let t = self.value(&a.value, None);
            let t = self.inf.shallow(&t);
            let fits = match &t {
                // A number literal: an `Int` or a `Float` once settled.
                Ty::Var(v) => self.inf.kind(*v) != crate::infer::VarKind::Any,
                Ty::Builtin("Ptr", _) => true,
                Ty::Prim(Prim::String) => true,
                t => number(t) && !matches!(t, Ty::Prim(Prim::Decimal | Prim::BigInt | Prim::Bool)),
            };
            if !fits && t != Ty::Error {
                let shown = self.show(&t);
                self.error(
                    a.value.span,
                    Code::Arguments,
                    format!(
                        "C's `...` takes numbers, `Ptr`s and `String`s, not `{shown}` (spec 10.7)"
                    ),
                );
            }
        }
        &args[..own.min(args.len())]
    }

    /// Each argument C calls back (spec 10.7) is a named Kavach function
    /// that can't fail: C can't keep what a closure captures, nor take an
    /// error back.
    pub(crate) fn check_callbacks(&mut self, c_fn: DefId, args: &[Arg]) {
        let Some(sig) = self.fns.get(&c_fn).cloned() else {
            return;
        };
        let params: Vec<Ty> = sig.params.into_iter().map(|p| p.ty).collect();
        self.check_callback_args(&params, args);
    }

    /// `check_callbacks` for a C function of parameters `params`, also
    /// one called through a `Ptr` (spec 10.7).
    pub(crate) fn check_callback_args(&mut self, params: &[Ty], args: &[Arg]) {
        for (param, arg) in params.iter().zip(args) {
            if !matches!(param, Ty::Fn(..)) {
                continue;
            }
            let named = match &arg.value.kind {
                ExprKind::Name(id) => self.res.uses.get(&id.span.start).copied(),
                _ => None,
            };
            let ok = named.and_then(|d| {
                let f = self.fns.get(&d)?;
                let plain = self.res.defs[d].kind == DefKind::Fn && !self.c_fns.contains_key(&d);
                Some(plain && f.errors.is_none() && f.generics.is_empty())
            });
            if ok != Some(true) {
                self.error(
                    arg.value.span,
                    Code::CanFail, "C calls back only a named Kavach function that can't fail (no `!`): C has nowhere to keep what a lambda or closure captures (spec 10.7)",
                );
            }
        }
    }

    /// A `String` given for a `Ptr<UInt16>` parameter of a C function
    /// goes as UTF-16 text (spec 10.7): Windows' `W` functions take it.
    /// Not yet to a library loaded while running (its functions are
    /// methods, not in `fns`): that is an error of its own.
    pub(crate) fn c_utf16(
        &mut self,
        callee: Callee,
        actual: &Ty,
        want: &Ty,
        span: kavach_ast::Span,
    ) -> bool {
        let (to_c, loaded) = match callee {
            Callee::Fn(d) => (
                self.c_fns.contains_key(&d) && self.res.defs[d].kind == DefKind::Fn,
                !self.fns.contains_key(&d),
            ),
            _ => (self.c_through, false),
        };
        let units = Ty::Builtin("Ptr", vec![Ty::Prim(Prim::UInt16)]);
        let text = to_c
            && self.inf.shallow(actual) == Ty::Prim(Prim::String)
            && self.inf.shallow(want) == units;
        if text && loaded {
            self.error(span, Code::Arguments, "a function of a library loaded while running takes a `Ptr<UInt16>`, not a `String`, for now: text goes as UTF-16 only to a function of `extern c \"name\"` (spec 10.7)");
        }
        text
    }

    /// What a `Ptr` may point to (spec 6.4): a number, a `Bool`, a `Ptr`,
    /// or a record of only those, laid out as a C struct.
    /// Each `Ptr<T>` written names a type C lays out (spec 6.4).
    pub(crate) fn check_pointees(&mut self) {
        let mut told = std::collections::HashSet::new();
        for (t, span) in std::mem::take(&mut self.ptr_checks) {
            let known = !matches!(t, Ty::Param(_) | Ty::Var(_) | Ty::Error);
            if known && !self.c_pointee(&t) && told.insert(span.start) {
                let shown = self.show(&t);
                self.error(
                    span,
                    Code::Unsafe, format!("a `Ptr` points at memory C lays out: numbers, `Bool`, `Ptr`s or a record of those, or at a C function of C's types, not `{shown}` (spec 6.4)"),
                );
            }
        }
    }

    /// What C takes as an argument (spec 10.7): what it passes as it is,
    /// a record of those by value, text and `Bytes` (copied) and
    /// callbacks.
    pub(crate) fn c_param(&self, t: &Ty) -> bool {
        self.c_plain(t)
            || shared(t)
            || self.c_record(t)
            || matches!(t, Ty::Prim(Prim::String | Prim::Bytes))
            || self.c_callback(t)
    }

    /// What C gives back: what it passes as it is, a record of those, or
    /// a `Shared` it was given (`none` for a null pointer).
    fn c_result(&self, t: &Ty) -> bool {
        self.c_plain(t) || self.c_record(t) || matches!(t, Ty::Optional(s) if shared(s))
    }

    /// Nothing, a number, a boolean, or a `Ptr` to what C lays out.
    fn c_plain(&self, t: &Ty) -> bool {
        match t {
            Ty::Unit => true,
            Ty::Builtin("Ptr", args) => args.first().is_some_and(|p| self.c_pointee(p)),
            t => number(t),
        }
    }

    /// A record of C's types, which goes by value as a C `struct` does.
    fn c_record(&self, t: &Ty) -> bool {
        matches!(t, Ty::Adt(..)) && self.c_pointee(t)
    }

    /// A callback: a C function pointer, with C types only.
    fn c_callback(&self, t: &Ty) -> bool {
        match t {
            Ty::Fn(params, ret, _) => {
                params
                    .iter()
                    .all(|p| *p != Ty::Unit && (self.c_plain(p) || shared(p) || self.c_record(p)))
                    && self.c_plain(ret)
            }
            _ => false,
        }
    }

    fn c_pointee(&self, t: &Ty) -> bool {
        self.c_laid_out(t, 0)
    }

    /// `c_pointee`, `depth` records deep: a record may hold records and
    /// C unions, as a C `struct` does (spec 6.4).
    fn c_laid_out(&self, t: &Ty, depth: u32) -> bool {
        match t {
            Ty::Builtin("Ptr", _) => true,
            // A C function, called through the pointer (spec 10.7).
            Ty::Fn(params, ret, uses) => {
                uses.as_ref().is_none_or(Vec::is_empty)
                    && params.iter().all(|p| *p != Ty::Unit && self.c_param(p))
                    && self.c_result(ret)
            }
            Ty::Adt(def, args) if args.is_empty() => match self.types.get(def) {
                Some(info) => match &info.shape {
                    Shape::Record(fields) => fields.iter().all(|f| match &f.ty {
                        Ty::Adt(..) => depth < 16 && self.c_laid_out(&f.ty, depth + 1),
                        t => number(t) || matches!(t, Ty::Builtin("Ptr", _)),
                    }),
                    _ => false,
                },
                // Declared further down: the native compiler checks it.
                None => true,
            },
            t => number(t),
        }
    }
}

/// A `Shared<T>`: C's `void* user_data`, given back to a callback (spec
/// 10.7).
fn shared(t: &Ty) -> bool {
    matches!(t, Ty::Builtin("Shared", _))
}

/// A number or a `Bool`: what C passes as it is.
fn number(t: &Ty) -> bool {
    matches!(t, Ty::Prim(p) if p.is_numeric() && *p != Prim::Decimal || *p == Prim::Bool)
}

impl Checker<'_> {
    /// The one field a C union is made from (spec 10.7): `Name(field:
    /// value)`. `None`, with an error, for any other arguments.
    pub(crate) fn c_union_field(
        &mut self,
        fields: &[crate::checker::FieldInfo],
        args: &[Arg],
        span: kavach_ast::Span,
        name: &str,
    ) -> Option<crate::checker::FieldInfo> {
        let named = match args {
            [a] => a.name.as_ref(),
            _ => None,
        };
        let found = named.and_then(|n| fields.iter().find(|f| f.name == n.name));
        if found.is_none() {
            let first = fields.first().map_or("field", |f| f.name.as_str());
            self.error(
                span,
                Code::Check, format!("a C union is made from one of its fields: write `{name}({first}: …)` (spec 10.7)"),
            );
            for a in args {
                self.value(&a.value, None);
            }
        }
        found.cloned()
    }

    /// A C union isn't changed in place: its fields share their bytes, so
    /// a new one is made from one field (spec 10.7).
    pub(crate) fn c_union_changed(&mut self, span: kavach_ast::Span, what: &str) {
        self.error(
            span,
            Code::TypeMismatch, format!("`{what}` is a C union, or a field of one: it isn't changed in place or copied `with` a new field; make a new one from one field (spec 10.7)"),
        );
    }

    /// Reading a C union's field reads its bytes as that field's type, so
    /// it is done inside `unsafe` (spec 10.7).
    pub(crate) fn c_union_read(&mut self, def: DefId, field: &kavach_ast::Ident) {
        if self.c_unions.contains(&def) {
            self.c_union_fields.insert(field.span.start);
        }
        if self.c_unions.contains(&def) && self.in_unsafe == 0 {
            self.error(
                field.span,
                Code::Unsafe, format!("`{}` is a field of a C union: reading it reads the union's bytes as its type, so read it inside `unsafe {{ … }}` (spec 10.7)", field.name),
            );
        }
    }
}
