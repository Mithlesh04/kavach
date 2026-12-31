// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Inline unions (spec 2.6): `String | Int` written where a type goes.
//! A value of a member type fits as it is; which member it is gets fixed
//! where it fits and kept with it as a tag. Running code learns where
//! from `UnionFacts`: each value made a member here (`wraps`), each type
//! check (`tests`, for `match` and `is`), and each use of a narrowed name
//! that reads the member out (`unwraps`).

use crate::checker::Checker;
use crate::infer::VarKind;
use crate::ty::{Prim, Ty};
use kavach_ast::{Code, Span, TypeExpr, TypeKind};
use kavach_resolver::DefId;
use std::collections::{HashMap, HashSet};

/// What a type check asks of a value while the program runs: a pattern
/// `s: String` or an `x is T` (spec 2.6, 2.15).
#[derive(Clone, Debug, PartialEq)]
pub enum TypeTest {
    /// An inline union's value holds the member with this tag.
    Member(u32),
    /// An inline union's value holds one of the members with these tags,
    /// in the order of the smaller union they make (`v: Int | String`).
    Members(Vec<u32>),
    /// An interface value holds a value of this type.
    Type(Ty),
    /// A declared union's value is this variant.
    Variant(String),
    /// Known while compiling (a warning says so).
    Always(bool),
    /// An `Unknown` holds this type, which has a type parameter, as the
    /// running call gives it (spec 2.23): `UnionFacts::generic_test`.
    Generic(Ty),
}

/// What running code needs to know about inline unions and `is`.
#[derive(Clone, Debug, Default)]
pub struct UnionFacts {
    /// Each member type, by its tag. One type has one tag in a program,
    /// whatever union it is in, so a value moves between unions as it is.
    pub members: Vec<Ty>,
    /// Each member type's name as code writes it, by its tag.
    pub names: Vec<String>,
    /// The values made members where they fit: the tag, by the span of
    /// the expression that gives the value.
    pub wraps: HashMap<(u32, u32), u32>,
    /// Each type check, by the span of its pattern or `is` expression.
    pub tests: HashMap<(u32, u32), TypeTest>,
    /// The errors that leave a function failing with an inline union, by
    /// the span of what `fail` or `try` takes: the union, and the member
    /// the error of a `try` is, unless it is an inline union too (5.2).
    pub errors: HashMap<(u32, u32), (Ty, Option<u32>)>,
    /// Whether any `try` adds a `context` to its error (spec 5.7).
    pub contexts: bool,
    /// The uses of a narrowed name that read its member out (2.15).
    pub unwraps: HashSet<(u32, u32)>,
    /// Each inline union written, by its span: its type, for code
    /// generation that reads written types.
    pub written: HashMap<(u32, u32), Ty>,
    /// Each `reflect.type_of` call's answer, by its span (spec 14.32).
    pub type_ofs: HashMap<(u32, u32), crate::type_of::TypeOf>,
    /// Each type name compared with a `Type`, by its span: the `Type` it
    /// stands for.
    pub type_names: HashMap<(u32, u32), crate::type_of::TypeName>,
    /// Each member type's `reflect.Kind` name, by its tag (spec 14.32).
    pub kinds: Vec<String>,
    /// The values put into an `Unknown` where they fit (spec 2.23): the
    /// tag of the whole type each went in with, by the span of the
    /// expression that gives the value. A value that may be `none`
    /// (an `Int?`) is made a member too.
    pub unknown_wraps: HashMap<(u32, u32), u32>,
    /// The values put into an `Unknown` whose type is found only while
    /// the program runs (spec 2.23): an interface value, or one whose
    /// type has a type parameter. By the span of the expression: its
    /// type there, and the tags of the types it may have.
    pub unknown_finds: HashMap<(u32, u32), (Ty, Vec<u32>)>,
    /// The values of a generic type put in an interface's value where they
    /// fit (spec 2.15): their type and the interface's, by the span of
    /// the expression. Native code's box is made from the value alone,
    /// which doesn't say the limits of the numbers in it (spec 2.1).
    pub iface_values: HashMap<(u32, u32), (Ty, Ty)>,
    /// The calls of generic functions whose type parameters decide what
    /// goes into an `Unknown`, through their callees too: each type
    /// parameter's whole type there, by the span of the call. Native
    /// code makes such calls copies of their own, so a `NetId` and an
    /// `Int`, kept alike, are two copies (spec 2.23).
    pub unknown_call_types: HashMap<(u32, u32), Vec<(DefId, Ty)>>,
    /// The tags of the types an `Unknown` may hold or is checked for, in
    /// the order first seen: native code's union for `Unknown`.
    pub unknown: Vec<u32>,
}

