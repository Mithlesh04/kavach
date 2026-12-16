// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls: of program functions and through function values. A closure's
//! function borrows its closure (`kavach_kir::borrows`): the caller keeps
//! its reference while the call runs, and lets go of a closure it made
//! just for the call afterwards.

use crate::codegen::FnGen;
use cranelift_codegen::ir::{InstBuilder, MemFlags, SigRef, SourceLoc, TrapCode, Value, types};
use cranelift_module::FuncId;
use kavach_kir::Expr;

impl FnGen<'_, '_> {
    /// Calls a program function, which may panic, and returns its results.
    pub(crate) fn call(&mut self, id: FuncId, args: &[Value]) -> Vec<Value> {
        self.before_panic();
        let results = self.plain_call(id, args);
        self.after_panic();
        results
    }

    /// The call alone.
    fn plain_call(&mut self, id: FuncId, args: &[Value]) -> Vec<Value> {
        let fref = self.module.declare_func_in_func(id, self.b.func);
        let inst = self.b.ins().call(fref, args);
        self.b.inst_results(inst).to_vec()
    }

    /// A call of the function at address `code`, which may panic.
    pub(crate) fn call_at(&mut self, sig: SigRef, code: Value, args: &[Value]) -> Vec<Value> {
        self.before_panic();
        let inst = self.b.ins().call_indirect(sig, code, args);
        let results = self.b.inst_results(inst).to_vec();
        self.after_panic();
        results
    }

    /// Calls runtime function `name` and returns its results.
    pub(crate) fn call_rt(&mut self, name: &str, args: &[Value]) -> Vec<Value> {
        let id = self.rt.id(name);
        match crate::cleanup::may_panic(name) {
            true => self.call(id, args),
            false => self.quiet_call(id, args),
        }
    }

    /// A call that never panics, so no panic's list names its line.
    fn quiet_call(&mut self, id: FuncId, args: &[Value]) -> Vec<Value> {
        self.b.set_srcloc(SourceLoc::default());
        let results = self.plain_call(id, args);
        if self.line != 0 {
            self.b.set_srcloc(SourceLoc::new(self.line));
        }
        results
    }

    /// Calls runtime function `name`, which always panics.
    pub(crate) fn fail_rt(&mut self, name: &str, args: &[Value]) {
        let id = self.rt.id(name);
        self.before_panic();
        self.plain_call(id, args);
        self.b.ins().trap(TrapCode::user(1).expect("a trap code"));
    }

    /// Calls runtime function `name` for an op that never panics.
    pub(crate) fn call_rt_quietly(&mut self, name: &str, args: &[Value]) -> Vec<Value> {
        let id = self.rt.id(name);
        self.quiet_call(id, args)
    }

    /// Marks the instructions written from here on as program line
    /// `line` (0 changes nothing), and gives the line before.
    pub(crate) fn at_line(&mut self, line: u32) -> u32 {
        let before = self.line;
        if line != 0 && line != self.line {
            self.line = line;
            self.b.set_srcloc(SourceLoc::new(line));
        }
        before
    }

    /// `at_line` for a call itself, which may have no line: one the
    /// compiler made, as around a function used as a value. A panic's list
    /// leaves it out.
    pub(crate) fn at_call(&mut self, line: u32) -> u32 {
        let before = std::mem::replace(&mut self.line, line);
        if before != line {
            self.b.set_srcloc(match line {
                0 => SourceLoc::default(),
                _ => SourceLoc::new(line),
            });
        }
        before
    }

    /// Calls program function `f` with `values`: straight to it, or, under
    /// `kavach run --hot --native`, to the address its table holds now
    /// (`hot.rs`). A C function is always called straight.
    pub(crate) fn call_program(&mut self, f: u32, values: &[Value]) -> Vec<Value> {
        let id = self.funcs[f as usize];
        let decl = self.module.declarations().get_function_decl(id);
        let (Some(table), cranelift_module::Linkage::Local) = (self.table, decl.linkage) else {
            return self.call(id, values);
        };
        let sig = self.b.import_signature(decl.signature.clone());
        let gv = self.module.declare_data_in_func(table, self.b.func);
        let base = self.b.ins().symbol_value(types::I64, gv);
        let flags = MemFlags::trusted();
        let code = self.b.ins().load(types::I64, flags, base, 8 * f as i32);
        self.call_at(sig, code, values)
    }

    /// A closure for a call that borrows it (`kavach_kir::borrows`), and
    /// whether it was made for the call (then it is let go of after): a
    /// place is read in place unless an argument gives the local it is
    /// read through a new value or moves it away (`callee_kept`).
    pub(crate) fn callee(&mut self, c: &Expr, args: &[Expr]) -> Option<(Value, bool)> {
        self.borrow(c, kavach_kir::borrows::callee_kept(c, args))
    }

    /// The values of the arguments of a call of program function `f`: a
    /// closure's function borrows its closure, which is also given back
    /// when it was made for the call, to be let go of after it.
    pub(crate) fn call_args(
        &mut self,
        f: u32,
        args: &[Expr],
    ) -> Option<(Vec<Value>, Option<Value>)> {
        let mut values = Vec::new();
        let mut made = None;
        let rest = match args.split_first() {
            Some((c, rest)) if self.closures[f as usize] => {
                let (v, owned) = self.callee(c, rest)?;
                values.push(v);
                made = owned.then_some(v);
                rest
            }
            _ => args,
        };
        self.arguments(rest, &mut values);
        Some((values, made))
    }

    /// The values of arguments `args`, into `values`: each heap value is on
    /// its way until the call takes them all.
    fn arguments(&mut self, args: &[Expr], values: &mut Vec<Value>) {
        for a in args {
            if let Some(v) = self.expr(a) {
                if a.ty.is_ref() {
                    self.hold(v);
                }
                values.push(v);
            }
        }
    }

    /// A call through function value `callee`: the closure goes in as the
    /// function's first argument, which its function borrows. Its results:
    /// the value, and the error too when it `fails`.
    pub(crate) fn call_value(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        ty: kavach_kir::Type,
        fails: bool,
        line: u32,
    ) -> Option<Vec<Value>> {
        // The closure is borrowed (`kavach_kir::borrows`): let go of after
        // the call when it was made for it.
        let (f, made) = self.callee(callee, args)?;
        let addr = self.field(f, 0);
        let mut values = vec![f];
        let on_way = self.on_way.len();
        self.arguments(args, &mut values);
        let mut params = vec![callee.ty];
        params.extend(args.iter().map(|a| a.ty));
        let sig = crate::abi::signature(&*self.module, &params, ty, fails);
        let sig = self.b.import_signature(sig);
        self.check_stack(line);
        self.on_way.truncate(on_way);
        let results = self.call_at(sig, addr, &values);
        if made {
            self.release_held(f);
        }
        Some(results)
    }
}
