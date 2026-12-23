// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every pipeline the checker found, made in one function kept as a root
//! (`lower_with_pipelines`), so the WGSL backend writes the shaders of a
//! pipeline made anywhere: in a `test` block, which lowering leaves out,
//! or in a method nothing else reaches (`kavach test`, spec 11.5). A
//! pipeline's shaders depend only on its two gpu fns and its depth.

use crate::Unsupported;
use crate::lower::{Lowered, Lowerer};
use kavach_ast::Span;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, ExprKind as K, FuncId, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// A function that makes each `gpu.pipeline(v, f)` the checker found,
    /// with and without depth. `None` when it would make none: a pair
    /// whose gpu fn wasn't lowered (it is in `failed`) is left out.
    pub(crate) fn pipeline_maker(
        &mut self,
        functions: &[ir::Function],
        failed: &[(FuncId, Unsupported)],
    ) -> Lowered<Option<FuncId>> {
        let mut pairs: Vec<_> = self.c.gpu_pipelines.values().copied().collect();
        pairs.sort_unstable();
        pairs.dedup();
        self.start_function(Type::Unit);
        let mut body = ir::Block::default();
        for (v, f) in pairs {
            let (Some(&vf), Some(&ff)) = (self.fn_ids.get(&v), self.fn_ids.get(&f)) else {
                continue;
            };
            if failed.iter().any(|(id, _)| *id == vf || *id == ff) {
                continue;
            }
            for depth in [false, true] {
                let mut args = Vec::new();
                for fid in [vf, ff] {
                    let ty = self.fn_type(&functions[fid as usize]);
                    args.push(self.function_value(fid, ty, Span::new(0, 0))?);
                }
                let key = if depth {
                    format!("{v} {f} depth")
                } else {
                    format!("{v} {f}")
                };
                let text = self.str_type();
                args.push(self.at(K::Str(key), text, 1));
                let made = self.at(K::Rt(RtOp::DrawPipeline, args), Type::I64, 1);
                body.stmts.push(Stmt::Expr(made));
            }
        }
        if body.stmts.is_empty() {
            return Ok(None);
        }
        let maker = ir::Function {
            name: "pipelines".into(),
            params: Vec::new(),
            ret: Type::Unit,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body,
            line: 1,
            fails: false,
            external: None,
            variadic: false,
        };
        Ok(Some(self.add_function(maker)))
    }

    /// The type of lowered function `f` as a value.
    fn fn_type(&mut self, f: &ir::Function) -> Type {
        let params = f.params.iter().map(|p| f.locals[*p as usize]).collect();
        self.shapes_intern(Shape::Func(params, f.ret, None))
    }
}

#[cfg(test)]
mod tests {
    use kavach_kir::RtOp;
    use kavach_kir::ir::{ExprKind, Program};

    /// The keys of the pipelines `p` makes.
    fn keys(p: &Program) -> Vec<String> {
        let mut out = Vec::new();
        for f in &p.functions {
            kavach_kir::walk::any_in_block(&f.body, &mut |e| {
                if let ExprKind::Rt(RtOp::DrawPipeline, args) = &e.kind
                    && let Some(ExprKind::Str(key)) = args.get(2).map(|a| &a.kind)
                {
                    out.push(key.clone());
                }
                false
            });
        }
        out
    }

    #[test]
    fn a_pipeline_made_only_in_a_test_block_is_made_by_the_maker() {
        let src = "use std.gpu\n\
            type Corner {\n    x: Float32\n}\n\
            type Spot {\n    position: (Float32, Float32, Float32, Float32)\n}\n\
            gpu vertex fn place(c: Corner) -> Spot {\n    Spot(position: (c.x, 0.0, 0.0, 1.0))\n}\n\
            gpu fragment fn white(s: Spot) -> (Float32, Float32, Float32, Float32) {\n    (1.0, 1.0, 1.0, 1.0)\n}\n\
            test \"makes one\" uses Window {\n    const p = gpu.pipeline(place, white)\n}\n";
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        assert!(!c.has_errors(), "{}", c.render());
        assert!(keys(&crate::lower(&c).expect("lowers")).is_empty());
        let made = keys(&crate::lower_with_pipelines(&c).expect("lowers"));
        assert_eq!(made.len(), 2, "{made:?}");
        assert!(made[1].ends_with(" depth") && made[1].starts_with(&made[0]));
    }
}
