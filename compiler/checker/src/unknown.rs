// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Unknown` (spec 2.23, decision 0179): one value of any type. A value
//! goes in as a member of an inline union does (`inline_unions.rs`): the
//! whole type it has gets a tag where it fits, kept with it while the
//! program runs, and `is` and type arms check that tag. Nothing else
//! reads an `Unknown`: the messages that refuse a use say to check its
//! type first.

use crate::checker::{Checker, Shape};
use crate::infer::VarKind;
use crate::inline_unions::TypeTest;
use crate::ty::{Prim, Ty, UNKNOWN};
use kavach_ast::{BinaryOp, Code, Expr, ExprKind, Pattern, PatternKind, Span, TypeExpr, TypeKind};
use kavach_resolver::DefKind;

impl Checker<'_> {
    /// Whether a value of type `actual` fits where an `Unknown` is
    /// expected: any value with a type of its own, made a member with
    /// its whole type. An `Unknown` goes in as it is, and an inline
    /// union's value as the member it holds.
    pub(crate) fn fits_unknown(&mut self, actual: &Ty) -> bool {
        match self.inf.shallow_keep(actual) {
            Ty::Error | Ty::Never => return true,
            t if t.is_unknown() => return true,
            Ty::Var(v) if self.inf.kind(v) == VarKind::Any => {
                return self.inf.unify(actual, &UNKNOWN);
            }
            Ty::Unit | Ty::Result(..) => return false,
            Ty::Union(members) => {
                for m in &members {
                    let tag = self.member_tag(m);
                    self.note_unknown(tag);
                }
                return true;
            }
            _ => {}
        }
        let ty = self.settled(actual);
        let Some(at) = self.unions.fit_at else {
            // A value known only by its type, as a branch's.
            return false;
        };
        if let Some(why) = self.unknown_refusal(&ty) {
            self.error(
                Span {
                    start: at.0,
                    end: at.1,
                },
                Code::TypeMismatch,
                why,
            );
            return true;
        }
        if !self.inf.params(&ty).is_empty() {
            // Its type comes from each call (`unknown_finds.rs`).
            let source = (self.current_fn, ty.clone(), at);
            self.unions.generic_unknowns.push(source);
            self.unions.facts.unknown_finds.insert(at, (ty, Vec::new()));
            return true;
        }
        if self.is_interface(&ty) {
            // Its types are known at the end (`iface_wholes.rs`).
            self.unions.facts.unknown_finds.insert(at, (ty, Vec::new()));
            return true;
        }
        let tag = self.tag_for(ty);
        self.note_unknown(tag);
        self.unions.facts.unknown_wraps.insert(at, tag);
        true
    }

    /// `t` all the way down, a number literal's type its own: `2` is an
    /// `Int`, `[2.5]` a `[Float]`.
    pub(crate) fn settled(&mut self, t: &Ty) -> Ty {
        self.settle_literals(t, false);
        self.inf.resolve_keep(t)
    }

    /// Gives each number literal's type in `t` its own: `Int` and `Float`,
    /// or `Int32` and `Float32` in a `gpu fn` (spec 1.7, 15.1).
    pub(crate) fn settle_literals(&mut self, t: &Ty, gpu: bool) {
        let mut vars = Vec::new();
        vars_in(&self.inf.resolve_keep(t), &mut vars);
        for v in vars {
            let own = match (self.inf.kind(v), gpu) {
                (VarKind::IntLiteral, false) => Prim::Int,
                (VarKind::FloatLiteral, false) => Prim::Float,
                (VarKind::IntLiteral, true) => Prim::Int32,
                (VarKind::FloatLiteral, true) => Prim::Float32,
                (VarKind::WideLiteral, _) => Prim::BigInt,
                (VarKind::Any, _) => continue,
            };
            self.inf.unify(&Ty::Var(v), &Ty::Prim(own));
        }
    }

    /// Why a value of type `ty` can't go into an `Unknown`, if it can't.
    fn unknown_refusal(&self, ty: &Ty) -> Option<String> {
        let mut vars = Vec::new();
        vars_in(ty, &mut vars);
        if !vars.is_empty() {
            return Some("this value has no type yet, so it can't go into an `Unknown`: give it one first, as `const empty: [Int] = []` (spec 2.23)".to_string());
        }
        None
    }

    /// The tag of `ty`, already resolved, as it is: a `Frozen<Order>` is
    /// not an `Order` (spec 2.23).
    pub(crate) fn tag_for(&mut self, ty: Ty) -> u32 {
        if let Some(i) = self.unions.facts.tag_of(&ty) {
            return i;
        }
        let name = self.show(&ty);
        let kind = self.kind_of(&ty).to_string();
        let facts = &mut self.unions.facts;
        facts.members.push(ty);
        facts.names.push(name);
        facts.kinds.push(kind);
        (facts.members.len() - 1) as u32
    }

    /// Notes that an `Unknown` may hold, or is checked for, the type with
    /// `tag`.
    pub(crate) fn note_unknown(&mut self, tag: u32) {
        if !self.unions.facts.unknown.contains(&tag) {
            self.unions.facts.unknown.push(tag);
        }
    }

    /// Whether `ty` is an `Unknown` or an optional one.
    pub(crate) fn unknown_inside(&self, ty: &Ty) -> bool {
        match self.inf.shallow(ty) {
            Ty::Optional(inner) => self.inf.shallow(&inner).is_unknown(),
            t => t.is_unknown(),
        }
    }

    /// The check that an `Unknown` holds type `t`, lowered as `lowered`:
    /// one type, or several written as an inline union (spec 2.23).
    /// `None` after an error.
    pub(crate) fn unknown_test(&mut self, lowered: &Ty, t: &TypeExpr) -> Option<TypeTest> {
        if let Some((union, variant)) = self.written_variant(t) {
            self.error(t.span, Code::TypeMismatch, format!("`{union}.{variant}` is a variant, and an `Unknown` is checked by type: check `is {union}` first, then the variant (spec 2.23)"));
            return None;
        }
        let want = self.inf.resolve_keep(lowered);
        match &want {
            Ty::Error => None,
            Ty::Adt(d, _) if self.res.defs[*d].kind == DefKind::Interface => {
                self.error(t.span, Code::TypeMismatch, format!("an `Unknown` can't be checked against an interface yet: check for a type that implements `{}` (spec 2.23)", self.show(&want)));
                None
            }
            w if w.is_unknown() => {
                self.error(t.span, Code::Check, "this is an `Unknown` already: check for the type it may hold, as `is Int` (spec 2.23)");
                None
            }
            _ if !self.inf.params(&want).is_empty() => {
                // The type each call gives it (`unknown_finds.rs`): each
                // is noted, and native code makes a copy for each call.
                let at = (t.span.start, t.span.end);
                let source = (self.current_fn, want.clone(), at);
                self.unions.generic_unknowns.push(source);
                self.unions
                    .facts
                    .unknown_finds
                    .insert(at, (want.clone(), Vec::new()));
                Some(TypeTest::Generic(want))
            }
            Ty::Union(ws) => {
                let tags = (ws.iter())
                    .map(|w| {
                        let tag = self.tag_for(w.clone());
                        self.note_unknown(tag);
                        tag
                    })
                    .collect();
                Some(TypeTest::Members(tags))
            }
            w => {
                let tag = self.tag_for(w.clone());
                self.note_unknown(tag);
                Some(TypeTest::Member(tag))
            }
        }
    }

    /// The union and variant `t` names, as `Shape.Circle` or
    /// `fs.FsError.NotFound`.
    pub(crate) fn written_variant(&self, t: &TypeExpr) -> Option<(String, String)> {
        let TypeKind::Named { path, .. } = &t.kind else {
            return None;
        };
        let last = path.segments.last()?;
        if let [.., union, _] = path.segments.as_slice()
            && let Some(def) = self.res.uses.get(&union.span.start)
            && let Some(Shape::Union(vs)) = self.types.get(def).map(|i| &i.shape)
            && vs.iter().any(|v| v.name == last.name)
        {
            return Some((union.name.clone(), last.name.clone()));
        }
        let def = *self.res.uses.get(&last.span.start)?;
        match self.res.defs[def].kind {
            DefKind::Variant { of } => Some((self.res.defs[of].name.clone(), last.name.clone())),
            _ => None,
        }
    }

    /// `x is Shape.Circle` where `x` isn't a `Shape`: always false, or an
    /// error where `x` may hold one, as `is Shape` is asked first.
    pub(crate) fn variant_of_another(
        &mut self,
        x: &Expr,
        t: &TypeExpr,
        inner: &Ty,
        span: Span,
    ) -> bool {
        if matches!(inner, Ty::Error | Ty::Var(_)) || inner.is_unknown() {
            return false;
        }
        let Some((union, variant)) = self.written_variant(t) else {
            return false;
        };
        let interface = matches!(inner, Ty::Adt(d, _)
            if self.res.defs[*d].kind == DefKind::Interface);
        let what = self.checked_value(x);
        let shown = crate::op_impls::a_shown(&self.show(inner));
        if interface || matches!(inner, Ty::Union(_)) {
            let message = format!(
                "`{union}.{variant}` is a variant, and {what} is {shown}, checked by type: check `is {union}` first, then the variant (spec 2.15)"
            );
            self.error(t.span, Code::TypeMismatch, message);
        } else {
            let message =
                format!("{what} is {shown}, not a `{union}`, so this is always false (spec 2.15)");
            self.warn(span, Code::Check, &message);
            let at = (span.start, span.end);
            self.unions.facts.tests.insert(at, TypeTest::Always(false));
        }
        true
    }

    /// `n: Int` in a `match` on an `Unknown`: the type it binds `n` to,
    /// after the check is noted at `at`.
    pub(crate) fn bind_unknown(&mut self, p: &Pattern, lowered: &Ty, t: &TypeExpr) -> Ty {
        let Some(test) = self.unknown_test(lowered, t) else {
            return Ty::Error;
        };
        let bound = self.inf.resolve_keep(lowered);
        self.unions
            .facts
            .tests
            .insert((p.span.start, p.span.end), test);
        self.unions.patterns.insert(p.span.start, bound.clone());
        bound
    }

    /// A pattern other than a type arm, a name or `_` on an `Unknown`: a
    /// compile error (spec 2.23). Its names are bound, with no type.
    pub(crate) fn refuse_unknown_pattern(&mut self, p: &Pattern, ty: &Ty) -> bool {
        if !self.inf.shallow(ty).is_unknown()
            || matches!(
                p.kind,
                PatternKind::Wildcard | PatternKind::Binding(_) | PatternKind::Typed(..)
            )
        {
            return false;
        }
        self.error(p.span, Code::TypeMismatch, "an `Unknown` is matched by its type: take the type with an arm such as `n: Int =>`, then match on the value it gives (spec 2.23)");
        self.bind(p, &Ty::Error);
        true
    }

    /// The help line under a use of an `Unknown` that needs its type
    /// checked first (spec 2.23), or nothing for another type: as `if u
    /// is String { u.len() }`, `$` in `then` standing for the name.
    pub(crate) fn unknown_help(&self, ty: &Ty, base: &Expr, guess: &str, then: &str) -> String {
        if !self.inf.shallow(ty).is_unknown() {
            return String::new();
        }
        let name = match &base.kind {
            ExprKind::Name(id) => id.name.clone(),
            _ => "x".to_string(),
        };
        let then = then.replace('$', &name);
        format!(
            "\nhelp: check its type first, with `is` or `match`: `if {name} is {guess} {{ {then} }}`"
        )
    }

    /// `u + 1` or `u < 1` on an `Unknown`: a compile error that says to
    /// check its type first (spec 2.23). `r` is checked too.
    pub(crate) fn refuse_unknown_operand(
        &mut self,
        op: BinaryOp,
        l: &Expr,
        r: &Expr,
        lt: &Ty,
    ) -> bool {
        if !self.inf.shallow(lt).is_unknown() {
            return false;
        }
        self.value(r, None);
        let o = op.as_str();
        let help = self.unknown_help(lt, l, "Int", &format!("$ {o} …"));
        self.error(
            l.span,
            Code::Operators,
            format!(
                "`{o}` can't be used on an `Unknown`: its type is checked first (spec 2.23){help}"
            ),
        );
        true
    }

    /// `Int | Unknown`: `Unknown` holds every type already, so it is no
    /// member of an inline union (spec 2.23). Leaves `Unknown` alone.
    pub(crate) fn unknown_member(&mut self, members: &mut Vec<Ty>, span: Span) {
        if members.len() > 1 && members.iter().any(Ty::is_unknown) {
            self.error(span, Code::TypeMismatch, "`Unknown` holds every type already, so it isn't a member of an inline union: write `Unknown` (spec 2.23)");
            members.retain(Ty::is_unknown);
        }
    }
}

