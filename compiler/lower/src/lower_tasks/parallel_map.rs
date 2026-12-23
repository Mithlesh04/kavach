// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `items.parallel_map(f, max: m)` (spec 9.3): a loop that starts a
//! task for each item, around a closure holding the function and the
//! item, then a loop that waits for each task in order.

use super::{at, local};
use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Function, Local, Shape, Stmt, Type};

impl<'a> Lowerer<'a> {
    /// `items.parallel_map(f, max: m)` (spec 9.3), as the interpreter
    /// runs it: each item in a task of its own; before starting task
    /// `i`, task `i - m` is waited for (0: no limit); then every result
    /// in order.
    pub(crate) fn parallel_map(
        &mut self,
        list: ir::Expr,
        args: &'a [ast::Arg],
        ty: Type,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let line = self.line(span);
        let (Some(Shape::List(item_ty)), Some(Shape::List(out_item))) = (
            self.shapes.shape(list.ty).cloned(),
            self.shapes.shape(ty).cloned(),
        ) else {
            return Err(self.unsupported("`parallel_map` here", span));
        };
        let Some(f) = args.iter().find(|a| a.name.is_none()) else {
            return Err(self.unsupported("`parallel_map` without a function", span));
        };
        let f = &f.value;
        let max = match args
            .iter()
            .find(|a| a.name.as_ref().is_some_and(|n| n.name == "max"))
        {
            Some(a) => self.expr(&a.value)?,
            None => at(K::Int(0), Type::I64, line),
        };
        let fn_ty = match self.c.expr_types.get(&f.type_key()).cloned() {
            Some(t) => self.kir_type(&t, f.span)?,
            None => return Err(self.unsupported("this function", f.span)),
        };
        let fv = match &f.kind {
            ast::ExprKind::Lambda { .. } | ast::ExprKind::DotLambda(_) => {
                self.closure(f, fn_ty, line)?
            }
            _ => self.expr(f)?,
        };
        // A function that can fail (spec 5.2): each task gives its value
        // with its error beside it, so the error keeps its own type.
        let fails = self.fn_error(fn_ty).map(|own| self.held_error(own));
        let task_out = match fails {
            Some(err) => self.shapes_intern(Shape::Tuple(vec![out_item, err])),
            None => out_item,
        };
        // Each task's closure holds the function and its item.
        let env_ty = self.shapes_intern(Shape::Closure(vec![fn_ty, item_ty]));
        let saved = self.save_function(task_out);
        let env = self.new_local(env_ty);
        let field =
            |i: u32, t: Type| at(K::GetField(Box::new(local(env, env_ty, line)), i), t, line);
        let call = at(
            K::CallValue(Box::new(field(1, fn_ty)), vec![field(2, item_ty)]),
            out_item,
            line,
        );
        let task_body = match fails {
            Some(err) => {
                let (value, error) = (self.new_local(out_item), self.new_local(err));
                let both = vec![local(value, out_item, line), local(error, err, line)];
                Block {
                    stmts: vec![Stmt::LetResult { value, error, call }],
                    value: Some(Box::new(at(K::Tuple(both), task_out, line))),
                }
            }
            None => Block {
                stmts: Vec::new(),
                value: Some(Box::new(call)),
            },
        };
        let body = Function {
            name: "parallel_map task".into(),
            params: vec![env],
            ret: task_out,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body: task_body,
            line,
            fails: true,
            external: None,
            variadic: false,
        };
        self.restore_function(saved);
        let body = self.add_function(body);
        let saved = self.save_function(Type::Unit);
        let error_ty = self.error_type();
        let thunk = self.task_thunk(body, env_ty, task_out, error_ty, line);
        self.restore_function(saved);
        let thunk = self.add_function(thunk);

        let task_ty = self.shapes_intern(Shape::Task(task_out));
        let tasks_ty = self.list_type(task_ty);
        let error_ty = self.error_type();
        let (f_local, max_local, src) = (
            self.new_local(fn_ty),
            self.new_local(Type::I64),
            self.new_local(list.ty),
        );
        let (tasks, item, index) = (
            self.new_local(tasks_ty),
            self.new_local(item_ty),
            self.new_local(Type::I64),
        );
        let (out, task, j) = (
            self.new_local(ty),
            self.new_local(task_ty),
            self.new_local(Type::I64),
        );
        let (value, error, skipped) = (
            self.new_local(task_out),
            self.new_local(error_ty),
            self.new_local(task_out),
        );
        let int = |n| at(K::Int(n), Type::I64, line);
        let wait = |t: ir::Expr| at(K::Rt(RtOp::TaskWait, vec![t]), task_out, line);
        let push = |acc: Local, acc_ty: Type, v: ir::Expr| {
            let pushed = at(
                K::Rt(RtOp::ListPush, vec![local(acc, acc_ty, line), v]),
                acc_ty,
                line,
            );
            Stmt::Expr(at(K::Assign(acc, Box::new(pushed)), Type::Unit, line))
        };
        // Before task `i`: wait for task `i - max`.
        let full = at(
            K::And(
                Box::new(at(
                    K::Binary(
                        ir::BinOp::Gt,
                        Box::new(local(max_local, Type::I64, line)),
                        Box::new(int(0)),
                    ),
                    Type::Bool,
                    line,
                )),
                Box::new(at(
                    K::Binary(
                        ir::BinOp::Ge,
                        Box::new(local(index, Type::I64, line)),
                        Box::new(local(max_local, Type::I64, line)),
                    ),
                    Type::Bool,
                    line,
                )),
            ),
            Type::Bool,
            line,
        );
        let earlier = at(
            K::Index(
                Box::new(local(tasks, tasks_ty, line)),
                Box::new(at(
                    K::Binary(
                        ir::BinOp::Sub,
                        Box::new(local(index, Type::I64, line)),
                        Box::new(local(max_local, Type::I64, line)),
                    ),
                    Type::I64,
                    line,
                )),
            ),
            task_ty,
            line,
        );
        // A task's panic is a panic here (spec 9.3): with errors given
        // back beside the value, the only error a wait can give is that.
        let text = self.str_type();
        let prefix = at(K::Str("an item of `parallel_map` ".into()), text, line);
        let message = at(
            K::Format(vec![prefix, local(error, error_ty, line)]),
            text,
            line,
        );
        let panic = at(K::Rt(RtOp::PanicText, vec![message]), Type::Unit, line);
        let pass_panic = Stmt::Expr(at(
            K::If(
                Box::new(self.failed(error, line)),
                Block {
                    stmts: vec![Stmt::Expr(panic)],
                    value: None,
                },
                Block::default(),
            ),
            Type::Unit,
            line,
        ));
        let wait_earlier = K::If(
            Box::new(full),
            Block {
                stmts: vec![
                    Stmt::LetResult {
                        value: skipped,
                        error,
                        call: wait(earlier),
                    },
                    pass_panic.clone(),
                ],
                value: None,
            },
            Block::default(),
        );
        let closure = K::Closure {
            func: thunk,
            env: env_ty,
            captures: vec![local(f_local, fn_ty, line), local(item, item_ty, line)],
        };
        let func_ty = self.shapes_intern(Shape::Func(Vec::new(), Type::Unit, None));
        // Each task is a thread (kind 1, as `spawn thread`): in a release
        // build it computes ahead on a core of its own until its first
        // effect, and takes its turn there (decision 0048), so the turns
        // stay those of 9.7.
        let thread = at(K::Int(1), Type::I64, line);
        let spawned = at(
            K::Rt(RtOp::TaskSpawn, vec![at(closure, func_ty, line), thread]),
            task_ty,
            line,
        );
        let start = Stmt::ForEach {
            var: item,
            index,
            list: src,
            body: Block {
                stmts: vec![
                    Stmt::Expr(at(wait_earlier, Type::Unit, line)),
                    push(tasks, tasks_ty, spawned),
                ],
                value: None,
            },
        };
        let waited = Stmt::LetResult {
            value,
            error,
            call: wait(local(task, task_ty, line)),
        };
        let (kept, loop_error) = match fails {
            Some(err) => {
                // The first error, in the items' order, ends the call.
                let loop_error = self.new_local(err);
                let own = self.tuple_item(value, task_out, 1, err, line);
                let failed = Block {
                    stmts: vec![
                        Stmt::Expr(at(
                            K::Assign(loop_error, Box::new(own.clone())),
                            Type::Unit,
                            line,
                        )),
                        Stmt::Break,
                    ],
                    value: None,
                };
                let item = self.tuple_item(value, task_out, 0, out_item, line);
                let pushed = Block {
                    stmts: vec![push(out, ty, item)],
                    value: None,
                };
                let is_error = at(K::IsSome(Box::new(own)), Type::Bool, line);
                let kept = K::If(Box::new(is_error), failed, pushed);
                (
                    Stmt::Expr(at(kept, Type::Unit, line)),
                    Some((loop_error, err)),
                )
            }
            None => (push(out, ty, local(value, out_item, line)), None),
        };
        let collect = Stmt::ForEach {
            var: task,
            index: j,
            list: tasks,
            body: Block {
                stmts: vec![waited, pass_panic, kept],
                value: None,
            },
        };
        let mut stmts = Vec::new();
        if let Some((loop_error, err)) = loop_error {
            stmts.push(Stmt::Let(loop_error, at(K::None, err, line)));
            self.pending_error = Some(loop_error);
        }
        stmts.extend([
            Stmt::Let(f_local, fv),
            Stmt::Let(max_local, max),
            Stmt::Let(src, list),
            Stmt::Let(tasks, at(K::List(Vec::new()), tasks_ty, line)),
            start,
            Stmt::Let(out, at(K::List(Vec::new()), ty, line)),
            collect,
        ]);
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(local(out, ty, line))),
            }),
            ty,
            line,
        ))
    }
}

#[cfg(test)]
mod tests {
    use kavach_kir::RtOp;
    use kavach_kir::ir::ExprKind;

    #[test]
    fn each_item_gets_a_thread_that_can_compute_ahead() {
        let src =
            "fn main() {\n    const xs = [1, 2, 3].parallel_map(x => x * 2)\n    print(xs)\n}\n";
        let c = kavach_driver::compile(src, "t.kav", Default::default());
        let program = crate::lower(&c).expect("lowers");
        let mut kinds = Vec::new();
        for f in &program.functions {
            kavach_kir::walk::any_in_block(&f.body, &mut |e| {
                if let ExprKind::Rt(RtOp::TaskSpawn, args) = &e.kind {
                    kinds.push(args.get(1).map(|k| matches!(k.kind, ExprKind::Int(1))));
                }
                false
            });
        }
        assert_eq!(kinds, vec![Some(true)]);
    }
}
