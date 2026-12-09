// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Calls: of program functions and through function values. A closure's
//! function borrows its closure (`kavach_kir::borrows`): the caller keeps
//! its reference while the call runs, and lets go of a closure it made
//! just for the call afterwards.

use crate::codegen::FnGen;
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, types};
use kavach_kir::Expr;

impl FnGen<'_, '_> {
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
        let call = self.b.ins().call_indirect(sig, code, values);
        self.b.inst_results(call).to_vec()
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
        values.extend(rest.iter().filter_map(|a| self.expr(a)));
        Some((values, made))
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
        values.extend(args.iter().filter_map(|a| self.expr(a)));
        let mut params = vec![callee.ty];
        params.extend(args.iter().map(|a| a.ty));
        let sig = crate::abi::signature(&*self.module, &params, ty, fails);
        let sig = self.b.import_signature(sig);
        self.check_stack(line);
        let call = self.b.ins().call_indirect(sig, addr, &values);
        let results = self.b.inst_results(call).to_vec();
        if made {
            self.release(f);
        }
        Some(results)
    }
}