impl Checker<'_> {
    /// Whether `t` is or holds an `Unknown`, as `[Unknown]` does.
    pub(crate) fn holds_unknown(&self, t: &Ty) -> bool {
        fn any(t: &Ty) -> bool {
            match t {
                Ty::Builtin("Unknown", _) => true,
                Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Range(x) => any(x),
                Ty::Map(a, b) | Ty::Result(a, b) => any(a) || any(b),
                Ty::Tuple(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => ts.iter().any(any),
                Ty::Anon(fs, _) => fs.iter().any(|(_, t)| any(t)),
                Ty::Fn(ps, r, _) => ps.iter().any(any) || any(r),
                Ty::Sized(t, ..) | Ty::Frozen(t, ..) => any(t),
                _ => false,
            }
        }
        any(&self.inf.resolve_keep(t))
    }
}

/// The type variables in `t`, all the way down.
pub(crate) fn vars_in(t: &Ty, out: &mut Vec<u32>) {
    match t {
        Ty::Var(v) => out.push(*v),
        Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Range(x) => vars_in(x, out),
        Ty::Map(a, b) | Ty::Result(a, b) | Ty::Sized(a, _, b) => {
            vars_in(a, out);
            vars_in(b, out);
        }
        Ty::Tuple(ts) | Ty::Union(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => {
            ts.iter().for_each(|t| vars_in(t, out));
        }
        Ty::Anon(fs, _) => fs.iter().for_each(|(_, t)| vars_in(t, out)),
        Ty::Fn(ps, r, _) => {
            ps.iter().for_each(|t| vars_in(t, out));
            vars_in(r, out);
        }
        Ty::Frozen(x, _, key) => {
            vars_in(x, out);
            if let Some(k) = key {
                vars_in(k, out);
            }
        }
        _ => {}
    }
}
