// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! C functions (`extern c`, spec 10.7) in native code: a function with no
//! body and its library recorded. The backends declare it as the C symbol
//! of its name, and the linker finds it in the library. A call copies
//! text and `Bytes` for C, and frees the copies after it.

use crate::ir::{self, Block, ExprKind as K, FuncId, Stmt, Type};
use crate::lower::{Lowered, Lowerer};
use crate::rt_op::RtOp;
use kavach_ast as ast;
use kavach_checker::Ty;

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

impl<'a> Lowerer<'a> {
    pub(crate) fn c_function(
        &mut self,
        f: &'a ast::FnDecl,
        library: &str,
    ) -> Lowered<ir::Function> {
        let ret = match &f.ret {
            Some(t) => self.written_type(t)?,
            None => Type::Unit,
        };
        self.start_function(ret);
        let mut params = Vec::new();
        for p in &f.params {
            let Some(t) = &p.ty else {
                return Err(self.unsupported("`self` in a C function", p.name.span));
            };
            // Text goes to C as the address of a copy (`lower_ptr.rs`),
            // and a callback as the address of the function.
            let ty = match self.written_type(t)? {
                _ if matches!(t.kind, ast::TypeKind::Fn { .. }) => Type::I64,
                ty if ty == self.str_type() => Type::I64,
                ty => ty,
            };
            params.push(self.new_local(ty));
        }
        Ok(ir::Function {
            name: f.name.name.clone(),
            params,
            ret,
            locals: self.locals.clone(),
            body: Block::default(),
            line: self.line(f.name.span),
            fails: false,
            external: Some(library.to_string()),
            variadic: f.c_variadic,
        })
    }

    /// A call of C function `fid` (spec 10.7): each text argument goes as
    /// a copy with a zero byte after it, freed when the call returns, and
    /// each callback as the address of the Kavach function, which C calls
    /// directly (an `env` of `Unit`: no closure object).
    pub(crate) fn c_call(
        &mut self,
        fid: FuncId,
        args: &'a [ast::Arg],
        ty: Type,
        line: u32,
    ) -> Lowered<ir::Expr> {
        let decl = self.decl_of(fid);
        let mut values = Vec::new();
        let text = self.str_type();
        let mut held = Vec::new();
        for (p, a) in decl.params.iter().zip(args) {
            let callback =
                p.ty.as_ref()
                    .is_some_and(|t| matches!(t.kind, ast::TypeKind::Fn { .. }));
            if callback {
                values.push(self.c_callback(a, line)?);
                continue;
            }
            let v = self.expr(&a.value)?;
            let utf16 = match &p.ty {
                Some(t) if v.ty == text => self.written_type(t)? != text,
                _ => false,
            };
            let v = self.c_text16(v, utf16);
            values.push(self.c_shared(v, &mut held));
        }
        // After `...`, as C promotes them: small whole numbers to an `int`,
        // a `Float32` to a `double` (spec 10.7).
        for a in args.iter().skip(decl.params.len()) {
            let v = self.expr(&a.value)?;
            let wide = match v.ty {
                Type::I8 | Type::I16 | Type::U8 | Type::U16 => Type::I32,
                Type::F32 => Type::F64,
                _ => {
                    values.push(v);
                    continue;
                }
            };
            values.push(at(K::Convert(Box::new(v), false), wide, line));
        }
        let target = K::Closure {
            func: fid,
            env: Type::Unit,
            captures: Vec::new(),
        };
        let span = decl.name.span;
        let (given, ty) = (ty, self.c_shared_back(ty));
        let values =
            match self.c_record_call(at(target, Type::I64, line), values, ty, line, span)? {
                Ok(_) if decl.c_variadic => {
                    return Err(
                        self.unsupported("a record by value to a C function with `...`", span)
                    );
                }
                Ok(call) => return Ok(self.c_let_go(call, held)),
                Err(values) => values,
            };
        let call = self.c_copied_call(values, ty, line, |args| K::Call(fid, args));
        let call = self.c_shared_given(call, given);
        Ok(self.c_let_go(call, held))
    }

    /// A C variable's address (spec 10.7): the backends find the symbol
    /// `f`'s name in its library, which is linked.
    pub(crate) fn c_variable(&mut self, f: &ast::FnDecl, line: u32) -> ir::Expr {
        let text = self.str_type();
        let library = f.c_library.clone().unwrap_or_default();
        let operands = vec![
            at(K::Str(f.name.name.clone()), text, line),
            at(K::Str(library), text, line),
        ];
        at(K::Rt(RtOp::CVariable, operands), Type::I64, line)
    }

