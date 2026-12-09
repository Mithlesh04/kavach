// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `gpu.pipeline(v, f)` and a frame's draws (spec 15.3, decision 0106).
//! A pipeline is its number: `DrawPipeline` takes the two gpu fns, as
//! closures, and the WGSL the backend writes for them (`attach` in
//! `compiler/backend/wgsl`). A draw takes the frame, the pipeline, and its
//! vertices, instances, shared value, textures, indices and commands as
//! one tuple.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, Shape, Type};

impl<'a> Lowerer<'a> {
    pub(crate) fn draw_call(
        &mut self,
        name: &str,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let mut values = Vec::new();
        for a in args
            .iter()
            .filter(|a| name != "pipeline" || a.name.is_none())
        {
            values.push(self.expr(&a.value)?);
        }
        if name == "pipeline" {
            // Until the backend writes the module: the two fns' definitions,
            // by which `kavach run` gives the interpreter the module, then
            // `depth` when it has depth (`depth:` is `true` or `false`), and
            // its shape and blending unless they are the defaults
            // (`shape: Shape.Lines`, `blend: Blend.Add`): `12 14 lines add`.
            let def = |a: &ast::Arg| match &a.value.kind {
                ast::ExprKind::Name(id) => self.c.resolution.uses.get(&id.span.start).copied(),
                _ => None,
            };
            let positional: Vec<&ast::Arg> = args.iter().filter(|a| a.name.is_none()).collect();
            let mut key = match positional[..] {
                [v, f] => format!("{} {}", def(v).unwrap_or(0), def(f).unwrap_or(0)),
                _ => String::new(),
            };
            let named = |n: &str| {
                args.iter()
                    .find(|a| a.name.as_ref().is_some_and(|x| x.name == n))
            };
            if named("depth").is_some_and(|a| matches!(a.value.kind, ast::ExprKind::Bool(true))) {
                key.push_str(" depth");
            }
            for (option, default) in [("shape", "Triangles"), ("blend", "Over")] {
                if let Some(a) = named(option)
                    && let ast::ExprKind::Field { name, .. } = &a.value.kind
                    && name.name != default
                {
                    key.push(' ');
                    key.push_str(&name.name.to_lowercase());
                }
            }
            let text = self.str_type();
            values.push(self.at(K::Str(key), text, line));
            return Ok(self.at(K::Rt(RtOp::DrawPipeline, values), Type::I64, line));
        }
        if values.len() != 8 {
            return Err(self.unsupported("this draw", span));
        }
        let rest = values.split_off(2);
        let tuple = self.shapes_intern(Shape::Tuple(rest.iter().map(|v| v.ty).collect()));
        values.push(self.at(K::Tuple(rest), tuple, line));
        Ok(self.at(K::Rt(RtOp::DrawDraw, values), ty, line))
    }
}

impl<'a> Lowerer<'a> {
    /// `frame.draw(p, vertices, instances:, shared:, textures:, indices:,
    /// draws:)` (spec 15.3, 15.7), lowered here rather than through `Frame.draw` in
    /// `std/gpu.kav`, whose defaults have the pipeline's types: an instance
    /// or shared value not given is an empty list or `none` of them,
    /// textures not given an empty list, and indices and commands not
    /// given `none`. `None` for any other call.
    pub(crate) fn frame_draw(
        &mut self,
        base: &'a ast::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<Option<ir::Expr>> {
        use kavach_checker::Ty;
        let typed = |e: &ast::Expr| self.c.expr_types.get(&(e.span.start, e.span.end)).cloned();
        match typed(base) {
            Some(Ty::Adt(d, _)) if self.c.resolution.defs[d].name == "Frame" => {}
            _ => return Ok(None),
        }
        let positional: Vec<&ast::Arg> = args.iter().filter(|a| a.name.is_none()).collect();
        let named = |n: &str| {
            args.iter()
                .find(|a| a.name.as_ref().is_some_and(|x| x.name == n))
        };
        let ([p, vertices], Some(Ty::Builtin("Pipeline", inputs))) =
            (&positional[..], typed(&positional[0].value))
        else {
            return Ok(None);
        };
        let frame = self.expr(base)?;
        let frame = self.at(K::GetField(Box::new(frame), 0), Type::I64, line);
        let pipeline = self.expr(&p.value)?;
        let vertices = self.expr(&vertices.value)?;
        let span = p.value.span;
        let instances = match named("instances") {
            Some(a) => self.expr(&a.value)?,
            None => {
                let t = self.kir_type(&Ty::List(Box::new(inputs[1].clone())), span)?;
                self.at(K::List(Vec::new()), t, line)
            }
        };
        let shared_ty = self.kir_type(&Ty::Optional(Box::new(inputs[2].clone())), span)?;
        let shared = match named("shared") {
            Some(a) => {
                let v = self.expr(&a.value)?;
                self.coerce(v, shared_ty)?
            }
            None => self.at(K::None, shared_ty, line),
        };
        let textures = match named("textures") {
            Some(a) => self.expr(&a.value)?,
            None => {
                let Some(def) = self.c.resolution.std_type("Texture") else {
                    return Ok(None);
                };
                let texture = Ty::Adt(def, Vec::new());
                let t = self.kir_type(&Ty::List(Box::new(texture)), span)?;
                self.at(K::List(Vec::new()), t, line)
            }
        };
        let indices_ty = self.kir_type(
            &Ty::Optional(Box::new(Ty::List(Box::new(Ty::Prim(
                kavach_checker::Prim::UInt32,
            ))))),
            span,
        )?;
        let indices = match named("indices") {
            Some(a) => {
                let v = self.expr(&a.value)?;
                self.coerce(v, indices_ty)?
            }
            None => self.at(K::None, indices_ty, line),
        };
        let Some(command) = self.c.resolution.std_type("DrawCommand") else {
            return Ok(None);
        };
        let draws_ty = self.kir_type(
            &Ty::Optional(Box::new(Ty::List(Box::new(Ty::Adt(command, Vec::new()))))),
            span,
        )?;
        let draws = match named("draws") {
            Some(a) => {
                let v = self.expr(&a.value)?;
                self.coerce(v, draws_ty)?
            }
            None => self.at(K::None, draws_ty, line),
        };
        let rest = vec![vertices, instances, shared, textures, indices, draws];
        let tuple = self.shapes_intern(Shape::Tuple(rest.iter().map(|v| v.ty).collect()));
        let parts = self.at(K::Tuple(rest), tuple, line);
        Ok(Some(self.at(
            K::Rt(RtOp::DrawDraw, vec![frame, pipeline, parts]),
            ty,
            line,
        )))
    }
}