impl UnionFacts {
    /// Whether some value is made a member, or read out of one, or a
    /// type's name stands for its `Type` (spec 14.32).
    pub fn has_wraps(&self) -> bool {
        !self.wraps.is_empty()
            || !self.unwraps.is_empty()
            || !self.type_names.is_empty()
            || !self.unknown_wraps.is_empty()
            || !self.unknown_finds.is_empty()
    }

    /// The tag of type `ty`, limits included, if any value has it.
    pub fn tag_of(&self, ty: &Ty) -> Option<u32> {
        let at = self.members.iter().position(|m| m == ty);
        at.map(|i| i as u32)
    }

    /// The tag of an inline union's member `ty`. JSON is read into a
    /// member with its limit (`holds_variants`); its tag has none.
    pub fn union_tag(&self, ty: &Ty) -> Option<u32> {
        self.tag_of(&crate::made_unions::without_limits(ty))
            .or_else(|| self.tag_of(ty))
    }

    /// What `TypeTest::Generic` is in a call that makes its type `ty`
    /// (spec 2.23): false when no value of that type goes in.
    pub fn generic_test(&self, ty: &Ty) -> TypeTest {
        let tags: Vec<u32> = match ty {
            Ty::Union(ws) => ws.iter().filter_map(|w| self.tag_of(w)).collect(),
            t => self.tag_of(t).into_iter().collect(),
        };
        match ty {
            Ty::Union(_) if !tags.is_empty() => TypeTest::Members(tags),
            _ => tags
                .first()
                .map_or(TypeTest::Always(false), |t| TypeTest::Member(*t)),
        }
    }

    /// What `reflect.type_of` gives for a member with `tag` (spec 14.32).
    pub fn type_name(&self, tag: u32) -> crate::type_of::TypeName {
        let i = tag as usize;
        crate::type_of::TypeName {
            ty: self.members[i].clone(),
            kind: self.kinds[i].clone(),
            name: self.names[i].clone(),
        }
    }
}

