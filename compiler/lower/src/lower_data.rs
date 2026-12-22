// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering data: calls and methods, records and variants, fields, and
//! `match` with patterns.

use crate::lower::{Lowered, Lowerer};
use crate::lower_expr::wrap;
use kavach_ast::{self as ast, ExprKind, ItemKind, TypeBody};
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};
use kavach_resolver::{DefId, DefKind};

/// What `construct_given` asks for each field: its value, by index and
/// name, with where it was written among the arguments (spec 3.10), or
/// `None` for its default.
pub(crate) type GivenField<'g, 'a> =
    dyn FnMut(&mut Lowerer<'a>, usize, &str) -> Lowered<Option<(ir::Expr, Option<usize>)>> + 'g;

impl<'a> Lowerer<'a> {
    /// A record (`variant` is `None`) or a union variant, from named arguments.
    pub(crate) fn construct(
        &mut self,
        def: DefId,
        variant: Option<&str>,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        self.construct_given(def, variant, ty, line, span, &mut |l, i, name| {
            // Where field `i`, named `name`, was written among the arguments.
            let at = (args.iter())
                .position(|a| a.name.as_ref().is_some_and(|n| n.name == name))
                .or_else(|| args.get(i).filter(|a| a.name.is_none()).map(|_| i));
            at.map(|j| Ok((l.expr(&args[j].value)?, Some(j))))
                .transpose()
        })
    }

    /// `construct`, with field `i` named `name` given by `given` (`None`:
    /// its default): from lowered values, as a tagged template's. The
    /// values are worked out in the order they were written (spec 3.10).
    pub(crate) fn construct_given(
        &mut self,
        def: DefId,
        variant: Option<&str>,
        ty: Type,
        line: u32,
        span: ast::Span,
        given: &mut GivenField<'_, 'a>,
    ) -> Lowered<ir::Expr> {
        let decl_span = self.c.resolution.defs[def].span;
        let decl = self.c.file.items.iter().find_map(|item| match &item.kind {
            ItemKind::Type(t) if Some(t.name.span) == decl_span => Some(t),
            _ => None,
        });
        let Some(decl) = decl else {
            return Err(self.unsupported("this type", span));
        };
        // A distinct type is the value it holds (spec 2.21).
        if let (TypeBody::Record(r), None) = (&decl.body, variant)
            && r.distinct
        {
            return match given(self, 0, "value")? {
                Some((v, _)) => self.coerce(v, ty),
                None => Err(self.unsupported("this constructor", span)),
            };
        }
        // A C union, from the one field given (spec 10.7).
        if let (TypeBody::Record(r), None) = (&decl.body, variant)
            && r.c_union
        {
            for (i, f) in r.fields.iter().enumerate() {
                if let Some((v, _)) = given(self, i, &f.name.name)? {
                    return self.c_union_value(ty, i, v, line);
                }
            }
            return Err(self.unsupported("this C union", span));
        }
        let (index, fields): (u32, &'a [ast::Field]) = match (&decl.body, variant) {
            (TypeBody::Record(r), None) => (0, &r.fields),
            (TypeBody::Union(vs), Some(v)) => match vs.iter().position(|x| x.name.name == v) {
                Some(i) => (i as u32, &vs[i].fields),
                None => return Err(self.unsupported("this variant", span)),
            },
            _ => return Err(self.unsupported("this constructor", span)),
        };
        // The field types of this type (and its type arguments).
        let types: Vec<Type> = match self.shapes.shape(ty) {
            Some(Shape::Record { fields, .. }) => fields.iter().map(|f| f.ty).collect(),
            Some(Shape::Union { variants, .. }) => variants[index as usize]
                .fields
                .iter()
                .map(|f| f.ty)
                .collect(),
            _ => return Err(self.unsupported("this constructor", span)),
        };
        let mut values = Vec::new();
        let (mut at, mut acts) = (Vec::new(), Vec::new());
        for (i, f) in fields.iter().enumerate() {
            let value = match (given(self, i, &f.name.name)?, &f.default) {
                (Some((v, written)), _) => {
                    at.push(written);
                    v
                }
                (None, Some(d)) => {
                    at.push(None);
                    self.note_type_at(span);
                    self.field_default(d, ty)?
                }
                (None, None) => return Err(self.unsupported("this constructor", span)),
            };
            acts.push(crate::lower_order::may_act(&value));
            values.push(self.coerce(value, types[i])?);
        }
        self.in_written_order(&mut values, &at, &acts);
        let record = ir::Expr {
            kind: K::Record {
                variant: index,
                fields: values,
            },
            ty,
            line,
        };
        if variant.is_some() {
            return Ok(record);
        }
        self.note_type_at(span);
        // Made under `try` or `catch`: a broken invariant fails (7.3).
        if self.checked_ctor == Some((span.start, span.end)) {
            return self.with_invariant_error(record);
        }
        self.with_invariants(record)
    }

    /// `value` made under `try` or `catch` (spec 7.3): an invariant that
    /// doesn't hold sets the error `outcome` reads (`pending_error`) to
    /// its text, the first one kept, instead of panicking.
    fn with_invariant_error(&mut self, value: ir::Expr) -> Lowered<ir::Expr> {
        let Some(def) = self.shapes.def_of(value.ty) else {
            return Ok(value);
        };
        let invariants = self.invariants_of(value.ty);
        let name = self.c.resolution.defs[def].name.clone();
        let (ty, line) = (value.ty, value.line);
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let (err_ty, text_ty) = (self.error_type(), self.str_type());
        let (tmp, error) = (self.new_local(ty), self.new_local(err_ty));
        let mut stmts = vec![Stmt::Let(tmp, value), Stmt::Let(error, at(K::None, err_ty))];
        let outer = self.enter_invariant(tmp, ty);
        for inv in invariants {
            let cond = match self.expr(inv) {
                Ok(c) => c,
                Err(e) => {
                    self.leave_invariant(outer);
                    return Err(e);
                }
            };
            // The text stays text: an error shows as its own value.
            let text = format!("invariant of `{name}` failed: {}", self.text(inv.span));
            let set = at(
                K::Assign(error, Box::new(at(K::Str(text), text_ty))),
                Type::Unit,
            );
            let broken = at(K::Unary(ir::UnOp::Not, Box::new(cond)), Type::Bool);
            let first = self.succeeded(error, line);
            let both = at(K::And(Box::new(broken), Box::new(first)), Type::Bool);
            let then = Block {
                stmts: vec![Stmt::Expr(set)],
                value: None,
            };
            stmts.push(Stmt::Expr(at(
                K::If(Box::new(both), then, Block::default()),
                Type::Unit,
            )));
        }
        self.leave_invariant(outer);
        self.pending_error = Some(error);
        let value = Some(Box::new(self.local_expr(tmp, line)));
        Ok(at(K::Block(Block { stmts, value }), ty))
    }

    /// Default `d` of a field of a value of type `ty`: a default of
    /// generic type (`items: [Item<S>] = []`) takes `ty`'s arguments.
    pub(crate) fn field_default(&mut self, d: &'a ast::Expr, ty: Type) -> Lowered<ir::Expr> {
        let outer = self.enter_type(ty);
        let value = self.expr(d);
        self.leave_type(outer);
        value
    }

    /// `value` (a new or changed record), after checking its type's
    /// invariants (spec 7.3): a false one panics with the contract.
    pub(crate) fn with_invariants(&mut self, value: ir::Expr) -> Lowered<ir::Expr> {
        self.with_invariants_on(value, None)
    }
    /// A variant of the union type `ty`, by name.
    pub(crate) fn variant_value(
        &mut self,
        ty: Type,
        name: &str,
        fields: Vec<ir::Expr>,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        match self.shapes.shape(ty) {
            Some(Shape::Union { variants, .. }) => {
                match variants.iter().position(|v| v.name == name) {
                    Some(i) => Ok(ir::Expr {
                        kind: K::Record {
                            variant: i as u32,
                            fields,
                        },
                        ty,
                        line,
                    }),
                    None => Err(self.unsupported("this variant", span)),
                }
            }
            _ => Err(self.unsupported("this variant", span)),
        }
    }
    pub(crate) fn field(
        &mut self,
        base: &'a ast::Expr,
        name: &'a ast::Ident,
        optional: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        if let Some(f) = self.type_function(base, name, ty)? {
            return Ok(f);
        }
        // `5.seconds` (spec 14.4): a `Duration` of `5 * 1000` ms.
        let unit = kavach_checker::DURATION_UNITS
            .iter()
            .find(|(u, _)| *u == name.name);
        let int_base = matches!(
            self.value_ty(base),
            Some(kavach_checker::Ty::Prim(kavach_checker::Prim::Int))
        ) || matches!(base.kind, ExprKind::Int(_));
        if let (Some((_, factor)), true) = (unit, int_base) {
            let n = self.expr(base)?;
            let n = self.coerce(n, Type::I64)?;
            let factor = ir::Expr {
                kind: K::Int(*factor as i128),
                ty: Type::I64,
                line,
            };
            let ms = ir::Expr {
                kind: K::Binary(ir::BinOp::Mul, Box::new(n), Box::new(factor)),
                ty: Type::I64,
                line,
            };
            return Ok(ir::Expr {
                kind: K::Record {
                    variant: 0,
                    fields: vec![ms],
                },
                ty,
                line,
            });
        }
        if let ExprKind::Name(id) = &base.kind {
            let def = self.c.resolution.uses.get(&id.span.start).copied();
            if let Some(module) = def.and_then(|d| self.std_modules.get(&d)).cloned() {
                return self.std_constant(&module, &name.name, name.span);
            }
            if def.is_some_and(|d| self.c.resolution.defs[d].kind == DefKind::Type) {
                return self.variant_value(ty, &name.name, Vec::new(), line, name.span);
            }
        }
        if !optional
            && !self.distinct_expr(base)
            && let Some(number) = self.const_field(base, name, ty, line)?
        {
            return Ok(number);
        }
        let value = self.expr(base)?;
        // A distinct type's `value` is itself (spec 2.21).
        if self.distinct_expr(base) {
            return self.coerce(value, ty);
        }
        if !optional {
            let (index, _) = self.field_index(value.ty, &name.name, name.span)?;
            return Ok(self.read_field(value, index, ty, line));
        }
        // `a?.b`: `none` stays `none`; otherwise the field, as an optional.
        let Some(Shape::Optional(inner)) = self.shapes.shape(value.ty).cloned() else {
            return Err(self.unsupported("`?.` here", name.span));
        };
        let (index, field_ty) = self.field_index(inner, &name.name, name.span)?;
        let tmp = self.new_local(value.ty);
        let present = ir::Expr {
            kind: K::IsSome(Box::new(self.local_expr(tmp, line))),
            ty: Type::Bool,
            line,
        };
        let inside = ir::Expr {
            kind: K::Unwrap(Box::new(self.local_expr(tmp, line))),
            ty: inner,
            line,
        };
        let got = ir::Expr {
            kind: K::GetField(Box::new(inside), index),
            ty: field_ty,
            line,
        };
        let got = self.coerce(got, ty)?;
        let none = ir::Expr {
            kind: K::None,
            ty,
            line,
        };
        let choice = ir::Expr {
            kind: K::If(Box::new(present), wrap(got, true), wrap(none, true)),
            ty,
            line,
        };
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(tmp, value)],
                value: Some(Box::new(choice)),
            }),
            ty,
            line,
        })
    }
    /// Field `index` of record `value`. Read straight from a `Shared`
    /// value's `get()` (`s.get().a.b`), it is read under the lock, and
    /// only the field is copied for this task (`RtOp::SharedField`), not
    /// the whole value (spec 6.2): up to four fields deep, of records
    /// with fewer than 65,535 fields and no `drop`.
    fn read_field(&self, value: ir::Expr, index: u32, ty: Type, line: u32) -> ir::Expr {
        let record = matches!(
            self.shapes.shape(value.ty),
            Some(Shape::Record { drop: false, .. })
        );
        let path = match &value.kind {
            _ if !record || index >= 0xFFFF || !self.passes.on("shared_fields") => None,
            K::Rt(kavach_kir::RtOp::SharedGet, args) if args.len() == 1 => Some(0),
            K::Rt(kavach_kir::RtOp::SharedField, args) => match args[1].kind {
                K::Int(p) if (p as u64) >> 48 == 0 => Some(p as u64),
                _ => None,
            },
            _ => None,
        };
        let Some(path) = path else {
            return ir::Expr {
                kind: K::GetField(Box::new(value), index),
                ty,
                line,
            };
        };
        let K::Rt(_, mut args) = value.kind else {
            unreachable!("a `Shared` value's read")
        };
        let depth = (64 - path.leading_zeros()).div_ceil(16);
        let path = path | (u64::from(index) + 1) << (16 * depth);
        let path = ir::Expr {
            kind: K::Int(path as i128),
            ty: Type::I64,
            line,
        };
        args.truncate(1);
        args.push(path);
        ir::Expr {
            kind: K::Rt(kavach_kir::RtOp::SharedField, args),
            ty,
            line,
        }
    }

    /// The index and type of a record field.
    pub(crate) fn field_index(
        &self,
        ty: Type,
        name: &str,
        span: ast::Span,
    ) -> Lowered<(u32, Type)> {
        match self.shapes.shape(ty) {
            Some(Shape::Record { fields, .. }) => fields
                .iter()
                .position(|f| f.name == name)
                .map(|i| (i as u32, fields[i].ty))
                .ok_or_else(|| self.unsupported(format!("the field `{name}`"), span)),
            _ => Err(self.unsupported(format!("the field `{name}` here"), span)),
        }
    }
}
