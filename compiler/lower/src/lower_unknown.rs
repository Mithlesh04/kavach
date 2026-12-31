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
//! and an `Int` are both `I64` but two members. So a generic function
//! whose type parameters decide what goes into an `Unknown` gets a copy
//! for each set of whole types its calls give them
//! (`UnionFacts::unknown_call_types`): `keep(NetId(1))` and `keep(1)`
//! are two copies, though one would do for code that keeps them alike.
//! A `reflect.type_of` of a `T` makes copies the same way (spec 14.32).

use crate::lower::{Lowered, Lowerer};
use kavach_ast::Span;
use kavach_checker::{Ty, TypeTest};
use kavach_kir::ir::{
    self, Block, ExprKind as K, FieldShape, Shape, Stmt, Type, TypeId, VariantShape,
};
use kavach_resolver::DefId;
use std::collections::HashMap;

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
                    json: Vec::new(),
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
        let (key, c) = ((at.start, at.end), self.c);
        if let Some((ty, tags)) = c.unions.unknown_finds.get(&key) {
            return self.find_in_unknown(e, ty, tags, at);
        }
        let Some(&tag) = self.c.unions.unknown_wraps.get(&key) else {
            return Ok(e);
        };
        let want = self.unknown_type(at)?;
        if e.ty == want {
            return Ok(e);
        }
        self.unknown_member(e, tag, want, at)
    }

    /// `e` as the member of `Unknown` (`want`) with `tag`.
    fn unknown_member(&mut self, e: ir::Expr, tag: u32, want: Type, at: Span) -> Lowered<ir::Expr> {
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

    /// The whole types call `call` gives the type parameters of a
    /// function made a copy of its own for an `Unknown`, as this copy
    /// sees them; `None` for other calls.
    pub(crate) fn call_types(&self, call: Span) -> Option<Vec<(DefId, Ty)>> {
        let (c, types) = (self.c, &self.types);
        let args = c.unions.unknown_call_types.get(&(call.start, call.end))?;
        let whole = |(g, t): &(DefId, Ty)| (*g, with_types(t, types));
        Some(args.iter().map(whole).collect())
    }

    /// Checked type `ty` as this copy of a generic function sees it: its
    /// type parameters replaced by the whole types its calls give them.
    pub(crate) fn with_types(&self, ty: &Ty) -> Ty {
        with_types(ty, &self.types)
    }

    /// `e`, of checked type `ty`, put into an `Unknown` with the tag, one
    /// of `tags`, of the type it has here (spec 2.23): in this copy of a
    /// generic function, the one of its whole type, or else of its code
    /// type; for an interface value, the one its type code names while
    /// the program runs.
    fn find_in_unknown(
        &mut self,
        e: ir::Expr,
        ty: &Ty,
        tags: &[u32],
        at: Span,
    ) -> Lowered<ir::Expr> {
        let want = self.unknown_type(at)?;
        if e.ty == want {
            return Ok(e);
        }
        if self.members_of(e.ty).is_some() {
            return self.make_member(e, want);
        }
        let c = self.c;
        let members = &c.unions.members;
        let types: Vec<Ty> = tags.iter().map(|t| members[*t as usize].clone()).collect();
        if matches!(self.shapes.shape(e.ty), Some(Shape::Iface { .. })) {
            return self.iface_in_unknown(e, tags, &types, want, at);
        }
        let whole = self.with_types(ty);
        if let Some(i) = types.iter().position(|t| *t == whole) {
            return self.unknown_member(e, tags[i], want, at);
        }
        let mut found = None;
        for (tag, t) in tags.iter().zip(&types) {
            if self.kir_type(&plain(t), at)? != e.ty {
                continue;
            }
            if found.is_some() {
                // A `NetId` and an `Int` share a copy made without its
                // whole types, as for a generic function used as a value.
                let what = "two types kept alike, put into an `Unknown` by one generic function";
                return Err(self.unsupported(what, at));
            }
            found = Some(*tag);
        }
        let tag = found.ok_or_else(|| self.unsupported("this value in an `Unknown`", at))?;
        self.unknown_member(e, tag, want, at)
    }

    /// Interface value `e` put into an `Unknown` (`want`): the member
    /// of the type, one of `types` (with `tags`), its type code names.
    fn iface_in_unknown(
        &mut self,
        e: ir::Expr,
        tags: &[u32],
        types: &[Ty],
        want: Type,
        at: Span,
    ) -> Lowered<ir::Expr> {
        // `Box<NetId>` and `Box<Int>` have one type code.
        let mut kept = Vec::new();
        for t in types {
            let t = self.kir_type(&plain(t), at)?;
            if kept.contains(&t) {
                let what = "two types kept alike, put into an `Unknown` as an interface value";
                return Err(self.unsupported(what, at));
            }
            kept.push(t);
        }
        let line = e.line;
        let tmp = self.new_local(e.ty);
        let mut value = ir::Expr {
            kind: K::Panic("found no type for this value in an `Unknown`".to_string()),
            ty: want,
            line,
        };
        for (tag, t) in tags.iter().zip(types).rev() {
            let test = TypeTest::Type(t.clone());
            let read = self.local_expr(tmp, line);
            let cond = self.type_cond(read, &test, at)?;
            let read = self.local_expr(tmp, line);
            let bound = self.type_bound(read, &test, at)?;
            let made = self.unknown_member(bound, *tag, want, at)?;
            value = ir::Expr {
                kind: K::If(Box::new(cond), block(made), block(value)),
                ty: want,
                line,
            };
        }
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(tmp, e)],
                value: Some(Box::new(value)),
            }),
            ty: want,
            line,
        })
    }
}

