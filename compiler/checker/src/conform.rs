// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A type that says it implements an interface (spec 2.8) or a capability
//! (8.2) keeps the promise: it has each of its methods, taking as many values,
//! with the same `inout` parameters (3.9), failing exactly when the
//! interface's method can fail (chapter 5), and with the same types once
//! `Self` and the interface's type arguments are put in.

use crate::checker::{Checker, FnSig};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefKind;
use std::collections::HashMap;

impl Checker<'_> {
    pub(crate) fn check_conformance(&mut self, file: &File) {
        for item in &file.items {
            match &item.kind {
                ItemKind::Type(t) => {
                    let own = self.decl.get(&t.name.span.start).copied();
                    let methods = own.and_then(|d| self.methods.get(&d)).cloned();
                    let self_ty = own.map(|d| {
                        let generics = self.types.get(&d).map(|t| t.generics.clone());
                        let args = generics.unwrap_or_default().into_iter().map(Ty::Param);
                        Ty::Adt(d, args.collect())
                    });
                    self.conforms(&t.name.name, self_ty, methods, &t.implements);
                }
                ItemKind::Extend(e) if !e.implements.is_empty() => {
                    let TypeKind::Named { path, .. } = &e.target.kind else {
                        continue;
                    };
                    let Some(last) = path.segments.last() else {
                        continue;
                    };
                    let methods =
                        match (crate::ty::Prim::from_name(&last.name), self.def_named(last)) {
                            (Some(p), _) => self.ext_methods.get(p.name()).cloned(),
                            (None, Some(d)) => self.methods.get(&d).cloned(),
                            (None, None) => None,
                        };
                    let self_ty = self.lower(&e.target, None);
                    self.conforms(&last.name, Some(self_ty), methods, &e.implements);
                }
                _ => {}
            }
        }
    }

    /// The definition `id` names, if it names one.
    fn def_named(&self, id: &Ident) -> Option<kavach_resolver::DefId> {
        self.res.uses.get(&id.span.start).copied()
    }

    /// `type Guard: Drop` has `fn drop(self)` (spec 6.1), and a `Display`
    /// type `fn display(self) -> String` (1.11).
    fn keeps_built_in(&mut self, name: &str, methods: &HashMap<String, FnSig>, i: &TypeExpr) {
        let iface = self.res.builtin_named(i);
        let (method, ret, want) = match iface {
            Some("Drop") => ("drop", Ty::Unit, "fn drop(self)"),
            Some("Display") => (
                "display",
                Ty::Prim(Prim::String),
                "fn display(self) -> String",
            ),
            _ => return,
        };
        let iface = iface.unwrap_or_default();
        let message = match methods.get(method) {
            None => {
                format!(
                    "`{name}` says it implements `{}`, so it needs the method `{want}`",
                    iface
                )
            }
            Some(sig)
                if !sig.has_self
                    || sig.self_inout
                    || !sig.params.is_empty()
                    || sig.errors.is_some()
                    || self.inf.resolve(&sig.ret) != ret =>
            {
                format!("`{name}.{method}` must be `{want}` for `{}`", iface)
            }
            Some(_) => return,
        };
        self.error(i.span, Code::TypeMismatch, message);
    }

    /// Checks type `name`, which is `self_ty` and has `methods`, against
    /// each interface in `implements`.
    fn conforms(
        &mut self,
        name: &str,
        self_ty: Option<Ty>,
        methods: Option<HashMap<String, FnSig>>,
        implements: &[TypeExpr],
    ) {
        let methods = methods.unwrap_or_default();
        for i in implements {
            let TypeKind::Named { path, .. } = &i.kind else {
                continue;
            };
            self.keeps_built_in(name, &methods, i);
            let Some(iface) = path.segments.last().and_then(|id| self.def_named(id)) else {
                continue;
            };
            if self.res.defs[iface].kind == DefKind::Type {
                // `type Dog: Animal` where `Animal` is a record: no
                // inheritance (decision 0029).
                let parent = self.res.defs[iface].name.clone();
                let field = parent.to_lowercase();
                self.error(
                    i.span,
                    Code::NotKavach, format!("`{name}` can't extend `{parent}`: `{parent}` is a type, not an interface, and Kavach has no inheritance (decision 0029). Give `{name}` a field `{field}: {parent}`, or make `{parent}` an interface"),
                );
                continue;
            }
            let kind = self.res.defs[iface].kind;
            if !matches!(kind, DefKind::Interface | DefKind::Capability) {
                continue;
            }
            let iface_name = self.res.defs[iface].name.clone();
            // What the interface's types mean for this type: `Self` is
            // `self_ty`, and its generics are the written arguments.
            let shown = self.lower(i, self_ty.as_ref());
            let mut subst = match &shown {
                Ty::Adt(_, args) => self.subst_of(iface, args),
                _ => HashMap::new(),
            };
            subst.insert(iface, self_ty.clone().unwrap_or(Ty::Error));
            let iface_shown = self.show(&shown);
            let mut wanted: Vec<(String, FnSig)> = self
                .methods
                .get(&iface)
                .map(|m| m.iter().map(|(n, s)| (n.clone(), s.clone())).collect())
                .unwrap_or_default();
            wanted.sort_by(|a, b| a.0.cmp(&b.0));
            for (method, want) in wanted {
                let what = format!("`{name}.{method}`");
                let Some(have) = methods.get(&method) else {
                    // A test's fake of some methods: a call of another
                    // panics (decision 0317).
                    if kavach_ast::is_method_fake(name) {
                        continue;
                    }
                    self.error(
                        i.span,
                        Code::TypeMismatch, format!("`{name}` says it implements `{iface_name}`, so it needs the method `{method}`"),
                    );
                    continue;
                };
                // Its `uses`, once capabilities are known (decision 0147).
                // A capability's implementation has its own (spec 8.2).
                if let (DefKind::Interface, Some(m), Some(w)) = (kind, have.def, want.def) {
                    self.note_implements(crate::cap_parts::Implements {
                        method: m,
                        shown: format!("{name}.{method}"),
                        wanted: w,
                        wanted_shown: format!("{iface_name}.{method}"),
                        span: i.span,
                    });
                }
                if have.params.len() != want.params.len() {
                    self.error(
                        i.span,
                        Code::Arguments, format!(
                            "{what} takes {}, and `{iface_name}.{method}` takes {}: they must match",
                            counted(have.params.len(), "value"),
                            counted(want.params.len(), "value")
                        ),
                    );
                    continue;
                }
                // An interface's method takes `self`, never `inout self` (2.5).
                if have.self_inout && !want.self_inout {
                    let at = (have.def).and_then(|d| self.res.defs[d].span);
                    let message = format!(
                        "{what} takes `inout self`, so it can't be `{iface_name}.{method}`, which takes `self` (spec 2.5)"
                    );
                    self.error(at.unwrap_or(i.span), Code::CannotChange, message);
                }
                for (h, w) in have.params.iter().zip(&want.params) {
                    if h.inout != w.inout {
                        let (is, not) = if w.inout { ("", "not ") } else { ("not ", "") };
                        // On the method, as `same_types` reports its own.
                        let at = (have.def).and_then(|d| self.res.defs[d].span);
                        self.error(
                            at.unwrap_or(i.span),
                            Code::CannotChange, format!(
                                "`{}` of {what} is {not}`inout`, and in `{iface_name}.{method}` it is {is}`inout`: they must match",
                                h.name
                            ),
                        );
                    }
                }
                let theirs = format!("`{iface_shown}.{method}`");
                self.same_types(i.span, &what, &theirs, have, &want, subst.clone());
                // A capability's call can always be refused, so its method can
                // fail even when this implementation never does (spec 8.2).
                let never = kind == DefKind::Capability && have.errors.is_none();
                if !never && have.errors.is_some() != want.errors.is_some() {
                    let (can, cant) = if want.errors.is_some() {
                        ("can't", "can")
                    } else {
                        ("can", "can't")
                    };
                    self.error(
                        i.span,
                        Code::CanFail,
                        format!(
                            "{what} {can} fail, and `{iface_name}.{method}` {cant}: they must match"
                        ),
                    );
                }
            }
        }
    }

    /// Reports each type of `have` that isn't the type of `want`, read
    /// with `subst`. A method's own generics are matched by position.
    fn same_types(
        &mut self,
        span: kavach_ast::Span,
        what: &str,
        theirs: &str,
        have: &FnSig,
        want: &FnSig,
        mut subst: HashMap<kavach_resolver::DefId, Ty>,
    ) {
        if have.generics.len() != want.generics.len() {
            self.error(
                span,
                Code::Arguments,
                format!(
                    "{what} has {}, and {theirs} has {}: they must match",
                    counted(have.generics.len(), "type parameter"),
                    counted(want.generics.len(), "type parameter")
                ),
            );
            return;
        }
        // On the method itself, so each wrong method gets its own message.
        let span = (have.def)
            .and_then(|d| self.res.defs[d].span)
            .unwrap_or(span);
        let mut own = HashMap::new();
        for ((h, _), (w, _)) in have.generics.iter().zip(&want.generics) {
            own.insert(*h, Ty::Param(*w));
            subst.entry(*w).or_insert(Ty::Param(*w));
        }
        // Both say `-> secret` or neither (spec 8.7).
        if have.ret_secret != want.ret_secret {
            let (yes, no) = match have.ret_secret {
                true => (what, theirs),
                false => (theirs, what),
            };
            self.error(
                span,
                Code::Check, format!("{yes} returns a secret (`-> secret …`) and {no} doesn't: they must agree (spec 8.7)"),
            );
        }
        let mut pairs: Vec<(Code, String, String, &Ty, &Ty)> = Vec::new();
        for (h, w) in have.params.iter().zip(&want.params) {
            // A secret given through the interface stays one (spec 8.7).
            if w.secret && !h.secret {
                let name = &h.name;
                self.error(
                    span,
                    Code::Secret,
                    format!("`{name}` of {what} isn't `secret`, and in {theirs} it is: write `secret {name}` (spec 8.7)"),
                );
            }
            // What comes back through the interface isn't known as one.
            if h.inout && h.secret && !w.secret {
                let name = &h.name;
                self.error(
                    span,
                    Code::Secret,
                    format!("`{name}` of {what} is `inout secret`, and in {theirs} it isn't `secret`: they must match (spec 8.7)"),
                );
            }
            let mine = format!("`{}` of {what} is", h.name);
            pairs.push((
                Code::Check,
                mine,
                format!("in {theirs} it is"),
                &h.ty,
                &w.ty,
            ));
        }
        let gives = (format!("{what} gives"), format!("{theirs} gives"));
        pairs.push((Code::TypeMismatch, gives.0, gives.1, &have.ret, &want.ret));
        if let (Some(h), Some(w)) = (&have.errors, &want.errors) {
            let fails = (format!("{what} fails with"), format!("{theirs} with"));
            pairs.push((Code::CanFail, fails.0, fails.1, h, w));
        }
        for (code, mine, them, h, w) in pairs {
            let (h, w) = (self.inf.subst(h, &own), self.inf.subst(w, &subst));
            let (h, w) = (self.inf.resolve(&h), self.inf.resolve(&w));
            if h == w || unknown(&h) || unknown(&w) {
                continue;
            }
            let (hs, ws) = (self.show(&h), self.show(&w));
            self.error(
                span,
                code,
                format!("{mine} `{hs}`, and {them} `{ws}`: they must match"),
            );
        }
    }
}

/// Whether `ty` holds a type the checker couldn't work out, so comparing it
/// would only repeat an earlier error.
fn unknown(ty: &Ty) -> bool {
    match ty {
        Ty::Error | Ty::Var(_) => true,
        Ty::List(t) | Ty::Set(t) | Ty::Optional(t) | Ty::Range(t) => unknown(t),
        Ty::Map(a, b) | Ty::Result(a, b) => unknown(a) || unknown(b),
        Ty::Tuple(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => ts.iter().any(unknown),
        Ty::Anon(fs, _) => fs.iter().any(|(_, t)| unknown(t)),
        Ty::Fn(ps, r, _) => ps.iter().any(unknown) || unknown(r),
        _ => false,
    }
}

/// `n` of `thing`, as a message says it: "no values", "1 value", "2 values".
fn counted(n: usize, thing: &str) -> String {
    match n {
        0 => format!("no {thing}s"),
        1 => format!("1 {thing}"),
        _ => format!("{n} {thing}s"),
    }
}