    /// The callback `a` for C: the address of the named Kavach function,
    /// which C calls directly (an `env` of `Unit`: no closure object).
    fn c_callback(&mut self, a: &'a ast::Arg, line: u32) -> Lowered<ir::Expr> {
        let named = match &a.value.kind {
            ast::ExprKind::Name(id) => self.c.resolution.uses.get(&id.span.start),
            _ => None,
        };
        let Some(&func) = named.and_then(|d| self.fn_ids.get(d)) else {
            return Err(self.unsupported("this callback", a.value.span));
        };
        let func = self.c_entry(func, self.type_at(a.value.span), a.value.span)?;
        let address = K::Closure {
            func,
            env: Type::Unit,
            captures: Vec::new(),
        };
        Ok(at(address, Type::I64, line))
    }

    /// `p.call(args)` for `p`, a `Ptr` to a C function of parameters
    /// `params` giving `ret` (spec 10.7): a call through the address, as
    /// for a library loaded while running.
    pub(crate) fn c_call_through(
        &mut self,
        (params, ret): (&[Ty], &Ty),
        base: &'a ast::Expr,
        args: &'a [ast::Arg],
        line: u32,
        span: ast::Span,
    ) -> Lowered<ir::Expr> {
        let address = self.expr(base)?;
        let ty = self.kir_type(ret, span)?;
        let units = Ty::Builtin("Ptr", vec![Ty::Prim(kavach_checker::Prim::UInt16)]);
        let text = self.str_type();
        let (mut values, mut held) = (Vec::new(), Vec::new());
        for (p, a) in params.iter().zip(args) {
            if matches!(p, Ty::Fn(..)) {
                values.push(self.c_callback(a, line)?);
                continue;
            }
            let v = self.expr(&a.value)?;
            let utf16 = v.ty == text && *p == units;
            let v = self.c_text16(v, utf16);
            values.push(self.c_shared(v, &mut held));
        }
        let (given, ty) = (ty, self.c_shared_back(ty));
        let values = match self.c_record_call(address.clone(), values, ty, line, span)? {
            Ok(call) => return Ok(self.c_let_go(call, held)),
            Err(values) => values,
        };
        let values = std::iter::once(address).chain(values).collect();
        let call = self.c_copied_call(values, ty, line, |args| K::Rt(RtOp::CallAddress, args));
        let call = self.c_shared_given(call, given);
        Ok(self.c_let_go(call, held))
    }

    /// Whether `t` is a `Shared` (`Shape::Shared`).
    fn is_shared(&self, t: Type) -> bool {
        matches!(self.shapes.shape(t), Some(crate::ir::Shape::Shared(_)))
    }

    /// `v`, a `Shared` given to C as its address (spec 10.7): held in a
    /// new local, added to `held`, which keeps the count, and passed as
    /// an `I64`, which takes none. Any other `v` as it is.
    fn c_shared(&mut self, v: ir::Expr, held: &mut Vec<ir::Local>) -> ir::Expr {
        if !self.is_shared(v.ty) {
            return v;
        }
        let (line, local) = (v.line, self.new_local(v.ty));
        held.push(local);
        let value = Some(Box::new(at(K::Local(local), Type::I64, line)));
        let stmts = vec![Stmt::Let(local, v)];
        at(K::Block(Block { stmts, value }), Type::I64, line)
    }

    /// `call`, then each `Shared` it gave C (`c_shared`) let go: its last
    /// read, as a whole value nothing keeps, gives back its count.
    fn c_let_go(&mut self, call: ir::Expr, held: Vec<ir::Local>) -> ir::Expr {
        if held.is_empty() {
            return call;
        }
        let (line, ty) = (call.line, call.ty);
        let result = (ty != Type::Unit).then(|| self.new_local(ty));
        let mut stmts = vec![match result {
            Some(r) => Stmt::Let(r, call),
            None => Stmt::Expr(call),
        }];
        for h in held {
            let t = self.locals[h as usize];
            stmts.push(Stmt::Expr(at(K::Local(h), t, line)));
        }
        let value = result.map(|r| Box::new(self.local_expr(r, line)));
        at(K::Block(Block { stmts, value }), ty, line)
    }

