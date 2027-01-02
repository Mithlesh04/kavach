// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A panic frees what its task held (decision 0160), as code built by
//! LLVM does (`llvm/src/unwind.rs`). Cranelift has no unwind edges for
//! calls on Windows, so a function keeps each heap value it holds in its
//! frame too, at a place its unwind tables name; as a panic unwinds the
//! frame, the runtime lets go of what is there
//! (`runtime/native/src/unwind_cleanup.rs`). Nothing more runs when no
//! panic passes:
//!
//! - A heap local has a *home*: a copy in the frame, written where the
//!   variable is given a value, 0 when it holds nothing.
//! - A value on its way (made for a call's argument while the next one is
//!   worked out, or to be read and let go of) is written down only around
//!   a call that may panic meanwhile.
//! - A variable an operation changes in place is emptied before the calls
//!   in it: the runtime may have let go of the value before it panics.

use crate::codegen::FnGen;
use cranelift_codegen::CompiledCode;
use cranelift_codegen::cursor::{Cursor, FuncCursor};
use cranelift_codegen::ir::{
    Block as CBlock, InstBuilder, StackSlot, StackSlotData, StackSlotKind, Value, types,
};
use kavach_kir::{Expr, Local, RtOp};

/// The runtime functions that never unwind and are no op's entry: as the
/// LLVM backend marks them.
const NEVER_PANIC: [&str; 5] = [
    "kv_free",
    "kv_bytes_data",
    "kv_bytes_count",
    "kv_map_int_view",
    "kv_thread_limit_slot",
];

/// Where a function keeps what it holds, for a panic.
pub(crate) struct Homes {
    /// Each heap local's home, once it has one.
    locals: Vec<Option<StackSlot>>,
    /// Where values on their way go, the first made first.
    on_way: Vec<StackSlot>,
    /// Whether some call may panic, so the homes matter.
    used: bool,
}

impl Homes {
    /// For a function with `locals` locals.
    pub(crate) fn new(locals: usize) -> Homes {
        Homes {
            locals: vec![None; locals],
            on_way: Vec::new(),
            used: false,
        }
    }

    /// The slots a panic lets go of, in order: values on their way, then
    /// the locals, the last made first.
    fn slots(&self) -> Vec<StackSlot> {
        let locals = self.locals.iter().rev().flatten();
        self.on_way.iter().chain(locals).copied().collect()
    }
}

/// Whether the runtime function `name` may panic.
pub(crate) fn may_panic(name: &str) -> bool {
    !NEVER_PANIC.contains(&name) && !RtOp::ENTRIES_THAT_NEVER_PANIC.contains(&name)
}

impl FnGen<'_, '_> {
    /// Gives heap local `l` the value `v` (owned), in its variable and in
    /// its home; `None` empties it. Other locals only have a variable.
    pub(crate) fn put(&mut self, l: Local, v: Value) {
        self.def_var(self.vars[l as usize], v);
        self.put_home(l, v);
    }

    fn put_home(&mut self, l: Local, v: Value) {
        let i = l as usize;
        if !self.types[i].is_ref() || self.borrowed[i] || self.homes.is_none() {
            return;
        }
        let slot = match self.homes.as_ref().and_then(|h| h.locals[i]) {
            Some(slot) => slot,
            None => {
                let slot = self.word_slot();
                if let Some(h) = self.homes.as_mut() {
                    h.locals[i] = Some(slot);
                }
                slot
            }
        };
        self.b.ins().stack_store(v, slot, 0);
    }

