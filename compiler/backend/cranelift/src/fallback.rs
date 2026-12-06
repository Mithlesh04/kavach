// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `Fallback` (`kavach_passes::fuse`): its fast block runs, and a check
//! that fails in it goes to its slow block instead of panicking, which
//! runs the steps again so the program fails where it says (spec 6.1).
//! LLVM builds do the same (`compiler/backend/llvm/src/branches.rs`).

use crate::abi::cl_type;
use crate::codegen::FnGen;
use cranelift_codegen::ir::{InstBuilder, TrapCode, Value};
use kavach_kir::{Block, Type};

impl FnGen<'_, '_> {
    /// A check that failed: runtime function `name`, which panics, then a
    /// trap; inside a `Fallback`'s fast block, a jump to its slow block.
    pub(crate) fn fail_check(&mut self, name: &str, args: &[Value]) {
        if let Some(&slow) = self.fallbacks.last() {
            self.b.ins().jump(slow, &[]);
            return;
        }
        self.call_rt(name, args);
        self.b.ins().trap(TrapCode::user(1).expect("a trap code"));
    }

    /// `fast`, whose failed checks go to `slow` (`kavach_passes::fuse`).
    pub(crate) fn fallback(&mut self, fast: &Block, slow: &Block, t: Type) -> Option<Value> {
        let ty = cl_type(t);
        let (slow_block, merge) = (self.b.create_block(), self.b.create_block());
        if let Some(ty) = ty {
            self.b.append_block_param(merge, ty);
        }
        self.fallbacks.push(slow_block);
        let v = self.block(fast);
        self.fallbacks.pop();
        for (i, v) in [v, None].into_iter().enumerate() {
            let v = if i == 0 {
                v
            } else {
                self.b.switch_to_block(slow_block);
                self.b.set_cold_block(slow_block);
                self.block(slow)
            };
            match (ty, v) {
                (Some(_), Some(v)) => self.b.ins().jump(merge, &[v.into()]),
                (Some(c), None) => {
                    let z = self.zero(t).unwrap_or_else(|| self.int(c, 0));
                    self.b.ins().jump(merge, &[z.into()])
                }
                (None, _) => self.b.ins().jump(merge, &[]),
            };
        }
        self.b.switch_to_block(merge);
        ty.map(|_| self.b.block_params(merge)[0])
    }
}
