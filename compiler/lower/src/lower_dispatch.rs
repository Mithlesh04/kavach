// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Capability calls in native code (spec 8.2): each method has a
//! dispatcher, which finds the running agent and makes its guarded call
//! (`lower_guard.rs`), or fails with `Denied` when no agent that can make
//! the call is running and no test gives an implementation
//! (`lower_given.rs`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_agents::{Called, Synth, expr, int, rt, when};
use kavach_ast as ast;
use kavach_kir::RtOp;
use kavach_kir::ir::{self, Block, ExprKind as K, FuncId, Shape, Stmt, Type};
use kavach_resolver::DefId;

impl<'a> Lowerer<'a> {
    /// `Payments.refund(…)`: a call of the dispatcher of that method.
    pub(crate) fn capability_call(
        &mut self,
        cap: DefId,
        name: &ast::Ident,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let key = (cap, name.name.clone());
        let fid = match self.agents.dispatchers.get(&key) {
            Some(f) => *f,
            None => {
                let decl = self.cap_method(cap, &name.name, span)?;
                let fid = self.fns.len() as FuncId;
                self.fns.push((Some(decl), None));
                let method = name.name.clone();
                self.agents
                    .synth
                    .insert(fid, Synth::Dispatch { cap, method });
                self.agents.dispatchers.insert(key, fid);
                fid
            }
        };
        let values = self.arguments(self.decl_of(fid), args, span)?;
        self.write_back(fid, expr(K::Call(fid, values), ty, line), args, 0, ty)
    }

