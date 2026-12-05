// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Unknown` (spec 2.23) in native code: an inline union (spec 2.6)
//! whose members are every type the checker saw go into an `Unknown`
//! or checked for on one (`UnionFacts::unknown`), each variant named as
//! code writes its type. So the runtime prints, compares, hashes and
//! writes JSON for it as for an inline union, and `is` and type arms
//! test its variant (`lower_members.rs`). A value goes in as the member
//! the checker chose by its whole type, not by its KIR type: a `NetId`
//! and an `Int` are both `I64` but two members.

use crate::lower::{Lowered, Lowerer};
use kavach_ast::Span;
use kavach_checker::Ty;
use kavach_kir::ir::{self, ExprKind as K, FieldShape, Shape, Type, TypeId, VariantShape};

impl Lowerer<'_> {
    /// The KIR type of `Unknown`: one union for the whole program. Its
    /// slot is reserved first, so a member that holds an `Unknown`
    /// (`[Unknown]`) refers back to it.
    pub(crate) fn unknown_type(&mut self, span: Span) -> Lowered<Type> {
        if let Some(id) = self.shapes.unknown {
            return Ok(Type::Ref(id));
        }
        let id = self.shapes.list.len() as TypeId;
        self.shapes.list.push(Shape::Str);
        self.shapes.unknown = Some(id);
        let c = self.c;
        let facts = &c.unions;
        let mut variants = Vec::new();
        for &tag in &facts.unknown {
            let member = plain(&facts.members[tag as usize]);
            let ty = self.kir_type(&member, span)?;
            variants.push(VariantShape {
                name: facts.names[tag as usize].clone(),
                fields: vec![FieldShape {
                    name: "value".to_string(),
                    ty,
                    secret: false,
                }],
                value: None,
            });
        }
        // ` | ` marks an inline union (`kavach_kir::is_inline_union`).
        let names: Vec<&str> = variants.iter().map(|v| v.name.as_str()).collect();
        let name = format!("Unknown | {}", names.join(" | "));
        self.shapes.list[id as usize] = Shape::Union { name, variants };
        Ok(Type::Ref(id))
    }

    /// `e`, the value of expression `at`, put into an `Unknown` when the
    /// checker said so (spec 2.23): the member of the type it went in with.
    pub(crate) fn put_in_unknown(&mut self, e: ir::Expr, at: Span) -> Lowered<ir::Expr> {
        let Some(&tag) = self.c.unions.unknown_wraps.get(&(at.start, at.end)) else {
            return Ok(e);
        };
        let want = self.unknown_type(at)?;
        if e.ty == want {
            return Ok(e);
        }
        let line = e.line;
        let variants = self.members_of(want).unwrap_or_default();
        let index = (self.member_index(want, tag))
            .ok_or_else(|| self.unsupported("this value in an `Unknown`", at))?;
        let value = self.coerce(e, variants[index as usize].fields[0].ty)?;
        Ok(ir::Expr {
            kind: K::Record {
                variant: index,
                fields: vec![value],
            },
            ty: want,
            line,
        })
    }
}

/// `ty` as code generation sees it: a collection's number dropped, a
/// frozen value its `T`, a sealed one the record of its value and key
/// (spec 2.20), all the way down.
fn plain(ty: &Ty) -> Ty {
    let all = |ts: &[Ty]| ts.iter().map(plain).collect();
    let b = |t: &Ty| Box::new(plain(t));
    match ty {
        Ty::Sized(t, ..) | Ty::Frozen(t, _, None) => plain(t),
        Ty::Frozen(t, _, Some(k)) => Ty::Builtin("Sealed", vec![plain(t), plain(k)]),
        Ty::List(t) => Ty::List(b(t)),
        Ty::Set(t) => Ty::Set(b(t)),
        Ty::Optional(t) => Ty::Optional(b(t)),
        Ty::Range(t) => Ty::Range(b(t)),
        Ty::Map(k, v) => Ty::Map(b(k), b(v)),
        Ty::Result(o, e) => Ty::Result(b(o), b(e)),
        Ty::Tuple(ts) => Ty::Tuple(all(ts)),
        Ty::Union(ts) => Ty::Union(all(ts)),
        Ty::Anon(fs) => Ty::Anon(fs.iter().map(|(n, t)| (n.clone(), plain(t))).collect()),
        Ty::Fn(ps, r, u) => Ty::Fn(all(ps), b(r), u.clone()),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
        other => other.clone(),
    }
}
