// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The stack check before each call (spec 3.8). While tasks take turns,
//! every thread reads the runtime's one limit, `kv_stack_limit`, which
//! belongs to the task whose turn it is. When tasks run on several
//! threads at once (`spawn cores`, spec 9.8), each thread has its own
//! limit: a function reads it once, on entry, through the runtime's
//! `kv_thread_limit_slot`, as a function's frame never leaves its stack.

use crate::codegen::FnGen;
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{InstBuilder, MemFlags, Value, types};
use cranelift_module::Module;

impl FnGen<'_, '_> {
    /// This thread's stack limit, read through its slot.
    pub(crate) fn thread_limit(&mut self) -> Value {
        let slot = self.call_rt("kv_thread_limit_slot", &[])[0];
        self.b.ins().load(types::I64, MemFlags::trusted(), slot, 0)
    }

    /// Before a call at `line`: panic there if the stack is nearly used
    /// up (spec 3.8), as in the interpreter. It is a load (none with a
    /// limit per thread), a compare and a branch, with no store, so calls
    /// stay as cheap as the hardware allows.
    pub(crate) fn check_stack(&mut self, line: u32) {
        // A call the compiler made has no line of its own (`at_call`).
        let line = if line == 0 { self.fn_line } else { line };
        let limit = match self.own_limit {
            Some(limit) => limit,
            None => {
                let gv = self
                    .module
                    .declare_data_in_func(self.stack_limit, self.b.func);
                let addr = self.b.ins().symbol_value(types::I64, gv);
                self.b.ins().load(types::I64, MemFlags::trusted(), addr, 0)
            }
        };
        let sp = self.b.ins().get_stack_pointer(types::I64);
        let too_deep = self.b.ins().icmp(IntCC::UnsignedLessThan, sp, limit);
        let (bad, ok) = (self.b.create_block(), self.b.create_block());
        self.b.ins().brif(too_deep, bad, &[], ok, &[]);
        self.b.switch_to_block(bad);
        self.b.set_cold_block(bad);
        let line = self.i32(line as i64);
        self.fail_rt("kv_stack_overflow", &[line]);
        self.b.switch_to_block(ok);
    }
}
