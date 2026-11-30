// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Inline unions while running (spec 2.6): a value made a member where
//! the checker said, with its member's tag (`Value::Member`); `s:
//! String` in a `match`; and `x is T` (spec 2.15), whose narrowed uses
//! read the member out.

use crate::interp::Interp;
use crate::json_decode::{problems_noted, take_back_problems};
use crate::value::{Eval, Flow, Value};
use kavach_ast::{Expr, Ident, Pattern, Span};
use kavach_checker::{Prim, Ty, TypeTest};
use kavach_resolver::DefId;
use kavach_runtime_core::json::Tree;
use std::rc::Rc;

impl<'a> Interp<'a> {
    /// `e`'s value, made the member the checker chose for it, or read out
    /// of its inline union where `is` narrowed the name.
    pub(crate) fn eval_member(&mut self, e: &'a Expr) -> Eval<'a> {
        let at = (e.span.start, e.span.end);
        // `Order` compared with a `Type` (spec 14.32).
        if let Some(t) = self.c.unions.type_names.get(&at) {
            return self.type_value(&t.kind, &t.name, e.span);
        }
        let v = self.eval_plain(e)?;
        if self.c.unions.unwraps.contains(&at) {
            return Ok(match v {
                Value::Member(_, inner) => (*inner).clone(),
                v => v,
            });
        }
        match self.c.unions.wraps.get(&at) {
            // A present optional is its value, so `none` stays `none`.
            Some(&tag) if !matches!(v, Value::Member(..) | Value::None) => {
                Ok(Value::Member(tag, Rc::new(v)))
            }
            _ => Ok(v),
        }
    }

    /// `s: String` in a `match`: whether `v` holds that member, binding
    /// it to `s`.
    pub(crate) fn match_typed(
        &mut self,
        p: &Pattern,
        id: &Ident,
        v: &Value<'a>,
        out: &mut Vec<(DefId, Value<'a>)>,
    ) -> bool {
        let at = (p.span.start, p.span.end);
        let Some(TypeTest::Member(tag)) = self.c.unions.tests.get(&at) else {
            return false;
        };
        match v {
            Value::Member(t, inner) if t == tag => {
                if let Some(&def) = self.decl.get(&id.span.start) {
                    out.push((def, (**inner).clone()));
                }
                true
            }
            _ => false,
        }
    }

    /// `json.decode` into an inline union (spec 2.6): the first member,
    /// in the order written, that the JSON fits; a `Json` member takes
    /// what the others don't, wherever it is written.
    pub(crate) fn decode_member(&mut self, t: &Tree, members: &[Ty], path: &str) -> Eval<'a> {
        let json = |m: &&Ty| matches!(m, Ty::Adt(d, _) if crate::json::is_json(*d));
        let plain = members.iter().filter(|m| !json(m));
        for m in plain.chain(members.iter().filter(json)) {
            let noted = problems_noted();
            match self.decode(t, m, path) {
                Ok(v) if problems_noted() == noted => {
                    let tag = self.c.unions.tag_of(m).unwrap_or(0);
                    return Ok(Value::Member(tag, Rc::new(v)));
                }
                Ok(_) | Err(Flow::Fail(_)) => take_back_problems(noted),
                Err(other) => return Err(other),
            }
        }
        let names: Vec<&str> = (members.iter())
            .filter_map(|m| self.c.unions.tag_of(m))
            .map(|tag| self.c.unions.names[tag as usize].as_str())
            .collect();
        self.problem(path, &one_of(&names))
    }

    /// `x is T` (spec 2.15).
    pub(crate) fn is_check(&mut self, x: &'a Expr, span: Span) -> Eval<'a> {
        let v = self.eval(x)?;
        let Some(test) = self.c.unions.tests.get(&(span.start, span.end)) else {
            return Err(self.panic("this type check has a compile error", span));
        };
        Ok(Value::Bool(match test {
            TypeTest::Member(tag) => matches!(&v, Value::Member(t, _) if t == tag),
            TypeTest::Type(ty) => {
                // `s is Slot<T>` in a generic function: the call's `T`.
                let ty = self.concrete(ty);
                holds(&v, &ty) && self.args_fit(&v, &ty)
            }
            TypeTest::Variant(name) => {
                matches!(&v, Value::Variant { name: n, .. } if **n == **name)
            }
            TypeTest::Always(b) => *b,
        }))
    }
}

impl<'a> Interp<'a> {
    /// Whether record or union value `v`, of generic type `ty`'s
    /// definition, has `ty`'s type arguments: a `Slot<String>` is not a
    /// `Slot<Int>` (spec 2.15). Values carry no type arguments here, so
    /// each field whose type has a parameter is checked against the type
    /// put in for it, as native code checks the type itself.
    pub(crate) fn args_fit(&self, v: &Value<'a>, ty: &Ty) -> bool {
        let Ty::Adt(d, args) = ty else {
            return true;
        };
        if args.is_empty() {
            return true;
        }
        let params = self.type_params(*d, args);
        let (owner, fields) = match v {
            Value::Record { def, fields, .. } => (*def, fields),
            Value::Variant { name, fields, .. } => {
                let decl = self.unions.get(d).map(|u| &u.body);
                let Some(kavach_ast::TypeBody::Union(variants)) = decl else {
                    return true;
                };
                let found = variants.iter().find(|x| *x.name.name == **name);
                let owner = found.and_then(|x| self.decl.get(&x.name.span.start));
                match owner {
                    Some(&owner) => (owner, fields),
                    None => return true,
                }
            }
            _ => return true,
        };
        fields.iter().all(|f| match self.field_ty(owner, &f.name) {
            Some(t) => self.fits(&f.value, &crate::generics::subst(&t, &params)),
            None => true,
        })
    }

    /// Whether `v`, inside a generic value, fits type `ty`. Only what a
    /// value shows is checked: an empty list fits a list of any type.
    fn fits(&self, v: &Value<'a>, ty: &Ty) -> bool {
        match (v, ty) {
            (_, Ty::Sized(t, ..) | Ty::Frozen(t, ..)) => self.fits(v, t),
            (Value::None, Ty::Optional(_)) => true,
            (_, Ty::Optional(t)) => self.fits(v, t),
            (_, Ty::Adt(d, _)) if self.records.contains_key(d) => {
                matches!(v, Value::Record { def, .. } if def == d) && self.args_fit(v, ty)
            }
            (_, Ty::Adt(d, _)) if self.unions.contains_key(d) => {
                matches!(v, Value::Variant { union, .. } if union == d) && self.args_fit(v, ty)
            }
            (Value::List(items), Ty::List(t)) => items.iter().all(|x| self.fits(x, t)),
            (Value::Set(m), Ty::Set(t)) => m.entries.iter().all(|(k, _)| self.fits(k, t)),
            (Value::Map(m), Ty::Map(kt, vt)) => {
                (m.entries.iter()).all(|(k, x)| self.fits(k, kt) && self.fits(x, vt))
            }
            (Value::Tuple(vs), Ty::Tuple(ts)) => {
                vs.len() == ts.len() && vs.iter().zip(ts).all(|(x, t)| self.fits(x, t))
            }
            // An anonymous record (spec 2.14): its fields by name.
            (Value::Record { def, fields, .. }, Ty::Anon(ts)) if *def == usize::MAX => {
                fields.len() == ts.len()
                    && fields.iter().all(|f| {
                        (ts.iter().find(|(n, _)| **n == *f.name))
                            .is_some_and(|(_, t)| self.fits(&f.value, t))
                    })
            }
            (Value::Member(tag, _), Ty::Union(members)) => {
                members.contains(&self.c.unions.members[*tag as usize])
            }
            // A value of another kind than the type's.
            (
                _,
                Ty::Prim(_)
                | Ty::List(_)
                | Ty::Set(_)
                | Ty::Map(..)
                | Ty::Tuple(_)
                | Ty::Anon(_)
                | Ty::Union(_),
            ) => holds(v, ty),
            // Functions, interface values, `Shared` and the like: their
            // types aren't seen in the value.
            _ => true,
        }
    }
}

/// What JSON decoding wanted for an inline union: `one of String, Int`.
/// Native code writes the same (`rt_json_members.rs`).
pub(crate) fn one_of(names: &[&str]) -> String {
    format!("one of {}", names.join(", "))
}

/// Whether `v`, an interface value's concrete value, is a `ty`.
pub(crate) fn holds(v: &Value<'_>, ty: &Ty) -> bool {
    match (v, ty) {
        (Value::Record { def, .. }, Ty::Adt(d, _)) => def == d,
        (Value::Variant { union, .. }, Ty::Adt(d, _)) => union == d,
        (Value::Int(_, p) | Value::Wide(_, p), Ty::Prim(q)) => p == q,
        (Value::Float(_), Ty::Prim(p)) => *p == Prim::Float,
        (Value::Float32(_), Ty::Prim(p)) => *p == Prim::Float32,
        (Value::Decimal(_) | Value::BigDecimal(_), Ty::Prim(p)) => *p == Prim::Decimal,
        (Value::BigInt(_), Ty::Prim(p)) => *p == Prim::BigInt,
        (Value::Bool(_), Ty::Prim(p)) => *p == Prim::Bool,
        (Value::Char(_), Ty::Prim(p)) => *p == Prim::Char,
        (Value::Str(_), Ty::Prim(p)) => *p == Prim::String,
        (Value::Bytes(_), Ty::Prim(p)) => *p == Prim::Bytes,
        _ => false,
    }
}
