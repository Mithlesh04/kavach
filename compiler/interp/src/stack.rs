// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How deep interpreted calls may go (spec 3.8): the interpreter recurses
//! on its thread's stack, so it measures how much of the stack is in use
//! instead of counting calls.

use crate::interp::Interp;
use crate::value::Flow;
use kavach_ast::Span;
use kavach_runtime_core::walks;

/// How much of the thread's stack calls may use before a call is a stack
/// overflow, a panic (spec 3.8): all of it but a margin for the call that
/// finds it so. Measured, not counted, so a call takes the room it needs
/// in any build: about 45,000 small calls deep in a release build, 16,000
/// in a debug one. On the playground's 16 MB stack (decision 0170), an
/// eighth of it is the margin.
const STACK_USE: usize = crate::STACK_SIZE - (crate::STACK_SIZE / 8);

/// This thread's calls start here: near enough the top of its stack.
pub(crate) fn start() {
    let here = 0u8;
    let at = std::ptr::addr_of!(here) as usize;
    walks::LIMIT.set(at.saturating_sub(STACK_USE).max(1));
}

/// Whether a call now would use more of the stack than calls may: then it
/// is a stack overflow, a panic.
pub(crate) fn too_deep() -> bool {
    walks::past_limit()
}

impl<'a> Interp<'a> {
    /// After a walk over a value: the panic, when the value was nested too
    /// deeply for the stack, or its JSON text too long.
    #[inline]
    pub(crate) fn walked(&self, span: Span) -> Result<(), Flow<'a>> {
        match walks::take_stopped() {
            None => Ok(()),
            Some(why) => Err(self.panic(why.message(), span)),
        }
    }
}
