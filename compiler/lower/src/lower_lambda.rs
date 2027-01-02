// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering lambdas written where they are used (spec 3.3): they are
//! inlined. `items.filter(.paid)` becomes a loop that builds the new
//! list, with the lambda's body in place, so it needs no closure object.
//! Other function values are closures (`lower_closure.rs`).

use crate::lower::{Lowered, Lowerer};
use kavach_ast::{self as ast, ExprKind};
use kavach_checker::Ty;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, Shape, Stmt, Type};

mod bodies;
mod called;
mod exact_sums;
mod list_loops;
mod range_loops;
mod scan;
use scan::{assigned, mentions};

/// List methods that take a lambda and become a loop.
pub(crate) const LIST_LOOPS: [&str; 12] = [
    "filter",
    "map",
    "flat_map",
    "any",
    "all",
    "sum",
    "find",
    "count",
    "for_each",
    "find_index",
    "find_last_index",
    "fold",
];

impl<'a> Lowerer<'a> {
    /// The function `args` give loop method `name`, the only one or, for
    /// `fold(start, f)`, the second: the loop then takes what it starts
    /// from out of `fold_from`.
    pub(crate) fn loop_fn(&mut self, name: &str, args: &'a [ast::Arg]) -> Option<&'a ast::Expr> {
        match args {
            [f] if name != "fold" => Some(&f.value),
            [from, f] if name == "fold" => {
                self.fold_from = Some(&from.value);
                Some(&f.value)
            }
            _ => None,
        }
    }

    /// The lambda's body with `args` bound to its parameters.
    pub(crate) fn inline_lambda(
        &mut self,
        f: &'a ast::Expr,
        args: Vec<ir::Expr>,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let inline = self.passes.on("lambdas");
        let (stmts, body) = match &f.kind {
            // A `return` inside ends the lambda's own call (spec 3.3), and
            // a task it spawns is its call's (9.6).
            ExprKind::Lambda { body, .. } if called::must_call(body) => {
                return self.called_lambda(f, args, line);
            }
            // `KAVACH_PASSES=-lambdas`: a closure, called, as a lambda
            // held in a variable is (spec 10.11).
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_) if !inline => {
                return self.called_lambda(f, args, line);
            }
            ExprKind::Lambda { params, body } => {
                let mut stmts = Vec::new();
                for (p, arg) in params.iter().zip(args) {
                    // A parameter never changes, so one given a local (a
                    // loop's item) is that local: no copy, and a flat
                    // list's item is read in place instead of boxed.
                    if let K::Local(l) = arg.kind {
                        self.bind(&p.name, l);
                        continue;
                    }
                    let local = self.new_local(arg.ty);
                    self.bind(&p.name, local);
                    stmts.push(Stmt::Let(local, arg));
                }
                // A lambda keeps a copy of each outside variable (spec
                // 3.3): one it changes is a copy for this call, so the
                // change never reaches the variable.
                let mut outside = Vec::new();
                let inout = |def| {
                    let decl = (self.fn_ids.get(&def)).and_then(|&f| self.fns[f as usize].0);
                    decl.map_or(Vec::new(), |d| {
                        (Self::inout_params(d).into_iter())
                            .map(|(i, n)| (i, n.to_string()))
                            .collect()
                    })
                };
                let changed = assigned(body, &self.c.resolution, &inout);
                for def in changed {
                    let Some(&l) = self.local_ids.get(&def) else {
                        continue;
                    };
                    let copy = self.new_local(self.locals[l as usize]);
                    let read = ir::Expr {
                        kind: K::Local(l),
                        ty: self.locals[l as usize],
                        line,
                    };
                    stmts.push(Stmt::Let(copy, read));
                    self.local_ids.insert(def, copy);
                    outside.push((def, l));
                }
                let body = self.inlined_body(body, line, &mut stmts);
                for (def, l) in outside {
                    self.local_ids.insert(def, l);
                }
                let mut body = body?;
                kavach_kir::inlined::lambda(&mut body, line);
                (stmts, body)
            }
            ExprKind::DotLambda(body) => {
                let Some(arg) = args.into_iter().next() else {
                    return Err(self.unsupported("this lambda", f.span));
                };
                let ret = match self.c.expr_types.get(&f.type_key()) {
                    Some(Ty::Fn(_, ret, _)) => self.kir_type(&ret.clone(), f.span)?,
                    _ => return Err(self.unsupported("this lambda", f.span)),
                };
                let local = self.new_local(arg.ty);
                self.its.push(local);
                let mut stmts = vec![Stmt::Let(local, arg)];
                let value = self.inlined_body(body, line, &mut stmts);
                self.its.pop();
                let mut value = self.coerce(value?, ret)?;
                kavach_kir::inlined::lambda(&mut value, line);
                (stmts, value)
            }
            // A named function (`items.map(double)`): called directly, as
            // in `x => double(x)`, so the backend can inline it.
            _ if inline && self.plain_fn(f, args.len()).is_some() => {
                let fid = self.plain_fn(f, args.len()).expect("checked above");
                let fn_ty = self.ty_of(f)?;
                let (params, ret) = self.fn_parts(fn_ty, f.span)?;
                let args = args
                    .into_iter()
                    .zip(params)
                    .map(|(a, t)| self.coerce(a, t))
                    .collect::<Lowered<Vec<_>>>()?;
                return Ok(ir::Expr {
                    kind: K::Call(fid, args),
                    ty: ret,
                    line,
                });
            }
            // Any other function value (a variable, a parameter…): called.
            _ => {
                let value = self.expr(f)?;
                return self.call_value(value, args, f.span);
            }
        };
        let ty = body.ty;
        Ok(ir::Expr {
            kind: K::Block(Block {
                stmts,
                value: Some(Box::new(body)),
            }),
            ty,
            line,
        })
    }

