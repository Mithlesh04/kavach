// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Type checks: `s: String` in a `match` on an inline union (spec 2.6),
//! and `x is T` (spec 2.15, decision 0149), which narrows `x` inside an
//! `if` and in the rest of a condition joined by `and`.

use crate::checker::{Checker, Shape};
use crate::inline_unions::TypeTest;
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::visit::{VisitMut, walk_stmt};
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};

/// A name a condition narrows: its type when the condition holds, and
/// when it doesn't, if that is known. `assigned`: the code the narrowing
/// covers assigns to the name, so it isn't narrowed (only remembered, for
/// the help of an error there).
pub(crate) struct Narrowed {
    def: DefId,
    then: Ty,
    otherwise: Option<Ty>,
    assigned: bool,
}

impl Checker<'_> {
    /// Whether `t`, checked against a value of type `ty`, has a number of
    /// its own (`List<Int, len: 2>`) that `ty` doesn't say too: an error,
    /// as a value doesn't show its type's numbers (spec 2.15).
    fn asks_number(&mut self, t: &TypeExpr, lowered: &Ty, ty: &Ty) -> bool {
        let Ty::Sized(base, ..) = self.inf.shallow_keep(lowered) else {
            return false;
        };
        let whole = self.inf.resolve_keep(lowered);
        let said = match self.inf.resolve_keep(ty) {
            Ty::Optional(x) => *x,
            other => other,
        };
        let known = match &said {
            Ty::Union(members) => members.contains(&whole),
            other => other.is_unknown() || *other == whole,
        };
        if !known {
            let (whole, plain) = (self.show(&whole), self.show(&base));
            self.error(t.span, Code::TypeMismatch, format!("this checks a value's type, not how much it holds: check for `{plain}`, then make a `{whole}` of it with `try` (spec 2.15)"));
        }
        !known
    }

    /// `s: String` in a `match`: the member of that type, or the members
    /// (`v: Int | String`), named `s`; on an interface value, the type it
    /// holds (spec 2.6, 2.15).
    pub(crate) fn bind_typed(&mut self, p: &Pattern, name: &Ident, t: &TypeExpr, ty: &Ty) {
        let lowered = self.lower(t, None);
        if self.asks_number(t, &lowered, ty) {
            return;
        }
        let want = self.inf.resolve(&lowered);
        let at = (p.span.start, p.span.end);
        let bound = match self.union_inside(ty) {
            // The type an `Unknown` holds (spec 2.23).
            _ if self.unknown_inside(ty) => self.bind_unknown(p, &lowered, t),
            Some(_) if matches!(want, Ty::Error) => Ty::Error,
            Some(members) => match self.members_test(&members, &want) {
                Some(test) => {
                    let want = self.as_members(&members, want);
                    self.unions.facts.tests.insert(at, test);
                    self.unions.patterns.insert(p.span.start, want.clone());
                    want
                }
                None => {
                    let message = self.not_a_member(&members, &want);
                    self.error(t.span, Code::TypeMismatch, format!("{message} (spec 2.6)"));
                    Ty::Error
                }
            },
            None => match self.inf.shallow(ty) {
                Ty::Error => Ty::Error,
                _ if matches!(want, Ty::Error) => Ty::Error,
                iface @ Ty::Adt(d, _) if self.res.defs[d].kind == DefKind::Interface => {
                    if self.implements_interface(&want, &iface) {
                        self.unions
                            .facts
                            .tests
                            .insert(at, TypeTest::Type(want.clone()));
                        want
                    } else {
                        let message = format!(
                            "`{}` doesn't implement `{}`, so this arm never matches (spec 2.15)",
                            self.show(&want),
                            self.show(&iface)
                        );
                        self.error(t.span, Code::TypeMismatch, message);
                        Ty::Error
                    }
                }
                _ => {
                    let shown = self.show(ty);
                    self.error(p.span, Code::Check, format!("`{}: {}` matches a member of an inline union or the type an interface value holds, and this value is `{shown}` (spec 2.6)", name.name, self.show(&want)));
                    Ty::Error
                }
            },
        };
        if let Some(&def) = self.decl.get(&name.span.start) {
            self.locals.insert(def, bound);
        }
    }

    /// The check that a value of inline union `members` is `want`: one
    /// member, or several written as a union (spec 2.6). `None` when
    /// `want` has a type that is not a member.
    fn members_test(&mut self, members: &[Ty], want: &Ty) -> Option<TypeTest> {
        if self.same_member(members, want).is_some() {
            return Some(TypeTest::Member(self.member_tag(want)));
        }
        let Ty::Union(wanted) = want else {
            return None;
        };
        if !(wanted.iter()).all(|w| self.same_member(members, w).is_some()) {
            return None;
        }
        Some(TypeTest::Members(
            wanted.iter().map(|w| self.member_tag(w)).collect(),
        ))
    }

    /// "`Float` is not a member of `Int | String`", naming the first type
    /// of `want` that is not one.
    fn not_a_member(&self, members: &[Ty], want: &Ty) -> String {
        let first = match want {
            Ty::Union(ws) => (ws.iter())
                .find(|w| self.same_member(members, w).is_none())
                .unwrap_or(want),
            _ => want,
        };
        format!(
            "`{}` is not a member of `{}`",
            self.show(first),
            self.show(&Ty::Union(members.to_vec()))
        )
    }

    /// The members of `ty`, an inline union or an optional one.
    pub(crate) fn union_inside(&self, ty: &Ty) -> Option<Vec<Ty>> {
        match self.inf.shallow(ty) {
            Ty::Union(members) => Some(members),
            Ty::Optional(inner) => match self.inf.shallow(&inner) {
                Ty::Union(members) => Some(members),
                _ => None,
            },
            _ => None,
        }
    }

    /// `x is T`: a `Bool`.
    pub(crate) fn is_check(&mut self, x: &Expr, t: &TypeExpr, span: Span) -> Ty {
        let xt = self.value(x, None);
        let at = (span.start, span.end);
        // A number literal's type is its own here: `3` is an `Int`.
        let (inner, optional) = match self.defaulted(&xt) {
            Ty::Optional(i) => (*i, true),
            other => (other, false),
        };
        // `shape is Shape.Circle`: a declared union's variant.
        if let Some(name) = self.variant_written(t, &inner) {
            self.unions.facts.tests.insert(at, TypeTest::Variant(name));
            return Ty::Prim(Prim::Bool);
        }
        if self.variant_of_another(x, t, &inner, span) {
            return Ty::Prim(Prim::Bool);
        }
        let lowered = self.lower(t, None);
        if self.asks_number(t, &lowered, &xt) {
            return Ty::Prim(Prim::Bool);
        }
        let want = self.inf.resolve(&lowered);
        let interface = matches!(&inner, Ty::Adt(d, _)
            if self.res.defs[*d].kind == DefKind::Interface);
        match &inner {
            Ty::Error | Ty::Var(_) => {}
            // The type an `Unknown` holds (spec 2.23).
            u if u.is_unknown() => {
                if let Some(test) = self.unknown_test(&lowered, t) {
                    self.unions.facts.tests.insert(at, test);
                }
            }
            _ if matches!(want, Ty::Error) => {}
            Ty::Union(members) => match self.members_test(members, &want) {
                Some(test) => {
                    self.unions.facts.tests.insert(at, test);
                }
                None => {
                    let message = self.not_a_member(members, &want);
                    let message = format!("{message}, so this is always false (spec 2.15)");
                    self.error(t.span, Code::TypeMismatch, message);
                }
            },
            _ if interface && self.implements_interface(&want, &inner) => {
                self.unions.facts.tests.insert(at, TypeTest::Type(want));
            }
            _ if interface => {
                let message = format!(
                    "`{}` doesn't implement `{}`, so this is always false (spec 2.15)",
                    self.show(&want),
                    self.show(&inner)
                );
                self.warn(span, Code::TypeMismatch, &message);
                self.unions.facts.tests.insert(at, TypeTest::Always(false));
            }
            _ if optional => {
                let message = format!(
                    "{} is {}: check whether it holds a value with `!= none` or `if let` (spec 2.7)",
                    self.checked_value(x),
                    crate::op_impls::a_shown(&self.show(&Ty::Optional(Box::new(inner.clone()))))
                );
                self.error(span, Code::TypeMismatch, message);
            }
            _ => {
                let always = inner == want;
                let message = format!(
                    "{} is {}, so this is always {always} (spec 2.15)",
                    self.checked_value(x),
                    crate::op_impls::a_shown(&self.show(&inner))
                );
                self.warn(span, Code::Check, &message);
                self.unions.facts.tests.insert(at, TypeTest::Always(always));
            }
        }
        Ty::Prim(Prim::Bool)
    }

    /// The value `x is T` checks, for its messages: `` `n` `` for a name
    /// or a field, "the result of `f`" for a call, else "this value".
    pub(crate) fn checked_value(&self, x: &Expr) -> String {
        fn path(e: &Expr) -> Option<String> {
            match &e.kind {
                ExprKind::Name(id) => Some(id.name.clone()),
                ExprKind::Field { base, name, .. } => {
                    Some(format!("{}.{}", path(base)?, name.name))
                }
                _ => None,
            }
        }
        match (path(x), &x.kind) {
            (Some(p), _) => format!("`{p}`"),
            (None, ExprKind::Call { .. }) => format!("the result of {}", self.describe(x)),
            _ => "this value".to_string(),
        }
    }

    /// The variant `t` names, `Shape.Circle` or, through its module,
    /// `fs.FsError.NotFound`, when `ty` is that union.
    fn variant_written(&self, t: &TypeExpr, ty: &Ty) -> Option<String> {
        let TypeKind::Named { path, args } = &t.kind else {
            return None;
        };
        let ([.., union, variant], true, Ty::Adt(def, _)) =
            (path.segments.as_slice(), args.is_empty(), ty)
        else {
            return None;
        };
        if self.res.uses.get(&union.span.start) != Some(def) {
            return None;
        }
        match &self.types.get(def)?.shape {
            Shape::Union(vs) if vs.iter().any(|v| v.name == variant.name) => {
                Some(variant.name.clone())
            }
            _ => None,
        }
    }

    /// The names `cond`, already checked, narrows (spec 2.15): `x is T`,
    /// and each side of `and`, whose `else` narrows nothing.
    /// `changed` says whether the code the narrowing covers assigns to a
    /// name.
    pub(crate) fn narrowings(
        &mut self,
        cond: &Expr,
        changed: &dyn Fn(&str) -> bool,
    ) -> Vec<Narrowed> {
        match &cond.kind {
            ExprKind::Binary(BinaryOp::And, l, r) => {
                let mut all = self.narrowings(l, changed);
                all.extend(self.narrowings(r, changed));
                for n in &mut all {
                    n.otherwise = None;
                }
                all
            }
            ExprKind::Is(x, _) => {
                let ExprKind::Name(id) = &x.kind else {
                    return Vec::new();
                };
                let Some(&def) = self.res.uses.get(&id.span.start) else {
                    return Vec::new();
                };
                let Some(own) = self.locals.get(&def).cloned() else {
                    return Vec::new();
                };
                let test = (self.unions.facts.tests)
                    .get(&(cond.span.start, cond.span.end))
                    .cloned();
                let then = match test {
                    Some(TypeTest::Member(tag)) => self.unions.facts.members[tag as usize].clone(),
                    Some(TypeTest::Members(tags)) => {
                        let members = &self.unions.facts.members;
                        let taken = tags.iter().map(|t| members[*t as usize].clone()).collect();
                        self.union_of(taken)
                    }
                    Some(TypeTest::Type(t) | TypeTest::Generic(t)) => t,
                    // `x is DbError.NotFound`: `else` holds the other
                    // variants (spec 2.24).
                    Some(TypeTest::Variant(name)) if !changed(&id.name) => {
                        return self.variant_narrowing(def, &own, &name);
                    }
                    _ => return Vec::new(),
                };
                let then = match self.union_inside(&own) {
                    Some(members) => self.as_members(&members, then),
                    None => then,
                };
                if changed(&id.name) && self.may_change(def) {
                    return vec![Narrowed {
                        def,
                        then,
                        otherwise: None,
                        assigned: true,
                    }];
                }
                let otherwise = self.members_left(&own, &then);
                vec![Narrowed {
                    def,
                    then,
                    otherwise,
                    assigned: false,
                }]
            }
            _ => Vec::new(),
        }
    }

    /// What `x is U.V` narrows `x`, of type `own`, to: the variant `V`,
    /// and otherwise the union without it (spec 2.24).
    fn variant_narrowing(&mut self, def: DefId, own: &Ty, name: &str) -> Vec<Narrowed> {
        let Some(have) = self.variants_in(own) else {
            return Vec::new();
        };
        let others: Vec<&str> = (have.iter().map(String::as_str))
            .filter(|v| *v != name)
            .collect();
        let then = (self.variants_left(own, &have, &others)).unwrap_or_else(|| own.clone());
        let otherwise = self.variants_left(own, &have, &[name]);
        vec![Narrowed {
            def,
            then,
            otherwise,
            assigned: false,
        }]
    }

    /// Whether variable `def` can be assigned to: a `let`.
    fn may_change(&self, def: DefId) -> bool {
        matches!(self.res.defs[def].kind, DefKind::Local { mutable: true })
    }

    /// What `own`, an inline union or an optional one, is when it isn't
    /// `taken`, one member or several: the members left.
    fn members_left(&mut self, own: &Ty, taken: &Ty) -> Option<Ty> {
        let optional = matches!(self.inf.shallow(own), Ty::Optional(_));
        let members = self.union_inside(own)?;
        let is_taken = |m: &Ty| match taken {
            Ty::Union(ts) => ts.contains(m),
            t => m == t,
        };
        let mut left: Vec<Ty> = members.into_iter().filter(|m| !is_taken(m)).collect();
        let t = match left.len() {
            0 => return None,
            1 => left.remove(0),
            _ => self.union_of(left),
        };
        Some(if optional {
            Ty::Optional(Box::new(t))
        } else {
            t
        })
    }

    /// Gives each narrowed name its type when the condition holds (or,
    /// with `otherwise`, when it doesn't); the types to put back after
    /// (`None` for a name the code assigns, only remembered).
    pub(crate) fn narrow(&mut self, all: &[Narrowed], otherwise: bool) -> Vec<(DefId, Option<Ty>)> {
        let mut saved = Vec::new();
        for n in all {
            if n.assigned {
                if !otherwise {
                    self.unions.assigned.push((n.def, n.then.clone()));
                    saved.push((n.def, None));
                }
                continue;
            }
            let t = if otherwise {
                n.otherwise.clone()
            } else {
                Some(n.then.clone())
            };
            let (Some(t), Some(own)) = (t, self.locals.get(&n.def).cloned()) else {
                continue;
            };
            self.locals.insert(n.def, t);
            self.unions.narrowed.push(n.def);
            saved.push((n.def, Some(own)));
        }
        saved
    }

    /// Puts back the types `narrow` changed.
    pub(crate) fn unnarrow(&mut self, saved: Vec<(DefId, Option<Ty>)>) {
        for (def, own) in saved.into_iter().rev() {
            match own {
                Some(own) => {
                    self.locals.insert(def, own);
                    self.unions.narrowed.pop();
                }
                None => {
                    self.unions.assigned.pop();
                }
            }
        }
    }

    /// A use of a narrowed name: when it was an inline union and is one
    /// member now, the code that runs reads the member out.
    pub(crate) fn note_narrowed(&mut self, id: &Ident, span: Span, ty: &Ty) {
        let Some(&def) = self.res.uses.get(&id.span.start) else {
            return;
        };
        // A form of a declared union is still the union (spec 2.24).
        let variants = matches!(self.inf.shallow_keep(ty), Ty::Variants(..));
        if self.unions.narrowed.contains(&def) && self.union_inside(ty).is_none() && !variants {
            self.unions.facts.unwraps.insert((span.start, span.end));
        }
    }
}

/// Whether the code of `e` assigns to a variable named `name`.
pub(crate) fn assigns(e: &Expr, name: &str) -> bool {
    assigns_in(name, |f| f.expr(&mut e.clone()))
}

/// Whether block `b` assigns to a variable named `name`.
pub(crate) fn assigns_block(b: &Block, name: &str) -> bool {
    assigns_in(name, |f| {
        b.stmts.iter().for_each(|s| f.stmt(&mut s.clone()))
    })
}

fn assigns_in(name: &str, walk: impl FnOnce(&mut dyn VisitMut)) -> bool {
    struct Finder<'n>(&'n str, bool);
    impl VisitMut for Finder<'_> {
        fn stmt(&mut self, s: &mut Stmt) {
            if let StmtKind::Assign { target, .. } = &s.kind {
                let mut root = target;
                while let ExprKind::Field { base, .. }
                | ExprKind::TupleField { base, .. }
                | ExprKind::Index { base, .. } = &root.kind
                {
                    root = base;
                }
                if matches!(&root.kind, ExprKind::Name(id) if id.name == self.0) {
                    self.1 = true;
                }
            }
            walk_stmt(self, s);
        }
    }
    let mut finder = Finder(name, false);
    walk(&mut finder);
    finder.1
}