    fn word_slot(&mut self) -> StackSlot {
        let word = StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3);
        self.b.create_sized_stack_slot(word)
    }

    /// `v`, an owned heap value, is on its way: a panic meanwhile lets go
    /// of it, until `release_held` or `self.on_way` is cut back.
    pub(crate) fn hold(&mut self, v: Value) {
        if self.homes.is_some() {
            self.on_way.push(v);
        }
    }

    /// Releases `v`, held by `hold`.
    pub(crate) fn release_held(&mut self, v: Value) {
        if let Some(i) = self.on_way.iter().rposition(|x| *x == v) {
            self.on_way.remove(i);
        }
        self.release(v);
    }

    /// The slot of `e`, worked out while `v` (owned) is on its way.
    pub(crate) fn slot_holding(&mut self, v: Value, e: &Expr) -> Value {
        let on_way = self.on_way.len();
        self.hold(v);
        let slot = self.slot_of(e);
        self.on_way.truncate(on_way);
        slot
    }

    /// The slots of `args` (owned), each heap value on its way until the
    /// last is worked out.
    pub(crate) fn operands(&mut self, args: &[Expr]) -> Vec<Value> {
        let on_way = self.on_way.len();
        let mut slots = Vec::with_capacity(args.len());
        for a in args {
            let slot = self.slot_of(a);
            if a.ty.is_ref() {
                self.hold(slot);
            }
            slots.push(slot);
        }
        self.on_way.truncate(on_way);
        slots
    }

    /// Before a call that may panic: writes down the values on their way,
    /// and empties the home of the variable being changed.
    pub(crate) fn before_panic(&mut self) {
        let Some(homes) = self.homes.as_mut() else {
            return;
        };
        homes.used = true;
        if let Some(l) = self.changing {
            let empty = self.int(types::I64, 0);
            self.put_home(l, empty);
        }
        for (k, v) in self.on_way.clone().into_iter().enumerate() {
            let slot = self.way_slot(k);
            self.b.ins().stack_store(v, slot, 0);
        }
    }

    /// After the call returned: the places of values on their way are
    /// empty again.
    pub(crate) fn after_panic(&mut self) {
        if self.homes.is_none() || self.on_way.is_empty() {
            return;
        }
        let empty = self.int(types::I64, 0);
        for k in 0..self.on_way.len() {
            let slot = self.way_slot(k);
            self.b.ins().stack_store(empty, slot, 0);
        }
    }

    fn way_slot(&mut self, k: usize) -> StackSlot {
        if let Some(slot) = self.homes.as_ref().and_then(|h| h.on_way.get(k)) {
            return *slot;
        }
        let slot = self.word_slot();
        if let Some(h) = self.homes.as_mut() {
            h.on_way.push(slot);
        }
        slot
    }

    /// Once the body is written: every home starts empty, at the top of
    /// `entry`. Gives the slots a panic lets go of, in order.
    pub(crate) fn start_homes(&mut self, entry: CBlock) -> Vec<StackSlot> {
        let Some(homes) = self.homes.as_ref().filter(|h| h.used) else {
            return Vec::new();
        };
        let slots = homes.slots();
        if slots.is_empty() {
            return slots;
        }
        let mut top = FuncCursor::new(self.b.func).at_first_insertion_point(entry);
        let empty = top.ins().iconst(types::I64, 0);
        for slot in &slots {
            top.ins().stack_store(empty, *slot, 0);
        }
        slots
    }
}

/// The calls in the compiled function `code` that a panic may come from:
/// for each, how many bytes from its start it returns to, and its line
/// (`kavach_runtime_native::call_places`).
pub(crate) fn calls(code: &CompiledCode) -> Vec<(u32, u32)> {
    let lines = code.buffer.get_srclocs_sorted();
    (code.buffer.call_sites())
        .filter_map(|c| {
            let last = lines.partition_point(|l| l.start < c.ret_addr);
            let at = lines[..last].last().filter(|l| c.ret_addr <= l.end)?;
            let line = at.loc.bits() & !kavach_kir::SECRET_LINE;
            (!at.loc.is_default() && line != 0).then_some((c.ret_addr, line))
        })
        .collect()
}

/// Where `slots` are in the frame of the compiled function `code`, as
/// bytes from its frame pointer: the stack slots start `frame_size` below
/// it (the saved registers and the fixed storage between them).
pub(crate) fn places(code: &CompiledCode, slots: &[StackSlot]) -> Vec<i32> {
    (slots.iter())
        .map(|s| code.sized_stackslot_offsets[*s] as i32 - code.frame_size as i32)
        .collect()
}
