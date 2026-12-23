// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A generic record's or union's type arguments while running: kept in
//! the value where it is made, from the checker's type there, so `x is
//! Slot<Int>` and `reflect.type_of` (spec 2.15, 14.32) see a
//! `Slot<String>` holding an empty list, `none`, a function or an
//! interface value as native code does, which makes one type per
//! instance. Values the runtime makes (`cli.parse`, `take`, `ask_full`)
//! take them from the call's type, and a value queued for its `drop`
//! keeps them in its `Life`. A value whose arguments aren't known (made
//! in a generic function whose arguments the interpreter didn't work
//! out) is checked by what its fields show instead.

use crate::interp::Interp;
use crate::members::holds;
use crate::value::Value;
use kavach_ast::Span;
use kavach_checker::{Prim, Ty};
use std::rc::Rc;

/// The type arguments a generic record or union value was made with;
/// `None` for other types, and where they aren't known.
pub type TypeArgs = Option<Rc<[Ty]>>;

impl<'a> Interp<'a> {
    /// The type arguments of the value made by the expression at `span`,
    /// from the checker's type of it.
    pub(crate) fn type_args_at(&self, span: Span) -> TypeArgs {
        // A type with an `invariant` is made by a call that can fail.
        let ty = match self.type_at(&(span.start, span.end))? {
            Ty::Result(ok, _) => ok,
            ty => ty,
        };
        match self.concrete(ty) {
            Ty::Adt(_, args) => self.type_args_of(&args),
            _ => None,
        }
    }

    /// `args`, kept in a value made with them: the running call's type
    /// arguments put in, and an unknown type's list or optional read as
    /// native code makes it.
    pub(crate) fn type_args_of(&self, args: &[Ty]) -> TypeArgs {
        if args.is_empty() {
            return None;
        }
        let args: Vec<Ty> = args.iter().map(|t| as_made(&self.concrete(t))).collect();
        Some(args.into())
    }

    /// Whether record or union value `v`, of generic type `ty`'s
    /// definition, has `ty`'s type arguments: a `Slot<String>` is not a
    /// `Slot<Int>` (spec 2.15).
    pub(crate) fn args_fit(&self, v: &Value<'a>, ty: &Ty) -> bool {
        let Ty::Adt(d, want) = ty else {
            return true;
        };
        if want.is_empty() {
            return true;
        }
        let kept = match v {
            Value::Record { fields, .. } | Value::Variant { fields, .. } => fields.args.as_deref(),
            _ => None,
        };
        match kept {
            Some(kept) if kept.iter().all(known) => {
                kept.len() == want.len() && kept.iter().zip(want).all(|(k, w)| *k == as_made(w))
            }
            _ => self.fields_fit(v, *d, want),
        }
    }

    /// `args_fit` for a value whose type arguments aren't known: each
    /// field whose type has a parameter is checked against the type put
    /// in for it.
    fn fields_fit(&self, v: &Value<'a>, d: usize, want: &[Ty]) -> bool {
        let params = self.type_params(d, want);
        let (owner, fields) = match v {
            Value::Record { def, fields, .. } => (*def, fields),
            Value::Variant { name, fields, .. } => {
                let decl = self.unions.get(&d).map(|u| &u.body);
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
            (_, Ty::Sized(t, ..) | Ty::Frozen(t, ..)) => self.fits(v.unsealed(), t),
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
            (Value::Record { def, fields, .. }, Ty::Anon(ts, _)) if *def == usize::MAX => {
                fields.len() == ts.len()
                    && fields.iter().all(|f| {
                        (ts.iter().find(|(n, _)| **n == *f.name))
                            .is_some_and(|(_, t)| f.value.left_out() || self.fits(&f.value, t))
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
                | Ty::Anon(..)
                | Ty::Union(_),
            ) => holds(v, ty),
            // Functions, interface values, `Shared` and the like: their
            // types aren't seen in the value.
            _ => true,
        }
    }
}

/// `ty` as native code makes it (`kir_type`): a list or optional of a
/// type nothing settled (`[]`, `none`) is one of `Int`, and a function
/// type has no limit.
fn as_made(ty: &Ty) -> Ty {
    let int = || Box::new(Ty::Prim(Prim::Int));
    let all = |ts: &[Ty]| ts.iter().map(as_made).collect();
    match ty {
        Ty::List(t) if matches!(**t, Ty::Var(_) | Ty::Error) => Ty::List(int()),
        Ty::Optional(t) if matches!(**t, Ty::Var(_) | Ty::Error) => Ty::Optional(int()),
        Ty::List(t) => Ty::List(Box::new(as_made(t))),
        Ty::Optional(t) => Ty::Optional(Box::new(as_made(t))),
        Ty::Set(t) => Ty::Set(Box::new(as_made(t))),
        Ty::Map(k, v) => Ty::Map(Box::new(as_made(k)), Box::new(as_made(v))),
        Ty::Tuple(ts) => Ty::Tuple(all(ts)),
        // A function's type in native code has no `uses` limit.
        Ty::Fn(ps, r, _) => Ty::Fn(all(ps), Box::new(as_made(r)), None),
        Ty::Result(o, e) => Ty::Result(Box::new(as_made(o)), Box::new(as_made(e))),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
        other => other.clone(),
    }
}

/// Whether `ty` is settled all through: no generic parameter left, and
/// nothing unknown.
fn known(ty: &Ty) -> bool {
    match ty {
        Ty::Param(_) | Ty::Var(_) | Ty::Error => false,
        Ty::List(t) | Ty::Optional(t) | Ty::Set(t) | Ty::Range(t) => known(t),
        Ty::Map(k, v) | Ty::Result(k, v) => known(k) && known(v),
        Ty::Tuple(ts) | Ty::Adt(_, ts) | Ty::Builtin(_, ts) | Ty::Union(ts) => ts.iter().all(known),
        Ty::Fn(ps, r, _) => ps.iter().all(known) && known(r),
        Ty::Anon(fs, _) => fs.iter().all(|(_, t)| known(t)),
        Ty::Sized(t, _, n) => known(t) && known(n),
        Ty::Frozen(t, _, k) => known(t) && k.as_deref().is_none_or(known),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::{as_made, known};
    use kavach_checker::{Prim, Ty};

    fn int() -> Box<Ty> {
        Box::new(Ty::Prim(Prim::Int))
    }

    /// A type as native code makes it, and whether it is settled: a
    /// list or optional of an unknown type is one of `Int`, as
    /// `kir_type` makes it; a parameter or an unknown elsewhere is not
    /// known, so the value's fields decide.
    #[test]
    fn types_as_native_code_makes_them() {
        let table = [
            (Ty::List(Box::new(Ty::Error)), Ty::List(int()), true),
            (
                Ty::Optional(Box::new(Ty::Var(3))),
                Ty::Optional(int()),
                true,
            ),
            (
                Ty::Fn(vec![], int(), Some(vec!["Net".into()])),
                Ty::Fn(vec![], int(), None),
                true,
            ),
            (
                Ty::Adt(4, vec![Ty::Param(9)]),
                Ty::Adt(4, vec![Ty::Param(9)]),
                false,
            ),
            (
                Ty::Map(int(), Box::new(Ty::Error)),
                Ty::Map(int(), Box::new(Ty::Error)),
                false,
            ),
        ];
        for (ty, made, settled) in table {
            assert_eq!(as_made(&ty), made, "{ty:?}");
            assert_eq!(known(&as_made(&ty)), settled, "{ty:?}");
        }
    }
}