    /// `ps = ps.map(f)` with items of the same type: each item replaced
    /// where it is (`ps[i] = f(ps[i])`), so no new list is made. Unshared,
    /// the list changes in place; shared, the first change copies it, as
    /// any change does (2.2). `f` must not read `ps`, which it would see
    /// half changed; a `map` that may run on the GPU is left to it.
    pub(crate) fn map_in_place(
        &mut self,
        target: &'a ast::Expr,
        value: &'a ast::Expr,
    ) -> Lowered<Option<Stmt>> {
        let (ExprKind::Name(var), ExprKind::Call { callee, args, .. }) =
            (&target.kind, &value.kind)
        else {
            return Ok(None);
        };
        let ExprKind::Field {
            base,
            name,
            optional: false,
        } = &callee.kind
        else {
            return Ok(None);
        };
        let (ExprKind::Name(list), [f]) = (&base.kind, &args[..]) else {
            return Ok(None);
        };
        let res = &self.c.resolution;
        let def = res.uses.get(&var.span.start);
        let gpu = self
            .c
            .gpu_maps
            .contains(&(value.span.start, value.span.end));
        if name.name != "map"
            || def.is_none()
            || res.uses.get(&list.span.start) != def
            || !self.passes.on("map_in_place")
        {
            return Ok(None);
        }
        // A named function can't read the caller's `ps`; a lambda might.
        let named = self.plain_fn(&f.value, 1).is_some();
        let lambda = matches!(
            f.value.kind,
            ExprKind::Lambda { .. } | ExprKind::DotLambda(_)
        );
        if !(named || lambda) || mentions(&f.value, def.copied(), res) {
            return Ok(None);
        }
        let local = self.local(var)?;
        let list_ty = self.locals[local as usize];
        let Some(Shape::List(item_ty)) = self.shapes.shape(list_ty).cloned() else {
            return Ok(None);
        };
        if self.ty_of(value)? != list_ty {
            return Ok(None);
        }
        let line = self.line(value.span);
        // A `map` that may run on the GPU changes its own local `work`:
        // `ps` may hold a list that is only on the GPU, so each read of it
        // fetches it (`gpu_stay.rs`); the list is taken out of `ps` once.
        let work = if gpu { self.new_local(list_ty) } else { local };
        let (item, index) = (self.new_local(item_ty), self.new_local(Type::I64));
        let new = self.inline_lambda(&f.value, vec![self.local_expr(item, line)], line)?;
        let new = self.coerce(new, item_ty)?;
        let set = ir::Expr {
            kind: K::Rt(
                RtOp::ListSet,
                vec![
                    self.local_expr(work, line),
                    self.local_expr(index, line),
                    new,
                ],
            ),
            ty: list_ty,
            line,
        };
        let in_place = Stmt::ForEach {
            var: item,
            index,
            list: work,
            body: self.assign(work, set),
        };
        if !gpu {
            return Ok(Some(in_place));
        }
        // A `map` that may run on the GPU (`lower_gpu.rs`): the GPU's try
        // stays as it is, so its list may stay on the GPU (`gpu_stay.rs`);
        // when the CPU does it, it does it in place.
        let mut tried =
            self.gpu_map(self.local_expr(local, line), &f.value, list_ty, value.span)?;
        let K::Block(b) = &mut tried.kind else {
            return Ok(None);
        };
        let Some(K::If(_, _, cpu)) = b.value.as_deref_mut().map(|v| &mut v.kind) else {
            return Ok(None);
        };
        // `KAVACH_GPU=check` compares the CPU's list with the GPU's.
        let checked = ir::Expr {
            kind: K::Rt(RtOp::GpuCheck, vec![self.local_expr(work, line)]),
            ty: list_ty,
            line,
        };
        // Moved, so `work` is the list's one holder and changes in place.
        let taken = ir::Expr {
            kind: K::Move(local),
            ty: list_ty,
            line,
        };
        *cpu = Block {
            stmts: vec![Stmt::Let(work, taken), in_place],
            value: Some(Box::new(checked)),
        };
        Ok(Some(Stmt::Expr(ir::Expr {
            kind: K::Assign(local, Box::new(tried)),
            ty: Type::Unit,
            line,
        })))
    }