    pub(crate) fn cap_method(
        &self,
        cap: DefId,
        method: &str,
        span: ast::Span,
    ) -> Lowered<&'a ast::FnDecl> {
        self.cap_methods()
            .into_iter()
            .find(|(c, f)| *c == cap && f.name.name == method)
            .map(|(_, f)| f)
            .ok_or_else(|| self.unsupported("this capability call", span))
    }

    /// The function that makes `agent`'s guarded call, for results of
    /// type `ret`.
    pub(crate) fn guarded_id(&mut self, agent: DefId, called: Called, ret: Type) -> FuncId {
        let name = match &called {
            Called::Cap { cap, method } => {
                format!("{}.{method}", self.c.resolution.cap_key(*cap))
            }
            // One guarded call for each model a call names.
            Called::Ask { model, .. } => match model {
                Some(m) => format!("Ai.ask {m:?}"),
                None => "Ai.ask".to_string(),
            },
        };
        let key = (agent, name, ret);
        if let Some(f) = self.agents.guarded.get(&key) {
            return *f;
        }
        let fid = self.fns.len() as FuncId;
        self.fns.push((None, None));
        self.agents
            .synth
            .insert(fid, Synth::Guarded { agent, called });
        self.agents.guarded.insert(key, fid);
        fid
    }

    /// The dispatcher of `cap.method`: the running agent's guarded call,
    /// or `Denied` when no agent that can make it is running.
    pub(crate) fn dispatch_fn(&mut self, cap: DefId, method: &str) -> Lowered<ir::Function> {
        // By key: two capabilities may share a name (`cap_keys.rs`).
        let cap_name = self.c.resolution.cap_key(cap);
        let span = self.def_span(cap);
        let decl = self.cap_method(cap, method, span)?;
        let (ret, err) = self.signature(decl)?;
        self.start_function(ret);
        let line = self.line(decl.name.span);
        let mut params = Vec::new();
        for p in &decl.params {
            let ty = match &p.ty {
                Some(t) => self.written_type(t)?,
                None => return Err(self.unsupported("this capability", p.name.span)),
            };
            params.push(self.new_local(ty));
        }
        // With `inout` parameters, the guarded call's tuple of its value
        // and theirs is given back as it is (spec 3.9).
        let inout: Vec<Type> = (Self::inout_params(decl).iter())
            .map(|(i, _)| self.locals[params[*i] as usize])
            .collect();
        let ret = match inout.is_empty() {
            true => ret,
            false => self.inout_tuple(ret, &inout, true),
        };
        let call = format!("{cap_name}.{method}");
        let mut body = Block::default();
        for (kind, (agent, adecl)) in self.agents.list.clone().into_iter().enumerate() {
            if !self.can_reach(adecl, cap, method) {
                continue;
            }
            let agent_ty = self.agent_type(agent, span)?;
            let some = self.optional_type(agent_ty);
            let current = self.new_local(some);
            let found = rt(RtOp::AgentCurrent, vec![int(kind, line)], some, line);
            body.stmts.push(Stmt::Let(current, found));
            let called = Called::Cap {
                cap,
                method: method.to_string(),
            };
            let guarded = self.guarded_id(agent, called, ret);
            let running = expr(
                K::Unwrap(Box::new(self.local_expr(current, line))),
                agent_ty,
                line,
            );
            let mut values = vec![running];
            values.extend(params.iter().map(|p| self.local_expr(*p, line)));
            // No line, here and below: a panic lists the calls written (5.6).
            let call = expr(K::Call(guarded, values), ret, 0);
            let (mut then, value) = self.pass_on(call, ret, err, line);
            let back = (ret != Type::Unit).then(|| self.local_expr(value, line));
            then.push(Stmt::Return(back));
            let present = expr(
                K::IsSome(Box::new(self.local_expr(current, line))),
                Type::Bool,
                line,
            );
            body.stmts.push(when(present, then, line));
        }
        // The implementation a `test` block gives (spec 11.8).
        if self.given_in_a_test(cap) {
            let given = self.given_id(cap, method);
            let values = params.iter().map(|p| self.local_expr(*p, line)).collect();
            let call = expr(K::Call(given, values), ret, 0);
            let (last, value) = self.pass_on(call, ret, err, line);
            body.stmts.extend(last);
            body.value = (ret != Type::Unit).then(|| Box::new(self.local_expr(value, line)));
        } else {
            let denied = self.no_implementation(&cap_name, err, line)?;
            body.stmts.push(denied);
        }
        Ok(ir::Function {
            name: call,
            params,
            ret,
            locals: self.locals.clone(),
            names: self.local_names.clone(),
            body,
            line,
            fails: true,
            external: None,
            variadic: false,
        })
    }

    /// Failing with `Denied("no implementation of …")`, of error `err`.
    pub(crate) fn no_implementation(
        &mut self,
        cap_name: &str,
        err: Type,
        line: u32,
    ) -> Lowered<Stmt> {
        let reason = expr(
            K::Str(format!("no implementation of {cap_name}")),
            self.str_type(),
            line,
        );
        let denied = self.denied(err, reason, line)?;
        let fail = K::Fail(Box::new(denied));
        Ok(Stmt::Expr(expr(fail, Type::Unit, line)))
    }

    /// The locals, among `named` (a guarded call's parameters), of the
    /// `inout` parameters of `called` (spec 3.9).
    pub(crate) fn cap_inout(
        &self,
        called: &Called,
        named: &[(String, ir::Local)],
        span: ast::Span,
    ) -> Lowered<Vec<ir::Local>> {
        let Called::Cap { cap, method } = called else {
            return Ok(Vec::new());
        };
        let decl = self.cap_method(*cap, method, span)?;
        Ok((Self::inout_params(decl).iter())
            .map(|(i, _)| named[*i].1)
            .collect())
    }

    /// Calls implementation `fid` (giving `ret`) with `values`: the block
    /// gives its value, its error goes into `error`, and when it succeeds
    /// its `inout` values go back into the locals `inout` (spec 3.9). When
    /// it fails, the block gives a zero in its value's place.
    ///
    /// The caller gives the block's value its `let`, not this block: a
    /// `Drop` value lives to the end of the block that holds it (spec
    /// 6.1), so one given its `let` here was dropped here, before its use.
    pub(crate) fn impl_call(
        &mut self,
        fid: FuncId,
        values: Vec<ir::Expr>,
        (ret, error): (Type, ir::Local),
        inout: &[ir::Local],
        line: u32,
    ) -> Block {
        let fails = self.decl_of(fid).errors.is_some();
        let types: Vec<Type> = inout.iter().map(|l| self.locals[*l as usize]).collect();
        let tuple = match inout.is_empty() {
            true => ret,
            false => self.inout_tuple(ret, &types, fails),
        };
        let call = expr(K::Call(fid, values), tuple, 0);
        let unit = ret == Type::Unit;
        let give = |stmts, value| gives(unit, stmts, value);
        if !fails && inout.is_empty() {
            return give(Vec::new(), Some(call));
        }
        let held = self.new_local(tuple);
        let stmts = vec![match fails {
            true => Stmt::LetResult {
                value: held,
                error,
                call,
            },
            false => Stmt::Let(held, call),
        }];
        let (own, parts) = match inout.is_empty() {
            true => ((!unit).then(|| self.local_expr(held, line)), Vec::new()),
            false => self.inout_parts(held, tuple, ret, &types, line),
        };
        let set = |l: &ir::Local, p: ir::Expr| {
            Stmt::Expr(expr(K::Assign(*l, Box::new(p)), Type::Unit, line))
        };
        let back: Vec<Stmt> = inout.iter().zip(parts).map(|(l, p)| set(l, p)).collect();
        if !fails {
            return give([stmts, back].concat(), own);
        }
        let zero = (!unit).then(|| Box::new(self.zero_of(ret, line)));
        let pick = expr(
            K::If(
                Box::new(self.succeeded(error, line)),
                give(back, own),
                Block {
                    stmts: Vec::new(),
                    value: zero,
                },
            ),
            ret,
            line,
        );
        give(stmts, Some(pick))
    }

    /// A capability method's return and error types.
    pub(crate) fn signature(&mut self, f: &ast::FnDecl) -> Lowered<(Type, Type)> {
        let ret = match &f.ret {
            Some(t) => self.written_type(t)?,
            None => Type::Unit,
        };
        let err = match &f.errors {
            Some(t) => self.written_type(t)?,
            None => return Err(self.unsupported("a capability method without errors", f.name.span)),
        };
        Ok((ret, err))
    }

    /// `Denied(reason)` of error union `err` (spec 8.2).
    pub(crate) fn denied(&mut self, err: Type, reason: ir::Expr, line: u32) -> Lowered<ir::Expr> {
        let index = match self.shapes.shape(err) {
            Some(Shape::Union { variants, .. }) => variants.iter().position(|v| v.name == "Denied"),
            _ => None,
        };
        let Some(index) = index else {
            let feature = "an error type without `Denied`".into();
            return Err(crate::Unsupported { feature, line });
        };
        Ok(expr(
            K::Record {
                variant: index as u32,
                fields: vec![reason],
            },
            err,
            line,
        ))
    }
}

/// A block of `stmts` giving `value`; when that has no type (`unit`), the
/// value runs as its last statement instead.
pub(crate) fn gives(unit: bool, mut stmts: Vec<Stmt>, value: Option<ir::Expr>) -> Block {
    match unit {
        true => {
            stmts.extend(value.map(Stmt::Expr));
            Block { stmts, value: None }
        }
        false => Block {
            stmts,
            value: value.map(Box::new),
        },
    }
}