/// A block that gives `v`.
fn block(v: ir::Expr) -> Block {
    Block {
        stmts: Vec::new(),
        value: Some(Box::new(v)),
    }
}

/// `ty` with each type parameter in `types` replaced, all the way down.
fn with_types(ty: &Ty, types: &HashMap<DefId, Ty>) -> Ty {
    let one = |t: &Ty| with_types(t, types);
    let all = |ts: &[Ty]| ts.iter().map(one).collect();
    let b = |t: &Ty| Box::new(one(t));
    match ty {
        Ty::Param(d) => types.get(d).cloned().unwrap_or_else(|| ty.clone()),
        Ty::Sized(t, k, n) => Ty::Sized(b(t), *k, b(n)),
        Ty::Frozen(t, deep, k) => Ty::Frozen(b(t), *deep, k.as_ref().map(|k| b(k))),
        Ty::List(t) => Ty::List(b(t)),
        Ty::Set(t) => Ty::Set(b(t)),
        Ty::Optional(t) => Ty::Optional(b(t)),
        Ty::Range(t) => Ty::Range(b(t)),
        Ty::Map(k, v) => Ty::Map(b(k), b(v)),
        Ty::Result(o, e) => Ty::Result(b(o), b(e)),
        Ty::Tuple(ts) => Ty::Tuple(all(ts)),
        Ty::Union(ts) => Ty::Union(all(ts)),
        Ty::Anon(fs, m) => Ty::Anon(
            fs.iter().map(|(n, t)| (n.clone(), one(t))).collect(),
            m.clone(),
        ),
        Ty::Fn(ps, r, u) => Ty::Fn(all(ps), b(r), u.clone()),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
        other => other.clone(),
    }
}

/// `ty` as code generation sees it: a collection's number dropped, a
/// frozen value its `T`, a sealed one the record of its value and key
/// (spec 2.20), all the way down.
pub(crate) fn plain(ty: &Ty) -> Ty {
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
        Ty::Anon(fs, m) => Ty::Anon(
            fs.iter().map(|(n, t)| (n.clone(), plain(t))).collect(),
            m.clone(),
        ),
        Ty::Fn(ps, r, u) => Ty::Fn(all(ps), b(r), u.clone()),
        Ty::Adt(d, ts) => Ty::Adt(*d, all(ts)),
        Ty::Builtin(n, ts) => Ty::Builtin(n, all(ts)),
        other => other.clone(),
    }
}