/// The checker's own state for inline unions.
#[derive(Default)]
pub(crate) struct Unions {
    pub(crate) facts: UnionFacts,
    /// Values put into an `Unknown` whose type has a type parameter: the
    /// function they are in, their type and where (`unknown_finds.rs`).
    pub(crate) generic_unknowns: Vec<(Option<DefId>, Ty, (u32, u32))>,
    /// The generic types whose values go into an interface's value, as
    /// noted, and each whole type they are, once everything is checked
    /// (`iface_wholes.rs`).
    pub(crate) iface_types: Vec<Ty>,
    pub(crate) iface_wholes: Option<Vec<Ty>>,
    /// Each call with type arguments, a method's type's own included.
    pub(crate) unknown_calls: Vec<crate::generic_json::GenericCall>,
    /// What each use of a generic function gives its type parameters
    /// (`Settled::given`), before every type is known.
    pub(crate) given: Vec<(Span, Vec<(DefId, Ty)>)>,
    /// One order for each set of members: the first written.
    orders: Vec<Vec<Ty>>,
    /// The expression `fits` is asked about, while it is.
    pub(crate) fit_at: Option<(u32, u32)>,
    /// The aliases being lowered, to refuse one that holds itself.
    pub(crate) aliases: Vec<DefId>,
    /// The type each `s: String` pattern takes, by its start.
    pub(crate) patterns: HashMap<u32, Ty>,
    /// The calls told to give no value (`mismatch.rs`).
    pub(crate) nothing: crate::mismatch::Nothing,
    /// The `?.` chains being checked (`extra_dots.rs`).
    pub(crate) chains: crate::extra_dots::Chains,
    /// The texts of one character that are `Char`s (`char_texts.rs`).
    pub(crate) char_texts: HashSet<(u32, u32)>,
    /// The names narrowed now by `is` (`is_checks.rs`).
    pub(crate) narrowed: Vec<DefId>,
    /// The names an `is` checks here but can't narrow, as the code it
    /// covers assigns to them, each with the type it checked for.
    pub(crate) assigned: Vec<(DefId, Ty)>,
    /// The `let` or `const` whose value is a list or dict literal with no
    /// type written: where the literal's first entry starts, and `let
    /// xs`, for the help about its type (`mixed_literals.rs`).
    pub(crate) literal: Option<(u32, String)>,
}

