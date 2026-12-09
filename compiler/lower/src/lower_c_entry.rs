// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What C calls for a Kavach callback (spec 10.7): a function made here.
//! It first checks that C called it on a thread of the program's, not one
//! C started itself (`RtOp::CallbackThread`). Then it takes the arguments
//! as C passes them and gives the callback Kavach's: a `Shared`'s
//! address, with a count of its own for the call, since a Kavach function
//! owns what it is given; a record's parts in registers (`c_abi.rs`), or
//! the address of C's copy, read into a record.

use crate::lower::{Lowered, Lowerer};
use kavach_ast as ast;
use kavach_checker::Ty;
use kavach_kir::RtOp;
use kavach_kir::c_abi::{self, Layout, Part, Passed, Rules};
use kavach_kir::ir::{self, Block, ExprKind as K, FastOp, FuncId, Stmt, Type};

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

impl Lowerer<'_> {
    /// What C calls for callback `func`, of checker type `ty`: the
    /// function made for it (once), or `func` itself when `ty` is unknown.
    pub(crate) fn c_entry(
        &mut self,
        func: FuncId,
        ty: Option<Ty>,
        span: ast::Span,
    ) -> Lowered<FuncId> {
        if let Some(&made) = self.c_entries.get(&func) {
            return Ok(made);
        }
        let Some(Ty::Fn(params, ret, _)) = ty else {
            return Ok(func);
        };
        let mut types = Vec::new();
        for p in &params {
            types.push(self.kir_type(p, span)?);
        }
        let ret = self.kir_type(&ret, span)?;
        let line = self.line(span);
        let saved = self.save_function(ret);
        let made = self.c_entry_body(func, &types, ret, line, span);
        let locals = std::mem::take(&mut self.locals);
        self.restore_function(saved);
        let (params, body) = made?;
        let name = format!("{} (called by C)", self.decl_of(func).name.name);
        let made = self.add_function(ir::Function {
            name,
            params,
            ret,
            locals,
            body,
            line,
            fails: false,
            external: None,
            variadic: false,
        });
        self.c_entries.insert(func, made);
        Ok(made)
    }

    /// The parameters and body of the function C calls for `func`, whose
    /// parameters are of `types`, made in a function of its own.
    fn c_entry_body(
        &mut self,
        func: FuncId,
        types: &[Type],
        ret: Type,
        line: u32,
        span: ast::Span,
    ) -> Lowered<(Vec<ir::Local>, Block)> {
        // How C passes each: records by this machine's rules.
        let layouts: Vec<_> = types.iter().map(|t| self.c_layout(*t)).collect();
        let flat: Vec<_> = types.iter().map(|t| self.c_scalars(*t)).collect();
        let rules = match layouts.iter().any(Option::is_some) {
            true => Rules::here(),
            false => Some(Rules::SysV64),
        };
        let Some(rules) = rules else {
            return Err(self.unsupported("a record by value from C on this machine", span));
        };
        let kinds: Vec<Result<Layout, Type>> = (layouts.iter().zip(&flat).zip(types))
            .map(|((l, f), t)| match l {
                Some((size, _)) => Ok(Layout {
                    size: *size,
                    fields: f,
                }),
                None if self.is_shared(*t) => Err(Type::I64),
                None => Err(*t),
            })
            .collect();
        if kinds.iter().flatten().any(|l| !rules.takes(l)) {
            return Err(self.unsupported("a record of `Float32`s alone from C on Arm64", span));
        }
        let refs: Vec<Result<&Layout, Type>> =
            kinds.iter().map(|k| k.as_ref().map_err(|t| *t)).collect();
        let passed = c_abi::passed(rules, &refs, false);
        let (mut params, mut args, mut memory) = (Vec::new(), Vec::new(), Vec::new());
        // Before anything else: C's own thread runs no Kavach code.
        let text = self.str_type();
        let name = at(K::Str(self.decl_of(func).name.name.clone()), text, line);
        let check = K::Rt(RtOp::CallbackThread, vec![name]);
        let mut stmts = vec![Stmt::Expr(at(check, Type::Unit, line))];
        for ((t, how), layout) in types.iter().zip(&passed).zip(&layouts) {
            let (Some(how), Some((size, fields))) = (how, layout) else {
                // A `Shared` comes as an address, read with a count.
                let local = match self.is_shared(*t) {
                    true => self.new_local(Type::I64),
                    false => self.new_local(*t),
                };
                params.push(local);
                args.push(at(K::Local(local), *t, line));
                continue;
            };
            let address = match how {
                Passed::Parts(parts) => {
                    let mem = self.new_local(Type::I64);
                    let count = at(K::Int(1), Type::I64, line);
                    let bytes = at(K::Int((*size).max(16)), Type::I64, line);
                    let alloc = K::Rt(RtOp::PtrAlloc, vec![count, bytes]);
                    stmts.push(Stmt::Let(mem, at(alloc, Type::I64, line)));
                    memory.push(mem);
                    for (k, part) in parts.iter().enumerate() {
                        let pt = match part {
                            Part::Int => Type::I64,
                            Part::Float => Type::F64,
                        };
                        let local = self.new_local(pt);
                        params.push(local);
                        let offset = Box::new(at(K::Int(8 * k as i128), Type::I64, line));
                        let base = Box::new(self.local_expr(mem, line));
                        let place = at(K::Fast(FastOp::Add, base, offset), Type::I64, line);
                        let value = self.local_expr(local, line);
                        let write = K::Rt(RtOp::PtrWrite, vec![place, value]);
                        stmts.push(Stmt::Expr(at(write, Type::Unit, line)));
                    }
                    self.local_expr(mem, line)
                }
                Passed::Copy => {
                    let local = self.new_local(Type::I64);
                    params.push(local);
                    self.local_expr(local, line)
                }
                Passed::Stack => {
                    return Err(self.unsupported("a record C passes on the stack", span));
                }
            };
            let fields = fields.clone();
            args.push(self.record_access(*t, &fields, address, None, line)?);
        }
        let call = at(K::Call(func, args), ret, line);
        let result = (ret != Type::Unit).then(|| self.new_local(ret));
        stmts.push(match result {
            Some(r) => Stmt::Let(r, call),
            None => Stmt::Expr(call),
        });
        for mem in memory {
            let free = K::Rt(RtOp::PtrFree, vec![self.local_expr(mem, line)]);
            stmts.push(Stmt::Expr(at(free, Type::Unit, line)));
        }
        let value = result.map(|r| Box::new(self.local_expr(r, line)));
        Ok((params, Block { stmts, value }))
    }
}
