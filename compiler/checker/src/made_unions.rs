// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `without` and `only` on unions (spec 2.24): `(String | Int | Bool)
//! without Bool` keeps an inline union's other members, and
//! `DbError without NotFound` keeps a declared union's other variants, as
//! a `Ty::Variants` whose values are still `DbError`s.

use crate::checker::Checker;
use crate::ty::{Made, MadeFrom, SizeKind, Ty};
use kavach_ast::*;
use std::sync::Arc;

impl Checker<'_> {
    /// `ty without a, b` or `ty only a, b` when `ty` is a union; `None`
    /// when it isn't one. `whole` is the whole form.
    pub(crate) fn made_union(
        &mut self,
        ty: &Ty,
        whole: Span,
        only: bool,
        names: &[Ident],
    ) -> Option<Ty> {
        let ty = self.inf.resolve_keep(ty);
        let (shown, have): (Vec<String>, Vec<Ty>) = match &ty {
            Ty::Union(members) => {
                let shown = members.iter().map(|m| self.show_in(m)).collect();
                (shown, members.clone())
            }
            _ => (self.variants_in(&ty)?, Vec::new()),
        };
        let inline = !have.is_empty();
        let mut taken: Vec<usize> = Vec::new();
        for n in names {
            let at = match inline {
                true => self.member_named(n, &shown, &have),
                false => shown.iter().position(|s| *s == n.name),
            };
            let Some(at) = at else {
                let what = if inline { "member" } else { "variant" };
                let list: Vec<String> = shown.iter().map(|s| format!("`{s}`")).collect();
                let message = format!(
                    "`{}` has no {what} `{}`; its {what}s are {} (spec 2.24)",
                    self.show_in(&ty),
                    n.name,
                    list.join(", ")
                );
                self.error(n.span, Code::NoField, message);
                return Some(Ty::Error);
            };
            if taken.contains(&at) {
                let message = format!("`{}` is written twice", n.name);
                self.error(n.span, Code::Duplicate, message);
                return Some(Ty::Error);
            }
            taken.push(at);
        }
        let word = if only { "only" } else { "without" };
        let written: Vec<&str> = names.iter().map(|n| n.name.as_str()).collect();
        let written = format!("{} {word} {}", self.show_in(&ty), written.join(", "));
        let kept: Vec<usize> = (0..shown.len())
            .filter(|i| taken.contains(i) == only)
            .collect();
        if kept.is_empty() {
            let message = format!("`{written}` leaves nothing (spec 2.24)");
            self.error(whole, Code::Check, message);
            return Some(Ty::Error);
        }
        if inline {
            let mut kept: Vec<Ty> = kept.into_iter().map(|i| have[i].clone()).collect();
            return Some(match kept.len() {
                1 => kept.remove(0),
                _ => self.union_of(kept),
            });
        }
        let base = match ty {
            Ty::Variants(base, ..) => *base,
            other => other,
        };
        let made = Made(Some(Arc::new(MadeFrom {
            written,
            ..Default::default()
        })));
        let kept = kept.into_iter().map(|i| shown[i].clone()).collect();
        Some(Ty::Variants(Box::new(base), kept, made))
    }

    /// The variants of `ty`, a declared union or a form of one, that its
    /// values may have; `None` for another type.
    pub(crate) fn variants_in(&self, ty: &Ty) -> Option<Vec<String>> {
        match self.inf.shallow_keep(ty) {
            Ty::Variants(_, kept, _) => Some(kept),
            Ty::Adt(def, _) => self.made.unions.get(&def).cloned(),
            _ => None,
        }
    }

    /// Which of an inline union's members `n` names: as it shows, or the
    /// type the name stands for (an alias).
    fn member_named(&mut self, n: &Ident, shown: &[String], have: &[Ty]) -> Option<usize> {
        if let Some(at) = shown.iter().position(|s| *s == n.name) {
            return Some(at);
        }
        self.res.uses.get(&n.span.start)?;
        let named = TypeExpr {
            kind: TypeKind::Named {
                path: Path {
                    segments: vec![n.clone()],
                    span: n.span,
                },
                args: Vec::new(),
            },
            span: n.span,
        };
        let lowered = self.lower(&named, None);
        let t = self.inf.resolve(&lowered);
        have.iter().position(|m| *m == t)
    }

    /// Whether a value of `actual` fits where `expected` is, when one of
    /// them is some of a union's variants (spec 2.24); `None` otherwise.
    /// A whole union fits the smaller type only when its variant is known
    /// (`variant_value_fits`).
    pub(crate) fn coerce_variants(&mut self, actual: &Ty, expected: &Ty) -> Option<bool> {
        let (a, e) = (
            self.inf.shallow_keep(actual),
            self.inf.shallow_keep(expected),
        );
        let open = |t: &Ty| matches!(t, Ty::Var(_) | Ty::Error | Ty::Never);
        match (&a, &e) {
            (Ty::Variants(x, have, _), Ty::Variants(y, want, _)) => {
                Some(have.iter().all(|v| want.contains(v)) && self.fits_ty(x, y))
            }
            (Ty::Variants(..), t) | (t, Ty::Variants(..)) if open(t) => {
                Some(self.inf.unify(&a, &e))
            }
            (Ty::Variants(x, ..), _) => Some(self.fits_ty(x, expected)),
            (_, Ty::Variants(..)) => Some(false),
            _ => None,
        }
    }

    /// `DbError.Conflict(key: k)` where `DbError without NotFound` is
    /// expected: a variant written out fits when it is kept (2.24).
    pub(crate) fn variant_value_fits(
        &mut self,
        e: &Expr,
        actual: &Ty,
        expected: &Ty,
    ) -> Option<bool> {
        let Ty::Variants(base, kept, _) = self.inf.shallow_keep(expected) else {
            return None;
        };
        let target = match &e.kind {
            ExprKind::Call { callee, .. } => callee,
            _ => e,
        };
        let ExprKind::Field {
            base: union, name, ..
        } = &target.kind
        else {
            return None;
        };
        let ExprKind::Name(id) = &union.kind else {
            return None;
        };
        let def = self.res.uses.get(&id.span.start)?;
        match &*base {
            Ty::Adt(u, _) if u == def && kept.contains(&name.name) => {
                Some(self.fits_ty(actual, &base))
            }
            _ => None,
        }
    }

    /// Whether error `err` may be passed on by a function that fails with
    /// `own` when either is some of a union's variants; `None` otherwise.
    pub(crate) fn variants_error_fits(&mut self, err: &Ty, own: &Ty) -> Option<bool> {
        let (e, o) = (self.inf.shallow_keep(err), self.inf.shallow_keep(own));
        match (&e, &o) {
            (Ty::Variants(..), _) | (_, Ty::Variants(..)) => self.coerce_variants(&e, &o),
            _ => None,
        }
    }

    /// The message for a whole union given where some of its variants are
    /// expected (spec 2.24); `None` for other types.
    pub(crate) fn variants_mismatch(&self, expected: &Ty, actual: &Ty) -> Option<String> {
        let Ty::Variants(base, ..) = self.inf.shallow_keep(expected) else {
            return None;
        };
        if matches!(self.inf.shallow_keep(actual), Ty::Variants(..)) {
            return None;
        }
        let (want, got) = (self.show(expected), self.show(actual));
        let union = self.show_in(&base);
        Some(format!(
            "expected `{want}`, found `{got}`: a `{union}` fits only where its variant is known (spec 2.24)\nhelp: handle the variants left out first, with `match` or `is`"
        ))
    }

    /// The type a `match` arm binds, given the arms before it (spec
    /// 2.24): a name arm (`other =>`, `err(other) =>`) after arms that take
    /// every value of some variants of a declared union holds the union
    /// without them. `None` when it holds the scrutinee's type `t`. An
    /// arm for a variant `t` doesn't have is an error.
    pub(crate) fn arm_type(&mut self, t: &Ty, earlier: &[MatchArm], arm: &MatchArm) -> Option<Ty> {
        let earlier: Vec<&Pattern> = (earlier.iter().filter(|a| a.guard.is_none()))
            .flat_map(|a| a.pattern.alternatives())
            .collect();
        match arm.pattern.alternatives() {
            [p] => self.pattern_type(t, &earlier, p),
            all => {
                for p in all {
                    self.pattern_type(t, &earlier, p);
                }
                None
            }
        }
    }

    /// `arm_type` for one pattern `p`, after `earlier`.
    fn pattern_type(&mut self, t: &Ty, earlier: &[&Pattern], p: &Pattern) -> Option<Ty> {
        match (&p.kind, self.inf.shallow_keep(t)) {
            (PatternKind::Err(inner), Ty::Result(ok, err)) => {
                let earlier: Vec<&Pattern> = (earlier.iter())
                    .filter_map(|q| match &q.kind {
                        PatternKind::Err(p) => Some(&**p),
                        _ => None,
                    })
                    .collect();
                let err = self.arm_variants(&err, &earlier, inner)?;
                Some(Ty::Result(ok, Box::new(err)))
            }
            _ => self.arm_variants(t, earlier, p),
        }
    }

    /// Whether `name`, a variant pattern's last part, names a variant of
    /// a union that has every variant in `have`: the union a form of it
    /// leaves some out of (spec 2.24).
    fn variant_of_union_with(&self, name: &Ident, have: &[String]) -> bool {
        let Some(def) = self.res.uses.get(&name.span.start) else {
            return false;
        };
        let kavach_resolver::DefKind::Variant { of } = self.res.defs[*def].kind else {
            return false;
        };
        // `Shape.Circle.radius` stands for `Shape.Circle` (resolver).
        if self.res.defs[*def].name != name.name {
            return false;
        }
        (self.made.unions.get(&of)).is_some_and(|all| have.iter().all(|v| all.contains(v)))
    }

    /// `arm_type` for pattern `p` on a value of type `t`, after `earlier`.
    fn arm_variants(&mut self, t: &Ty, earlier: &[&Pattern], p: &Pattern) -> Option<Ty> {
        let have = self.variants_in(t)?;
        if let PatternKind::Variant { path, .. } = &p.kind
            && let Some(last) = path.segments.last()
            && !have.contains(&last.name)
        {
            // A variant of another union, or a name no union has, is the
            // pattern's own error (`patterns.rs`, the resolver): one
            // mistake, one message.
            if !self.variant_of_union_with(last, &have) {
                return None;
            }
            let message = format!(
                "`{}` has no variant `{}`, so this arm could never match (spec 2.24)",
                self.show_in(t),
                last.name
            );
            self.error(last.span, Code::NotCovered, message);
            return None;
        }
        if !matches!(p.kind, PatternKind::Binding(_)) {
            return None;
        }
        let taken: Vec<&str> = (earlier.iter())
            .filter_map(|q| match &q.kind {
                PatternKind::Variant { path, fields } => {
                    let all = fields.iter().flatten().all(|f| {
                        matches!(
                            f.pattern.kind,
                            PatternKind::Wildcard | PatternKind::Binding(_)
                        )
                    });
                    path.segments
                        .last()
                        .filter(|_| all)
                        .map(|n| n.name.as_str())
                }
                _ => None,
            })
            .collect();
        self.variants_left(t, &have, &taken)
    }

    /// `t`, a declared union or a form of one whose variants are `have`,
    /// without the variants `taken`; `None` when none is taken or none is
    /// left.
    pub(crate) fn variants_left(&self, t: &Ty, have: &[String], taken: &[&str]) -> Option<Ty> {
        let left: Vec<String> = (have.iter())
            .filter(|v| !taken.contains(&v.as_str()))
            .cloned()
            .collect();
        if left.len() == have.len() || left.is_empty() {
            return None;
        }
        let base = match self.inf.shallow_keep(t) {
            Ty::Variants(base, ..) => *base,
            other => other,
        };
        let union = self.show_in(&base);
        let all = self.variants_in(&base).unwrap_or_default();
        let gone: Vec<&str> = (all.iter())
            .filter(|v| !left.contains(v))
            .map(|v| v.as_str())
            .collect();
        let made = Made(Some(Arc::new(MadeFrom {
            written: format!("{union} without {}", gone.join(", ")),
            ..Default::default()
        })));
        Some(Ty::Variants(Box::new(base), left, made))
    }
}