impl Checker<'_> {
    /// `String | Int | none` as a checker type.
    pub(crate) fn lower_union(
        &mut self,
        t: &TypeExpr,
        written: &[TypeExpr],
        self_ty: Option<&Ty>,
    ) -> Ty {
        let mut members: Vec<Ty> = Vec::new();
        let mut none = false;
        let mut unknown = false;
        for m in written {
            if matches!(m.kind, TypeKind::None) {
                none = true;
                continue;
            }
            let ty = self.lower(m, self_ty);
            let ty = self.inf.resolve_keep(&ty);
            unknown |= ty == Ty::Error;
            if self.same_member(&members, &ty).is_some() {
                let shown = self.show(&ty);
                let message = match members.contains(&ty) {
                    true => format!("`{shown}` is in this union twice: write each member once"),
                    false => format!(
                        "this union has `{shown}` with another limit too, and a value doesn't show which it is: write one of them"
                    ),
                };
                let message = format!("{message} (spec 2.6)");
                self.error(m.span, Code::TypeMismatch, message);
            }
            self.add_member(ty, &mut members, &mut none, m.span);
        }
        self.unknown_member(&mut members, t.span);
        let ty = match members.len() {
            0 if none => {
                self.error(
                    t.span,
                    Code::TypeMismatch,
                    "a union needs a type besides `none` (spec 2.6)",
                );
                Ty::Error
            }
            0 => Ty::Error,
            1 => members.remove(0),
            _ => self.union_of(members),
        };
        let ty = match (none, unknown) {
            // A member with a message of its own: what the union holds
            // isn't known (`String | null`, spec 13.6).
            (_, true) => Ty::Error,
            (true, _) => Ty::Optional(Box::new(ty)),
            _ => ty,
        };
        self.unions
            .facts
            .written
            .insert((t.span.start, t.span.end), self.inf.resolve_plain(&ty));
        ty
    }

    /// Adds member `ty`: an inline union's members one by one, an
    /// optional's inner type with `none`.
    fn add_member(&mut self, ty: Ty, members: &mut Vec<Ty>, none: &mut bool, span: Span) {
        match ty {
            Ty::Error => {}
            Ty::Union(inner) => {
                for t in inner {
                    self.add_member(t, members, none, span);
                }
            }
            Ty::Optional(inner) => {
                *none = true;
                self.add_member(*inner, members, none, span);
            }
            Ty::Param(_) => self.error(
                span,
                Code::Arguments,
                "a type parameter can't be a member of an inline union: a member must be known while compiling (spec 2.6)\nhelp: declare a union with variants, as `type Slot<T> = Given(value: T) | Count(n: Int)`",
            ),
            t if self.same_member(members, &t).is_some() => {}
            t => members.push(t),
        }
    }

    /// A union of `members`, in the order its set was first written, so
    /// one set is one type.
    pub(crate) fn union_of(&mut self, members: Vec<Ty>) -> Ty {
        let same = |known: &Vec<Ty>| {
            known.len() == members.len() && members.iter().all(|m| known.contains(m))
        };
        if let Some(known) = self.unions.orders.iter().find(|k| same(k)) {
            return Ty::Union(known.clone());
        }
        // Every member has a tag, for values decoded from JSON too.
        for m in &members {
            self.member_tag(m);
        }
        self.unions.orders.push(members.clone());
        Ty::Union(members)
    }

    /// The member that is `ty`, a limit of its own aside: a value's type
    /// tells an `Int` from a `Bytes<len: 2>`, not two lengths apart.
    pub(crate) fn same_member(&self, members: &[Ty], ty: &Ty) -> Option<Ty> {
        let plain = self.inf.resolve(ty);
        (members.iter().find(|m| *m == ty))
            .or_else(|| members.iter().find(|m| self.inf.resolve(m) == plain))
            .cloned()
    }

    /// `want`, one member or several of `members`, with the limits those
    /// members have there.
    pub(crate) fn as_members(&mut self, members: &[Ty], want: Ty) -> Ty {
        match want {
            Ty::Union(ws) => {
                let own = |w| self.same_member(members, &w).unwrap_or(w);
                let ws = ws.into_iter().map(own).collect();
                self.union_of(ws)
            }
            w => self.same_member(members, &w).unwrap_or(w),
        }
    }

    /// The tag of member type `ty`.
    pub(crate) fn member_tag(&mut self, ty: &Ty) -> u32 {
        let ty = self.inf.resolve(ty);
        self.tag_for(ty)
    }

    /// Whether a value of type `a` fits where inline union `members` is
    /// expected: an inline union with no other members, or a value of one
    /// member, made that member here (spec 2.6).
    pub(crate) fn fits_union(&mut self, a: &Ty, members: &[Ty]) -> bool {
        match a {
            Ty::Error | Ty::Never => return true,
            // A value that keeps a limit fits where none is asked for.
            Ty::Union(xs) => {
                return xs.iter().all(|x| {
                    members.contains(x)
                        || (matches!(x, Ty::Sized(..)) && members.contains(&self.inf.resolve(x)))
                });
            }
            Ty::Var(v) if self.inf.kind(*v) == VarKind::Any => {
                return self.inf.unify(a, &Ty::Union(members.to_vec()));
            }
            _ => {}
        }
        let Some(member) = self.member_for(a, members) else {
            return false;
        };
        let Some(at) = self.unions.fit_at else {
            // A value known only by its type, as a branch's: nothing to
            // make it a member at. The branches need a written type.
            return false;
        };
        let fits = self.fits_ty(a, &member);
        let tag = self.member_tag(&member);
        self.unions.facts.wraps.insert(at, tag);
        fits
    }

    /// Whether `try` on `call` passes error `err` on into `own`, an inline
    /// union of error types (spec 5.2); the member it is there is kept for
    /// running code.
    pub(crate) fn error_joins(&mut self, err: &Ty, own: &Ty, call: Span) -> bool {
        let (err, own) = (self.inf.resolve(err), self.inf.resolve(own));
        let Ty::Union(members) = &own else {
            return false;
        };
        let tag = match &err {
            Ty::Union(xs) if xs.iter().all(|x| members.contains(x)) => None,
            _ if members.contains(&err) => Some(self.member_tag(&err)),
            _ => return false,
        };
        let at = (call.start, call.end);
        self.unions.facts.errors.insert(at, (own, tag));
        true
    }

    /// The member a value of type `a` is: the same type, or the one
    /// member it fits. A number literal takes its own type when that is a
    /// member: `2` is an `Int`, `2.0` a `Float` (spec 2.6).
    fn member_for(&mut self, a: &Ty, members: &[Ty]) -> Option<Ty> {
        for own in [self.inf.resolve_keep(a), self.inf.resolve(a)] {
            if members.contains(&own) {
                return Some(own);
            }
        }
        if let Ty::Var(v) = a {
            let own = match self.inf.kind(*v) {
                VarKind::IntLiteral => Ty::Prim(Prim::Int),
                VarKind::WideLiteral => Ty::Prim(Prim::BigInt),
                _ => Ty::Prim(Prim::Float),
            };
            if members.contains(&own) {
                return Some(own);
            }
        }
        let fitting: Vec<Ty> = members
            .iter()
            .filter(|m| self.would_fit(a, m))
            .cloned()
            .collect();
        match fitting.as_slice() {
            [one] => Some(one.clone()),
            [] => None,
            many => {
                let shown: Vec<String> =
                    many.iter().map(|m| format!("`{}`", self.show(m))).collect();
                if let Some(at) = self.unions.fit_at {
                    self.error(
                        Span { start: at.0, end: at.1 },
                        Code::TypeMismatch, format!(
                            "this value could be {}: give it its type first, as `const items: [Int] = []`, so its member is known (spec 2.6)",
                            shown.join(" or ")
                        ),
                    );
                }
                // Reported here, so the place doesn't report it again.
                Some(many[0].clone())
            }
        }
    }

    /// Whether `a` fits `m`, leaving every type as it was.
    fn would_fit(&mut self, a: &Ty, m: &Ty) -> bool {
        let inf = self.inf.clone();
        let errors = self.errors.len();
        let at = self.unions.fit_at.take();
        let fits = self.fits_ty(a, m);
        self.unions.fit_at = at;
        self.errors.truncate(errors);
        self.inf = inf;
        fits
    }
}

