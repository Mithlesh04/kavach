// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tagged literals whose checker gives the value, in native code (spec
//! 10.15, decision 0163): the value the checker gave while the program
//! was compiled, made from constants where the literal is, as a text
//! literal is. The checker doesn't run and the text isn't read.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_driver::Constant;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};

impl<'a> Lowerer<'a> {
    /// The value of the tagged literal of type `ty` whose text is `args`,
    /// when its checker gave one; `None` for any other.
    pub(crate) fn literal_value(
        &mut self,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Option<Lowered<ir::Expr>> {
        let at = args.first()?.value.span;
        let c = self.c;
        let found = (c.literal_values.get()).and_then(|m| m.get(&(at.start, at.end)));
        if let Some(constant) = found {
            return Some(self.constant(constant, ty, line, span));
        }
        // Only a program whose literals weren't checked gets here.
        let gives = c.literal_uses.iter().any(|u| u.span == at && u.gives);
        gives.then(|| Err(self.unsupported("a tagged literal whose value wasn't worked out", span)))
    }

    /// `constant` as an expression of type `ty`.
    fn constant(
        &mut self,
        constant: &'a Constant,
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let at = |kind| ir::Expr { kind, ty, line };
        Ok(match constant {
            Constant::Int(n, _) => at(K::Int(*n)),
            Constant::Float(f) => at(K::Float(*f)),
            Constant::Float32(f) => at(K::Float(f64::from(*f))),
            Constant::Bool(b) => at(K::Bool(*b)),
            Constant::Char(ch) => at(K::Char(*ch)),
            Constant::Str(s) => at(K::Str(s.clone())),
            Constant::List(items) => {
                let Some(Shape::List(item)) = self.shapes.shape(ty).cloned() else {
                    return Err(self.unsupported("this tagged literal's value", span));
                };
                let mut values = Vec::new();
                for i in items {
                    values.push(self.constant(i, item, line, span)?);
                }
                at(K::List(values))
            }
            Constant::Record {
                def,
                variant,
                fields,
            } => {
                let types: Vec<Type> = match (self.shapes.shape(ty), variant) {
                    (Some(Shape::Record { fields, .. }), None) => {
                        fields.iter().map(|f| f.ty).collect()
                    }
                    (Some(Shape::Union { variants, .. }), Some(v)) => (variants.iter())
                        .find(|x| x.name == *v)
                        .map(|x| x.fields.iter().map(|f| f.ty).collect())
                        .unwrap_or_default(),
                    _ => return Err(self.unsupported("this tagged literal's value", span)),
                };
                let mut values = Vec::new();
                for (field, t) in fields.iter().zip(types) {
                    values.push(Some(self.constant(field, t, line, span)?));
                }
                self.construct_given(*def, variant.as_deref(), ty, line, span, &mut |_, i, _| {
                    Ok(values.get_mut(i).and_then(Option::take).map(|v| (v, None)))
                })?
            }
        })
    }
}
