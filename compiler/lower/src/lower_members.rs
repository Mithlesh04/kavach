// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Inline unions (spec 2.6) in native code. `String | Int` is a union
//! shape with one variant per member, in the checker's order, each
//! holding the value as its one field and named as code writes the
//! member's type; the union's name joins those names with ` | `, which
//! no declared union's name has (`is_inline_union`). The runtime prints,
//! compares and writes JSON for such a union as its member's value. Type
//! checks (`s: String`, `x is T`, spec 2.15) test the variant, and a
//! narrowed name reads its member out.

use crate::Unsupported;
use crate::lower::{Lowered, Lowerer};
use kavach_ast::Span;
use kavach_checker::{Ty, TypeTest};
use kavach_kir::ir::{self, Block, ExprKind as K, FieldShape, Shape, Stmt, Type, VariantShape};
use kavach_kir::is_inline_union;

fn expr(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

impl Lowerer<'_> {
    /// The KIR type of inline union `members`.
    pub(crate) fn members_type(&mut self, members: &[Ty], span: Span) -> Lowered<Type> {
        let mut variants = Vec::new();
        for m in members {
            let ty = self.kir_type(m, span)?;
            variants.push(VariantShape {
                name: self.member_name(m),
                fields: vec![FieldShape {
                    name: "value".to_string(),
                    ty,
                    secret: false,
                    json: Vec::new(),
                }],
                value: None,
            });
        }
        let name = (variants.iter().map(|v| v.name.as_str()))
            .collect::<Vec<_>>()
            .join(" | ");
        Ok(self.shapes.intern(Shape::Union { name, variants }))
    }

    /// Member type `m` as code writes it.
    fn member_name(&self, m: &Ty) -> String {
        let u = &self.c.unions;
        u.union_tag(m)
            .map_or_else(|| "?".to_string(), |t| u.names[t as usize].clone())
    }

    /// The variants of `ty` when it is an inline union.
    pub(crate) fn members_of(&self, ty: Type) -> Option<Vec<VariantShape>> {
        match self.shapes.shape(ty) {
            Some(Shape::Union { name, variants }) if is_inline_union(name) => {
                Some(variants.clone())
            }
            _ => None,
        }
    }

    /// `e` as inline union `want`: the member of its type, or from
    /// another inline union, the same member of `want`.
    pub(crate) fn make_member(&mut self, e: ir::Expr, want: Type) -> Lowered<ir::Expr> {
        let line = e.line;
        // Code that leaves (`return` in a `catch`) gives no value at all.
        if e.ty == Type::Unit {
            return Ok(expr(e.kind, want, line));
        }
        let variants = self.members_of(want).unwrap_or_default();
        if let Some(from) = self.members_of(e.ty) {
            return Ok(self.rewrap(e, &from, want, &variants));
        }
        let index = match variants.iter().position(|v| v.fields[0].ty == e.ty) {
            Some(i) => i,
            None => {
                // A value of a type that implements a member interface.
                let iface = variants.iter().position(|v| {
                    matches!(self.shapes.shape(v.fields[0].ty), Some(Shape::Iface { .. }))
                });
                let Some(i) = iface else {
                    return Err(Unsupported {
                        feature: "this value in an inline union".to_string(),
                        line,
                    });
                };
                let boxed = self.coerce(e, variants[i].fields[0].ty)?;
                return Ok(member(i, boxed, want, line));
            }
        };
        Ok(member(index, e, want, line))
    }

    /// The value of inline union `e` (variants `from`) as inline union
    /// `want` (variants `to`): each member kept, by its name.
    fn rewrap(
        &mut self,
        e: ir::Expr,
        from: &[VariantShape],
        want: Type,
        to: &[VariantShape],
    ) -> ir::Expr {
        let line = e.line;
        let tmp = self.new_local(e.ty);
        let mut value = expr(
            K::Panic("an inline union holds a member it can't".to_string()),
            want,
            line,
        );
        for (i, v) in from.iter().enumerate().rev() {
            let Some(j) = to.iter().position(|t| t.name == v.name) else {
                continue;
            };
            let inner = self.read_member(self.local_expr(tmp, line), v.fields[0].ty);
            let made = member(j, inner, want, line);
            let has = expr(
                K::HasVariant(Box::new(self.local_expr(tmp, line)), i as u32),
                Type::Bool,
                line,
            );
            value = expr(K::If(Box::new(has), plain(made), plain(value)), want, line);
        }
        let block = Block {
            stmts: vec![Stmt::Let(tmp, e)],
            value: Some(Box::new(value)),
        };
        expr(K::Block(block), want, line)
    }

    /// The member value inside inline union `e`, of type `ty`.
    fn read_member(&self, e: ir::Expr, ty: Type) -> ir::Expr {
        let line = e.line;
        expr(K::GetField(Box::new(e), 0), ty, line)
    }

    /// A name `is` narrowed (spec 2.15), read as its narrowed type
    /// `want`: an inline union's member read out, one of fewer members,
    /// or an interface value's concrete value.
    pub(crate) fn read_narrowed(&mut self, e: ir::Expr, want: Type) -> Lowered<ir::Expr> {
        if e.ty == want {
            return Ok(e);
        }
        let line = e.line;
        if self.members_of(e.ty).is_some() {
            return match self.members_of(want) {
                Some(_) => self.make_member(e, want),
                None => Ok(self.read_member(e, want)),
            };
        }
        match (
            self.shapes.shape(e.ty).cloned(),
            self.shapes.shape(want).cloned(),
        ) {
            (Some(Shape::Iface { .. }), _) => Ok(self.read_member(e, want)),
            (Some(Shape::Optional(from)), Some(Shape::Optional(to)))
                if self.members_of(from).is_some() =>
            {
                let tmp = self.new_local(e.ty);
                let inner = expr(K::Unwrap(Box::new(self.local_expr(tmp, line))), from, line);
                let read = self.read_narrowed(inner, to)?;
                let some = expr(K::Some(Box::new(read)), want, line);
                let has = expr(
                    K::IsSome(Box::new(self.local_expr(tmp, line))),
                    Type::Bool,
                    line,
                );
                let none = expr(K::None, want, line);
                let pick = expr(K::If(Box::new(has), plain(some), plain(none)), want, line);
                Ok(expr(
                    K::Block(Block {
                        stmts: vec![Stmt::Let(tmp, e)],
                        value: Some(Box::new(pick)),
                    }),
                    want,
                    line,
                ))
            }
            // `x is String` on an optional inline union: present, then
            // that member.
            (Some(Shape::Optional(from)), _) if self.members_of(from).is_some() => {
                let present = expr(K::Unwrap(Box::new(e)), from, line);
                self.read_narrowed(present, want)
            }
            _ => Ok(e),
        }
    }

    /// Whether a value of type `own` may be read as a narrower type: an
    /// inline union, an optional one, or an interface value.
    pub(crate) fn narrowable(&self, own: Type) -> bool {
        match self.shapes.shape(own) {
            Some(Shape::Iface { .. }) => true,
            Some(Shape::Optional(inner)) => self.members_of(*inner).is_some(),
            _ => self.members_of(own).is_some(),
        }
    }

    /// `e`, an optional of a member or of fewer members, as the optional
    /// of inline union `want`.
    pub(crate) fn optional_into_member(&mut self, e: ir::Expr, want: Type) -> Lowered<ir::Expr> {
        let line = e.line;
        if matches!(e.kind, K::None) {
            return Ok(expr(K::None, want, line));
        }
        let (Some(Shape::Optional(from)), Some(Shape::Optional(to))) = (
            self.shapes.shape(e.ty).cloned(),
            self.shapes.shape(want).cloned(),
        ) else {
            return Ok(e);
        };
        let tmp = self.new_local(e.ty);
        let inner = expr(K::Unwrap(Box::new(self.local_expr(tmp, line))), from, line);
        let made = self.make_member(inner, to)?;
        let some = expr(K::Some(Box::new(made)), want, line);
        let has = expr(
            K::IsSome(Box::new(self.local_expr(tmp, line))),
            Type::Bool,
            line,
        );
        let none = expr(K::None, want, line);
        let pick = expr(K::If(Box::new(has), plain(some), plain(none)), want, line);
        Ok(expr(
            K::Block(Block {
                stmts: vec![Stmt::Let(tmp, e)],
                value: Some(Box::new(pick)),
            }),
            want,
            line,
        ))
    }

    /// The variant of inline union `ty` that holds the member with `tag`.
    pub(crate) fn member_index(&self, ty: Type, tag: u32) -> Option<u32> {
        let name = &self.c.unions.names[tag as usize];
        let variants = self.members_of(ty)?;
        variants
            .iter()
            .position(|v| v.name == *name)
            .map(|i| i as u32)
    }

    /// Whether `value` passes type check `test`: an inline union's
    /// member, or one of several, a declared union's variant, or the type
    /// an interface value holds (spec 2.6, 2.15). `value` is read once per
    /// member, so it is a plain read.
    pub(crate) fn type_cond(
        &mut self,
        value: ir::Expr,
        test: &TypeTest,
        at: Span,
    ) -> Lowered<ir::Expr> {
        let line = value.line;
        let has =
            |value: ir::Expr, i: u32| expr(K::HasVariant(Box::new(value), i), Type::Bool, line);
        Ok(match test {
            TypeTest::Member(tag) => {
                let i = (self.member_index(value.ty, *tag))
                    .ok_or_else(|| self.unsupported("this type check", at))?;
                has(value, i)
            }
            TypeTest::Members(tags) => {
                let mut found: Option<ir::Expr> = None;
                for tag in tags {
                    let i = (self.member_index(value.ty, *tag))
                        .ok_or_else(|| self.unsupported("this type check", at))?;
                    let one = has(value.clone(), i);
                    found = Some(match found {
                        Some(f) => expr(K::Or(Box::new(f), Box::new(one)), Type::Bool, line),
                        None => one,
                    });
                }
                found.ok_or_else(|| self.unsupported("this type check", at))?
            }
            TypeTest::Variant(name) => {
                let Some(Shape::Union { variants, .. }) = self.shapes.shape(value.ty) else {
                    return Err(self.unsupported("this type check", at));
                };
                let i = (variants.iter().position(|v| v.name == *name))
                    .ok_or_else(|| self.unsupported("this variant", at))?;
                has(value, i as u32)
            }
            TypeTest::Type(t) => {
                let t = self.kir_type(t, at)?;
                let code = expr(K::GetField(Box::new(value), 1), Type::I64, line);
                let want = expr(K::Int(ir::type_code(t) as i128), Type::I64, line);
                expr(
                    K::Binary(ir::BinOp::Eq, Box::new(code), Box::new(want)),
                    Type::Bool,
                    line,
                )
            }
            TypeTest::Always(b) => expr(K::Bool(*b), Type::Bool, line),
            TypeTest::Generic(t) => {
                let test = self.c.unions.generic_test(&self.with_types(t));
                return self.type_cond(value, &test, at);
            }
        })
    }

    /// The value a type pattern names once `value` passed `test`: the
    /// member read out, the smaller union (`v: Int | String`), or an
    /// interface value's concrete value (spec 2.6, 2.15).
    pub(crate) fn type_bound(
        &mut self,
        value: ir::Expr,
        test: &TypeTest,
        at: Span,
    ) -> Lowered<ir::Expr> {
        match test {
            TypeTest::Member(tag) => {
                let variants = self.members_of(value.ty).unwrap_or_default();
                let i = (self.member_index(value.ty, *tag))
                    .ok_or_else(|| self.unsupported("this pattern", at))?;
                let ty = variants[i as usize].fields[0].ty;
                Ok(self.read_member(value, ty))
            }
            TypeTest::Members(tags) => {
                let members = &self.c.unions.members;
                let taken = tags.iter().map(|t| members[*t as usize].clone()).collect();
                let want = self.kir_type(&Ty::Union(taken), at)?;
                self.make_member(value, want)
            }
            TypeTest::Type(t) => {
                let ty = self.kir_type(t, at)?;
                Ok(self.read_member(value, ty))
            }
            // In this copy of a generic function (spec 2.23).
            TypeTest::Generic(t) => {
                let test = self.c.unions.generic_test(&self.with_types(t));
                self.type_bound(value, &test, at)
            }
            _ => Err(self.unsupported("this pattern", at)),
        }
    }

    /// `x is T` (spec 2.15), `x` already lowered.
    pub(crate) fn is_test(&mut self, x: ir::Expr, at: Span) -> Lowered<ir::Expr> {
        let line = x.line;
        let test = (self.c.unions.tests.get(&(at.start, at.end)).cloned())
            .ok_or_else(|| self.unsupported("this type check", at))?;
        let tmp = self.new_local(x.ty);
        let value = self.local_expr(tmp, line);
        let (value, optional) = match self.shapes.shape(x.ty).cloned() {
            Some(Shape::Optional(inner)) => (expr(K::Unwrap(Box::new(value)), inner, line), true),
            _ => (value, false),
        };
        let found = self.type_cond(value, &test, at)?;
        let found = match optional {
            true => {
                let some = expr(
                    K::IsSome(Box::new(self.local_expr(tmp, line))),
                    Type::Bool,
                    line,
                );
                expr(K::And(Box::new(some), Box::new(found)), Type::Bool, line)
            }
            false => found,
        };
        Ok(expr(
            K::Block(Block {
                stmts: vec![Stmt::Let(tmp, x)],
                value: Some(Box::new(found)),
            }),
            Type::Bool,
            line,
        ))
    }
}

/// Variant `index` of inline union `want`, holding `value`.
fn member(index: usize, value: ir::Expr, want: Type, line: u32) -> ir::Expr {
    expr(
        K::Record {
            variant: index as u32,
            fields: vec![value],
        },
        want,
        line,
    )
}

/// A block whose value is `e`.
pub(crate) fn plain(e: ir::Expr) -> Block {
    Block {
        stmts: Vec::new(),
        value: Some(Box::new(e)),
    }
}