    /// Whether `f`, given to `update`, ends with one change to the value,
    /// in a branch too, and is worked out here, not called.
    fn changes_last(&mut self, f: &'a ast::Expr) -> bool {
        let ExprKind::Lambda { params, body } = &f.kind else {
            return false;
        };
        let [p] = &params[..] else {
            return false;
        };
        let given = |id: &ast::Ident| id.name == p.name.name;
        let own = kavach_checker::OwnCode {
            drops: !self.c.drop_types.is_empty(),
            invariants: &self.c.invariant_records,
            method: false,
        };
        if !self.passes.on("lambdas") || called::must_call(body) {
            return false;
        }
        let types = &self.c.expr_types;
        let last = match kavach_checker::last_change(body, &given, types, &own) {
            Some(last) => vec![last],
            None => match kavach_checker::last_changes(body, &given, types, &own) {
                Some(each) => each,
                None => return false,
            },
        };
        for last in last {
            if !last.tried.is_empty() {
                let at = (last.at.start, last.at.end);
                self.tried.insert(at, last.tried);
            }
        }
        true
    }

    /// The new numbers of the changes to try before `s`, the first an
    /// `update` ends with, for the panic one may end with.
    pub(crate) fn try_changes(&mut self, s: &ast::Stmt, out: &mut Vec<Stmt>) -> Lowered<()> {
        for change in (self.tried.remove(&(s.span.start, s.span.end)).into_iter()).flatten() {
            let ast::StmtKind::Assign { target, op, value } = &change.kind else {
                continue;
            };
            let line = self.line(change.span);
            let mut new = self.expr(value)?;
            if let Some(bin) = op.binary() {
                new = self.compound(bin, target, new, line, change.span)?;
            }
            out.push(Stmt::Expr(new));
        }
        Ok(())
    }

