// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `room_for(n)` (spec 5.10): a list made only when the machine has the
//! memory for it, which `runtime/process` knows. An entry of its own, so
//! other programs with lists don't link that crate (decision 0024).

crate::rt_data::entry!(kv_rt_room, |_op, a, _b, _c, code, _line| {
    crate::capacity::room(a, code, kavach_runtime_process::machine::past_memory)
});