/// Whether `t` is or holds a form of a declared union (`DbError without
/// NotFound`), whose left-out variants JSON decoding refuses (spec 2.24),
/// or a text or collection with a limit, which it checks (spec 2.12).
/// A record's own fields are noted by the record (`MadeFacts::fields`).
pub(crate) fn holds_variants(t: &Ty) -> bool {
    holds(t, &|t| matches!(t, Ty::Variants(..)) || limited(t))
}

/// Whether `t` is or holds a text or collection with a limit of its own
/// (`[Int]<max: 2>`, spec 2.9).
pub(crate) fn holds_limit(t: &Ty) -> bool {
    holds(t, &limited)
}

fn limited(t: &Ty) -> bool {
    matches!(t, Ty::Sized(_, SizeKind::Max | SizeKind::Len, _))
}

/// Whether `t`, or a type inside it, is `one`.
fn holds(t: &Ty, one: &dyn Fn(&Ty) -> bool) -> bool {
    let any = |t: &Ty| holds(t, one);
    if one(t) {
        return true;
    }
    match t {
        Ty::List(x) | Ty::Set(x) | Ty::Optional(x) | Ty::Sized(x, ..) | Ty::Frozen(x, ..) => any(x),
        Ty::Map(k, v) | Ty::Result(k, v) => any(k) || any(v),
        Ty::Tuple(ts) | Ty::Union(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) => ts.iter().any(any),
        Ty::Anon(fs, _) => fs.iter().any(|(_, t)| any(t)),
        _ => false,
    }
}

/// `t` without what `holds_variants` looks for, all the way down: the
/// type a value has where it runs.
pub(crate) fn without_limits(t: &Ty) -> Ty {
    let one = |t: &Ty| Box::new(without_limits(t));
    let all = |ts: &[Ty]| ts.iter().map(without_limits).collect();
    match t {
        Ty::Variants(x, ..) | Ty::Sized(x, ..) => without_limits(x),
        Ty::List(x) => Ty::List(one(x)),
        Ty::Set(x) => Ty::Set(one(x)),
        Ty::Optional(x) => Ty::Optional(one(x)),
        Ty::Map(k, v) => Ty::Map(one(k), one(v)),
        Ty::Tuple(ts) => Ty::Tuple(all(ts)),
        Ty::Union(ts) => Ty::Union(all(ts)),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Anon(fs, made) => {
            let plain = |(n, t): &(String, Ty)| (n.clone(), without_limits(t));
            Ty::Anon(fs.iter().map(plain).collect(), made.clone())
        }
        t => t.clone(),
    }
}
