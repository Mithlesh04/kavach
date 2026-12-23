// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! What C calls for a library's export that takes or gives records by
//! value, as C structs (spec 10.10, decision 0228): a function made here.
//! It takes the arguments as this machine's C passes them (`c_abi.rs`): a
//! record's parts in registers, written into C memory, or the address of
//! C's copy; reads each record from there, and calls the export. A record
//! result is written where the export's C function says: memory it reads
//! the parts back from, the caller's hidden result pointer, or, for a
//! function that can fail, its `result` pointer (unless null). The
//! backends follow the descriptor (`c_abi::export_descriptor`).

use crate::lower::{Lowered, Lowerer};
use crate::lower_agents::when;
use kavach_kir::RtOp;
use kavach_kir::c_abi::{self, Layout, Part, Passed, Returned, Rules};
use kavach_kir::ir::{self, BinOp, Block, ExprKind as K, FastOp, FuncId, Stmt, Type};

fn at(kind: K, ty: Type, line: u32) -> ir::Expr {
    ir::Expr { kind, ty, line }
}

impl Lowerer<'_> {
    /// Each export of `roots` as C calls it, lowered into `functions`:
    /// itself with an empty descriptor, or the function made for it.
    pub(crate) fn c_exports(
        &mut self,
        roots: &[FuncId],
        functions: &[ir::Function],
    ) -> Lowered<Vec<(FuncId, String)>> {
        let mut out = Vec::new();
        for &root in roots {
            let f = &functions[root as usize];
            let types: Vec<Type> = f.params.iter().map(|p| f.locals[*p as usize]).collect();
            let records = (types.iter().chain([&f.ret])).any(|t| self.c_layout(*t).is_some());
            out.push(match records {
                true => self.c_export(root, &types, f.ret, f.fails)?,
                false => (root, String::new()),
            });
        }
        Ok(out)
    }

    /// The function C calls for export `func`, which takes `types` and
    /// gives `ret`, and its descriptor.
    fn c_export(
        &mut self,
        func: FuncId,
        types: &[Type],
        ret: Type,
        fails: bool,
    ) -> Lowered<(FuncId, String)> {
        let decl = self.decl_of(func);
        let span = decl.name.span;
        let err = match (&decl.errors, fails) {
            (Some(t), true) => Some(self.written_type(t)?),
            _ => None,
        };
        let Some(rules) = Rules::here() else {
            return Err(self.unsupported("a record by value to or from C on this machine", span));
        };
        let line = self.line(span);
        let result = self.c_layout(ret);
        let made_ret = if result.is_some() { Type::Unit } else { ret };
        let saved = self.save_function(made_ret);
        let made = self.c_export_body(func, (types, ret, err), rules, line);
        let locals = std::mem::take(&mut self.locals);
        self.restore_function(saved);
        let (params, body, descriptor) = made?;
        let name = format!("{} (called by C)", decl.name.name);
        let made = self.add_function(ir::Function {
            name,
            params,
            ret: made_ret,
            locals,
            names: Vec::new(),
            body,
            line,
            fails,
            external: None,
            variadic: false,
        });
        Ok((made, descriptor))
    }

    /// The parameters, body and descriptor of the function C calls for
    /// `func`, of `types`, `ret` and error type `err`.
    fn c_export_body(
        &mut self,
        func: FuncId,
        (types, ret, err): (&[Type], Type, Option<Type>),
        rules: Rules,
        line: u32,
    ) -> Lowered<(Vec<ir::Local>, Block, String)> {
        let layouts: Vec<_> = types.iter().map(|t| self.c_layout(*t)).collect();
        let flat: Vec<_> = types.iter().map(|t| self.c_scalars(*t)).collect();
        let result = self.c_layout(ret);
        let flat_result = self.c_scalars(ret);
        let (mut params, mut words, mut stmts) = (Vec::new(), Vec::new(), Vec::new());
        // Where the record result goes: first, unless the call can fail.
        let returned = (result.as_ref().filter(|_| err.is_none())).map(|(size, _)| {
            let layout = Layout {
                size: *size,
                fields: &flat_result,
            };
            (c_abi::returned(rules, &layout), *size)
        });
        let mut result_word = "n".to_string();
        let mut place = None;
        if let Some((how, size)) = &returned {
            let local = self.new_local(Type::I64);
            params.push(local);
            place = Some(local);
            words.push(match how {
                Returned::Hidden => format!("h{size}"),
                Returned::Parts(_) => format!("m{}", size.max(&16)),
            });
            result_word = c_abi::result_word(how);
        }
        let kinds: Vec<Result<Layout, Type>> = (layouts.iter().zip(&flat).zip(types))
            .map(|((l, f), t)| match l {
                Some((size, _)) => Ok(Layout {
                    size: *size,
                    fields: f,
                }),
                None => Err(*t),
            })
            .collect();
        let refs: Vec<Result<&Layout, Type>> =
            kinds.iter().map(|k| k.as_ref().map_err(|t| *t)).collect();
        let hidden = matches!(returned, Some((Returned::Hidden, _)));
        let passed = c_abi::passed(rules, &refs, hidden);
        let (mut args, mut memory) = (Vec::new(), Vec::new());
        for ((t, how), layout) in types.iter().zip(&passed).zip(&layouts) {
            let (Some(how), Some((size, fields))) = (how, layout) else {
                let local = self.new_local(*t);
                params.push(local);
                words.push("n".into());
                args.push(local);
                continue;
            };
            let parts = match how {
                Passed::Parts(parts) => parts.clone(),
                Passed::Pushed { pad, words: pushed } => {
                    // Registers C left unused, then the words on the stack.
                    for _ in 0..*pad {
                        params.push(self.new_local(pushed[0].ty()));
                        words.push("n".into());
                    }
                    pushed.clone()
                }
                Passed::Copy | Passed::Stack => {
                    let local = self.new_local(Type::I64);
                    params.push(local);
                    words.push(match how {
                        Passed::Stack => format!("s{size}"),
                        _ => "n".into(),
                    });
                    let address = self.local_expr(local, line);
                    let read = self.record_access(*t, fields, address, None, line)?;
                    let arg = self.new_local(*t);
                    stmts.push(Stmt::Let(arg, read));
                    args.push(arg);
                    continue;
                }
            };
            let mem = self.new_local(Type::I64);
            let count = at(K::Int(1), Type::I64, line);
            let bytes = at(K::Int((*size).max(16)), Type::I64, line);
            let alloc = K::Rt(RtOp::PtrAlloc, vec![count, bytes]);
            stmts.push(Stmt::Let(mem, at(alloc, Type::I64, line)));
            memory.push(mem);
            for (part, offset) in Part::offsets(&parts) {
                let local = self.new_local(part.ty());
                params.push(local);
                words.push("n".into());
                let offset = Box::new(at(K::Int(offset), Type::I64, line));
                let base = Box::new(self.local_expr(mem, line));
                let to = at(K::Fast(FastOp::Add, base, offset), Type::I64, line);
                let value = self.local_expr(local, line);
                let write = K::Rt(RtOp::PtrWrite, vec![to, value]);
                stmts.push(Stmt::Expr(at(write, Type::Unit, line)));
            }
            let address = self.local_expr(mem, line);
            let read = self.record_access(*t, fields, address, None, line)?;
            let arg = self.new_local(*t);
            stmts.push(Stmt::Let(arg, read));
            args.push(arg);
        }
        // The records are read: their C memory isn't needed any more.
        for mem in memory {
            let free = K::Rt(RtOp::PtrFree, vec![self.local_expr(mem, line)]);
            stmts.push(Stmt::Expr(at(free, Type::Unit, line)));
        }
        if err.is_some() && result.is_some() {
            // A function that can fail writes its value through `result`.
            let local = self.new_local(Type::I64);
            params.push(local);
            words.push("n".into());
            place = Some(local);
        }
        let args = args.iter().map(|a| self.local_expr(*a, line)).collect();
        let call = at(K::Call(func, args), ret, line);
        let value = self.new_local(ret);
        match err {
            Some(err) => {
                let error = self.new_local(err);
                stmts.push(Stmt::LetResult { value, error, call });
                let fail = K::Fail(Box::new(self.local_expr(error, line)));
                let fail = vec![Stmt::Expr(at(fail, Type::Unit, line))];
                stmts.push(when(self.failed(error, line), fail, line));
            }
            None => stmts.push(Stmt::Let(value, call)),
        }
        let back = match (place, &result) {
            (Some(place), Some((_, fields))) => {
                let to = self.local_expr(place, line);
                let record = Some(self.local_expr(value, line));
                let write = self.record_access(ret, fields, to, record, line)?;
                let zero = Box::new(at(K::Int(0), Type::I64, line));
                let given = K::Binary(BinOp::Ne, Box::new(self.local_expr(place, line)), zero);
                stmts.push(when(
                    at(given, Type::Bool, line),
                    vec![Stmt::Expr(write)],
                    line,
                ));
                None
            }
            _ if ret == Type::Unit => None,
            _ => Some(Box::new(self.local_expr(value, line))),
        };
        let descriptor = c_abi::export_descriptor(&result_word, &words);
        Ok((params, Block { stmts, value: back }, descriptor))
    }
}
