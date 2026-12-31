// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls: functions, records and variants, methods, and their arguments.

use crate::checker::{Checker, FnSig, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};
use std::collections::HashMap;

impl Checker<'_> {
    pub(crate) fn call(
        &mut self,
        e: &Expr,
        callee: &Expr,
        generics: &[TypeExpr],
        args: &[Arg],
        expected: Option<&Ty>,
    ) -> Ty {
        // `T(x)`, with `T` a type parameter with a number bound (spec 2.9).
        if let Some(t) = self.number_conversion(callee, args) {
            return t;
        }
        self.check_own_thread(callee, e.span);
        // `x < y > (z)` with `y` a value: the resolver said so, with how to
        // compare (spec 1.8); one mistake, one message.
        if let [t] = generics
            && let TypeKind::Named { path, .. } = &t.kind
            && let [y] = path.segments.as_slice()
            && let Some(&d) = self.res.uses.get(&y.span.start)
            && matches!(
                self.res.defs[d].kind,
                DefKind::Fn | DefKind::Local { .. } | DefKind::Param | DefKind::Field
            )
        {
            for a in args {
                self.value(&a.value, None);
            }
            return Ty::Error;
        }
        match &callee.kind {
            ExprKind::Name(id) => {
                if let Some(&def) = self.res.uses.get(&id.span.start) {
                    match self.res.defs[def].kind {
                        DefKind::Fn if self.c_vars.contains(&def) => {
                            return self.c_variable_called(id, args);
                        }
                        DefKind::Fn => {
                            self.check_fwidth(def, id.span);
                            let args = match self.c_fns.contains_key(&def) {
                                true => self.c_arguments(def, args),
                                false => args,
                            };
                            let sig = self.fns.get(&def).cloned();
                            let args = self.hook_key(def, sig.as_ref(), args, e.span);
                            self.check_from_bytes(id, generics, e.span);
                            if let Some(sig) = sig {
                                if self.tensor_given_a_shape(def, args) {
                                    return Ty::Error;
                                }
                                let bound = HashMap::new();
                                let given =
                                    self.apply(&sig, bound, generics, args, e.span, &id.name);
                                return self.tensor_of_lists(def, given, args);
                            }
                        }
                        DefKind::Type => {
                            if callee.span == id.span && self.means_channel(def, args, e.span) {
                                return Ty::Error;
                            }
                            if let Some(t) = self.tensor_conversion(def, generics, args, e.span) {
                                return t;
                            }
                            return self
                                .construct(def, None, args, e.span, &id.name, generics, expected);
                        }
                        DefKind::Variant { of } => {
                            self.bare_variant(id, of);
                            return self.construct(
                                of,
                                Some(def),
                                args,
                                e.span,
                                &id.name,
                                generics,
                                expected,
                            );
                        }
                        DefKind::Builtin => {
                            let name = self.res.defs[def].name.clone();
                            return self.builtin_call(&name, generics, args, e.span, expected);
                        }
                        _ => {}
                    }
                }
            }
            ExprKind::Field {
                base,
                name,
                optional: false,
            } => {
                if self.is_set_of(callee) {
                    return self.set_of(args, expected);
                }
                return self.method_call(e, base, name, generics, args);
            }
            _ => {}
        }
        let f = self.value(callee, None);
        match self.decided(&f, callee) {
            Ty::Fn(params, ret, limit) => {
                let callee_name = match &callee.kind {
                    ExprKind::Name(id) => format!("`{}`", id.name),
                    _ => "this function value".to_string(),
                };
                let fty = Ty::Fn(params.clone(), ret.clone(), limit);
                self.fn_value_in_contract(&fty, &callee_name, e.span);
                let params: Vec<_> = params
                    .into_iter()
                    .enumerate()
                    .map(|(i, t)| (format!("argument {}", i + 1), t, false))
                    .collect();
                // A function value's parameters have no names (spec 3.4):
                // one error, then the arguments checked by place.
                let unnamed: Vec<Arg>;
                let args = match args.iter().find_map(|a| a.name.as_ref()) {
                    Some(n) => {
                        self.error(n.span, Code::Arguments, format!("{callee_name} is a function value, whose parameters have no names: give its arguments by place (spec 3.4)"));
                        unnamed = (args.iter())
                            .map(|a| Arg {
                                name: None,
                                value: a.value.clone(),
                            })
                            .collect();
                        &unnamed[..]
                    }
                    None => args,
                };
                self.args(args, &params, e.span, "this function", "argument");
                if let ExprKind::Name(id) = &callee.kind {
                    let def = self.res.uses.get(&id.span.start).copied();
                    // A lambda checked only now may turn out to fail.
                    if let Some(d) = def
                        && self.deferred.contains_key(&d)
                    {
                        self.check_deferred(def);
                        if let Some(Ty::Fn(_, r, _)) =
                            self.locals.get(&d).map(|t| self.inf.resolve(t))
                        {
                            return *r;
                        }
                    }
                }
                *ret
            }
            other => {
                for a in args {
                    // `isinstance(x, Int)`: one mistake, the function.
                    if other != Ty::Error || !self.names_built_in(&a.value) {
                        self.value(&a.value, None);
                    }
                }
                if !matches!(other, Ty::Error) {
                    let shown = self.show(&other);
                    let a = match shown.starts_with(['A', 'E', 'I', 'O', 'U']) {
                        true => "an",
                        false => "a",
                    };
                    let what = match &callee.kind {
                        ExprKind::Name(id) => format!("`{}` is {a} `{shown}`", id.name),
                        _ => format!("this is {a} `{shown}`"),
                    };
                    let help = self.unknown_help(&other, callee, "fn() -> Int", "$()");
                    self.error(
                        callee.span,
                        Code::TypeMismatch,
                        format!("{what}, not a function, so it can't be called (spec 3.4){help}"),
                    );
                }
                Ty::Error
            }
        }
    }

    /// Calls a function or method with signature `sig`.
    pub(crate) fn apply(
        &mut self,
        sig: &FnSig,
        mut subst: HashMap<DefId, Ty>,
        explicit: &[TypeExpr],
        args: &[Arg],
        span: Span,
        name: &str,
    ) -> Ty {
        self.c_needs_unsafe(sig, span, name);
        // A `-> secret T` function gives a secret (spec 8.7).
        if sig.ret_secret {
            self.secret.insert((span.start, span.end));
        }
        let gdefs: Vec<DefId> = sig.generics.iter().map(|(g, _)| *g).collect();
        let numbered = gdefs.iter().any(|g| self.is_num_param(*g))
            || explicit
                .iter()
                .any(|w| matches!(w.kind, TypeKind::Num { .. }));
        if numbered {
            // Types in order, numbers by name (spec 2.9).
            let given = self.explicit_generics(&gdefs, explicit, name);
            for g in &gdefs {
                let t = match given.get(g) {
                    Some(t) => self.beside(t),
                    None => self.fresh(),
                };
                subst.insert(*g, t);
            }
            let nums = (gdefs.iter().filter(|g| self.is_num_param(**g)))
                .map(|g| (*g, subst[g].clone()))
                .collect();
            self.sizes.calls.push((span, name.to_string(), nums));
        } else {
            for (i, (g, _)) in sig.generics.iter().enumerate() {
                let t = match explicit.get(i) {
                    Some(t) => {
                        let t = self.lower(t, None);
                        self.beside(&t)
                    }
                    None => self.fresh(),
                };
                subst.insert(*g, t);
            }
        }
        // Every call with type arguments, a generic type's own included,
        // for an `Unknown` (`unknown_finds.rs`).
        if let Some(def) = sig.def.filter(|_| !subst.is_empty()) {
            let all = subst.iter().map(|(g, t)| (*g, t.clone())).collect();
            (self.unions.unknown_calls).push((self.current_fn, def, all, span));
        }
        if let Some(def) = sig.def.filter(|_| !sig.generics.is_empty()) {
            let args = sig
                .generics
                .iter()
                .filter_map(|(g, _)| Some((*g, subst.get(g)?.clone())));
            self.generic_calls
                .push((self.current_fn, def, args.collect(), span));
        }
        let params: Vec<_> = sig
            .params
            .iter()
            .map(|p| (p.name.clone(), self.inf.subst(&p.ty, &subst), p.has_default))
            .collect();
        let secret: Vec<bool> = sig.params.iter().map(|p| p.secret).collect();
        if let Some(def) = sig.def {
            self.frozen.callee = crate::frozen::Callee::Fn(def);
        }
        let before = self.errors.len();
        self.sizes.two_way = sig.params.iter().map(|p| p.inout).collect();
        let open: Vec<DefId> = (subst.iter())
            .filter(|(_, t)| self.inf.is_open(t))
            .map(|(g, _)| *g)
            .collect();
        let owner = format!("`{name}`");
        let fit = self.args_with(args, &params, &secret, span, &owner, "argument");
        let module = (sig.def.and_then(|d| self.res.defs[d].span))
            .map(|s| &self.res.modules[self.res.module_at(s.start)].name);
        if module.is_some_and(|m| m.starts_with("std.")) {
            self.note_keys(args, &params, &secret);
        }
        if !numbered {
            self.name_written_type_args(sig, &subst, explicit.len(), args, before);
        }
        self.check_inout_args(sig, args);
        if self.errors.len() == before {
            self.check_comes_back(sig, args, &subst);
        }
        // A type worked out from an argument that doesn't fit, or stands in
        // another's place, says nothing of the bounds (spec 13.6).
        for (g, bounds) in sig.generics.iter().filter(|_| fit) {
            self.check_number_bound(*g, &subst[g], span);
            self.iface_bounds(bounds, &subst[g], span);
        }
        if let Some(def) = sig.def {
            self.note_fn(def, span);
        }
        if !sig.uses.is_empty() {
            self.check_round_effect(
                &format!("`{name}`, which uses {},", sig.uses.join(", ")),
                span,
            );
        }
        if self.in_contract && !sig.uses.is_empty() {
            self.error(span, Code::Contract, format!("a contract can't call `{name}`: it uses {}, and contracts must be pure (spec 7.5)", sig.uses.join(", ")));
        }
        // An argument that doesn't fit says nothing of the types it gives.
        let ret = match fit || !self.inf.params(&sig.ret).iter().any(|g| open.contains(g)) {
            true => self.inf.subst(&sig.ret, &subst),
            false => Ty::Error,
        };
        let Some(err) = &sig.errors else {
            return ret;
        };
        let err = self.inf.subst(err, &subst);
        // `! E` with `E` a type parameter that no function given here
        // fails with: the call can't fail (spec 3.4).
        match self.inf.shallow(&err) {
            Ty::Var(_) => {
                self.inf.unify(&err, &Ty::Never);
                ret
            }
            Ty::Never => ret,
            _ => Ty::Result(Box::new(ret), Box::new(err)),
        }
    }

    /// `Rect.square(3)`, `Int(text)`, `Payments.refund(…)`, `Bot.start(…)`.
    pub(crate) fn static_call(
        &mut self,
        base: &Expr,
        name: &Ident,
        generics: &[TypeExpr],
        args: &[Arg],
        span: Span,
    ) -> Option<Ty> {
        let ExprKind::Name(id) = &base.kind else {
            return None;
        };
        let def = *self.res.uses.get(&id.span.start)?;
        if let Some(t) = self.reflect_static(def, name, args, span) {
            return Some(t);
        }
        let kind = self.res.defs[def].kind;
        let type_name = self.res.defs[def].name.clone();
        match kind {
            DefKind::Type | DefKind::Capability => {
                if let Some(Shape::Union(vs)) = self.types.get(&def).map(|t| &t.shape)
                    && let Some(v) = vs.iter().find(|v| v.name == name.name).map(|v| v.def)
                {
                    return Some(self.construct(def, Some(v), args, span, &name.name, &[], None));
                }
                let sig = self
                    .methods
                    .get(&def)
                    .and_then(|m| m.get(&name.name))
                    .cloned();
                match sig {
                    Some(sig) if !sig.has_self || kind == DefKind::Capability => {
                        self.method_calls
                            .extend(sig.def.map(|d| (name.span.start, d)));
                        self.check_method_access(def, &sig, name);
                        // A capability call needs that method (spec 8.2).
                        if kind == DefKind::Capability {
                            let key = self.res.cap_key(def);
                            self.note_cap(&format!("{key}.{}", name.name), name.span);
                        }
                        let args = match sig.def {
                            Some(d) => self.hook_key(d, Some(&sig), args, span),
                            None => args,
                        };
                        let (_, subst) = self.instance(def);
                        let own: Vec<(DefId, Ty)> =
                            subst.iter().map(|(g, t)| (*g, t.clone())).collect();
                        let before = self.errors.len();
                        let ty = self.apply(&sig, subst, generics, args, span, &name.name);
                        if self.errors.len() == before {
                            for (g, t) in &own {
                                self.check_type_bounds(*g, t, span);
                            }
                        }
                        self.types_given.push((def, own, span, None));
                        Some(ty)
                    }
                    _ => {
                        if let Some(t) = self.enum_call(def, name, args, span) {
                            return Some(t);
                        }
                        // A capital name on a union is a variant it lacks,
                        // as in a pattern (spec 2.6).
                        let variant = name.name.starts_with(char::is_uppercase)
                            && matches!(
                                self.types.get(&def).map(|t| &t.shape),
                                Some(Shape::Union(_))
                            );
                        let (code, what, why) = match variant {
                            true => (Code::UnknownName, "variant", self.res.refusal_note(def)),
                            false => {
                                let help = crate::library_names::made_with(&type_name, &name.name);
                                (Code::NoMethod, "function", help)
                            }
                        };
                        let message = format!("`{type_name}` has no {what} `{}`{why}", name.name);
                        self.error(name.span, code, message);
                        for a in args {
                            self.value(&a.value, None);
                        }
                        Some(Ty::Error)
                    }
                }
            }
            DefKind::Agent if name.name == "start" => Some(self.agent_start(def, args, span)),
            DefKind::Import => match self.std_call(def, &name.name, generics, args, span) {
                None => self.no_library_function(def, &name.name, span),
                known => known,
            },
            DefKind::Builtin if type_name == "List" && name.name == "filled" => {
                Some(self.list_filled(generics, args, span))
            }
            // `List.capacity(n)`, `Map.capacity(n)`, `Set.capacity(n)`, at
            // most `n` entries, maybe with the first ones (spec 2.2). With
            // none, the types come from where the value goes, as `{:}`.
            DefKind::Builtin
                if matches!(type_name.as_str(), "Dict" | "Set" | "List" | "Ring")
                    && name.name == "capacity" =>
            {
                self.check_known_capacity(&type_name, args);
                let (made, first) = match type_name.as_str() {
                    "Dict" => {
                        let (k, v) = (Box::new(self.fresh()), Box::new(self.fresh()));
                        (Ty::Map(k.clone(), v.clone()), Ty::Map(k, v))
                    }
                    "Set" => {
                        let t = Box::new(self.fresh());
                        (Ty::Set(t.clone()), Ty::List(t))
                    }
                    "Ring" => {
                        let t = self.fresh();
                        (Ty::Builtin("Ring", vec![t.clone()]), Ty::List(Box::new(t)))
                    }
                    _ => {
                        let t = Box::new(self.fresh());
                        (Ty::List(t.clone()), Ty::List(t))
                    }
                };
                let params = [
                    ("n".to_string(), Ty::Prim(Prim::Int), false),
                    ("first".to_string(), first, true),
                ];
                self.args(args, &params, span, "`capacity`", "argument");
                Some(made)
            }
            // `TextBuilder.capacity(n)`: room for `n` bytes (spec 2.18).
            DefKind::Builtin if type_name == "TextBuilder" && name.name == "capacity" => {
                let params = [("n".to_string(), Ty::Prim(Prim::Int), false)];
                self.args(args, &params, span, "`capacity`", "argument");
                Some(Ty::Builtin("TextBuilder", Vec::new()))
            }
            DefKind::Builtin if type_name == "Bytes" && name.name == "of" => {
                Some(self.bytes_of(generics, args, span))
            }
            DefKind::Builtin if type_name == "Bytes" && name.name == "of_list" => {
                Some(self.bytes_of_list(generics, args, span))
            }
            DefKind::Builtin if type_name == "Float" && name.name == "from_bits" => {
                Some(self.float_from_bits(args, span))
            }
            // A raw address, such as C's `(void *) -1` (spec 6.4), or a
            // register's, `Ptr.at(address)` (6.5).
            DefKind::Builtin if type_name == "Ptr" && matches!(&*name.name, "from_int" | "at") => {
                let what = format!("`Ptr.{}`", name.name);
                if self.in_unsafe == 0 {
                    self.error(
                        span,
                        Code::Unsafe,
                        format!(
                            "{what} makes a raw address: use it inside `unsafe {{ … }}` (spec 6.4)"
                        ),
                    );
                }
                let params = [("n".to_string(), Ty::Prim(Prim::Int), false)];
                self.args(args, &params, span, &what, "argument");
                Some(Ty::Builtin("Ptr", vec![self.fresh()]))
            }
            DefKind::Builtin => {
                Prim::from_name(&type_name)?;
                if name.name == "parse" {
                    self.error(name.span, Code::NotKavach, format!(
                        "`{type_name}.parse` is gone: write `{type_name}(text)`, which can fail the same way (spec 2.1)"
                    ));
                } else {
                    let message = format!("`{type_name}` has no function `{}`", name.name);
                    self.error(name.span, Code::NoMethod, message);
                }
                for a in args {
                    self.value(&a.value, None);
                }
                Some(Ty::Error)
            }
            _ => None,
        }
    }
}
