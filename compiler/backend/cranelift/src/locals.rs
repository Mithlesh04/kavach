// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where locals are kept. Each is one of Cranelift's variables, which it
//! follows through every block of the function. The end of a function
//! releases all its heap locals, so it makes a value for each of them in
//! each block: a `main` of 130 waits for tasks passed the 2^24 values
//! Cranelift can number. In a function with that many, they are on the
//! stack, where each read and write is one instruction.

use crate::codegen::FnGen;
use cranelift_codegen::ir::{InstBuilder, StackSlotData, StackSlotKind, Value, types};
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
}
