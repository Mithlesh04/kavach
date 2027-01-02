// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The runtime calls that never panic (decision 0160): native code calls
//! them with no unwind edge, so a function that calls them often needs no
//! cleanup for each call. Every other call may panic and gets one.
//!
//! A wrong entry only leaks: a call listed here that does panic unwinds
//! past its caller's cleanup, so what the caller held is not freed. It
//! never crashes, as the calls are not marked as unwinding never.
//! `runtime/native/src/never_panic_tests.rs` checks each entry's code.

use super::RtOp;

impl RtOp {
    /// Runtime functions that never panic: they make an object (running
    /// out of memory ends the program, it is not a panic), read one, or
    /// let go of one (a `drop` waits for a statement's end).
    pub const ENTRIES_THAT_NEVER_PANIC: &'static [&'static str] = &[
        "kv_record",
        "kv_list",
        "kv_init",
        "kv_set",
        "kv_some",
        "kv_is_some",
        "kv_map_new",
        "kv_str_new",
        "kv_str_same",
        "kv_take_error",
        "kv_variant_of",
        "kv_field_of",
    ];

    /// Ops that never panic: flags, the line a call is made from, the
    /// error trace, and the constants kept once per thread.
    pub fn never_panics(self) -> bool {
        matches!(
            self,
            RtOp::TaskCancelling
                | RtOp::TaskStopPoint
                | RtOp::CallLineSet
                | RtOp::CallLineSwap
                | RtOp::ErrorTried
                | RtOp::ErrorCaught
                | RtOp::ContractValues
                | RtOp::ConstHas
                | RtOp::ConstGet
                | RtOp::ConstKeep
        )
    }

    /// Ops a quiet loop chunk may call (decision 0031): they never panic
    /// and touch no state another thread shares, so chunks on several
    /// cores call them at once. `on cores xs.sum(f)` of floats keeps an
    /// exact sum in each chunk (spec 14.2).
    pub fn in_chunks(self) -> bool {
        matches!(self, RtOp::ExactNew | RtOp::ExactAdd)
    }
}
