// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.reflect` in native code (spec 14.32): the compiler worked each
//! answer out while compiling. `x.has_member(name)` is its `Bool`;
//! `T.members()` and `m.members()` pass its JSON to `std.reflect`'s
//! `members_from`.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::{TypeName, TypeOf};
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// The answer to reflection call `e` of type `ty`, if it is one.
    pub(crate) fn reflected(&mut self, e: &'a ast::Expr, ty: Type) -> Option<Lowered<ir::Expr>> {
        let at = (e.span.start, e.span.end);
        let line = self.line(e.span);
        if let Some(data) = self.c.embedded.get(&at) {
            return Some(Ok(self.embedded(data, ty, line)));
        }
        if let Some(answer) = self.c.unions.type_ofs.get(&at) {
            return Some(self.type_of(e, answer, ty));
        }
        if let Some(&has) = self.c.reflect_bools.get(&at) {
            return Some(Ok(ir::Expr {
                kind: K::Bool(has),
                ty: Type::Bool,
                line,
            }));
        }
        let text = self.c.reflect_texts.get(&at)?.clone();
        let reader = "members_from";
        let res = &self.c.resolution;
        let fid = self.fn_ids.iter().find_map(|(d, f)| {
            let def = &res.defs[*d];
            let module = def
                .span
                .map(|s| res.modules[res.module_at(s.start)].name.as_str());
            (def.name == reader && module == Some("std.reflect")).then_some(*f)
        })?;
        let text = ir::Expr {
            kind: K::Str(text),
            ty: self.str_type(),
            line,
        };
        Some(Ok(ir::Expr {
            kind: K::Call(fid, vec![text]),
            ty,
            line,
        }))
    }

    /// `reflect.type_of(x)` (spec 14.32): known while compiling, or the
    /// type of what `x` holds, an inline union's member by its variant,
    /// an interface value's by its type code.
    fn type_of(&mut self, e: &'a ast::Expr, answer: &TypeOf, ty: Type) -> Lowered<ir::Expr> {
        let line = self.line(e.span);
        let held = match answer {
            TypeOf::Known(t) => return self.type_value(t, ty, e.span),
            TypeOf::Held(held) => held.clone(),
            // Inside generic code: the answer for the type this copy
            // gives it (spec 14.32, `lower_unknown.rs`).
            TypeOf::Generic(t, cases) => {
                let whole = self.with_types(t);
                let Some((_, answer)) = cases.iter().find(|(c, _)| *c == whole) else {
                    return Err(self.unsupported("this `type_of` in generic code", e.span));
                };
                return self.type_of(e, answer, ty);
            }
            // What an `Unknown` holds (spec 2.23): each type it may hold.
            TypeOf::Unknown => (self.c.unions.unknown.iter())
                .map(|tag| self.c.unions.type_name(*tag))
                .collect(),
        };
        let ast::ExprKind::Call { args, .. } = &e.kind else {
            return Err(self.unsupported("this `type_of`", e.span));
        };
        let x = self.expr(&args[0].value)?;
        let tmp = self.new_local(x.ty);
        let members = self.members_of(x.ty);
        let mut value = ir::Expr {
            kind: K::Panic("`type_of` found no type for this value".to_string()),
            ty,
            line,
        };
        for t in held.iter().rev() {
            let at = self.local_expr(tmp, line);
            let test = match &members {
                Some(vs) => match vs.iter().position(|v| v.name == t.name) {
                    Some(i) => K::HasVariant(Box::new(at), i as u32),
                    None => continue,
                },
                None if matches!(self.shapes.shape(x.ty), Some(Shape::Iface { .. })) => {
                    let code = ir::type_code(self.kir_type(&t.ty, e.span)?);
                    let slot = Box::new(ir::Expr {
                        kind: K::GetField(Box::new(at), 1),
                        ty: Type::I64,
                        line,
                    });
                    let want = Box::new(ir::Expr {
                        kind: K::Int(code as i128),
                        ty: Type::I64,
                        line,
                    });
                    K::Binary(ir::BinOp::Eq, slot, want)
                }
                None => return Err(self.unsupported("this `type_of`", e.span)),
            };
            let made = self.type_value(t, ty, e.span)?;
            let block = |v| Block {
                stmts: Vec::new(),
                value: Some(Box::new(v)),
            };
            let test = ir::Expr {
                kind: test,
                ty: Type::Bool,
                line,
            };
            value = ir::Expr {
                kind: K::If(Box::new(test), block(made), block(value)),
                ty,
                line,
            };
        }
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts: vec![Stmt::Let(tmp, x)],
                value: Some(Box::new(value)),
            }),
            ty,
            line,
        })
    }

    /// The `std.reflect` `Type` named in `t`, of KIR type `ty`.
    pub(crate) fn type_value(
        &mut self,
        t: &TypeName,
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let res = &self.c.resolution;
        let fid = self.fn_ids.iter().find_map(|(d, f)| {
            let def = &res.defs[*d];
            let module = def
                .span
                .map(|s| res.modules[res.module_at(s.start)].name.as_str());
            (def.name == "type_from" && module == Some("std.reflect")).then_some(*f)
        });
        let fid =
            fid.ok_or_else(|| self.unsupported("`type_of` without `use std.reflect`", span))?;
        let str_ty = self.str_type();
        let text = |s: &str| ir::Expr {
            kind: K::Str(s.to_string()),
            ty: str_ty,
            line,
        };
        Ok(ir::Expr {
            kind: K::Call(fid, vec![text(&t.kind), text(&t.name)]),
            ty,
            line,
        })
    }
}