    /// The type a C call gives: an `I64` for a `Shared<T>?`, which C gives
    /// with no count of its own (`c_shared_given`).
    fn c_shared_back(&self, ty: Type) -> Type {
        match self.shapes.shape(ty) {
            Some(crate::ir::Shape::Optional(t)) if self.is_shared(*t) => Type::I64,
            _ => ty,
        }
    }

    /// `call`, made with the type `c_shared_back` gives, as a value of
    /// type `ty`: a `Shared` C gave takes a count of its own when read.
    fn c_shared_given(&mut self, call: ir::Expr, ty: Type) -> ir::Expr {
        if call.ty == ty {
            return call;
        }
        let (line, got) = (call.line, self.new_local(Type::I64));
        let value = Some(Box::new(at(K::Local(got), ty, line)));
        let stmts = vec![Stmt::Let(got, call)];
        at(K::Block(Block { stmts, value }), ty, line)
    }

    /// `v` given for a `Ptr<UInt16>` parameter: a `String` goes as a
    /// UTF-16 copy, freed after the call (spec 10.7).
    fn c_text16(&mut self, v: ir::Expr, utf16: bool) -> ir::Expr {
        if !utf16 {
            return v;
        }
        let line = v.line;
        at(K::Rt(RtOp::PtrText16, vec![v]), Type::I64, line)
    }

    /// A call into C of `values`, made by `call` from them: text and
    /// `Bytes` go as copies, freed after the call (spec 10.7), as does
    /// UTF-16 text already copied (`c_text16`).
    pub(crate) fn c_copied_call(
        &mut self,
        values: Vec<ir::Expr>,
        ty: Type,
        line: u32,
        call: impl FnOnce(Vec<ir::Expr>) -> K,
    ) -> ir::Expr {
        let text = self.str_type();
        // The op that copies `v` for C, or `None` when `v` is a copy
        // already (`Some(None)`) or goes as it is (`None`).
        let copied = |l: &Self, v: &ir::Expr| {
            if matches!(v.kind, K::Rt(RtOp::PtrText16, _)) {
                Some(None)
            } else if v.ty == text {
                Some(Some(RtOp::PtrText))
            } else if matches!(l.shapes.shape(v.ty), Some(crate::ir::Shape::Bytes)) {
                Some(Some(RtOp::PtrBytes))
            } else {
                None
            }
        };
        if values.iter().all(|v| copied(self, v).is_none()) {
            return at(call(values), ty, line);
        }
        let (mut stmts, mut copies, mut args) = (Vec::new(), Vec::new(), Vec::new());
        for v in values {
            let Some(op) = copied(self, &v) else {
                args.push(v);
                continue;
            };
            let copy = self.new_local(Type::I64);
            let made = match op {
                Some(op) => at(K::Rt(op, vec![v]), Type::I64, line),
                None => v,
            };
            stmts.push(Stmt::Let(copy, made));
            args.push(self.local_expr(copy, line));
            copies.push(copy);
        }
        let result = self.new_local(ty);
        stmts.push(Stmt::Let(result, at(call(args), ty, line)));
        for c in copies {
            let free = K::Rt(RtOp::PtrFree, vec![self.local_expr(c, line)]);
            stmts.push(Stmt::Expr(at(free, Type::Unit, line)));
        }
        let value = (ty != Type::Unit).then(|| Box::new(self.local_expr(result, line)));
        at(K::Block(Block { stmts, value }), ty, line)
    }

    /// What C calls for callback `func` (spec 10.7): `func` itself, or,
    /// when it takes a `Shared`, a function made here that takes each as
    /// an address and gives `func` a count of its own, as a Kavach
    /// function owns what it is given and C gave none.
    fn c_entry(&mut self, func: FuncId, ty: Option<Ty>, span: ast::Span) -> Lowered<FuncId> {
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
        if !types.iter().any(|t| self.is_shared(*t)) {
            return Ok(func);
        }
        let ret = self.kir_type(&ret, span)?;
        let line = self.line(span);
        let locals: Vec<Type> = (types.iter())
            .map(|t| if self.is_shared(*t) { Type::I64 } else { *t })
            .collect();
        let params: Vec<ir::Local> = (0..types.len() as ir::Local).collect();
        let args = (params.iter().zip(&types))
            .map(|(l, t)| at(K::Local(*l), *t, line))
            .collect();
        let call = at(K::Call(func, args), ret, line);
        let body = match ret {
            Type::Unit => Block {
                stmts: vec![Stmt::Expr(call)],
                value: None,
            },
            _ => Block {
                stmts: Vec::new(),
                value: Some(Box::new(call)),
            },
        };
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
}
