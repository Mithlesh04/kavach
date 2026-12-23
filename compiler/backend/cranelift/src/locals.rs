// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where locals are kept, and how a function lets go of them. Each is one
//! of Cranelift's variables, which it follows through every block of the
//! function. The end of a function releases all its heap locals, so it
//! makes a value for each of them in each block: a `main` of 130 waits for
//! tasks passed the 2^24 values Cranelift can number. In a function with
//! that many, they are on the stack, where each read and write is one
//! instruction.
//!
//! Every return jumps to one exit block, which releases them once: when
//! each return released them itself, a function with n returns and n
//! locals had n² releases, and a `main` of 70 `try` calls took 50 s to
//! compile.

use crate::codegen::FnGen;
use cranelift_codegen::ir::{
    Block, BlockArg, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, types,
};
use cranelift_frontend::Variable;

/// The heap locals a function may have as variables.
const MOST: usize = 300;

impl FnGen<'_, '_> {
    /// Puts the heap locals on the stack when there are many.
    pub(crate) fn locals_on_stack(&mut self) {
        let heap = self.types.iter().filter(|t| t.is_ref()).count();
        if heap <= MOST {
            return;
        }
        let slot = StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3);
        for i in 0..self.types.len() {
            let on_stack = self.types[i].is_ref();
            let slot = on_stack.then(|| self.b.create_sized_stack_slot(slot.clone()));
            self.slots.push(slot);
        }
    }

    /// The stack's place of `var`, when it is a local kept there.
    fn slot(&self, var: Variable) -> Option<cranelift_codegen::ir::StackSlot> {
        // The locals are the function's first variables, in order.
        *self.slots.get(var.as_u32() as usize)?
    }

    pub(crate) fn use_var(&mut self, var: Variable) -> Value {
        match self.slot(var) {
            Some(slot) => self.b.ins().stack_load(types::I64, slot, 0),
            None => self.b.use_var(var),
        }
    }

    pub(crate) fn def_var(&mut self, var: Variable, v: Value) {
        match self.slot(var) {
            Some(slot) => {
                self.b.ins().stack_store(v, slot, 0);
            }
            None => self.b.def_var(var, v),
        }
    }

    /// Leaves the function with `value`, and `error` (0 when `None`) if it
    /// can fail, through its exit block (`finish_exit`). A local borrowed
    /// only here, as a `for` variable, is emptied on the way, so the exit
    /// doesn't let go of it.
    pub(crate) fn leave_and_return(&mut self, value: Option<Value>, error: Option<Value>) {
        for i in (0..self.vars.len()).rev() {
            if !self.types[i].is_ref() || self.borrowed[i] == self.always_borrowed[i] {
                continue;
            }
            if self.borrowed[i] {
                let none = self.int(types::I64, 0);
                self.def_var(self.vars[i], none);
            } else {
                let v = self.use_var(self.vars[i]);
                self.release(v);
            }
        }
        let mut results: Vec<BlockArg> = value.into_iter().map(BlockArg::from).collect();
        if self.this_fails {
            let error = error.unwrap_or_else(|| self.int(types::I64, 0));
            results.push(error.into());
        }
        let exit = self.exit_block();
        self.b.ins().jump(exit, &results);
        self.after_terminator();
    }

    /// The function's exit block, made on first use, with a parameter for
    /// each value the function returns.
    fn exit_block(&mut self) -> Block {
        if let Some(exit) = self.exit {
            return exit;
        }
        let exit = self.b.create_block();
        let returns: Vec<_> = (self.b.func.signature.returns.iter())
            .map(|r| r.value_type)
            .collect();
        for ty in returns {
            self.b.append_block_param(exit, ty);
        }
        self.exit = Some(exit);
        exit
    }

    /// Writes the exit block: releases every heap local, the last made
    /// first, as a cancelled function returns from the middle of its
    /// blocks (6.1), then returns.
    pub(crate) fn finish_exit(&mut self) {
        let Some(exit) = self.exit else { return };
        self.b.switch_to_block(exit);
        let results = self.b.block_params(exit).to_vec();
        // `main` frees its locals only when leaks are checked: the program
        // ends right after it, and the system takes back all memory.
        let done = self.free_at_exit.map(|flag| {
            let gv = self.module.declare_data_in_func(flag, self.b.func);
            let addr = self.b.ins().symbol_value(types::I64, gv);
            let free = self.b.ins().load(types::I64, MemFlags::trusted(), addr, 0);
            let (release, done) = (self.b.create_block(), self.b.create_block());
            self.b.ins().brif(free, release, &[], done, &[]);
            self.b.switch_to_block(release);
            done
        });
        for i in (0..self.vars.len()).rev() {
            if self.types[i].is_ref() && !self.always_borrowed[i] {
                let v = self.use_var(self.vars[i]);
                self.release(v);
            }
        }
        if let Some(done) = done {
            self.b.ins().jump(done, &[]);
            self.b.switch_to_block(done);
        }
        self.b.ins().return_(&results);
    }
}