    /// `shared.update(f)`: stores `f` of the current value (spec 6.2).
    /// `s.update(f)`, which gives the new value, and `s.update_with(f)`,
    /// whose `f` gives a pair: the new value and the call's result
    /// (spec 6.2). `ty` is the call's type.
    pub(crate) fn shared_update(
        &mut self,
        shared: ir::Expr,
        f: &'a ast::Expr,
        with: bool,
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let Some(Shape::Shared(inner)) = self.shapes.shape(shared.ty).cloned() else {
            return Err(self.unsupported("`update` here", f.span));
        };
        let at = |kind, ty| ir::Expr { kind, ty, line };
        let local = self.new_local(shared.ty);
        // Lent for the change its function ends with (spec 6.2): the
        // `Shared` keeps no count of its own meanwhile (`send::lend`).
        let mut read = vec![self.local_expr(local, line)];
        if self.changes_last(f) {
            read.push(at(K::Int(1), Type::I64));
        }
        let current = at(K::Rt(RtOp::SharedGet, read), inner);
        let given = self.inline_lambda(f, vec![current], line)?;
        // The lock is held from before the read to after the write, so no
        // other task's update comes between (decision 0052).
        let lock = |l: &Self, op| at(K::Rt(op, vec![l.local_expr(local, line)]), Type::Unit);
        let (take, let_go) = (lock(self, RtOp::SharedLock), lock(self, RtOp::SharedUnlock));
        let mut stmts = vec![Stmt::Let(local, shared), Stmt::Expr(take)];
        let result = self.new_local(ty);
        if with {
            let Some(Shape::Tuple(parts)) = self.shapes.shape(given.ty).cloned() else {
                return Err(self.unsupported("`update_with` here", f.span));
            };
            let pair_ty = given.ty;
            let pair = self.new_local(pair_ty);
            stmts.push(Stmt::Let(pair, given));
            let new = self.tuple_item(pair, pair_ty, 0, parts[0], line);
            let new = self.coerce(new, inner)?;
            let out = self.tuple_item(pair, pair_ty, 1, parts[1], line);
            stmts.push(Stmt::Expr(at(
                K::Rt(RtOp::SharedSet, vec![self.local_expr(local, line), new]),
                Type::Unit,
            )));
            stmts.push(Stmt::Let(result, self.coerce(out, ty)?));
        } else {
            let new = self.new_local(inner);
            stmts.push(Stmt::Let(new, self.coerce(given, inner)?));
            stmts.push(Stmt::Expr(at(
                K::Rt(
                    RtOp::SharedSet,
                    vec![self.local_expr(local, line), self.local_expr(new, line)],
                ),
                Type::Unit,
            )));
            // The new value is the result: no `get`, so no copy of it
            // when tasks run on several cores (the cell keeps a copy of
            // its own, `send::set_shared`).
            stmts.push(Stmt::Let(
                result,
                self.coerce(self.local_expr(new, line), ty)?,
            ));
        }
        stmts.push(Stmt::Expr(let_go));
        Ok(at(
            K::Block(Block {
                stmts,
                value: Some(Box::new(self.local_expr(result, line))),
            }),
            ty,
        ))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_named_function_given_to_map_is_called_directly() {
        let src = "fn double(x: Int) -> Int {\n    x * 2\n}\n\nfn main() {\n    print([1, 2].map(double))\n}\n";
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        let program = crate::lower(&c).expect("lowered");
        let main = &program.functions[program.entry as usize];
        let body = format!("{:?}", main.body);
        // Called directly, so inlined: no call through a function value.
        assert!(!body.contains("CallValue"), "{body}");
    }

    /// `main`'s body, lowered, for a `price` that fails above 5 and
    /// `call`, printed with a `catch`.
    fn main_with_price(call: &str) -> String {
        let src = format!(
            "type E = Big(n: Int)\n\nfn price(n: Int) -> Int ! E {{\n    if n > 5 {{\n        fail E.Big(n: n)\n    }}\n    n * 10\n}}\n\nfn main() {{\n    print({call} catch _ => [])\n}}\n"
        );
        let c = kavach_driver::compile(&src, "main.kav", Default::default());
        let program = crate::lower(&c).expect("lowered");
        format!("{:?}", program.functions[program.entry as usize].body)
    }

    #[test]
    fn a_lambda_that_can_fail_is_inlined_into_the_loop() {
        let body = main_with_price("[1, 9].map(x => try price(x) + 1)");
        assert!(!body.contains("CallValue"), "{body}");
        assert!(!body.contains("Fail"), "{body}");
        assert!(body.contains("Break"), "{body}");
    }

    #[test]
    fn a_lambda_that_fails_inside_a_loop_of_its_own_is_called() {
        let lambda = "x => {\n        let t = 0\n        for i in 0..x {\n            t += try price(i)\n        }\n        t\n    }";
        let body = main_with_price(&format!("[1, 9].map({lambda})"));
        assert!(body.contains("CallValue"), "{body}");
    }
}