impl Checker<'_> {
    /// The help line under "`String | Int` has no method `upper`": check
    /// the member first (spec 2.6), as in `if x is String { x.upper() }`.
    pub(crate) fn union_method_help(
        &self,
        recv: &Ty,
        base: &kavach_ast::Expr,
        method: &str,
        args: usize,
    ) -> Option<String> {
        let given = if args == 0 { "" } else { "…" };
        if self.inf.shallow(recv).is_unknown() {
            let then = format!("$.{method}({given})");
            return Some(self.unknown_help(recv, base, "String", &then));
        }
        let Ty::Union(members) = self.inf.shallow(recv) else {
            return None;
        };
        let name = match &base.kind {
            kavach_ast::ExprKind::Name(id) => id.name.clone(),
            _ => "x".to_string(),
        };
        // `if x is String { x = 3 … x.upper() }`: checked, but not narrowed.
        let checked = match &base.kind {
            kavach_ast::ExprKind::Name(id) => (self.res.uses.get(&id.span.start))
                .and_then(|def| self.unions.assigned.iter().rev().find(|(d, _)| d == def)),
            _ => None,
        };
        if let Some((_, ty)) = checked {
            let ty = self.show(ty);
            return Some(format!(
                "\nhelp: the block assigns to `{name}`, so `{name} is {ty}` doesn't narrow it there (spec 2.15): check it again right where it is used, `if {name} is {ty} {{ {name}.{method}({given}) }}`, or give the new value a name of its own"
            ));
        }
        let first = self.show(members.first()?);
        Some(format!(
            "\nhelp: check which member it holds first, with `is` or `match`: `if {name} is {first} {{ {name}.{method}({given}) }}`"
        ))
    }

    /// The help line under "the branches give different types": a value
    /// that may be either needs the inline union written where it goes
    /// (spec 2.6).
    pub(crate) fn branches_help(&self, a: &str, b: &str) -> String {
        format!(
            "\nhelp: if either is meant, write the union where the value goes: `const v: {a} | {b} = …`"
        )
    }
}
